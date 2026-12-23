#[cfg(feature = "async_parsing")]
use crate::{AsyncParse, PollReader, TakeReader};
use crate::{Extent, Offset, Parsed};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::{Options, ParseError};
#[cfg(feature = "sync_parsing")]
use crate::{Parse, Reader};

pub struct PredicatedArray<T, const INCLUDE_PREDICATE: bool, O = usize> {
    extent: Extent<O, O>,
    _pd: core::marker::PhantomData<T>,
}

impl<T, const INCLUDE_PREDICATE: bool, O: core::fmt::Debug> core::fmt::Debug
    for PredicatedArray<T, INCLUDE_PREDICATE, O>
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("PredicatedArray")
            .field("extent", &self.extent)
            .finish()
    }
}

impl<T: Parsed, const INCLUDE_PREDICATE: bool> Parsed for PredicatedArray<T, INCLUDE_PREDICATE> {
    type Output<O> = PredicatedArray<T, INCLUDE_PREDICATE, O>;
}

impl<T, const INCLUDE_PREDICATE: bool, O: Offset> PredicatedArray<T, INCLUDE_PREDICATE, O> {
    pub fn extent(&self) -> Extent<O, O> {
        self.extent
    }
}

#[cfg(feature = "sync_parsing")]
impl<O: Offset, T: Parse<O>, const INCLUDE_PREDICATE: bool>
    PredicatedArray<T, INCLUDE_PREDICATE, O>
{
    pub fn parse_with_predicate<
        R: Reader<O>,
        P: Options,
        F: FnMut(&<T as Parsed>::Output<O>) -> bool,
    >(
        reader: &mut R,
        options: P,
        mut finished: F,
    ) -> Result<PredicatedArray<T, INCLUDE_PREDICATE, O>, ParseError> {
        let offset = reader.offset();
        let mut end;
        loop {
            end = reader.offset();
            let item = T::parse(reader, &options)?;
            if finished(&item) {
                if INCLUDE_PREDICATE {
                    end = reader.offset();
                }
                break;
            }
        }
        Ok(PredicatedArray {
            extent: Extent {
                offset,
                len: end - offset,
            },
            _pd: core::marker::PhantomData,
        })
    }
}

#[cfg(feature = "async_parsing")]
pub enum AsyncPredicatedParse<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
    I: AsyncParse<O>,
    F: Unpin,
    const INCLUDE_PREDICATE: bool,
> where
    <I as Parsed>::Output<O>: Unpin,
{
    Iterating {
        offset: O,
        end: O,
        fut: <I as AsyncParse<O>>::Fut<P, R>,
        finished: F,
    },
    Done(R, P),
    Empty,
}

#[cfg(feature = "async_parsing")]
impl<
    const INCLUDE_PREDICATE: bool,
    F: FnMut(&<I as Parsed>::Output<O>) -> bool + Unpin,
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
    I: AsyncParse<O>,
> Future for AsyncPredicatedParse<P, O, R, I, F, INCLUDE_PREDICATE>
where
    <I as Parsed>::Output<O>: Unpin,
{
    type Output = Result<PredicatedArray<I, INCLUDE_PREDICATE, O>, ParseError>;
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
                    mut finished,
                } => match Pin::new(&mut fut).poll(cx) {
                    Poll::Pending => {
                        *self = Self::Iterating {
                            offset,
                            end,
                            fut,
                            finished,
                        };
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

                        if finished(&item) {
                            if INCLUDE_PREDICATE {
                                end = reader.offset();
                            }
                            *self = Self::Done(reader, opts);
                            return Poll::Ready(Ok(PredicatedArray {
                                extent: Extent {
                                    offset,
                                    len: end - offset,
                                },
                                _pd: core::marker::PhantomData,
                            }));
                        }

                        end = reader.offset();

                        *self = Self::Iterating {
                            offset,
                            end,
                            fut: I::create_fut(reader, opts),
                            finished,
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
impl<
    const INCLUDE_PREDICATE: bool,
    F: Unpin,
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
    I: AsyncParse<O>,
> TakeReader<P, R> for AsyncPredicatedParse<P, O, R, I, F, INCLUDE_PREDICATE>
where
    <I as Parsed>::Output<O>: Unpin,
{
    fn take_reader(self) -> (R, P) {
        match self {
            Self::Done(reader, opts) => (reader, opts),
            _ => panic!("invalid async predicated parse state"),
        }
    }

    fn borrow_reader(&mut self) -> (&mut R, &P) {
        match self {
            Self::Iterating { fut, .. } => fut.borrow_reader(),
            Self::Done(reader, opts) => (reader, opts),
            Self::Empty => unreachable!(),
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<O: Offset + Unpin, T: AsyncParse<O>, const INCLUDE_PREDICATE: bool>
    PredicatedArray<T, INCLUDE_PREDICATE, O>
where
    <T as Parsed>::Output<O>: Unpin,
{
    pub fn create_fut_from_predicate<
        P: Options + Unpin,
        R: PollReader<O> + Unpin,
        F: FnMut(&<T as Parsed>::Output<O>) -> bool + Unpin,
    >(
        reader: R,
        options: P,
        finished: F,
    ) -> AsyncPredicatedParse<P, O, R, T, F, INCLUDE_PREDICATE> {
        let offset = reader.offset();
        let end = reader.offset();
        AsyncPredicatedParse::Iterating {
            offset,
            end,
            fut: T::create_fut(reader, options),
            finished,
        }
    }
}
