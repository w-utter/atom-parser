#[cfg(feature = "async_parsing")]
use crate::{AsyncParse, PollReader, TakeReader};

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
use crate::Options;
use crate::{Offset, ParseError, Parsed, Readable};
#[cfg(feature = "sync_parsing")]
use crate::{Parse, Reader};

mod fn_bound {
    use super::*;
    pub trait MapOnce {
        type Input: Parsed;
        type Output;
        fn map<O: Offset>(
            arg: <<Self as MapOnce>::Input as Parsed>::Output<O>,
        ) -> <Self as MapOnce>::Output;
    }

    pub trait TryMapOnce {
        type Input: Parsed;
        type Output;
        fn try_map<O: Offset, R: Readable<O>>(
            arg: <<Self as TryMapOnce>::Input as Parsed>::Output<O>,
            reader: &R,
        ) -> Result<<Self as TryMapOnce>::Output, ParseError>;
    }

    impl<F: MapOnce> TryMapOnce for F {
        type Input = <F as MapOnce>::Input;
        type Output = <F as MapOnce>::Output;
        fn try_map<O: Offset, R: Readable<O>>(
            arg: <<Self as TryMapOnce>::Input as Parsed>::Output<O>,
            _: &R,
        ) -> Result<<Self as TryMapOnce>::Output, ParseError> {
            Ok(F::map(arg))
        }
    }
}
pub use fn_bound::*;

mod map {
    pub use super::*;
    pub struct Map<F>(core::marker::PhantomData<F>);

