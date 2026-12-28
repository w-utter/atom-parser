use crate::Parsed;
#[cfg(feature = "async_parsing")]
use crate::{AsyncParse, PollReader, TakeReader};
#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
use crate::{Offset, Options, ParseError};
#[cfg(feature = "sync_parsing")]
use crate::{Parse, Reader};

pub struct Bytes<const N: usize>;

impl<const N: usize> Parsed for Bytes<N> {
    type Output<O> = [u8; N];
}

#[cfg(feature = "sync_parsing")]
impl<const N: usize, O: Offset> Parse<O> for Bytes<N> {
    fn parse<T: Reader<O>, P: Options>(
        reader: &mut T,
        _: P,
    ) -> Result<<Self as Parsed>::Output<O>, ParseError> {
        let mut arr = [0; N];
        reader.read(&mut arr)?;
        Ok(arr)
    }
}

#[cfg(feature = "async_parsing")]
pub enum AsyncBytesParse<
    const N: usize,
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
> {
    Waiting(R, P, [u8; N], core::marker::PhantomData<O>),
    Done(R, P),
    Empty,
}

#[cfg(feature = "async_parsing")]
impl<const N: usize, P: Options + Unpin, O: Offset + Unpin, R: PollReader<O> + Unpin>
    TakeReader<P, R> for AsyncBytesParse<N, P, O, R>
{
    fn take_reader(self) -> (R, P) {
        match self {
            Self::Done(reader, opts) => return (reader, opts),
            _ => unreachable!("invalid state of BytesParse"),
        }
    }

    fn borrow_reader(&mut self) -> (&mut R, &P) {
        match self {
            Self::Waiting(reader, opts, _, _) => (reader, opts),
            Self::Done(reader, opts) => (reader, opts),
            _ => unreachable!(),
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<const N: usize, P: Options + Unpin, O: Offset + Unpin, R: PollReader<O> + Unpin> Future
    for AsyncBytesParse<N, P, O, R>
{
    type Output = Result<[u8; N], ParseError>;
    fn poll(
        mut self: core::pin::Pin<&mut Self>,
        cx: &mut core::task::Context<'_>,
    ) -> core::task::Poll<Self::Output> {
        let this = core::mem::replace(&mut *self, Self::Empty);
        match this {
            Self::Waiting(mut r, opts, mut arr, _) => {
                match core::pin::Pin::new(&mut r).poll_read(cx, &mut arr) {
                    core::task::Poll::Pending => {
                        *self = Self::Waiting(r, opts, arr, core::marker::PhantomData);
                        return core::task::Poll::Pending;
                    }
                    core::task::Poll::Ready(res) => {
                        *self = Self::Done(r, opts);
                        let _ = res?;
                        return core::task::Poll::Ready(Ok(arr));
                    }
                }
            }
            Self::Done(..) => panic!("future polled after completion"),
            Self::Empty => unreachable!(),
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<const N: usize, O: Offset + Unpin> AsyncParse<O> for Bytes<N> {
    type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> = AsyncBytesParse<N, P, O, R>;
    fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(
        reader: R,
        options: P,
    ) -> Self::Fut<P, R> {
        AsyncBytesParse::Waiting(reader, options, [0; N], core::marker::PhantomData)
    }
}
