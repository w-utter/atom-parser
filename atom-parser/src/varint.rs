use crate::Parsed;
#[cfg(feature = "async_parsing")]
use crate::{AsyncParse, PollReader, TakeReader};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::{FullHasher, IoError, Offset, Options, ParseError};
#[cfg(feature = "sync_parsing")]
use crate::{Parse, Reader};

/// variable length encoded integer with `T` as its storage
/// see protobuf encoding docs for more info
pub struct Varint<T>(core::marker::PhantomData<T>);
/// variable length encoded integer with zigzag encoding & `T` as its storage
/// see protobuf encoding docs for more info
pub struct ZigZag<T>(core::marker::PhantomData<T>);

#[cfg(feature = "async_parsing")]
pub enum AsyncVarintParse<T, P, R, O> {
    Reading(R, VarintHasher<T, P>, core::marker::PhantomData<O>),
    Done(R, P),
    Empty,
}

#[cfg(feature = "async_parsing")]
pub struct AsyncZigZagParse<T, P, R, O>(AsyncVarintParse<T, P, R, O>);

macro_rules! zigzag_encoding {
    ($($t:ty),*$(,)?) => {
        // any zigzag encoded integer supports normal 2s complement
        // encoding as well
        varint_encoding!{
            $($t,)*
        }
        $(
            impl Parsed for ZigZag<$t> {
                type Output<O> = $t;
            }
            #[cfg(feature = "sync_parsing")]
            impl <O: Offset> Parse<O> for ZigZag<$t> {
                fn parse<R: Reader<O>, P: Options>(
                    reader: &mut R,
                    options: P,
                ) -> Result<<Self as Parsed>::Output<O>, ParseError> {
                    let bits = <Varint<$t> as Parse<O>>::parse(reader, options)?.cast_unsigned();
                    Ok(((bits >> 1) as $t) ^ -((bits & 1) as $t))
                }
            }

            #[cfg(feature = "async_parsing")]
            impl <P: Options + Unpin, R: PollReader<O> + Unpin, O: Offset + Unpin> Future for AsyncZigZagParse<$t, P, R, O> {
                type Output = Result<$t, ParseError>;
                fn poll(mut self: core::pin::Pin<&mut Self>, cx: &mut core::task::Context<'_>) -> core::task::Poll<Self::Output> {
                    let bits = core::task::ready!(core::pin::Pin::new(&mut self.0).poll(cx))?;
                    core::task::Poll::Ready(Ok(((bits >> 1) as $t) ^ -((bits & 1) as $t)))
                }
            }

            #[cfg(feature = "async_parsing")]
            impl <P: Options + Unpin, R: PollReader<O> + Unpin, O: Offset + Unpin> TakeReader<P, R> for AsyncZigZagParse<$t, P, R, O> {
                fn take_reader(self) -> (R, P) {
                    self.0.take_reader()
                }

                fn borrow_reader(&mut self) -> (&mut R, &P) {
                    self.0.borrow_reader()
                }
            }

            #[cfg(feature = "async_parsing")]
            impl <O: Offset + Unpin> AsyncParse<O> for ZigZag<$t> {
                type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> = AsyncZigZagParse<$t, P, R, O>;
                fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(
                    reader: R,
                    options: P,
                ) -> Self::Fut<P, R> {
                    AsyncZigZagParse(<Varint<$t>>::create_fut(reader, options))
                }
            }
        )*
    }
}

#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
pub struct VarintHasher<T, P> {
    accum: T,
    shift: u8,
    opts: P,
}

#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
impl<T: Default, P> VarintHasher<T, P> {
    fn new(opts: P) -> Self {
        Self {
            accum: T::default(),
            shift: 0,
            opts,
        }
    }
}

