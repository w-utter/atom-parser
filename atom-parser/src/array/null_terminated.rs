#[cfg(feature = "async_parsing")]
use crate::{AsyncParse, AsyncPredicatedParse, PollReader, TakeReader};
use crate::{Extent, Parsed};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::{Offset, Options, ParseError, PredicatedArray};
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
        let Extent { offset, len } =
            PredicatedArray::<I, false, O>::parse_with_predicate(reader, options, |item| unsafe {
                *item == core::mem::zeroed()
            })?
            .extent();

        Ok(NullTerminated {
            offset,
            size: len,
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
>(AsyncPredicatedParse<P, O, R, I, fn(&<I as Parsed>::Output<O>) -> bool, false>)
where
    <I as Parsed>::Output<O>: Unpin;

#[cfg(feature = "async_parsing")]
impl<P: Options + Unpin, O: Offset + Unpin, R: PollReader<O> + Unpin, I: AsyncParse<O> + Unpin>
    Future for AsyncNullTerminatedParse<P, O, R, I>
where
    <I as Parsed>::Output<O>: PartialEq + Unpin,
{
    type Output = Result<NullTerminated<O, I>, ParseError>;
    fn poll(
        mut self: core::pin::Pin<&mut Self>,
        cx: &mut core::task::Context<'_>,
    ) -> core::task::Poll<Self::Output> {
        let Extent { offset, len } =
            core::task::ready!(core::pin::Pin::new(&mut self.0).poll(cx))?.extent();

        core::task::Poll::Ready(Ok(NullTerminated {
            offset,
            size: len,
            _pd: core::marker::PhantomData,
        }))
    }
}

#[cfg(feature = "async_parsing")]
impl<P: Options + Unpin, O: Offset + Unpin, R: PollReader<O> + Unpin, I: AsyncParse<O>>
    TakeReader<P, R> for AsyncNullTerminatedParse<P, O, R, I>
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
impl<O: Offset + Unpin, I: AsyncParse<O> + Unpin> AsyncParse<O> for NullTerminated<O, I>
where
    <I as Parsed>::Output<O>: Unpin + PartialEq,
{
    type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> = AsyncNullTerminatedParse<P, O, R, I>;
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
