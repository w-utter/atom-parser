use crate::Parsed;
#[cfg(feature = "async_parsing")]
use crate::{AsyncParse, PollReader, TakeReader, impl_take_reader};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::{Endianess, Offset, Options, ParseError};
#[cfg(feature = "sync_parsing")]
use crate::{Parse, Reader};

#[cfg(feature = "async_parsing")]
pub enum IntegerParse<P, O, R, T, const N: usize> {
    Waiting(R, P, core::marker::PhantomData<(O, T)>),
    Done(R, P),
    Empty,
}

#[cfg(feature = "async_parsing")]
pub struct NonzeroIntegerParse<P, O, R, T, const N: usize>(IntegerParse<P, O, R, T, N>);
#[cfg(feature = "async_parsing")]
pub struct OptionalNonzeroIntegerParse<P, O, R, T, const N: usize>(IntegerParse<P, O, R, T, N>);

#[cfg(feature = "async_parsing")]
impl<P: Options, O, R, T, const N: usize> TakeReader<P, R> for NonzeroIntegerParse<P, O, R, T, N> {
    fn take_reader(self) -> (R, P) {
        self.0.take_reader()
    }
    fn borrow_reader(&mut self) -> (&mut R, &P) {
        self.0.borrow_reader()
    }
}

#[cfg(feature = "async_parsing")]
impl<P: Options, O, R, T, const N: usize> TakeReader<P, R>
    for OptionalNonzeroIntegerParse<P, O, R, T, N>
{
    fn take_reader(self) -> (R, P) {
        self.0.take_reader()
    }
    fn borrow_reader(&mut self) -> (&mut R, &P) {
        self.0.borrow_reader()
    }
}

#[cfg(feature = "async_parsing")]
impl<P: Options, O, R, T, const N: usize> TakeReader<P, R> for IntegerParse<P, O, R, T, N> {
    impl_take_reader! {}

    fn borrow_reader(&mut self) -> (&mut R, &P) {
        match self {
            Self::Waiting(r, opts, ..) => (r, opts),
            Self::Done(r, opts) => (r, opts),
            _ => unreachable!(),
        }
    }
}

macro_rules! parse_num {
    ($($i:ty),*,) => {
        $(
            impl Parsed for $i {
                type Output<O> = $i;
            }

            #[cfg(feature = "sync_parsing")]
            impl <O: Offset> Parse<O> for $i {
                fn parse<T: Reader<O>, P: Options>(reader: &mut T, options: P) -> Result<Self, ParseError> {
                    let buf = reader.read()?;

                    Ok(if matches!(options.endianess(), Endianess::Big) {
                        // likely path
                        <$i>::from_be_bytes(*buf)
                    } else {
                        <$i>::from_le_bytes(*buf)
                    })
                }
            }

            #[cfg(feature = "async_parsing")]
            impl <O: Offset + Unpin> AsyncParse<O> for $i {
                type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> = IntegerParse<P, O, R, $i, { core::mem::size_of::<$i>() }>;
                fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(reader: R, options: P) -> Self::Fut<P, R> {
                    IntegerParse::Waiting(reader, options, core::marker::PhantomData)
                }
            }

            #[cfg(feature = "async_parsing")]
            impl <P: Options + Unpin, O: Offset + Unpin, R: PollReader<O> + Unpin> Future for IntegerParse<P, O, R, $i, { core::mem::size_of::<$i>() }> {
                type Output = Result<$i, ParseError>;
                fn poll(mut self: core::pin::Pin<&mut Self>, cx: &mut core::task::Context<'_>) -> core::task::Poll<Self::Output> {
                    let this = core::mem::replace(&mut *self, IntegerParse::Empty);
                    match this {
                        IntegerParse::Waiting(mut r, opts, _) => {
                            match core::pin::Pin::new(&mut r).poll_read(cx) {
                                core::task::Poll::Pending => {
                                    *self = Self::Waiting(r, opts, core::marker::PhantomData);
                                    return core::task::Poll::Pending
                                }
                                core::task::Poll::Ready(res) => {
                                    let num = match res {
                                        Ok(buf) => {
                                            if matches!(opts.endianess(), Endianess::Big) {
                                                // likely path
                                                <$i>::from_be_bytes(*buf)
                                            } else {
                                                <$i>::from_le_bytes(*buf)
                                            }
                                        }
                                        Err(e) => {
                                            *self = Self::Done(r, opts);
                                            return core::task::Poll::Ready(Err(e.into()));
                                        }
                                    };
                                    *self = Self::Done(r, opts);
                                    return core::task::Poll::Ready(Ok(num))
                                }
                            }
                        }
                        IntegerParse::Done(..) => panic!("future polled after completion"),
                        IntegerParse::Empty => unreachable!(),
                    }
                }
            }
        )*
    }
}

