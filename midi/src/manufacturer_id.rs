pub struct ManufacturerId;
impl atom_parser::Parsed for ManufacturerId {
    type Output<O> = u16;
}

#[cfg(feature = "sync_parsing")]
impl<O: atom_parser::Offset> atom_parser::Parse<O> for ManufacturerId {
    fn parse<R: atom_parser::Reader<O>, P: atom_parser::Options>(
        reader: &mut R,
        options: P,
    ) -> Result<<Self as atom_parser::Parsed>::Output<O>, atom_parser::ParseError> {
        let id = u8::parse(reader, &options)?;
        Ok(if id == 0 {
            u16::parse(reader, &options)?
        } else {
            id as u16
        })
    }
}

#[cfg(feature = "async_parsing")]
pub enum AsyncManufacturerIdParse<
    O: atom_parser::Offset + Unpin,
    P: atom_parser::Options + Unpin,
    R: atom_parser::PollReader<O> + Unpin,
> {
    SingleByte(<u8 as atom_parser::AsyncParse<O>>::Fut<P, R>),
    MultiByte(<u16 as atom_parser::AsyncParse<O>>::Fut<P, R>),
    Done(R, P),
    Empty,
}

#[cfg(feature = "async_parsing")]
impl<
    O: atom_parser::Offset + Unpin,
    P: atom_parser::Options + Unpin,
    R: atom_parser::PollReader<O> + Unpin,
> Future for AsyncManufacturerIdParse<O, P, R>
{
    type Output = Result<u16, atom_parser::ParseError>;
    fn poll(
        mut self: core::pin::Pin<&mut Self>,
        cx: &mut core::task::Context,
    ) -> core::task::Poll<Self::Output> {
        use atom_parser::{AsyncParse, TakeReader};
        loop {
            let this = core::mem::replace(&mut *self, Self::Empty);
            match this {
                Self::SingleByte(mut fut) => match core::pin::Pin::new(&mut fut).poll(cx) {
                    core::task::Poll::Pending => {
                        *self = Self::SingleByte(fut);
                        return core::task::Poll::Pending;
                    }
                    core::task::Poll::Ready(res) => {
                        let (reader, opts) = fut.take_reader();
                        match res {
                            Err(e) => {
                                *self = Self::Done(reader, opts);
                                return core::task::Poll::Ready(Err(e));
                            }
                            Ok(0) => {
                                *self = Self::MultiByte(u16::create_fut(reader, opts));
                            }
                            Ok(id) => {
                                *self = Self::Done(reader, opts);
                                return core::task::Poll::Ready(Ok(id as u16));
                            }
                        }
                    }
                },
                Self::MultiByte(mut fut) => match core::pin::Pin::new(&mut fut).poll(cx) {
                    core::task::Poll::Pending => {
                        *self = Self::MultiByte(fut);
                        return core::task::Poll::Pending;
                    }
                    core::task::Poll::Ready(res) => {
                        let (reader, opts) = fut.take_reader();
                        *self = Self::Done(reader, opts);
                        return core::task::Poll::Ready(res);
                    }
                },
                Self::Done(..) => panic!("poll after future complete"),
                Self::Empty => unreachable!(),
            }
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<
    O: atom_parser::Offset + Unpin,
    P: atom_parser::Options + Unpin,
    R: atom_parser::PollReader<O> + Unpin,
> atom_parser::TakeReader<P, R> for AsyncManufacturerIdParse<O, P, R>
{
    fn take_reader(self) -> (R, P) {
        match self {
            Self::Done(reader, opts) => (reader, opts),
            _ => panic!("invalid state"),
        }
    }

    fn borrow_reader(&mut self) -> (&mut R, &P) {
        match self {
            Self::SingleByte(f) => f.borrow_reader(),
            Self::MultiByte(f) => f.borrow_reader(),
            Self::Done(reader, opts) => (reader, opts),
            Self::Empty => unreachable!(),
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<O: atom_parser::Offset + Unpin> atom_parser::AsyncParse<O> for ManufacturerId {
    type Fut<P: atom_parser::Options + Unpin, R: atom_parser::PollReader<O> + Unpin> =
        AsyncManufacturerIdParse<O, P, R>;
    fn create_fut<P: atom_parser::Options + Unpin, R: atom_parser::PollReader<O> + Unpin>(
        reader: R,
        options: P,
    ) -> Self::Fut<P, R> {
        AsyncManufacturerIdParse::SingleByte(u8::create_fut(reader, options))
    }
}
