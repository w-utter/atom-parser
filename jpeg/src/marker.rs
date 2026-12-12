#[cfg(feature = "async_parsing")]
use atom_parser::{AsyncParse, PollReader, TakeReader};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use atom_parser::{Offset, Options};
#[cfg(feature = "sync_parsing")]
use atom_parser::{Parse, Reader};
use atom_parser::{ParseError, Parsed};

// a jpeg marker allows for leading fill/padded bytes (0x00/0xff)
// so it needs a custom impl

impl Parsed for Marker {
    type Output<O> = Marker;
}

#[cfg(feature = "sync_parsing")]
impl<O: Offset> Parse<O> for Marker {
    fn parse<R: Reader<O>, P: Options>(reader: &mut R, options: P) -> Result<Self, ParseError> {
        let [pad, mut marker] = <[u8; 2] as Parse<O>>::parse(reader, &options)?;
        if pad != 0xff {
            return Err(ParseError::UnexpectedValue);
        }
        while matches!(marker, 0x00 | 0xff) {
            marker = <u8 as Parse<O>>::parse(reader, &options)?;
        }
        Marker::from_bits(marker)
    }
}

#[cfg(feature = "async_parsing")]
pub enum AsyncMarkerParse<R: PollReader<O> + Unpin, P: Options + Unpin, O: Offset + Unpin> {
    Fast(<[u8; 2] as AsyncParse<O>>::Fut<P, R>),
    Padded(<u8 as AsyncParse<O>>::Fut<P, R>),
    Done(R, P),
    Empty,
}