macro_rules! varint_encoding {
    ($($t:ty),*$(,)?) => {
        $(
            impl Parsed for Varint<$t> {
                type Output<O> = $t;
            }

            #[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
            impl <P: Options> FullHasher for VarintHasher<$t, P> {
                type Hash = $t;
                fn finish(self) -> Self::Hash {
                    self.accum
                }
                fn hash(&mut self, bytes: &[u8]) {
                    use crate::Endianess;
                    match self.opts.endianess() {
                        Endianess::Little => {
                            for byte in bytes {
                                self.accum |= ((byte & 0x7f) as $t) << ((self.shift * 7) as $t);
                                self.shift += 1;
                            }
                        }
                        Endianess::Big => {
                            for byte in bytes {
                                self.accum <<= 7;
                                self.accum |= (byte & 0x7f) as $t;
                            }
                        }
                    }
                }
            }

            #[cfg(feature = "sync_parsing")]
            impl <O: Offset> Parse<O> for Varint<$t> {
                fn parse<R: Reader<O>, P: Options>(
                    reader: &mut R,
                    opts: P,
                ) -> Result<<Self as Parsed>::Output<O>, ParseError> {
                    let mut hash = VarintHasher::<$t, _>::new(opts);
                    let len = reader.read_until_with_hash::<_, _, _, true>(|[b]| *b & 0x80 == 0, &mut &mut hash)?;
                    let len: usize = match len.try_into() {
                        Ok(len) => len,
                        Err(_) => return Err(ParseError::IntegerConversion(crate::TryFromIntError)),
                    };

                    if len > (core::mem::size_of::<$t>() * 8).div_ceil(7) {
                        return Err(ParseError::Io(IoError::Io(core::io::ErrorKind::InvalidData.into())));
                    }
                    Ok(hash.finish())
                }
            }

            #[cfg(feature = "async_parsing")]
            impl <P: Options + Unpin, R: PollReader<O> + Unpin, O: Offset + Unpin> Future for AsyncVarintParse<$t, P, R, O> {
                type Output = Result<$t, ParseError>;
                fn poll(mut self: core::pin::Pin<&mut Self>, cx: &mut core::task::Context<'_>) -> core::task::Poll<Self::Output> {
                    loop {
                        let this = core::mem::replace(&mut *self, Self::Empty);
                        match this {
                            Self::Reading(mut reader, hasher, _) => {
                                let mut hasher = hasher;
                                match core::pin::Pin::new(&mut reader).poll_read_until_with_hash::<_, _, _, true>(cx, |[b]| *b & 0x80 == 0, &mut &mut hasher) {
                                    core::task::Poll::Pending => {
                                        *self = Self::Reading(reader, hasher, core::marker::PhantomData);
                                        return core::task::Poll::Pending;
                                    }
                                    core::task::Poll::Ready(res) => {
                                        let val = hasher.accum;
                                        *self = Self::Done(reader, hasher.opts);
                                        let len = res?;

                                        let len: usize = match len.try_into() {
                                            Ok(len) => len,
                                            Err(_) => return core::task::Poll::Ready(Err(ParseError::IntegerConversion(crate::TryFromIntError))),
                                        };

                                        return core::task::Poll::Ready(if len > (core::mem::size_of::<$t>() * 8).div_ceil(7) {
                                            Err(ParseError::Io(IoError::Io(core::io::ErrorKind::InvalidData.into())))
                                        } else {
                                            Ok(val)
                                        });
                                    }
                                }
                            }
                            Self::Done(..) => panic!("poll after future completed"),
                            Self::Empty => unreachable!(),
                        }
                    }
                }
            }

            #[cfg(feature = "async_parsing")]
            impl <P: Options + Unpin, R: PollReader<O> + Unpin, O: Offset + Unpin> TakeReader<P, R> for AsyncVarintParse<$t, P, R, O> {
                fn take_reader(self) -> (R, P) {
                    match self {
                        Self::Done(reader, opts) => (reader, opts),
                        _ => panic!(),
                    }
                }
                fn borrow_reader(&mut self) -> (&mut R, &P) {
                    match self {
                        Self::Reading(reader, hasher, _) => (reader, &hasher.opts),
                        Self::Done(reader, opts) => (reader, opts),
                        Self::Empty => unreachable!(),
                    }
                }
            }

            #[cfg(feature = "async_parsing")]
            impl <O: Offset + Unpin> AsyncParse<O> for Varint<$t> {
                type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> = AsyncVarintParse<$t, P, R, O>;
                fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(
                    reader: R,
                    options: P,
                ) -> Self::Fut<P, R> {
                    AsyncVarintParse::Reading(reader, VarintHasher::new(options), core::marker::PhantomData)
                }
            }
        )*
    }
}

zigzag_encoding! {
    i8, i16, i32, i64, i128,
}

varint_encoding! {
    u8, u16, u32, u64, u128,
}
