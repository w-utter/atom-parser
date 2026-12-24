use crate::{ArrayBounds, Extent, Parsed};
#[cfg(feature = "async_parsing")]
use crate::{AsyncParse, AsyncPredicatedParse, PollReader, TakeReader};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::{Offset, Options, ParseError, PredicatedArray};
#[cfg(feature = "sync_parsing")]
use crate::{Parse, Reader};

pub struct NullTerminated<O, T, B: ArrayBounds<usize> = ()> {
    extent: Extent<O, O>,
    count: usize,
    _pd: core::marker::PhantomData<(T, B)>,
}

impl<O: core::fmt::Debug, T, B: ArrayBounds<usize>> core::fmt::Debug for NullTerminated<O, T, B> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("NullTerminated")
            .field("extent", &self.extent)
            .field("count", &self.count)
            .finish()
    }
}

impl<O: Copy, T, B: ArrayBounds<usize>> NullTerminated<O, T, B> {
    pub fn extent(&self) -> Extent<O, O> {
        self.extent
    }

    pub fn len(&self) -> usize {
        self.count
    }
}

impl<U, T, B: ArrayBounds<usize>> Parsed for NullTerminated<U, T, B> {
    type Output<O> = NullTerminated<U, T, B>;
}

#[cfg(feature = "sync_parsing")]
impl<O: Offset, I: Parse<O>, B: ArrayBounds<usize>> Parse<O> for NullTerminated<O, I, B>
where
    <I as Parsed>::Output<O>: PartialEq,
{
    fn parse<T: Reader<O>, P: Options>(
        reader: &mut T,
        options: P,
    ) -> Result<<Self as Parsed>::Output<O>, ParseError> {
        let predicated = PredicatedArray::<I, false, B, O>::parse_with_predicate(
            reader,
            options,
            |item| unsafe { *item == core::mem::zeroed() },
        )?;
        let extent = predicated.extent();
        let count = predicated.len();

        Ok(NullTerminated {
            extent,
            count,
            _pd: core::marker::PhantomData,
        })
    }
}

#[cfg(feature = "async_parsing")]
pub struct AsyncNullTerminatedParse<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
    I: AsyncParse<O>,
    B: ArrayBounds<usize>,
>(AsyncPredicatedParse<P, O, R, I, fn(&<I as Parsed>::Output<O>) -> bool, false, B>)
where
    <I as Parsed>::Output<O>: Unpin;

#[cfg(feature = "async_parsing")]
impl<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
    I: AsyncParse<O> + Unpin,
    B: ArrayBounds<usize> + Unpin,
> Future for AsyncNullTerminatedParse<P, O, R, I, B>
where
    <I as Parsed>::Output<O>: PartialEq + Unpin,
{
    type Output = Result<NullTerminated<O, I, B>, ParseError>;
    fn poll(
        mut self: core::pin::Pin<&mut Self>,
        cx: &mut core::task::Context<'_>,
    ) -> core::task::Poll<Self::Output> {
        let predicated = core::task::ready!(core::pin::Pin::new(&mut self.0).poll(cx))?;
        let extent = predicated.extent();
        let count = predicated.len();

        core::task::Poll::Ready(Ok(NullTerminated {
            extent,
            count,
            _pd: core::marker::PhantomData,
        }))
    }
}

#[cfg(feature = "async_parsing")]
impl<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
    I: AsyncParse<O>,
    B: ArrayBounds<usize>,
> TakeReader<P, R> for AsyncNullTerminatedParse<P, O, R, I, B>
where
    <I as Parsed>::Output<O>: Unpin,
{
    fn take_reader(self) -> (R, P) {
        self.0.take_reader()
    }
    fn borrow_reader(&mut self) -> (&mut R, &P) {
        self.0.borrow_reader()
    }
}

#[cfg(feature = "async_parsing")]
impl<O: Offset + Unpin, I: AsyncParse<O> + Unpin, B: ArrayBounds<usize> + Unpin> AsyncParse<O>
    for NullTerminated<O, I, B>
where
    <I as Parsed>::Output<O>: Unpin + PartialEq,
{
    type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> =
        AsyncNullTerminatedParse<P, O, R, I, B>;
    fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(
        reader: R,
        options: P,
    ) -> Self::Fut<P, R> {
        AsyncNullTerminatedParse(PredicatedArray::create_fut_from_predicate(
            reader,
            options,
            |item| unsafe { *item == core::mem::zeroed() },
        ))
    }
}
