use atom_parser::make_atom;
mod marker;
pub use marker::{JpegMarker, Marker};

make_atom! {
    struct WithLength<T> {
        #[payload_length(offset = 2)]
        len: u16,
        #[padded]
        item: T,
    }
}

make_atom! {
    #[derive(Debug)]
    #[tag(Marker, Marker::HuffmanTable)]
    struct HuffmanTable {
        #[trailing]
        entries: HTEntry,
    }

    #[bitfield_repr(u8)]
    struct HTEntryInfo {
        #[bits(4)]
        index: u8,
        #[enum_bits(4)]
        class: enum Class {
            Dc = 0,
            Ac = 1,
        },
    }

    #[derive(Debug)]
    struct HTEntry {
        info: HTEntryInfo,
        histogram: [u8; 16],

        #[payload(u16, histogram.iter().try_fold(0u16, sum_histogram_frequencies).ok_or(atom_parser::ParseError::UnexpectedValue)?)]
        table_values: Vec<u8>,
    }
}

#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
fn sum_histogram_frequencies(mut accum: u16, freq: &u8) -> Option<u16> {
    accum += u16::from(*freq);
    if accum > 256 { None } else { Some(accum) }
}

make_atom! {
    #[bitfield_repr(u8)]
    struct ArithmeticInfo {
        #[enum_bits(4)]
        class: enum Class {
            Dc = 0,
            Ac = 1,
        },
        #[bits(4)]
        index: u8,
    }

    #[derive(Debug)]
    struct ArithmeticConditioningEntry {
        info: ArithmeticInfo,
        value: u8,
    }

    #[derive(Debug)]
    #[tag(Marker, Marker::ArithmeticCodingConditioning)]
    struct ArithmeticConditioningTable {
        #[trailing]
        entries: HTEntry,
    }
}

make_atom! {
    #[derive(Debug)]
    #[tag(Marker, Marker::RestartInterval)]
    struct Dri {
        // # of mcu in the restart interval
        restart_interval: u16,
    }

    #[derive(Debug)]
    #[tag(Marker, Marker::HierarchicalProgression)]
    struct Dhp {
        completed_sequence_frame: Sof,
    }

    #[derive(Debug)]
    #[tag(Marker, Marker::Comment)]
    struct Com {
        #[payload]
        comment: String,
    }

    #[derive(Debug)]
    struct App {
        #[payload]
        app_specific: Vec<u8>,
    }

    #[derive(Debug)]
    struct JpegExtension {

    }

    #[derive(Debug)]
    #[tag(Marker, Marker::NumberOfLines)]
    struct Dnl {
        number_of_lines: core::num::NonZero<u16>,
    }

    #[bitfield_repr(u8)]
    struct ExpPacked {
        #[bits(4)]
        expand_horizontally: u8,
        #[bits(4)]
        expand_vertially: u8,
    }

    #[derive(Debug)]
    #[tag(Marker, Marker::Expand)]
    struct Exp {
        packed: ExpPacked,
    }
}

make_atom! {
    #[derive(Debug)]
    #[tag(Marker, Marker::QuantizationTable)]
    struct Dqt {
        #[trailing_array]
        components: DqtTable,
    }

    #[bitfield_repr(u8)]
    struct DqtPacked {
        #[bits(4)]
        index: u8,
        #[bits(4)]
        precision: u8,
    }

    #[derive(Debug)]
    struct DqtTable {
        packed: DqtPacked,
        #[conditional(QuantizationTable)]
        table: {
            match packed.precision() {
                0 => {
                    EightBit {
                        table: [u8; 64],
                    }
                }
                1 => {
                    SixteenBit {
                        table: [u16; 64],
                    }
                }
                _ => {
                    Unknown { }
                }
            }
        }
    }
}

impl<T: atom_parser::Tag<U> + atom_parser::Parsed, U> atom_parser::Tag<U> for WithLength<T> {
    const TAG: U = <T as atom_parser::Tag<U>>::TAG;
}

impl<T: atom_parser::Parsed, O> core::fmt::Debug for WithLength<T, O>
where
    <T as atom_parser::Parsed>::Output<O>: core::fmt::Debug,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.item.fmt(f)
    }
}

make_atom! {
    #[derive(Debug)]
    #[tag(Marker, Marker::StartOfImage)]
    struct StartOfImage { }
    #[derive(Debug)]
    #[tag(Marker, Marker::EndOfImage)]
    struct EndOfImage { }

    #[derive(Debug)]
    struct Restart {
        #[payload(until = take_scan_data_until_marker, advance_after_predicate = false, window_size = 2)]
        scan: Vec<u8>,
    }
}

