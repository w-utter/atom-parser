use crate::Parsed;
#[cfg(feature = "async_parsing")]
use crate::{AsyncParse, PollReader, TakeReader};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::{Offset, Options, ParseError};
#[cfg(feature = "sync_parsing")]
use crate::{Parse, Reader};

impl Parsed for () {
    type Output<O> = ();
}

impl<T> Parsed for core::marker::PhantomData<T> {
    type Output<O> = core::marker::PhantomData<T>;
}

#[cfg(feature = "sync_parsing")]
impl<O: Offset> Parse<O> for () {
    fn parse<R: Reader<O>, P: Options>(
        _: &mut R,
        _: P,
    ) -> Result<<Self as Parsed>::Output<O>, ParseError> {
        Ok(())
    }
}

#[cfg(feature = "sync_parsing")]
impl<T, O: Offset> Parse<O> for core::marker::PhantomData<T> {
    fn parse<R: Reader<O>, P: Options>(
        _: &mut R,
        _: P,
    ) -> Result<<Self as Parsed>::Output<O>, ParseError> {
        Ok(core::marker::PhantomData)
    }
}

#[cfg(feature = "async_parsing")]
pub struct AsyncZstParse<O, T, R, P>(R, P, core::marker::PhantomData<(O, T)>);
#[cfg(feature = "async_parsing")]
impl<O: Offset + Unpin, T: Default, R: PollReader<O> + Unpin, P: Options + Unpin> Future
    for AsyncZstParse<O, T, R, P>
{
    type Output = Result<T, ParseError>;
    fn poll(
        self: ::core::pin::Pin<&mut Self>,
        _: &mut ::core::task::Context<'_>,
    ) -> ::core::task::Poll<Self::Output> {
        core::task::Poll::Ready(Ok(T::default()))
    }
}

#[cfg(feature = "async_parsing")]
impl<O: Offset + Unpin, T: Default, R: PollReader<O> + Unpin, P: Options + Unpin> TakeReader<P, R>
    for AsyncZstParse<O, T, R, P>
{
    fn take_reader(self) -> (R, P) {
        (self.0, self.1)
    }
    fn borrow_reader(&mut self) -> (&mut R, &P) {
        (&mut self.0, &self.1)
    }
}

#[cfg(feature = "async_parsing")]
impl<O: Offset + Unpin> AsyncParse<O> for () {
    type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> = AsyncZstParse<O, (), R, P>;
    fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(
        reader: R,
        options: P,
    ) -> Self::Fut<P, R> {
        AsyncZstParse(reader, options, core::marker::PhantomData)
    }
}

#[cfg(feature = "async_parsing")]
impl<O: Offset + Unpin, T: core::marker::Unpin> AsyncParse<O> for core::marker::PhantomData<T> {
    type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> =
        AsyncZstParse<O, core::marker::PhantomData<T>, R, P>;
    fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(
        reader: R,
        options: P,
    ) -> Self::Fut<P, R> {
        AsyncZstParse(reader, options, core::marker::PhantomData)
    }
}
