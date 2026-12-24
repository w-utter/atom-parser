use crate::{ArrayBounds, Extent, Offset, Parsed};
#[cfg(feature = "async_parsing")]
use crate::{AsyncParse, AsyncReadCstr, AsyncSeek, PollReader, TakeReader, impl_take_reader};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::{Options, ParseError, TryFromIntError};
#[cfg(feature = "sync_parsing")]
use crate::{Parse, Reader};

mod pascal {
    use super::*;

    pub struct PascalString<O, S: Parsed, B: ArrayBounds<<S as Parsed>::Output<O>> = ()> {
        len: <S as Parsed>::Output<O>,
        offset: O,
        _pd: core::marker::PhantomData<B>,
    }

    impl<O: core::fmt::Debug, S: Parsed, B: ArrayBounds<<S as Parsed>::Output<O>>> core::fmt::Debug
        for PascalString<O, S, B>
    where
        <S as Parsed>::Output<O>: core::fmt::Debug,
    {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            f.debug_struct("PascalString")
                .field("offset", &self.offset)
                .field("len", &self.len)
                .finish()
        }
    }

    impl<U, S: Parsed, B: ArrayBounds<<S as Parsed>::Output<U>>> Parsed for PascalString<U, S, B> {
        type Output<O> = PascalString<U, S, B>;
    }

    impl<O: Offset, S: Parsed, B: ArrayBounds<<S as Parsed>::Output<O>>> PascalString<O, S, B>
    where
        <S as Parsed>::Output<O>: Copy,
    {
        pub fn extent(&self) -> Extent<O, <S as Parsed>::Output<O>> {
            let Self { len, offset, _pd } = self;

            Extent {
                offset: *offset,
                len: *len,
            }
        }
    }

    #[cfg(feature = "sync_parsing")]
    impl<O: Offset, S: Parse<O>, B: ArrayBounds<<S as Parsed>::Output<O>>> Parse<O>
        for PascalString<O, S, B>
    where
        <S as Parsed>::Output<O>: TryInto<O> + Copy + PartialOrd,
    {
        fn parse<T: Reader<O>, P: Options>(
            reader: &mut T,
            options: P,
        ) -> Result<<Self as Parsed>::Output<O>, ParseError> {
            let len = S::parse(reader, options)?;
            let offset = reader.offset();
            let length: O = len.try_into().map_err(|_| TryFromIntError)?;

            match (B::MIN, B::MAX) {
                (Some(min), _) if len < min => return Err(ParseError::ArraySizeTooSmall),
                (_, Some(max)) if len > max => return Err(ParseError::ArraySizeTooLarge),
                _ => (),
            }

            reader.seek(length)?;
            Ok(PascalString {
                len,
                offset,
                _pd: core::marker::PhantomData,
            })
        }
    }

    #[cfg(feature = "async_parsing")]
    pub enum PascalStringParse<
        P: Options + Unpin,
        O: Offset + Unpin,
        R: PollReader<O> + Unpin,
        S: AsyncParse<O> + Unpin,
        B,
    >
    where
        <S as AsyncParse<O>>::Fut<P, R>: Unpin,
        <S as Parsed>::Output<O>: Unpin,
        <S as Parsed>::Output<O>: TryInto<O>,
    {
        Waiting(
            <S as AsyncParse<O>>::Fut<P, R>,
            core::marker::PhantomData<B>,
        ),
        Seeking {
            offset: O,
            len: <S as Parsed>::Output<O>,
            fut: AsyncSeek<O, R>,
            opts: P,
        },
        Done(R, P),
        Empty,
    }

    #[cfg(feature = "async_parsing")]
    impl<
        P: Options + Unpin,
        O: Offset + Unpin,
        R: PollReader<O> + Unpin,
        S: AsyncParse<O> + Unpin + Copy,
        B: ArrayBounds<<S as Parsed>::Output<O>> + Unpin,
    > Future for PascalStringParse<P, O, R, S, B>
    where
        <S as Parsed>::Output<O>: Unpin,
        <S as Parsed>::Output<O>: TryInto<O> + Copy + PartialOrd,
    {
        type Output = Result<<PascalString<O, S, B> as Parsed>::Output<O>, ParseError>;
        fn poll(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Self::Output> {
            use core::pin::Pin;
            use core::task::Poll;
            loop {
                match core::mem::replace(&mut *self, Self::Empty) {
                    Self::Waiting(mut s, _) => match Pin::new(&mut s).poll(cx) {
                        Poll::Pending => {
                            *self = Self::Waiting(s, core::marker::PhantomData);
                            return Poll::Pending;
                        }
                        Poll::Ready(res) => {
                            let (reader, opts) = s.take_reader();
                            let res = match res {
                                Ok(res) => res,
                                Err(e) => {
                                    *self = Self::Done(reader, opts);
                                    return Poll::Ready(Err(e));
                                }
                            };

                            match (B::MIN, B::MAX) {
                                (Some(min), _) if res < min => {
                                    return Poll::Ready(Err(ParseError::ArraySizeTooSmall));
                                }
                                (_, Some(max)) if res > max => {
                                    return Poll::Ready(Err(ParseError::ArraySizeTooLarge));
                                }
                                _ => (),
                            }

                            let len = res
                                .try_into()
                                .map_err(|_| ParseError::IntegerConversion(TryFromIntError))?;
                            let offset = reader.offset();

                            *self = Self::Seeking {
                                offset,
                                len: res,
                                fut: AsyncSeek::seek(reader, len),
                                opts,
                            }
                        }
                    },
                    Self::Seeking {
                        offset,
                        len,
                        mut fut,
                        opts,
                    } => match Pin::new(&mut fut).poll(cx) {
                        Poll::Pending => {
                            *self = Self::Seeking {
                                offset,
                                len,
                                fut,
                                opts,
                            };
                            return Poll::Pending;
                        }
                        Poll::Ready(res) => {
                            let reader = fut.reader;
                            *self = Self::Done(reader, opts);
                            return Poll::Ready(Ok(res.map(|_| PascalString {
                                offset,
                                len,
                                _pd: core::marker::PhantomData,
                            })?));
                        }
                    },
                    Self::Done(..) => panic!("polled after done"),
                    Self::Empty => unreachable!(),
                }
            }
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<
        P: Options + Unpin,
        O: Offset + Unpin,
        R: PollReader<O> + Unpin,
        S: AsyncParse<O> + Unpin,
        B,
    > TakeReader<P, R> for PascalStringParse<P, O, R, S, B>
    where
        <S as Parsed>::Output<O>: Unpin,
        <S as Parsed>::Output<O>: TryInto<O>,
    {
        impl_take_reader! {}
        fn borrow_reader(&mut self) -> (&mut R, &P) {
            match self {
                Self::Waiting(w, _) => w.borrow_reader(),
                Self::Seeking { fut, opts, .. } => (&mut fut.reader, opts),
                Self::Done(r, opts) => (r, opts),
                _ => unreachable!(),
            }
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<
        O: Offset + Unpin,
        S: AsyncParse<O> + Unpin + Copy,
        B: ArrayBounds<<S as Parsed>::Output<O>> + Unpin,
    > AsyncParse<O> for PascalString<O, S, B>
    where
        <S as Parsed>::Output<O>: Unpin,
        <S as Parsed>::Output<O>: TryInto<O> + Copy + PartialOrd,
    {
        type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> = PascalStringParse<P, O, R, S, B>;
        fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(
            reader: R,
            options: P,
        ) -> Self::Fut<P, R> {
            PascalStringParse::Waiting(S::create_fut(reader, options), core::marker::PhantomData)
        }
    }
}
pub use pascal::*;

mod null_terminated {
    use super::*;
    #[derive(Debug)]
    pub struct NullTerminatedString<O, B: ArrayBounds<usize> = ()> {
        extent: Extent<O, O>,
        _pd: core::marker::PhantomData<B>,
    }

    impl<U, B: ArrayBounds<usize>> Parsed for NullTerminatedString<U, B> {
        type Output<O> = NullTerminatedString<O, B>;
    }

    impl<O: Offset, B: ArrayBounds<usize>> NullTerminatedString<O, B> {
        pub fn extent(&self) -> Extent<O, O> {
            self.extent
        }
    }

    #[cfg(feature = "sync_parsing")]
    impl<O: Offset, B: ArrayBounds<usize>> Parse<O> for NullTerminatedString<O, B> {
        fn parse<T: Reader<O>, P: Options>(
            reader: &mut T,
            _: P,
        ) -> Result<<Self as Parsed>::Output<O>, ParseError> {
            let offset = reader.offset();
            let len = reader.read_cstr()?;

            match (B::MIN, B::MAX, TryInto::<usize>::try_into(len)) {
                (Some(min), _, Ok(len)) if len < min => return Err(ParseError::ArraySizeTooSmall),
                (_, Some(max), Ok(len)) if len > max => return Err(ParseError::ArraySizeTooLarge),
                (_, Some(_), Err(_)) | (Some(_), _, Err(_)) => {
                    return Err(ParseError::IntegerConversion(crate::TryFromIntError));
                }
                _ => (),
            }

            Ok(Self {
                extent: Extent { offset, len },
                _pd: core::marker::PhantomData,
            })
        }
    }

    #[cfg(feature = "async_parsing")]
    pub struct NullTerminatedStringParse<P, O, R, B>(
        O,
        AsyncReadCstr<O, R>,
        P,
        core::marker::PhantomData<B>,
    );

    #[cfg(feature = "async_parsing")]
    impl<
        P: Options + Unpin,
        O: Offset + Unpin,
        R: PollReader<O> + Unpin,
        B: ArrayBounds<usize> + Unpin,
    > Future for NullTerminatedStringParse<P, O, R, B>
    {
        type Output = Result<NullTerminatedString<O, B>, ParseError>;
        fn poll(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Self::Output> {
            use core::pin::Pin;
            use core::task::{Poll, ready};
            let len = ready!(Pin::new(&mut self.1).poll(cx))?;

            match (B::MIN, B::MAX, TryInto::<usize>::try_into(len)) {
                (Some(min), _, Ok(len)) if len < min => {
                    return Poll::Ready(Err(ParseError::ArraySizeTooSmall));
                }
                (_, Some(max), Ok(len)) if len > max => {
                    return Poll::Ready(Err(ParseError::ArraySizeTooLarge));
                }
                (_, Some(_), Err(_)) | (Some(_), _, Err(_)) => {
                    return Poll::Ready(Err(ParseError::IntegerConversion(crate::TryFromIntError)));
                }
                _ => (),
            }

            Poll::Ready(Ok(NullTerminatedString {
                extent: Extent {
                    offset: self.0,
                    len,
                },
                _pd: core::marker::PhantomData,
            }))
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<P: Options + Unpin, O: Offset + Unpin, R: PollReader<O> + Unpin, B> TakeReader<P, R>
        for NullTerminatedStringParse<P, O, R, B>
    {
        fn take_reader(self) -> (R, P) {
            (self.1.reader, self.2)
        }
        fn borrow_reader(&mut self) -> (&mut R, &P) {
            (&mut self.1.reader, &self.2)
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<O: Offset + Unpin, B: ArrayBounds<usize> + Unpin> AsyncParse<O>
        for NullTerminatedString<O, B>
    {
        type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> =
            NullTerminatedStringParse<P, O, R, B>;
        fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(
            reader: R,
            options: P,
        ) -> Self::Fut<P, R> {
            let offset = reader.offset();
            NullTerminatedStringParse(
                offset,
                AsyncReadCstr::read_cstr(reader),
                options,
                core::marker::PhantomData,
            )
        }
    }
}
pub use null_terminated::*;