macro_rules! parse_integers {
    ($($i:ty),*,) => {
        parse_num!{
            $($i,)*
        }
        $(
            impl Parsed for core::num::NonZero<$i> {
                type Output<O> = core::num::NonZero<$i>;
            }

            impl Parsed for Option<core::num::NonZero<$i>> {
                type Output<O> = Option<core::num::NonZero<$i>>;
            }

            #[cfg(feature = "sync_parsing")]
            impl <O: Offset> Parse<O> for core::num::NonZero<$i> {
                fn parse<T: Reader<O>, P: Options>(reader: &mut T, options: P) -> Result<Self, ParseError> {
                    let num = <$i as Parse<O>>::parse(reader, options)?;
                    core::num::NonZero::new(num).ok_or(ParseError::NonNonZeroInteger)
                }
            }

            #[cfg(feature = "sync_parsing")]
            impl <O: Offset> Parse<O> for Option<core::num::NonZero<$i>> {
                fn parse<T: Reader<O>, P: Options>(reader: &mut T, options: P) -> Result<Self, ParseError> {
                    let num = <$i as Parse<O>>::parse(reader, options)?;
                    Ok(core::num::NonZero::new(num))
                }
            }

            #[cfg(feature = "async_parsing")]
            impl <O: Offset + Unpin> AsyncParse<O> for core::num::NonZero<$i> {
                type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> = NonzeroIntegerParse<P, O, R, $i, { core::mem::size_of::<$i>() }>;
                fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(reader: R, options: P) -> Self::Fut<P, R> {
                    NonzeroIntegerParse(IntegerParse::Waiting(reader, options, core::marker::PhantomData))
                }
            }

            #[cfg(feature = "async_parsing")]
            impl <O: Offset + Unpin> AsyncParse<O> for Option<core::num::NonZero<$i>> {
                type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> = OptionalNonzeroIntegerParse<P, O, R, $i, { core::mem::size_of::<$i>() }>;
                fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(reader: R, options: P) -> Self::Fut<P, R> {
                    OptionalNonzeroIntegerParse(IntegerParse::Waiting(reader, options, core::marker::PhantomData))
                }
            }

            #[cfg(feature = "async_parsing")]
            impl <P: Options + Unpin, O: Offset + Unpin, R: PollReader<O> + Unpin> Future for NonzeroIntegerParse<P, O, R, $i, { core::mem::size_of::<$i>() }> {
                type Output = Result<core::num::NonZero<$i>, ParseError>;
                fn poll(mut self: core::pin::Pin<&mut Self>, cx: &mut core::task::Context<'_>) -> core::task::Poll<Self::Output> {
                    core::task::Poll::Ready(core::num::NonZero::new(core::task::ready!(core::pin::Pin::new(&mut self.0).poll(cx))?).ok_or(ParseError::NonNonZeroInteger))
                }
            }

            #[cfg(feature = "async_parsing")]
            impl <P: Options + Unpin, O: Offset + Unpin, R: PollReader<O> + Unpin> Future for OptionalNonzeroIntegerParse<P, O, R, $i, { core::mem::size_of::<$i>() }> {
                type Output = Result<Option<core::num::NonZero<$i>>, ParseError>;
                fn poll(mut self: core::pin::Pin<&mut Self>, cx: &mut core::task::Context<'_>) -> core::task::Poll<Self::Output> {
                    core::task::Poll::Ready(Ok(core::num::NonZero::new(core::task::ready!(core::pin::Pin::new(&mut self.0).poll(cx))?)))
                }
            }
        )*
    }
}

parse_integers! {
    u8, u16, u32, u64, u128,
    i8, i16, i32, i64, i128,
}

parse_num! {
    f32, f64,
}

// bool is treated as a special case of u8,
// where its 7 most significant bits are reserved
mod bool_impl {
    use super::*;
    impl Parsed for bool {
        type Output<O> = bool;
    }

    #[cfg(feature = "sync_parsing")]
    impl<O: Offset> Parse<O> for bool {
        fn parse<T: Reader<O>, P: Options>(reader: &mut T, opts: P) -> Result<Self, ParseError> {
            let byte = u8::parse(reader, &opts)?;
            if opts.options().error_on_used_reserved_fields && (byte & !1) != 0 {
                return Err(ParseError::UsedReservedField);
            }
            Ok(byte & 1 == 1)
        }
    }

    #[cfg(feature = "async_parsing")]
    pub struct AsyncBoolParse<P, O, R> {
        integer: IntegerParse<P, O, R, u8, 1>,
    }

    #[cfg(feature = "async_parsing")]
    impl<P: Options, O, R> TakeReader<P, R> for AsyncBoolParse<P, O, R> {
        fn take_reader(self) -> (R, P) {
            self.integer.take_reader()
        }

        fn borrow_reader(&mut self) -> (&mut R, &P) {
            self.integer.borrow_reader()
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<P: Options + Unpin, O: Offset + Unpin, R: PollReader<O> + Unpin> Future
        for AsyncBoolParse<P, O, R>
    {
        type Output = ::core::result::Result<bool, ParseError>;
        fn poll(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Self::Output> {
            let mut this = core::mem::replace(
                &mut *self,
                Self {
                    integer: IntegerParse::Empty,
                },
            );
            match core::pin::Pin::new(&mut this.integer).poll(cx) {
                core::task::Poll::Pending => {
                    *self = this;
                    return core::task::Poll::Pending;
                }
                core::task::Poll::Ready(r) => {
                    *self = this;
                    let byte = r?;

                    let (_, opts) = self.borrow_reader();

                    if opts.options().error_on_used_reserved_fields && (byte & !1) != 0 {
                        return core::task::Poll::Ready(Err(ParseError::UsedReservedField));
                    }
                    return core::task::Poll::Ready(Ok(byte & 1 == 1));
                }
            }
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<O: Offset + Unpin> AsyncParse<O> for bool {
        type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> = AsyncBoolParse<P, O, R>;
        fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(
            reader: R,
            options: P,
        ) -> Self::Fut<P, R> {
            AsyncBoolParse {
                integer: u8::create_fut(reader, options),
            }
        }
    }
}

#[cfg(feature = "async_parsing")]
pub use bool_impl::*;
