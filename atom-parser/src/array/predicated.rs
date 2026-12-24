use crate::{ArrayBounds, Extent, Offset, Parsed};
#[cfg(feature = "async_parsing")]
use crate::{AsyncParse, PollReader, TakeReader};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::{Options, ParseError};
#[cfg(feature = "sync_parsing")]
use crate::{Parse, Reader};

pub struct PredicatedArray<T, const INCLUDE_PREDICATE: bool, B: ArrayBounds<usize> = (), O = usize>
{
    extent: Extent<O, O>,
    count: usize,
    _pd: core::marker::PhantomData<(T, B)>,
}

impl<T, const INCLUDE_PREDICATE: bool, B: ArrayBounds<usize>, O: core::fmt::Debug> core::fmt::Debug
    for PredicatedArray<T, INCLUDE_PREDICATE, B, O>
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("PredicatedArray")
            .field("extent", &self.extent)
            .field("count", &self.count)
            .finish()
    }
}

impl<T: Parsed, const INCLUDE_PREDICATE: bool, B: ArrayBounds<usize>> Parsed
    for PredicatedArray<T, INCLUDE_PREDICATE, B>
{
    type Output<O> = PredicatedArray<T, INCLUDE_PREDICATE, B, O>;
}

impl<T, const INCLUDE_PREDICATE: bool, B: ArrayBounds<usize>, O: Offset>
    PredicatedArray<T, INCLUDE_PREDICATE, B, O>
{
    pub fn extent(&self) -> Extent<O, O> {
        self.extent
    }

    pub fn len(&self) -> usize {
        self.count
    }
}

#[cfg(feature = "sync_parsing")]
impl<O: Offset, T: Parse<O>, const INCLUDE_PREDICATE: bool, B: ArrayBounds<usize>>
    PredicatedArray<T, INCLUDE_PREDICATE, B, O>
{
    pub fn parse_with_predicate<
        R: Reader<O>,
        P: Options,
        F: FnMut(&<T as Parsed>::Output<O>) -> bool,
    >(
        reader: &mut R,
        options: P,
        mut finished: F,
    ) -> Result<PredicatedArray<T, INCLUDE_PREDICATE, B, O>, ParseError> {
        let offset = reader.offset();
        let mut end;
        let mut count = 0;
        loop {
            end = reader.offset();
            let item = T::parse(reader, &options)?;
            if finished(&item) {
                if INCLUDE_PREDICATE {
                    count += 1;
                    end = reader.offset();
                }
                break;
            }
            count += 1;
        }

        match (B::MIN, B::MAX) {
            (Some(min), _) if count < min => return Err(ParseError::ArraySizeTooSmall),
            (_, Some(max)) if count > max => return Err(ParseError::ArraySizeTooLarge),
            _ => (),
        }

        Ok(PredicatedArray {
            extent: Extent {
                offset,
                len: end - offset,
            },
            count,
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
    B: ArrayBounds<usize>,
> where
    <I as Parsed>::Output<O>: Unpin,
{
    Iterating {
        offset: O,
        end: O,
        count: usize,
        fut: <I as AsyncParse<O>>::Fut<P, R>,
        finished: F,
        _pd: core::marker::PhantomData<B>,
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
    B: ArrayBounds<usize> + Unpin,
> Future for AsyncPredicatedParse<P, O, R, I, F, INCLUDE_PREDICATE, B>
where
    <I as Parsed>::Output<O>: Unpin,
{
    type Output = Result<PredicatedArray<I, INCLUDE_PREDICATE, B, O>, ParseError>;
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
                    mut count,
                    ..
                } => match Pin::new(&mut fut).poll(cx) {
                    Poll::Pending => {
                        *self = Self::Iterating {
                            offset,
                            end,
                            fut,
                            finished,
                            count,
                            _pd: core::marker::PhantomData,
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
                                count += 1;
                            }
                            *self = Self::Done(reader, opts);

                            match (B::MIN, B::MAX) {
                                (Some(min), _) if count < min => {
                                    return Poll::Ready(Err(ParseError::ArraySizeTooSmall));
                                }
                                (_, Some(max)) if count > max => {
                                    return Poll::Ready(Err(ParseError::ArraySizeTooLarge));
                                }
                                _ => (),
                            }

                            return Poll::Ready(Ok(PredicatedArray {
                                extent: Extent {
                                    offset,
                                    len: end - offset,
                                },
                                count,
                                _pd: core::marker::PhantomData,
                            }));
                        }

                        count += 1;
                        end = reader.offset();

                        *self = Self::Iterating {
                            offset,
                            end,
                            fut: I::create_fut(reader, opts),
                            finished,
                            count,
                            _pd: core::marker::PhantomData,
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
    B: ArrayBounds<usize>,
> TakeReader<P, R> for AsyncPredicatedParse<P, O, R, I, F, INCLUDE_PREDICATE, B>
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
impl<O: Offset + Unpin, T: AsyncParse<O>, const INCLUDE_PREDICATE: bool, B: ArrayBounds<usize>>
    PredicatedArray<T, INCLUDE_PREDICATE, B, O>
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
    ) -> AsyncPredicatedParse<P, O, R, T, F, INCLUDE_PREDICATE, B> {
        let offset = reader.offset();
        let end = reader.offset();
        AsyncPredicatedParse::Iterating {
            offset,
            end,
            fut: T::create_fut(reader, options),
            finished,
            count: 0,
            _pd: core::marker::PhantomData,
        }
    }
}