#[cfg(feature = "async_parsing")]
impl<R: PollReader<O> + Unpin, P: Options + Unpin, O: Offset + Unpin> Future
    for AsyncMarkerParse<R, P, O>
{
    type Output = Result<Marker, ParseError>;
    fn poll(
        mut self: core::pin::Pin<&mut Self>,
        cx: &mut core::task::Context<'_>,
    ) -> core::task::Poll<Self::Output> {
        use core::pin::Pin;
        use core::task::Poll;
        loop {
            let this = core::mem::replace(&mut *self, Self::Empty);
            match this {
                Self::Fast(mut f) => match Pin::new(&mut f).poll(cx) {
                    Poll::Pending => {
                        *self = Self::Fast(f);
                        return Poll::Pending;
                    }
                    Poll::Ready(buf) => {
                        let (reader, opts) = f.take_reader();
                        let [pad, marker] = match buf {
                            Ok(b) => b,
                            Err(e) => {
                                *self = Self::Done(reader, opts);
                                return Poll::Ready(Err(e));
                            }
                        };
                        if pad != 0xff {
                            return Poll::Ready(Err(ParseError::UnexpectedValue));
                        }
                        if !matches!(marker, 0xff | 0x00) {
                            *self = Self::Done(reader, opts);
                            return Poll::Ready(Marker::from_bits(marker));
                        }
                        *self = Self::Padded(<u8 as AsyncParse<O>>::create_fut(reader, opts));
                    }
                },
                Self::Padded(mut f) => match Pin::new(&mut f).poll(cx) {
                    Poll::Pending => {
                        *self = Self::Padded(f);
                        return Poll::Pending;
                    }
                    Poll::Ready(r) => {
                        let (reader, opts) = f.take_reader();
                        let marker = match r {
                            Ok(b) => b,
                            Err(e) => {
                                *self = Self::Done(reader, opts);
                                return Poll::Ready(Err(e));
                            }
                        };
                        if !matches!(marker, 0x00 | 0xff) {
                            *self = Self::Done(reader, opts);
                            return Poll::Ready(Marker::from_bits(marker));
                        }
                        *self = Self::Padded(<u8 as AsyncParse<O>>::create_fut(reader, opts));
                    }
                },
                Self::Done(..) => panic!("future polled after completion"),
                Self::Empty => unreachable!(),
            }
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<R: PollReader<O> + Unpin, P: Options + Unpin, O: Offset + Unpin> TakeReader<P, R>
    for AsyncMarkerParse<R, P, O>
{
    fn take_reader(self) -> (R, P) {
        match self {
            Self::Done(reader, opts) => (reader, opts),
            _ => panic!(),
        }
    }

    fn borrow_reader(&mut self) -> (&mut R, &P) {
        match self {
            Self::Fast(f) => f.borrow_reader(),
            Self::Padded(f) => f.borrow_reader(),
            Self::Done(reader, opts) => (reader, opts),
            Self::Empty => unreachable!(),
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<O: Offset + Unpin> AsyncParse<O> for Marker {
    type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> = AsyncMarkerParse<R, P, O>;

    fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(
        reader: R,
        opts: P,
    ) -> Self::Fut<P, R> {
        AsyncMarkerParse::Fast(<[u8; 2] as AsyncParse<O>>::create_fut(reader, opts))
    }
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Sof {
    HuffmanBaselineDCT,
    HuffmanExtendedSequentialDct,
    HuffmanProgressiveDct,
    HuffmanLosslessSequential,

    DifferentialHuffmanSequentialDct,
    DifferentialHuffmanProgressiveDct,
    DifferentialHuffmanLosslessSequential,

    JpegExtension,
    ArithmeticExtendedSequentialDct,
    ArithmeticProgressiveDct,
    ArithmeticLosslessSequential,

    ArithmeticDifferentialSequentialDct,
    ArithmeticDifferentialProgressiveDct,
    ArithmeticDifferentialLosslessSequential,
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Restart {
    R0,
    R1,
    R2,
    R3,
    R4,
    R5,
    R6,
    R7,
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum App {
    A0,
    A1,
    A2,
    A3,
    A4,
    A5,
    A6,
    A7,
    A8,
    A9,
    A10,
    A11,
    A12,
    A13,
    A14,
    A15,
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum JpegExtension {
    J0,
    J1,
    J2,
    J3,
    J4,
    J5,
    J6,
    J7,
    J8,
    J9,
    J10,
    J11,
    J12,
    J13,
}

// B.1
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Marker {
    Sof(Sof),

    HuffmanTable,

    ArithmeticCodingConditioning,

    Restart(Restart),

    StartOfImage,
    EndOfImage,

    StartOfScan,

    QuantizationTable,

    NumberOfLines,
    RestartInterval,
    HierarchicalProgression,
    Expand,

    App(App),

    JpegExtension(JpegExtension),

    Comment,
}

impl Marker {
    pub fn from_bits(bits: u8) -> Result<Self, ParseError> {
        Ok(match bits {
            0xc0 => Self::Sof(Sof::HuffmanBaselineDCT),
            0xc1 => Self::Sof(Sof::HuffmanExtendedSequentialDct),
            0xc2 => Self::Sof(Sof::HuffmanProgressiveDct),
            0xc3 => Self::Sof(Sof::HuffmanLosslessSequential),

            0xc5 => Self::Sof(Sof::DifferentialHuffmanSequentialDct),
            0xc6 => Self::Sof(Sof::DifferentialHuffmanProgressiveDct),
            0xc7 => Self::Sof(Sof::DifferentialHuffmanLosslessSequential),

            0xc8 => Self::Sof(Sof::JpegExtension),
            0xc9 => Self::Sof(Sof::ArithmeticExtendedSequentialDct),
            0xca => Self::Sof(Sof::ArithmeticProgressiveDct),
            0xcb => Self::Sof(Sof::ArithmeticLosslessSequential),

            0xcd => Self::Sof(Sof::ArithmeticDifferentialSequentialDct),
            0xce => Self::Sof(Sof::ArithmeticDifferentialProgressiveDct),
            0xcf => Self::Sof(Sof::ArithmeticDifferentialLosslessSequential),

            0xc4 => Self::HuffmanTable,

            0xcc => Self::ArithmeticCodingConditioning,

            0xd0 => Self::Restart(Restart::R0),
            0xd1 => Self::Restart(Restart::R1),
            0xd2 => Self::Restart(Restart::R2),
            0xd3 => Self::Restart(Restart::R3),
            0xd4 => Self::Restart(Restart::R4),
            0xd5 => Self::Restart(Restart::R5),
            0xd6 => Self::Restart(Restart::R6),
            0xd7 => Self::Restart(Restart::R7),

            0xd8 => Self::StartOfImage,
            0xd9 => Self::EndOfImage,

            0xda => Self::StartOfScan,

            0xdb => Self::QuantizationTable,

            0xdc => Self::NumberOfLines,
            0xdd => Self::RestartInterval,
            0xde => Self::HierarchicalProgression,
            0xdf => Self::Expand,

            0xe0 => Self::App(App::A0),
            0xe1 => Self::App(App::A1),
            0xe2 => Self::App(App::A2),
            0xe3 => Self::App(App::A3),
            0xe4 => Self::App(App::A4),
            0xe5 => Self::App(App::A5),
            0xe6 => Self::App(App::A6),
            0xe7 => Self::App(App::A7),
            0xe8 => Self::App(App::A8),
            0xe9 => Self::App(App::A9),
            0xea => Self::App(App::A10),
            0xeb => Self::App(App::A11),
            0xec => Self::App(App::A12),
            0xed => Self::App(App::A13),
            0xee => Self::App(App::A14),
            0xef => Self::App(App::A15),

            0xf0 => Self::JpegExtension(JpegExtension::J0),
            0xf1 => Self::JpegExtension(JpegExtension::J1),
            0xf2 => Self::JpegExtension(JpegExtension::J2),
            0xf3 => Self::JpegExtension(JpegExtension::J3),
            0xf4 => Self::JpegExtension(JpegExtension::J4),
            0xf5 => Self::JpegExtension(JpegExtension::J5),
            0xf6 => Self::JpegExtension(JpegExtension::J6),
            0xf7 => Self::JpegExtension(JpegExtension::J7),
            0xf8 => Self::JpegExtension(JpegExtension::J8),
            0xf9 => Self::JpegExtension(JpegExtension::J9),
            0xfa => Self::JpegExtension(JpegExtension::J10),
            0xfb => Self::JpegExtension(JpegExtension::J11),
            0xfc => Self::JpegExtension(JpegExtension::J12),
            0xfd => Self::JpegExtension(JpegExtension::J13),

            0xfe => Self::Comment,
            o => panic!("unknown {o:?}"),
        })
    }

    pub fn as_sof(self) -> Sof {
        let Self::Sof(sof) = self else {
            panic!();
        };
        sof
    }

    pub fn as_restart(self) -> Restart {
        let Self::Restart(rst) = self else {
            panic!();
        };
        rst
    }

    pub fn as_app(self) -> App {
        let Self::App(app) = self else {
            panic!();
        };
        app
    }

    pub fn as_jpeg_extension(self) -> JpegExtension {
        let Self::JpegExtension(ext) = self else {
            panic!();
        };
        ext
    }
}
