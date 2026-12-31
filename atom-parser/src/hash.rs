pub trait FullHasher {
    type Hash;
    fn finish(self) -> Self::Hash;
    fn hash(&mut self, bytes: &[u8]);
}

pub trait Hasher {
    fn hash(&mut self, bytes: &[u8]);
}

impl<'a, H: FullHasher> Hasher for &'a mut H {
    fn hash(&mut self, bytes: &[u8]) {
        H::hash(self, bytes)
    }
}

// a hasher comprised of multiple hashers
// e.g, in case there is nested error detection
pub struct CombinedHasher<'a, H1, H2> {
    h1: &'a mut H1,
    h2: &'a mut H2,
}

impl<'a, H1: Hasher, H2: Hasher> CombinedHasher<'a, H1, H2> {
    pub fn combine_hashes(h1: &'a mut H1, h2: &'a mut H2) -> Self {
        Self { h1, h2 }
    }
}

impl<'a, H1: Hasher, H2: Hasher> Hasher for CombinedHasher<'a, H1, H2> {
    fn hash(&mut self, bytes: &[u8]) {
        self.h1.hash(bytes);
        self.h2.hash(bytes);
    }
}

mod output {
    use super::*;
    use crate::Parsed;
    #[cfg(feature = "async_parsing")]
    use crate::{AsyncParse, PollReader, TakeReader};
    #[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
    use crate::{Offset, Options, ParseError, reader::ErrorDetectionReader};
    #[cfg(feature = "sync_parsing")]
    use crate::{Parse, Reader};

    pub struct WithHashedOutput<T: Parsed, H: FullHasher, O = usize> {
        pub output: <T as Parsed>::Output<O>,
        pub hash: <H as FullHasher>::Hash,
    }

    impl<T: Parsed, H: FullHasher> Parsed for WithHashedOutput<T, H> {
        type Output<O> = WithHashedOutput<T, H, O>;
    }

    #[cfg(feature = "sync_parsing")]
    impl<O: Offset, H: FullHasher + Default, T: Parse<O>> Parse<O> for WithHashedOutput<T, H> {
        fn parse<R: Reader<O>, P: Options>(
            reader: &mut R,
            options: P,
        ) -> Result<WithHashedOutput<T, H, O>, ParseError> {
            let mut h = H::default();
            let output = {
                let mut r = ErrorDetectionReader::new_with(reader, &mut h);
                T::parse(&mut r, options)?
            };
            Ok(WithHashedOutput {
                output,
                hash: h.finish(),
            })
        }
    }

    #[cfg(feature = "async_parsing")]
    pub enum AsyncWithHashedOutputParse<
        T: AsyncParse<O>,
        H: FullHasher + Unpin,
        R: PollReader<O> + Unpin,
        P: Options + Unpin,
        O: Offset + Unpin,
    >
    where
        <T as Parsed>::Output<O>: Unpin,
    {
        Parsing(<T as AsyncParse<O>>::Fut<P, ErrorDetectionReader<H, R>>),
        Done(R, P),
        Empty,
    }

    #[cfg(feature = "async_parsing")]
    impl<
        T: AsyncParse<O>,
        H: FullHasher + Unpin,
        R: PollReader<O> + Unpin,
        P: Options + Unpin,
        O: Offset + Unpin,
    > Future for AsyncWithHashedOutputParse<T, H, R, P, O>
    where
        <T as Parsed>::Output<O>: Unpin,
    {
        type Output = Result<WithHashedOutput<T, H, O>, ParseError>;
        fn poll(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Self::Output> {
            let this = core::mem::replace(&mut *self, Self::Empty);
            match this {
                Self::Parsing(mut fut) => {
                    let output = match core::pin::Pin::new(&mut fut).poll(cx) {
                        core::task::Poll::Pending => {
                            *self = Self::Parsing(fut);
                            return core::task::Poll::Pending;
                        }
                        core::task::Poll::Ready(res) => res,
                    };
                    let (reader, opts) = fut.take_reader();
                    let (hash, reader) = reader.split();
                    *self = Self::Done(reader, opts);
                    let output = output?;
                    let hash = hash.finish();
                    return core::task::Poll::Ready(Ok(WithHashedOutput { output, hash }));
                }
                Self::Done(..) => panic!("future polled after completion"),
                Self::Empty => unreachable!(),
            }
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<
        T: AsyncParse<O>,
        H: FullHasher + Unpin,
        R: PollReader<O> + Unpin,
        P: Options + Unpin,
        O: Offset + Unpin,
    > TakeReader<P, R> for AsyncWithHashedOutputParse<T, H, R, P, O>
    where
        <T as Parsed>::Output<O>: Unpin,
    {
        fn take_reader(self) -> (R, P) {
            match self {
                Self::Done(reader, opts) => (reader, opts),
                _ => panic!("invalid AsyncWithHashedOutputParse take_reader state"),
            }
        }
        fn borrow_reader(&mut self) -> (&mut R, &P) {
            match self {
                Self::Parsing(fut) => {
                    let (reader, opts) = fut.borrow_reader();
                    (reader.reader(), opts)
                }
                Self::Done(reader, opts) => (reader, opts),
                Self::Empty => unreachable!(),
            }
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<T: AsyncParse<O>, H: FullHasher + Default + Unpin, O: Offset + Unpin> AsyncParse<O>
        for WithHashedOutput<T, H>
    where
        <T as Parsed>::Output<O>: Unpin,
        <H as FullHasher>::Hash: Unpin,
    {
        type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> =
            AsyncWithHashedOutputParse<T, H, R, P, O>;
        fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(
            reader: R,
            opts: P,
        ) -> Self::Fut<P, R> {
            AsyncWithHashedOutputParse::Parsing(T::create_fut(
                ErrorDetectionReader::new_with(reader, H::default()),
                opts,
            ))
        }
    }
}
pub use output::*;
