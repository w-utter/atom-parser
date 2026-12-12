use crate::Parsed;
#[cfg(feature = "async_parsing")]
use crate::{AsyncParse, AsyncSeek, PollReader, Readable, TakeReader, impl_take_reader};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::{Offset, Options, ParseError, TrailingReader, TryFromIntError};
#[cfg(feature = "sync_parsing")]
use crate::{Parse, Reader};

pub struct Padded<O, S, T> {
    _pd: core::marker::PhantomData<(O, S, T)>,
}

impl<U, S, T: Parsed> Parsed for Padded<U, S, T> {
    type Output<O> = <T as Parsed>::Output<U>;
}

// cant use parse here since it needs a size
#[cfg(feature = "sync_parsing")]
impl<O: Offset, S: TryInto<O>, T: Parse<O>> Padded<O, S, T> {
    pub fn parse_from_len<R: Reader<O>, P: Options>(
        size: S,
        reader: &mut R,
        opts: P,
    ) -> Result<<T as Parsed>::Output<O>, ParseError> {
        let offset = reader.offset();
        let size: O = size
            .try_into()
            .map_err(|_| ParseError::IntegerConversion(TryFromIntError))?;

        let max_offset = offset + size;
        let mut r = TrailingReader::new(reader, max_offset);
        let inner = T::parse(&mut r, opts)?;
        r.seek_remaining()?;
        Ok(inner)
    }
}

#[cfg(feature = "sync_parsing")]
impl<O: Offset, T: Parse<O>> Padded<O, O, T> {
    pub fn parse_from_predicate<
        R: Reader<O>,
        P: Options,
        const M: usize,
        F: FnMut(&[u8; M]) -> bool,
        const ADVANCE_AFTER_PREDICATE: bool,
    >(
        reader: &mut R,
        opts: P,
        f: F,
    ) -> Result<<T as Parsed>::Output<O>, ParseError> {
        let inner = T::parse(reader, opts)?;
        let _ = reader.read_until::<_, _, ADVANCE_AFTER_PREDICATE>(f)?;
        Ok(inner)
    }
}

#[cfg(feature = "async_parsing")]
pub enum AsyncPaddedParse<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
    S,
    T: AsyncParse<O>,
> where
    <T as Parsed>::Output<O>: Unpin,
{
    Setup(O, S, R, P),
    ParsingInner(<T as AsyncParse<O>>::Fut<P, TrailingReader<O, R>>),
    SeekRemaining(
        <T as Parsed>::Output<O>,
        AsyncSeek<O, TrailingReader<O, R>>,
        P,
    ),
    Done(R, P),
    Empty,
}

#[cfg(feature = "async_parsing")]
impl<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
    S: TryInto<O> + Unpin,
    T: AsyncParse<O>,