    impl<F> core::fmt::Debug for Map<F> {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            f.debug_tuple("Map").finish()
        }
    }

    impl<F: MapOnce> Parsed for Map<F> {
        type Output<O> = <F as MapOnce>::Output;
    }

    #[cfg(feature = "sync_parsing")]
    impl<O: Offset, F: MapOnce> Parse<O> for Map<F>
    where
        F::Input: Parse<O>,
    {
        fn parse<R: Reader<O>, P: Options>(
            reader: &mut R,
            options: P,
        ) -> Result<<Self as Parsed>::Output<O>, ParseError> {
            let item = <<F as MapOnce>::Input>::parse(reader, options)?;
            Ok(F::map(item))
        }
    }

    #[cfg(feature = "async_parsing")]
    pub enum AsyncMapParse<
        F: MapOnce,
        R: PollReader<O> + Unpin,
        P: Options + Unpin,
        O: Offset + Unpin,
    >
    where
        F::Input: AsyncParse<O>,
        <F::Input as Parsed>::Output<O>: Unpin,
    {
        Parsing(
            <F::Input as AsyncParse<O>>::Fut<P, R>,
            core::marker::PhantomData<F>,
        ),
        Done(R, P),
        Empty,
    }

    #[cfg(feature = "async_parsing")]
    impl<F: MapOnce + Unpin, R: PollReader<O> + Unpin, P: Options + Unpin, O: Offset + Unpin> Future
        for AsyncMapParse<F, R, P, O>
    where
        F::Input: AsyncParse<O>,
        <F::Input as Parsed>::Output<O>: Unpin,
    {
        type Output = Result<<F as MapOnce>::Output, ParseError>;

        fn poll(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Self::Output> {
            let this = core::mem::replace(&mut *self, Self::Empty);
            use core::pin::Pin;
            use core::task::Poll;
            match this {
                Self::Parsing(mut fut, _) => match Pin::new(&mut fut).poll(cx) {
                    Poll::Pending => {
                        *self = Self::Parsing(fut, core::marker::PhantomData);
                        return Poll::Pending;
                    }
                    Poll::Ready(r) => {
                        let (reader, opts) = fut.take_reader();
                        *self = Self::Done(reader, opts);
                        let item = r?;
                        return Poll::Ready(Ok(F::map(item)));
                    }
                },
                Self::Done(..) => panic!("future polled after completion"),
                Self::Empty => unreachable!(),
            }
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<F: MapOnce + Unpin, R: PollReader<O> + Unpin, P: Options + Unpin, O: Offset + Unpin>
        TakeReader<P, R> for AsyncMapParse<F, R, P, O>
    where
        F::Input: AsyncParse<O>,
        <F::Input as Parsed>::Output<O>: Unpin,
    {
        fn take_reader(self) -> (R, P) {
            match self {
                Self::Done(reader, opts) => (reader, opts),
                _ => unreachable!(),
            }
        }

        fn borrow_reader(&mut self) -> (&mut R, &P) {
            match self {
                Self::Parsing(fut, _) => fut.borrow_reader(),
                Self::Done(reader, opts) => (reader, opts),
                _ => unreachable!(),
            }
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<O: Offset + Unpin, F: MapOnce + Unpin> AsyncParse<O> for Map<F>
    where
        F::Input: AsyncParse<O>,
        <F::Input as Parsed>::Output<O>: Unpin,
        <F as MapOnce>::Output: Unpin,
    {
        type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> = AsyncMapParse<F, R, P, O>;

        fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(
            reader: R,
            options: P,
        ) -> Self::Fut<P, R> {
            AsyncMapParse::Parsing(
                <F::Input>::create_fut(reader, options),
                core::marker::PhantomData,
            )
        }
    }
}

pub use map::*;

mod try_map {
    pub use super::*;

    pub struct TryMap<F>(core::marker::PhantomData<F>);

    impl<F> core::fmt::Debug for TryMap<F> {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            f.debug_tuple("Map").finish()
        }
    }

    impl<F: TryMapOnce> Parsed for TryMap<F> {
        type Output<O> = <F as TryMapOnce>::Output;
    }

    #[cfg(feature = "sync_parsing")]
    impl<O: Offset, F: TryMapOnce> Parse<O> for TryMap<F>
    where
        F::Input: Parse<O>,
    {
        fn parse<R: Reader<O>, P: Options>(
            reader: &mut R,
            options: P,
        ) -> Result<<Self as Parsed>::Output<O>, ParseError> {
            let item = <<F as TryMapOnce>::Input>::parse(reader, options)?;
            F::try_map(item, reader)
        }
    }

    #[cfg(feature = "async_parsing")]
    pub enum AsyncTryMapParse<
        F: TryMapOnce,
        R: PollReader<O> + Unpin,
        P: Options + Unpin,
        O: Offset + Unpin,
    >
    where
        F::Input: AsyncParse<O>,
        <F::Input as Parsed>::Output<O>: Unpin,
    {
        Parsing(
            <F::Input as AsyncParse<O>>::Fut<P, R>,
            core::marker::PhantomData<F>,
        ),
        Done(R, P),
        Empty,
    }

    #[cfg(feature = "async_parsing")]
    impl<F: TryMapOnce + Unpin, R: PollReader<O> + Unpin, P: Options + Unpin, O: Offset + Unpin>
        Future for AsyncTryMapParse<F, R, P, O>
    where
        F::Input: AsyncParse<O>,
        <F::Input as Parsed>::Output<O>: Unpin,
    {
        type Output = Result<<F as TryMapOnce>::Output, ParseError>;

        fn poll(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Self::Output> {
            let this = core::mem::replace(&mut *self, Self::Empty);
            use core::pin::Pin;
            use core::task::Poll;
            match this {
                Self::Parsing(mut fut, _) => match Pin::new(&mut fut).poll(cx) {
                    Poll::Pending => {
                        *self = Self::Parsing(fut, core::marker::PhantomData);
                        return Poll::Pending;
                    }
                    Poll::Ready(r) => {
                        let (reader, opts) = fut.take_reader();
                        *self = Self::Done(reader, opts);
                        let item = r?;
                        let (reader, _) = self.borrow_reader();
                        return Poll::Ready(F::try_map(item, reader));
                    }
                },
                Self::Done(..) => panic!("future polled after completion"),
                Self::Empty => unreachable!(),
            }
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<F: TryMapOnce + Unpin, R: PollReader<O> + Unpin, P: Options + Unpin, O: Offset + Unpin>
        TakeReader<P, R> for AsyncTryMapParse<F, R, P, O>
    where
        F::Input: AsyncParse<O>,
        <F::Input as Parsed>::Output<O>: Unpin,
    {
        fn take_reader(self) -> (R, P) {
            match self {
                Self::Done(reader, opts) => (reader, opts),
                _ => unreachable!(),
            }
        }

        fn borrow_reader(&mut self) -> (&mut R, &P) {
            match self {
                Self::Parsing(fut, _) => fut.borrow_reader(),
                Self::Done(reader, opts) => (reader, opts),
                _ => unreachable!(),
            }
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<O: Offset + Unpin, F: TryMapOnce + Unpin> AsyncParse<O> for TryMap<F>
    where
        F::Input: AsyncParse<O>,
        <F::Input as Parsed>::Output<O>: Unpin,
        <F as TryMapOnce>::Output: Unpin,
    {
        type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> = AsyncTryMapParse<F, R, P, O>;

        fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(
            reader: R,
            options: P,
        ) -> Self::Fut<P, R> {
            AsyncTryMapParse::Parsing(
                <F::Input>::create_fut(reader, options),
                core::marker::PhantomData,
            )
        }
    }
}
pub use try_map::*;
