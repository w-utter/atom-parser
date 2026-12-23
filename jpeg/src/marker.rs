use atom_parser::{Offset, ParseError, Parsed, Readable, TryMap, TryMapOnce};

#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
fn take_marker_padding([byte]: &[u8; 1]) -> bool {
    !matches!(byte, 0xff | 0x00)
}

atom_parser::make_atom! {
    struct MarkerPadding {
        #[payload(until = take_marker_padding, advance_after_predicate = false, window_size = 1)]
        padding: Vec<u8>,
    }

    struct MarkerData {
        padding: MarkerPadding,
        marker: u8,
    }
}

pub struct MarkerMap;

impl TryMapOnce for MarkerMap {
    type Input = MarkerData;
    type Output = Marker;
    fn try_map<O: Offset, R: Readable<O>>(
        data: <MarkerData as Parsed>::Output<O>,
        _: &R,
    ) -> Result<Marker, ParseError> {
        Marker::from_bits(data.marker)
    }
}

pub type JpegMarker = TryMap<MarkerMap>;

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
