use atom_parser::{FourCC, Varint, make_atom};

mod chunk_size;
#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
use chunk_size::ChunkSize;

make_atom! {
    #[derive(Debug)]
    struct CafFile {
        #[expected(FourCC::new(*b"caff"))]
        file_type: FourCC,
        #[expected(1)]
        file_version: u16,
        #[reserved]
        flags: u16,
        #[trailing_array]
        chunks: Chunk,
    }

    #[derive(Debug)]
    struct Chunk {
        #[tag]
        ty: FourCC,
        #[payload_length]
        size: ChunkSize,
        #[tagged]
        chunk: enum ChunkKind {
            AudioDescription,
            AudioData,

            PacketTable,
            ChannelLayout,
            MagicCookie,
            Strings,
            Marker,
            Region,
            Instrument,
            Midi,
            Overview,
            Peak,
            EditComments,
            Information,
            UniqueMaterialIdentifier,
            UserDefined,

            Free,
        }
    }
}

use core::num::NonZeroU32;

make_atom! {
    #[derive(Debug)]
    #[enum_repr(FourCC)]
    enum AudioFormat {
        Lpcm = FourCC::new(*b"lpcm"),
        AppleIma4 = FourCC::new(*b"ima4"),
        AppleMpeg4Aac = FourCC::new(*b"aac "),
        Mace3 = FourCC::new(*b"MAC3"),
        Mace6 = FourCC::new(*b"MAC6"),
        Ulaw = FourCC::new(*b"ulaw"),
        Alaw = FourCC::new(*b"alaw"),
        MpegLayer1 = FourCC::new(*b".mp1"),
        MpegLayer2 = FourCC::new(*b".mp2"),
        MpegLayer3 = FourCC::new(*b".mp3"),
        AppleLossless = FourCC::new(*b"alac"),
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"desc"))]
    struct AudioDescription {
        sample_rate: f64,
        format_id: AudioFormat,
        // repr dependent on the format_id
        format_flags: u32,
        bytes_per_packet: u32,
        frames_per_packet: u32,
        channels_per_frame: NonZeroU32,
        bits_per_channel: u32,
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"data"))]
    struct AudioData {
        edit_count: u32,
        #[payload]
        bytes: Vec<u8>,
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"pakt"))]
    struct PacketTable {
        num_packets: i64,
        num_valid_frames: i64,
        priming_frames: i32,
        remainder_frames: i32,
        #[trailing_array]
        packet_sizes: Varint<u64>,
    }

    #[flags_repr(u32)]
    struct ChannelBitmap {
        const LEFT = 1 << 0;
        const RIGHT = 1 << 1;
        const CENTER = 1 << 2;
        const LFE_SCREEN = 1 << 3;
        const LEFT_SURROUND = 1 << 4;
        const RIGHT_SURROUND = 1 << 5;
        const LEFT_CENTER = 1 << 6;
        const RIGHT_CENTER = 1 << 7;
        const CENTER_SURROUND = 1 << 8;
        const LEFT_SURROUND_DIRECT = 1 << 9;
        const RIGHT_SURROUND_DIRECT = 1 << 10;
        const TOP_CENTER_SURROUND = 1 << 11;
        const VERTICAL_HEIGHT_LEFT = 1 << 12;
        const VERTICAL_HEIGHT_CENTER = 1 << 13;
        const VERTICAL_HEIGHT_RIGHT = 1 << 14;
        const TOP_BACK_LEFT = 1 << 15;
        const TOP_BACK_CENTER = 1 << 16;
        const TOP_BACK_RIGHT = 1 << 17;
    }

    #[derive(Debug)]
    #[enum_repr(u32)]
    enum ChannelLayoutKind {
        UseChannelDescriptions = (0 << 16) | 0,
        UseChannelBitmap = (1 << 16) | 0,

        Mono = (100 << 16) | 1,

        Stereo = (101 << 16) | 2,
        StereoHeadphones = (102 << 16) | 2,
        MatrixStereo = (103 << 16) | 2,
        MidSide = (104 << 16) | 2,
        Xy = (105 << 16) | 2,
        Binaural = (106 << 16) | 2,

        AmbisonicBFormat = (107 << 16) | 4,
        Quadraphonic = (108 << 16) | 4,
        Pentagonal = (109 << 16) | 5,
        Hexagonal = (110 << 16) | 6,
        Octagonal = (111 << 16) | 8,
        Cube = (112 << 16) | 8,

        Mpeg3_0A = (113 << 16) | 3,
        Mpeg3_0B = (114 << 16) | 3,
        Mpeg4_0A = (115 << 16) | 4,
        Mpeg4_0B = (116 << 16) | 4,
        Mpeg5_0A = (117 << 16) | 5,
        Mpeg5_0B = (118 << 16) | 5,
        Mpeg5_0C = (119 << 16) | 5,
        Mpeg5_0D = (120 << 16) | 5,
        Mpeg5_1A = (121 << 16) | 6,
        Mpeg5_1B = (122 << 16) | 6,
        Mpeg5_1C = (123 << 16) | 6,
        Mpeg5_1D = (124 << 16) | 6,
        Mpeg6_1A = (125 << 16) | 7,
        Mpeg7_1A = (126 << 16) | 8,
        Mpeg7_1B = (127 << 16) | 8,
        Mpeg7_1C = (128 << 16) | 8,

        EmagicDefault = (129 << 16) | 8,

        SmpteDtv = (130 << 16) | 8,

        Itu2_1 = (131 << 16) | 3,
        Itu2_2 = (132 << 16) | 4,

        Dvd4 = (133 << 16) | 3,
        Dvd5 = (134 << 16) | 4,
        Dvd6 = (135 << 16) | 5,

        Dvd10 = (136 << 16) | 4,
        Dvd11 = (137 << 16) | 5,
        Dvd18 = (138 << 16) | 5,

        AudioUnit6 = (139 << 16) | 6,
        AudioUnit7 = (140 << 16) | 7,

        Aac6_0 = (141 << 16) | 6,
        Aac6_1 = (142 << 16) | 7,
        Aac7 = (143 << 16) | 7,

        AacOctagonal = (144 << 16) | 8,

        Tmh10_0_2Std = (145 << 16) | 16,
        Tmh10_0_2Full = (146 << 16) | 21,

        Reserved = 147 << 16,
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"chan"))]
    struct ChannelLayout {
        layout_tag: ChannelLayoutKind,
        channel_bitmap: ChannelBitmap,
        #[dynamic_array(size_type = u32, zero_relative = false)]
        channel_descriptions: ChannelDescription,
    }

    #[derive(Debug)]
    #[enum_repr(u32)]
    enum ChannelLabel {
        UnknownLabel = u32::MAX,
        Unused = 0,

        UseCoordinates = 100,

        Left = 1,
        Right = 2,
        Center = 3,
        LfeScreen = 4,
        LeftSurround = 5,
        RightSurround = 6,
        LeftCenter = 7,
        RightCenter = 8,
        CenterSurround = 9,

        LeftSurroundDirect = 10,
        RightSurroundDirect = 11,
        TopCenterSurround = 12,
        VerticalHeightLeft = 13,
        VerticalHeightCenter = 14,
        VerticalHeightRight = 15,
        TopBackLeft = 16,
        TopBackCenter = 17,
        TopBackRight = 18,

        RearSurroundLeft = 33,
        RearSurroundRight = 34,
        LeftWide = 35,
        RightWide = 36,
        Lfe2 = 37,
        LeftTotal = 38,
        RightTotal = 39,
        HearingImpaired = 40,
        Narration = 41,
        Mono = 42,
        DialogCentricMix = 43,

        CenterSurroundDirect = 44,

        AmbisonicW = 200,
        AmbisonicX = 201,
        AmbisonicY = 202,
        AmbisonicZ = 203,

        MsMid = 204,
        MsSide = 205,

        XyX = 206,
        XyY = 207,

        HeadphonesLeft = 301,
        HeadphonesRight = 302,
        ClickTrack = 304,
        ForeignLanguage = 305,
    }

    #[flags_repr(u32)]
    struct ChannelFlags {
        const RECTANGULAR_COORDINATES = 1 << 0;
        const SPHERICAL_COORDINATES = 1 << 1;
        const METERS = 1 << 2;
    }

    #[derive(Debug)]
    struct ChannelDescription {
        channel_label: ChannelLabel,
        channel_flags: ChannelFlags,
        coordinates: [f32; 3],
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"kuki"))]
    struct MagicCookie {
        // dependent on the audio format
        #[payload]
        data: Vec<u8>,
    }

    #[derive(Debug)]
    struct StringId {
        id: u32,
        // offset from start of `strings`
        start_offset: i64,
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"strg"))]
    struct Strings {
        #[dynamic_array(size_type = u32, zero_relative = false)]
        string_ids: StringId,
        // group of null terminated strings
        #[payload]
        strings: Vec<String>,
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"mark"))]
    struct Marker {
        timecode: SmpteTimecode,
        #[dynamic_array(size_type = u32, zero_relative = false)]
        regions: MarkerDescription,
    }

    #[derive(Debug)]
    #[enum_repr(FourCC)]
    enum MarkerKind {
        Generic = FourCC::from_le_bits(0),
        ProgramStart = FourCC::new(*b"pbeg"),
        ProgramEnd = FourCC::new(*b"pend"),
        TrackStart = FourCC::new(*b"tbeg"),
        TrackEnd = FourCC::new(*b"tend"),
        Index = FourCC::new(*b"indx"),
        RegionStart = FourCC::new(*b"rbeg"),
        RegionEnd = FourCC::new(*b"rend"),
        RegionSyncPoint = FourCC::new(*b"rsyc"),
        SelectionStart = FourCC::new(*b"sbeg"),
        SelectionEnd = FourCC::new(*b"send"),
        EditSourceBegin = FourCC::new(*b"cbeg"),
        EditSourceEnd = FourCC::new(*b"cend"),
        EditDestinationBegin = FourCC::new(*b"dbeg"),
        EditDestinationEnd = FourCC::new(*b"dend"),
        SustainLoopStart = FourCC::new(*b"slbg"),
        SustainLoopEnd = FourCC::new(*b"slen"),
        ReleaseLoopStart = FourCC::new(*b"rlbg"),
        ReleaseLoopEnd = FourCC::new(*b"rlen"),
    }

    #[derive(Debug)]
    struct SmpteTime {
        hours: i8,
        minutes: i8,
        seconds: i8,
        frames: i8,
        sub_frame_sample_offset: u32,
    }

    #[derive(Debug)]
    struct MarkerDescription {
        kind: MarkerKind,
        frame_pos: f64,
        marker_id: u32,
        time: SmpteTime,
        channel: u32,
    }

    #[derive(Debug)]
    #[enum_repr(u32)]
    enum SmpteTimecode {
        None = 0,
        Time24 = 1,
        Time25 = 2,
        Time30Drop = 3,
        Time30 = 4,
        Time2997 = 5,
        Time2997Drop = 6,
        Time60 = 7,
        Time5994 = 8,
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"regn"))]
    struct Region {
        timecode: SmpteTimecode,
        #[dynamic_array(size_type = u32, zero_relative = false)]
        regions: RegionDescription
    }

    #[flags_repr(u32)]
    struct RegionDescriptionFlags {
        const LOOP_ENABLE = 1 << 0;
        const PLAY_FORWARD = 1 << 1;
        const PLAY_BACKWARD = 1 << 2;
    }

    #[derive(Debug)]
    struct RegionDescription {
        id: u32,
        flags: RegionDescriptionFlags,
        #[dynamic_array(size_type = u32, zero_relative = false)]
        markers: MarkerDescription,
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"inst"))]
    struct Instrument {
        base_node: f32,
        midi_low_note: u8,
        midi_high_note: u8,
        midi_low_velocity: u8,
        midi_high_velocity: u8,
        db_gain: f32,
        start_region_id: u32,
        sustain_region_id: u32,
        release_region_id: u32,
        instrument_id: u32,
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"midi"))]
    struct Midi {
        #[payload]
        bytes: Vec<u8>,
    }

    #[derive(Debug)]
    struct OverviewSample {
        #[endianess(big)]
        min_value: i16,
        #[endianess(big)]
        max_value: i16,
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"ovvw"))]
    struct Overview {
        edit_count: u32,
        frames_per_ovw_sample: u32,
        #[trailing_array]
        samples: OverviewSample,
    }

    #[derive(Debug)]
    struct PositionPeak {
        value: f32,
        frame_num: u64,
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"peak"))]
    struct Peak {
        edit_count: u32,
        #[trailing]
        peaks: PositionPeak,
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"edct"))]
    struct EditComments {
        #[dynamic_array(size_type = u32, zero_relative = false)]
        comments: EditComment,
    }

    #[derive(Debug)]
    struct EditComment {
        #[null_terminated_string]
        key: String,
        #[null_terminated_string]
        value: String,
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"info"))]
    struct Information {
        #[dynamic_array(size_type = u32, zero_relative = false)]
        comments: EditComment,
    }

    #[derive(Debug)]
    struct InformationEntry {
        #[null_terminated_string]
        key: String,
        #[null_terminated_string]
        value: String,
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"umid"))]
    struct UniqueMaterialIdentifier {
        bytes: [u8; 64],
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"uuid"))]
    struct UserDefined {
        uuid: [u8; 16],
        #[payload]
        data: Vec<u8>,
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"free"))]
    struct Free {
        #[payload]
        empty: Vec<u8>,
    }
}

#[cfg(all(test, any(feature = "async_parsing", feature = "sync_parsing")))]
const TEST_FILE: &str = "../sound.caf";

#[cfg(feature = "sync_parsing")]
#[test]
fn caf() {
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
    let caf = CafFile::parse(&mut r, &opts).unwrap();
    let mut chunk_iter = caf.chunks(&mut r, &opts).unwrap();
    while let Some(chunk) = chunk_iter.next() {
        let chunk = chunk.unwrap();
        println!("chunk: {chunk:?}");
    }
    panic!()
}

#[cfg(feature = "async_parsing")]
#[tokio::test]
async fn caf_async() {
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
    let caf = CafFile::parse_async(&mut r, &opts).await.unwrap();
    let mut chunk_iter = caf.chunks_async(&mut r, &opts).unwrap();
    use tokio_stream::StreamExt;
    while let Some(chunk) = chunk_iter.next().await {
        let chunk = chunk.unwrap();
        println!("chunk: {chunk:?}");
    }
    panic!()
}
