use atom_parser::Parsed;
#[cfg(feature = "async_parsing")]
use atom_parser::{AsyncParse, PollReader, TakeReader};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use atom_parser::{Offset, Options, ParseError};
#[cfg(feature = "sync_parsing")]
use atom_parser::{Parse, Reader};

pub struct Length;
impl Parsed for Length {
    type Output<O> = u64;
}

#[cfg(feature = "sync_parsing")]
impl<O: Offset> Parse<O> for Length {
    fn parse<R: Reader<O>, P: Options>(
        reader: &mut R,
        opts: P,
    ) -> Result<<Self as Parsed>::Output<O>, ParseError> {
        let first_byte = u8::parse(reader, opts)?;
        if first_byte >= 0x80 {
            let len = first_byte & (!0x80);
            if len == 0 {
                panic!("???")
            }
            if len > 8 {
                panic!("8 bytes is the max supported length")
            }
            let mut buf = [0; 8];
            reader.read(&mut buf[(8 - (len as usize))..])?;
            Ok(u64::from_be_bytes(buf))
        } else {
            Ok(first_byte as u64)
        }
    }
}

#[cfg(feature = "async_parsing")]
pub enum AsyncLengthParse<O: Offset + Unpin, P: Options + Unpin, R: PollReader<O> + Unpin> {
    FirstByte(<u8 as AsyncParse<O>>::Fut<P, R>),
    Rest(u8, [u8; 8], R, P),
    Done(R, P),
    Empty,
}

#[cfg(feature = "async_parsing")]
impl<O: Offset + Unpin, P: Options + Unpin, R: PollReader<O> + Unpin> Future
    for AsyncLengthParse<O, P, R>
{
    type Output = Result<u64, ParseError>;
    fn poll(
        mut self: core::pin::Pin<&mut Self>,
        cx: &mut core::task::Context<'_>,
    ) -> core::task::Poll<Self::Output> {
        loop {
            let this = core::mem::replace(&mut *self, Self::Empty);
            match this {
                Self::FirstByte(mut fut) => match core::pin::Pin::new(&mut fut).poll(cx) {
                    core::task::Poll::Pending => {
                        *self = Self::FirstByte(fut);
                        return core::task::Poll::Pending;
                    }
                    core::task::Poll::Ready(r) => {
                        let (reader, opts) = fut.take_reader();
                        let byte = match r {
                            Ok(b) => b,
                            Err(e) => {
                                *self = Self::Done(reader, opts);
                                return core::task::Poll::Ready(Err(e));
                            }
                        };

                        if byte >= 0x80 {
                            let len = byte & !(0x80);
                            if len == 0 {
                                panic!("???")
                            }
                            if len > 8 {
                                panic!("8 bytes is the max supported length")
                            }
                            *self = Self::Rest(len, [0; 8], reader, opts);
                        } else {
                            *self = Self::Done(reader, opts);
                            return core::task::Poll::Ready(Ok(byte as u64));
                        }
                    }
                },
                Self::Rest(len, mut bytes, mut reader, opts) => {
                    match core::pin::Pin::new(&mut reader)
                        .poll_read(cx, &mut bytes[(8 - (len as usize))..])
                    {
                        core::task::Poll::Pending => {
                            *self = Self::Rest(len, bytes, reader, opts);
                            return core::task::Poll::Pending;
                        }
                        core::task::Poll::Ready(res) => {
                            *self = Self::Done(reader, opts);
                            let _ = res?;
                            return core::task::Poll::Ready(Ok(u64::from_be_bytes(bytes)));
                        }
                    }
                }
                Self::Done(..) => panic!("future polled after completion"),
                Self::Empty => unreachable!(),
            }
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<O: Offset + Unpin, P: Options + Unpin, R: PollReader<O> + Unpin> TakeReader<P, R>
    for AsyncLengthParse<O, P, R>
{
    fn take_reader(self) -> (R, P) {
        match self {
            Self::Done(reader, opts) => (reader, opts),
            _ => panic!(),
        }
    }

    fn borrow_reader(&mut self) -> (&mut R, &P) {
        match self {
            Self::FirstByte(f) => f.borrow_reader(),
            Self::Rest(_, _, reader, opts) => (reader, opts),
            Self::Done(reader, opts) => (reader, opts),
            Self::Empty => unreachable!(),
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<O: Offset + Unpin> AsyncParse<O> for Length {
    type Fut<P: atom_parser::Options + Unpin, R: atom_parser::PollReader<O> + Unpin> =
        AsyncLengthParse<O, P, R>;
    fn create_fut<P: atom_parser::Options + Unpin, R: atom_parser::PollReader<O> + Unpin>(
        reader: R,
        options: P,
    ) -> Self::Fut<P, R> {
        AsyncLengthParse::FirstByte(u8::create_fut(reader, options))
    }
}