> Future for AsyncPaddedParse<P, O, R, S, T>
where
    <T as Parsed>::Output<O>: Unpin,
{
    type Output = Result<<T as Parsed>::Output<O>, ParseError>;
    fn poll(
        mut self: core::pin::Pin<&mut Self>,
        cx: &mut core::task::Context<'_>,
    ) -> core::task::Poll<Self::Output> {
        use core::pin::Pin;
        use core::task::Poll;
        loop {
            let this = core::mem::replace(&mut *self, Self::Empty);
            match this {
                Self::Setup(offset, size, reader, opts) => {
                    let size = match size.try_into() {
                        Ok(size) => size,
                        Err(_) => {
                            *self = Self::Done(reader, opts);
                            return Poll::Ready(Err(ParseError::IntegerConversion(
                                TryFromIntError,
                            )));
                        }
                    };

                    let max_offset = offset + size;
                    let r = TrailingReader::new(reader, max_offset);
                    *self = Self::ParsingInner(T::create_fut(r, opts));
                }
                Self::ParsingInner(mut fut) => match Pin::new(&mut fut).poll(cx) {
                    Poll::Pending => {
                        *self = Self::ParsingInner(fut);
                        return Poll::Pending;
                    }
                    Poll::Ready(f) => {
                        let (reader, opts) = fut.take_reader();
                        let inner = match f {
                            Ok(inner) => inner,
                            Err(e) => {
                                *self = Self::Done(reader.reader, opts);
                                return Poll::Ready(Err(e));
                            }
                        };
                        let remaining = reader.remaining_size();
                        let seek = AsyncSeek::seek(reader, remaining);
                        *self = Self::SeekRemaining(inner, seek, opts);
                    }
                },
                Self::SeekRemaining(inner, mut seek, opts) => match Pin::new(&mut seek).poll(cx) {
                    Poll::Pending => {
                        *self = Self::SeekRemaining(inner, seek, opts);
                        return Poll::Pending;
                    }
                    Poll::Ready(res) => {
                        *self = Self::Done(seek.reader.reader, opts);
                        let _ = res?;
                        return Poll::Ready(Ok(inner));
                    }
                },
                Self::Done(..) => panic!("poll after future complete"),
                Self::Empty => unreachable!(),
            }
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<P: Options + Unpin, O: Offset + Unpin, R: PollReader<O> + Unpin, S, T: AsyncParse<O>>
    TakeReader<P, R> for AsyncPaddedParse<P, O, R, S, T>
where
    <T as Parsed>::Output<O>: Unpin,
{
    impl_take_reader! {}

    fn borrow_reader(&mut self) -> (&mut R, &P) {
        match self {
            Self::Setup(_, _, reader, opts) => (reader, opts),
            Self::ParsingInner(fut) => {
                let (reader, opts) = fut.borrow_reader();
                (&mut reader.reader, opts)
            }
            Self::SeekRemaining(_, seek, opts) => (&mut seek.reader.reader, opts),
            Self::Done(reader, opts) => (reader, opts),
            Self::Empty => unreachable!(),
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<O: Offset + Unpin, S: TryInto<O> + Unpin, T: AsyncParse<O>> Padded<O, S, T>
where
    <T as Parsed>::Output<O>: Unpin,
{
    pub fn create_fut_from_len<P: Options + Unpin, R: PollReader<O> + Unpin>(
        size: S,
        reader: R,
        opts: P,
    ) -> AsyncPaddedParse<P, O, R, S, T> {
        let offset = reader.offset();
        AsyncPaddedParse::Setup(offset, size, reader, opts)
    }
}

#[cfg(feature = "async_parsing")]
impl<O: Offset + Unpin, T: AsyncParse<O>> Padded<O, O, T>
where
    <T as Parsed>::Output<O>: Unpin,
{
    pub fn create_fut_from_predicate<
        P: Options + Unpin,
        R: PollReader<O> + Unpin,
        F: FnMut(&[u8; M]) -> bool,
        const M: usize,
        const ADVANCE_AFTER_PREDICATE: bool,
    >(
        reader: R,
        options: P,
        f: F,
    ) -> PaddedPredicateParse<P, O, R, T, F, M, ADVANCE_AFTER_PREDICATE> {
        PaddedPredicateParse::ParseInner(T::create_fut(reader, options), f)
    }
}

#[cfg(feature = "async_parsing")]
pub enum PaddedPredicateParse<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
    T: AsyncParse<O>,
    F,
    const M: usize,
    const ADVANCE_AFTER_PREDICATE: bool,
> where
    <T as Parsed>::Output<O>: Unpin,
{
    ParseInner(<T as AsyncParse<O>>::Fut<P, R>, F),
    SeekRemaining(
        <T as Parsed>::Output<O>,
        crate::reader::async_reader::AsyncReadUntil<F, R, O, M, ADVANCE_AFTER_PREDICATE>,
        P,
    ),
    Done(R, P),
    Empty,
}

#[cfg(feature = "async_parsing")]
impl<
    T: AsyncParse<O> + Unpin,
    P: Options + Unpin,
    F: FnMut(&[u8; M]) -> bool + Unpin,
    const M: usize,
    const ADVANCE_AFTER_PRED: bool,
    R: PollReader<O> + Unpin,
    O: Offset + Unpin,
> Future for PaddedPredicateParse<P, O, R, T, F, M, ADVANCE_AFTER_PRED>
where
    <T as Parsed>::Output<O>: Unpin,
{
    type Output = Result<<T as Parsed>::Output<O>, ParseError>;
    fn poll(
        mut self: core::pin::Pin<&mut Self>,
        cx: &mut core::task::Context<'_>,
    ) -> core::task::Poll<Self::Output> {
        loop {
            let this = core::mem::replace(&mut *self, Self::Empty);
            match this {
                Self::ParseInner(mut fut, f) => match core::pin::Pin::new(&mut fut).poll(cx) {
                    core::task::Poll::Pending => {
                        *self = Self::ParseInner(fut, f);
                        return core::task::Poll::Pending;
                    }
                    core::task::Poll::Ready(res) => {
                        let (reader, opts) = fut.take_reader();
                        let inner = match res {
                            Ok(r) => r,
                            Err(e) => {
                                *self = Self::Done(reader, opts);
                                return core::task::Poll::Ready(Err(e));
                            }
                        };
                        *self = Self::SeekRemaining(
                            inner,
                            crate::reader::async_reader::AsyncReadUntil::read_until(reader, f),
                            opts,
                        );
                    }
                },
                Self::SeekRemaining(inner, mut seek, opts) => {
                    match core::pin::Pin::new(&mut seek).poll(cx) {
                        core::task::Poll::Pending => {
                            *self = Self::SeekRemaining(inner, seek, opts);
                            return core::task::Poll::Pending;
                        }
                        core::task::Poll::Ready(s) => {
                            let reader = seek.reader;
                            *self = Self::Done(reader, opts);
                            let _ = s?;
                            return core::task::Poll::Ready(Ok(inner));
                        }
                    }
                }
                Self::Done(..) => panic!("future polled after completion"),
                Self::Empty => unreachable!(),
            }
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<
    T: AsyncParse<O> + Unpin,
    P: Options + Unpin,
    F: FnMut(&[u8; M]) -> bool + Unpin,
    const M: usize,
    const ADVANCE_AFTER_PRED: bool,
    R: PollReader<O> + Unpin,
    O: Offset + Unpin,
> TakeReader<P, R> for PaddedPredicateParse<P, O, R, T, F, M, ADVANCE_AFTER_PRED>
where
    <T as Parsed>::Output<O>: Unpin,
{
    fn take_reader(self) -> (R, P) {
        match self {
            Self::Done(reader, opts) => (reader, opts),
            _ => panic!("invalid padded predicate take reader state"),
        }
    }
    fn borrow_reader(&mut self) -> (&mut R, &P) {
        match self {
            Self::ParseInner(f, _) => f.borrow_reader(),
            Self::SeekRemaining(_, seek, opts) => (&mut seek.reader, opts),
            Self::Done(reader, opts) => (reader, opts),
            Self::Empty => unreachable!(),
        }
    }
}
