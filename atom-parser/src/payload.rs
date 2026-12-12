#[cfg(feature = "sync_parsing")]
use crate::Reader;
#[cfg(feature = "async_parsing")]
use crate::{AsyncSeek, PollReader, TakeReader, impl_take_reader};
use crate::{Extent, Offset};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::{Options, ParseError, TryFromIntError};

#[derive(Debug)]
pub struct Payload<O, S = O> {
    offset: O,
    size: S,
}

impl<O: Offset, S: Copy> Payload<O, S> {
    pub fn extent(&self) -> Extent<O, S> {
        let Self { offset, size, .. } = self;

        Extent {
            offset: *offset,
            len: *size,
        }
    }

    pub fn from_extent(extent: Extent<O, S>) -> Self {
        let Extent { offset, len } = extent;

        Self { offset, size: len }
    }
}

#[cfg(feature = "sync_parsing")]
impl<O: Offset> Payload<O> {
    pub fn parse<T: Reader<O>, P: Options>(reader: &mut T, _: P) -> Result<Self, ParseError> {
        let offset = reader.offset();
        let size = reader.remaining_size();
        reader.seek(size)?;
        Ok(Self { offset, size })
    }

    pub fn parse_from_predicate<
        T: Reader<O>,
        P: Options,
        const M: usize,
        F: FnMut(&[u8; M]) -> bool,
        const ADVANCE_AFTER_PREDICATE: bool,
    >(
        reader: &mut T,
        _: P,
        f: F,
    ) -> Result<Self, ParseError> {
        let offset = reader.offset();
        let size = reader.read_until::<_, _, ADVANCE_AFTER_PREDICATE>(f)?;
        Ok(Self { size, offset })
    }
}

#[cfg(feature = "sync_parsing")]
impl<O: Offset + core::convert::TryFrom<S>, S: Copy> Payload<O, S> {
    pub fn parse_from_len<T: Reader<O>, P: Options>(
        size: S,
        reader: &mut T,
        _: P,
    ) -> Result<Self, ParseError> {
        let offset = reader.offset();

        let payload_size =
            O::try_from(size).map_err(|_| ParseError::IntegerConversion(TryFromIntError))?;
        reader.seek(payload_size)?;

        Ok(Self { offset, size })
    }
}

#[cfg(feature = "async_parsing")]
pub struct PayloadPredicateParse<
    P,
    O: Unpin,
    R,
    F,
    const M: usize,
    const ADVANCE_AFTER_PREDICATE: bool,
>(
    P,
    O,
    crate::reader::async_reader::AsyncReadUntil<F, R, O, M, ADVANCE_AFTER_PREDICATE>,
);

#[cfg(feature = "async_parsing")]
impl<
    P: Options + Unpin,
    F: FnMut(&[u8; M]) -> bool + Unpin,
    const M: usize,
    const ADVANCE_AFTER_PRED: bool,
    R: PollReader<O> + Unpin,
    O: Offset + Unpin,
> Future for PayloadPredicateParse<P, O, R, F, M, ADVANCE_AFTER_PRED>
{
    type Output = Result<Payload<O>, ParseError>;
    fn poll(
        mut self: core::pin::Pin<&mut Self>,
        cx: &mut core::task::Context<'_>,
    ) -> core::task::Poll<Self::Output> {
        let size = core::task::ready!(core::pin::Pin::new(&mut self.2).poll(cx)?);
        core::task::Poll::Ready(Ok(Payload {
            offset: self.1,
            size,
        }))
    }
}

#[cfg(feature = "async_parsing")]
impl<
    P: Options + Unpin,
    F: FnMut(&[u8; M]) -> bool + Unpin,
    const M: usize,
    const ADVANCE_AFTER_PRED: bool,
    R: PollReader<O> + Unpin,
    O: Offset + Unpin,
> TakeReader<P, R> for PayloadPredicateParse<P, O, R, F, M, ADVANCE_AFTER_PRED>
{
    fn take_reader(self) -> (R, P) {
        (self.2.reader, self.0)
    }
    fn borrow_reader(&mut self) -> (&mut R, &P) {
        (&mut self.2.reader, &self.0)
    }
}

#[cfg(feature = "async_parsing")]
pub enum PayloadParse<P, O: Unpin, R, S = O> {
    Waiting(R, P, O, S),
    Seek(P, O, S, AsyncSeek<O, R>),
    Done(R, P),
    Empty,
}

#[cfg(feature = "async_parsing")]
impl<
    P: Options + Unpin,
    O: Offset + Unpin + core::convert::TryFrom<S>,
    R: PollReader<O> + Unpin,
    S: Copy + Unpin,
> Future for PayloadParse<P, O, R, S>
{
    type Output = Result<Payload<O, S>, ParseError>;
    fn poll(
        mut self: core::pin::Pin<&mut Self>,
        cx: &mut core::task::Context<'_>,
    ) -> core::task::Poll<Self::Output> {
        loop {
            let this = core::mem::replace(&mut *self, Self::Empty);
            match this {
                Self::Waiting(reader, opts, offset, size) => {
                    let payload_size = match O::try_from(size)
                        .map_err(|_| ParseError::IntegerConversion(TryFromIntError))
                    {
                        Ok(payload_size) => payload_size,
                        Err(e) => {
                            *self = Self::Done(reader, opts);
                            return core::task::Poll::Ready(Err(e));
                        }
                    };
                    let seek = AsyncSeek::seek(reader, payload_size);
                    *self = Self::Seek(opts, offset, size, seek);
                }
                Self::Seek(opts, offset, size, mut fut) => {
                    match core::pin::Pin::new(&mut fut).poll(cx) {
                        core::task::Poll::Pending => {
                            *self = Self::Seek(opts, offset, size, fut);
                            return core::task::Poll::Pending;
                        }
                        core::task::Poll::Ready(res) => {
                            *self = Self::Done(fut.reader, opts);
                            let _ = res?;
                            return core::task::Poll::Ready(Ok(Payload { offset, size }));
                        }
                    }
                }
                Self::Done(..) => panic!("poll after future complete"),
                Self::Empty => unreachable!(),
            }
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<P, O: Unpin, R, S> TakeReader<P, R> for PayloadParse<P, O, R, S> {
    impl_take_reader! {}

    fn borrow_reader(&mut self) -> (&mut R, &P) {
        match self {
            Self::Waiting(reader, opts, ..) => (reader, opts),
            Self::Seek(opts, _, _, seek) => (&mut seek.reader, opts),
            Self::Done(reader, opts) => (reader, opts),
            Self::Empty => unreachable!(),
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<O: Offset + Unpin> Payload<O> {
    pub fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(
        reader: R,
        options: P,
    ) -> PayloadParse<P, O, R> {
        let offset = reader.offset();
        let len = reader.remaining_size();
        PayloadParse::Waiting(reader, options, offset, len)
    }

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
    ) -> PayloadPredicateParse<P, O, R, F, M, ADVANCE_AFTER_PREDICATE> {
        PayloadPredicateParse(
            options,
            reader.offset(),
            crate::reader::async_reader::AsyncReadUntil::read_until(reader, f),
        )
    }
}

#[cfg(feature = "async_parsing")]
impl<O: Offset + Unpin, S> Payload<O, S> {
    pub fn create_fut_from_len<P: Options + Unpin, R: PollReader<O> + Unpin>(
        len: S,
        reader: R,
        options: P,
    ) -> PayloadParse<P, O, R, S> {
        let offset = reader.offset();
        PayloadParse::Waiting(reader, options, offset, len)
    }
}
