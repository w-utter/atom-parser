#[cfg(feature = "async_parsing")]
use crate::{AsyncParse, PollReader, TakeReader, impl_take_reader};
use crate::{Extent, Parsed};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::{Offset, Options, ParseError};
#[cfg(feature = "sync_parsing")]
use crate::{Parse, Reader};

pub struct NullTerminated<O, T> {
    offset: O,
    size: O,
    _pd: core::marker::PhantomData<T>,
}

impl<O: core::fmt::Debug, T> core::fmt::Debug for NullTerminated<O, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("NullTerminated")
            .field("offset", &self.offset)
            .field("len", &self.size)
            .finish()
    }
}

impl<O: Copy, T> NullTerminated<O, T> {
    pub fn extent(&self) -> Extent<O, O> {
        let Self { offset, size, .. } = self;
        Extent {
            offset: *offset,
            len: *size,
        }
    }
}

impl<U, T> Parsed for NullTerminated<U, T> {
    type Output<O> = NullTerminated<U, T>;
}

#[cfg(feature = "sync_parsing")]
impl<O: Offset, I: Parse<O>> Parse<O> for NullTerminated<O, I>
where
    <I as Parsed>::Output<O>: PartialEq,
{
    fn parse<T: Reader<O>, P: Options>(
        reader: &mut T,
        options: P,
    ) -> Result<<Self as Parsed>::Output<O>, ParseError> {
        let offset = reader.offset();
        let mut end;
        loop {
            end = reader.offset();
            let item = I::parse(reader, &options)?;
            if item == unsafe { core::mem::zeroed() } {
                break;
            }
        }

        Ok(NullTerminated {
            offset,
            size: end - offset,
            _pd: core::marker::PhantomData,
        })
    }
}

#[cfg(feature = "async_parsing")]
pub enum AsyncNullTerminatedParse<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
    I: AsyncParse<O>,
> where
    <I as Parsed>::Output<O>: Unpin,
{
    Iterating {
        offset: O,
        end: O,
        fut: <I as AsyncParse<O>>::Fut<P, R>,
    },
    Done(R, P),
    Empty,
}

#[cfg(feature = "async_parsing")]
impl<P: Options + Unpin, O: Offset + Unpin, R: PollReader<O> + Unpin, I: AsyncParse<O>> Future
    for AsyncNullTerminatedParse<P, O, R, I>
where
    <I as Parsed>::Output<O>: PartialEq + Unpin,
{
    type Output = Result<NullTerminated<O, I>, ParseError>;
    fn poll(
        mut self: core::pin::Pin<&mut Self>,
        cx: &mut core::task::Context<'_>,
    ) -> core::task::Poll<Self::Output> {
        use core::pin::Pin;
        use core::task::Poll;

        loop {
            let this = core::mem::replace(&mut *self, Self::Empty);
            match this {
                Self::Iterating {
                    offset,
                    mut end,
                    mut fut,
                } => match Pin::new(&mut fut).poll(cx) {
                    Poll::Pending => {
                        *self = Self::Iterating { offset, end, fut };
                        return Poll::Pending;
                    }
                    Poll::Ready(i) => {
                        let (reader, opts) = fut.take_reader();
                        let item = match i {
                            Ok(i) => i,
                            Err(e) => {
                                *self = Self::Done(reader, opts);
                                return Poll::Ready(Err(e));
                            }
                        };

                        if item == unsafe { core::mem::zeroed() } {
                            *self = Self::Done(reader, opts);
                            return Poll::Ready(Ok(NullTerminated {
                                offset,
                                size: end - offset,
                                _pd: core::marker::PhantomData,
                            }));
                        }

                        end = reader.offset();

                        *self = Self::Iterating {
                            offset,
                            end,
                            fut: I::create_fut(reader, opts),
                        };
                    }
                },
                Self::Done(..) => panic!("poll after future complete"),
                Self::Empty => unreachable!(),
            }
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<P: Options + Unpin, O: Offset + Unpin, R: PollReader<O> + Unpin, I: AsyncParse<O>>
    TakeReader<P, R> for AsyncNullTerminatedParse<P, O, R, I>
where
    <I as Parsed>::Output<O>: Unpin,
{
    impl_take_reader! {}
    fn borrow_reader(&mut self) -> (&mut R, &P) {
        match self {
            Self::Iterating { fut, .. } => fut.borrow_reader(),
            Self::Done(reader, opts) => (reader, opts),
            Self::Empty => unreachable!(),
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<O: Offset + Unpin, I: AsyncParse<O> + Unpin> AsyncParse<O> for NullTerminated<O, I>
where
    <I as Parsed>::Output<O>: Unpin + PartialEq,
{
    type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> = AsyncNullTerminatedParse<P, O, R, I>;
    fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(
        reader: R,
        options: P,
    ) -> Self::Fut<P, R> {
        let offset = reader.offset();
        let end = reader.offset();
        AsyncNullTerminatedParse::Iterating {
            offset,
            end,
            fut: I::create_fut(reader, options),
        }
    }
}
