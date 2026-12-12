#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
pub struct ChunkSize;
#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
impl ChunkSize {
    fn from_bits<O: atom_parser::Offset, R: atom_parser::Readable<O>>(
        len: i64,
        reader: &R,
    ) -> Result<u64, atom_parser::ParseError> {
        Ok(if len < -1 {
            panic!("invalid len")
        } else if len == -1 {
            let len: u64 = match reader.remaining_size().try_into() {
                Ok(len) => len,
                Err(_) => panic!(),
            };
            len
        } else {
            len as u64
        })
    }
}

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
impl atom_parser::Parsed for ChunkSize {
    type Output<O> = u64;
}

#[cfg(feature = "sync_parsing")]
impl<O: atom_parser::Offset> atom_parser::Parse<O> for ChunkSize {
    fn parse<R: atom_parser::Reader<O>, P: atom_parser::Options>(
        reader: &mut R,
        options: P,
    ) -> Result<<Self as atom_parser::Parsed>::Output<O>, atom_parser::ParseError> {
        let len = i64::parse(reader, options)?;
        ChunkSize::from_bits(len, reader)
    }
}

#[cfg(feature = "async_parsing")]
pub struct AsyncChunkSizeParse<
    O: atom_parser::Offset + Unpin,
    P: atom_parser::Options + Unpin,
    R: atom_parser::PollReader<O> + Unpin,
>(<i64 as atom_parser::AsyncParse<O>>::Fut<P, R>);
#[cfg(feature = "async_parsing")]
impl<
    O: atom_parser::Offset + Unpin,
    P: atom_parser::Options + Unpin,
    R: atom_parser::PollReader<O> + Unpin,
> Future for AsyncChunkSizeParse<O, P, R>
{
    type Output = Result<u64, atom_parser::ParseError>;
    fn poll(
        mut self: core::pin::Pin<&mut Self>,
        cx: &mut core::task::Context,
    ) -> core::task::Poll<Self::Output> {
        let bits = core::task::ready!(core::pin::Pin::new(&mut self.0).poll(cx))?;
        use atom_parser::TakeReader;
        let (reader, _) = self.0.borrow_reader();
        core::task::Poll::Ready(ChunkSize::from_bits(bits, reader))
    }
}

#[cfg(feature = "async_parsing")]
impl<
    O: atom_parser::Offset + Unpin,
    P: atom_parser::Options + Unpin,
    R: atom_parser::PollReader<O> + Unpin,
> atom_parser::TakeReader<P, R> for AsyncChunkSizeParse<O, P, R>
{
    fn take_reader(self) -> (R, P) {
        self.0.take_reader()
    }

    fn borrow_reader(&mut self) -> (&mut R, &P) {
        self.0.borrow_reader()
    }
}

#[cfg(feature = "async_parsing")]
impl<O: atom_parser::Offset + Unpin> atom_parser::AsyncParse<O> for ChunkSize {
    type Fut<P: atom_parser::Options + Unpin, R: atom_parser::PollReader<O> + Unpin> =
        AsyncChunkSizeParse<O, P, R>;
    fn create_fut<P: atom_parser::Options + Unpin, R: atom_parser::PollReader<O> + Unpin>(
        reader: R,
        options: P,
    ) -> Self::Fut<P, R> {
        AsyncChunkSizeParse(i64::create_fut(reader, options))
    }
}