make_atom! {
    // start of frame
    #[derive(Debug)]
    struct Sof {
        // this is dependent on the sof kind
        precision: u8,
        height: u16,
        width: core::num::NonZero<u16>,
        #[dynamic_array(size_type = u8, zero_relative = false)]
        components: SofComponent,
    }

    #[bitfield_repr(u8)]
    struct SofComponentSampling {
        #[bits(4)]
        vertical_factor: u8,
        #[bits(4)]
        horizontal_factor: u8,
    }

    struct SofComponent {
        identifier: u8,
        sampling: SofComponentSampling,
        quantization_table_index: u8,
    }

    // start of scan
    #[derive(Debug)]
    #[tag(Marker, Marker::StartOfScan)]
    struct Sos {
        #[dynamic_array(size_type = u8, zero_relative = false)]
        components: ScanComponent,
        spectral_start: u8,
        spectral_end: u8,
        bit_approx: u8,
    }

    #[bitfield_repr(u8)]
    struct ScanComponentTableIndices {
        #[bits(4)]
        ac_index: u8,
        #[bits(4)]
        dc_index: u8,
    }

    struct ScanComponent {
        id: u8,
        table_indices: ScanComponentTableIndices,
    }

    #[derive(Debug)]
    #[tag(Marker, Marker::StartOfScan)]
    struct Scan {
        start: WithLength<Sos>,

        #[payload(until = take_scan_data_until_marker, advance_after_predicate = false, window_size = 2)]
        scan: Vec<u8>,
    }
}

#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
fn take_scan_data_until_marker(bytes: &[u8; 2]) -> bool {
    match bytes {
        [0xff, 0] => false,
        [0xff, _] => true,
        _ => false,
    }
}

make_atom! {
    #[derive(Debug)]
    struct Segment {
        // note: the output of this type is jpeg::marker
        #[tag]
        m: JpegMarker,
        #[tagged(skip_seek)]
        kind: enum SegmentKind {
            #[tag_pattern(Marker::Sof(_))]
            #[rebind_tag(marker::Sof, Marker::as_sof)]
            WithLength<Sof> as Sof,

            WithLength<HuffmanTable> as HuffmanTable,

            WithLength<ArithmeticConditioningTable> as ArithmeticCodingConditioning,

            #[tag_pattern(Marker::Restart(_))]
            #[rebind_tag(marker::Restart, Marker::as_restart)]
            Restart,

            StartOfImage,
            EndOfImage,

            Scan,

            WithLength<Dqt> as QuantizationTable,

            WithLength<Dnl> as NumberOfLines,
            WithLength<Dri> as RestartInterval,
            WithLength<Dhp> as HierarchicalProgression,
            WithLength<Exp> as Expand,

            #[tag_pattern(Marker::App(_))]
            #[rebind_tag(marker::App, Marker::as_app)]
            WithLength<App> as App,

            #[tag_pattern(Marker::JpegExtension(_))]
            #[rebind_tag(marker::JpegExtension, Marker::as_jpeg_extension)]
            WithLength<JpegExtension> as JpegExtension,

            WithLength<Com> as Comment,
        }
    }
}

make_atom! {
    #[derive(Debug)]
    struct JpegFile {
        #[trailing_array]
        segments: Segment,
    }
}

#[cfg(all(test, any(feature = "async_parsing", feature = "sync_parsing")))]
const TEST_FILE: &str = "../Sample_0.JPEG";

#[cfg(feature = "sync_parsing")]
#[test]
fn jpeg() {
    #[cfg(feature = "std")]
    let mut r = atom_parser::FileReader::<_, 1024>::from_path(TEST_FILE).unwrap();
    #[cfg(not(feature = "std"))]
    let mut r = {
        let bytes = std::fs::read(TEST_FILE).unwrap();
        atom_parser::InMemoryReader::from_buf(bytes)
    };

    let opts = atom_parser::ParseOptions {
        endianess: atom_parser::Endianess::Big,
        ..Default::default()
    };
    use atom_parser::Parse;

    let jpeg = JpegFile::parse(&mut r, &opts).unwrap();
    println!("jpeg: {jpeg:?}");
    let mut segment_iter = jpeg.segments(&mut r, &opts).unwrap();
    while let Some(segment) = segment_iter.next() {
        let segment = segment.unwrap();
        println!("{segment:?}");
        // TODO: decode jpeg bitstream
    }
    panic!()
}

#[cfg(feature = "async_parsing")]
#[tokio::test]
async fn jpeg_async() {
    #[cfg(feature = "std")]
    let mut r = {
        let file = tokio::fs::File::open(TEST_FILE).await.unwrap();
        let size = file.metadata().await.unwrap().len();
        let file = std::sync::Arc::new(file.into_std().await);
        atom_parser::reader::AsyncFileReader::<_, 1024>::new(file, size)
    };
    #[cfg(not(feature = "std"))]
    let mut r = {
        let bytes = std::fs::read(TEST_FILE).unwrap();
        atom_parser::InMemoryReader::from_buf(bytes)
    };

    let opts = atom_parser::ParseOptions {
        endianess: atom_parser::Endianess::Big,
        ..Default::default()
    };
    use atom_parser::AsyncParse;

    let jpeg = JpegFile::parse_async(&mut r, &opts).await.unwrap();
    println!("jpeg: {jpeg:?}");
    use tokio_stream::StreamExt;
    let mut segment_iter = jpeg.segments_async(&mut r, &opts).unwrap();
    while let Some(segment) = segment_iter.next().await {
        let segment = segment.unwrap();
        println!("{segment:?}");
        // TODO: decode jpeg bitstream
    }
    panic!()
}
