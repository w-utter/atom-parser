pub mod tags;
use atom_parser::make_atom;

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
fn take_frame_padding(bytes: &[u8; 2]) -> bool {
    let [b0, b1] = bytes;
    *b0 == 0xff && *b1 & 0xe0 == 0xe0
}

make_atom! {
    #[derive(Debug)]
    struct Mp3File {
        #[trailing_array]
        frames: Frame,
    }

    #[derive(Debug)]
    struct FramePadding {
        #[payload(until = take_frame_padding, advance_after_predicate = false, window_size = 2)]
        padding: Vec<u8>,
    }

    #[derive(Debug)]
    struct Frame {
        padding: FramePadding,
        header: FrameHeader,
        #[payload(u16, header.frame_size().unwrap_or(0))]
        contents: Vec<u8>,
    }

    #[bitfield_repr(u32)]
    struct FrameHeader {
        #[enum_bits(2)]
        emphasis: enum Emphasis {
            None = 0b00,
            Microseconds = 0b01,
            CcitJ17 = 0b11,
        },
        #[flag]
        original: bool,
        #[flag]
        copyright: bool,
        #[bits(2)]
        mode_extension: u8,
        #[enum_bits(2)]
        channel_mode: enum ChannelMode {
            Stereo = 0b00,
            JointStereo = 0b01,
            Dual = 0b10,
            Mono = 0b11,
        },
        #[flag]
        private: bool,
        #[flag]
        has_padding: bool,
        #[bits(2)]
        sample_rate_bits: u8,
        #[bits(4)]
        bitrate_bits: u8,
        #[flag]
        crc: bool,
        #[enum_bits(2)]
        layer: enum Layer {
            L3 = 0b01,
            L2 = 0b10,
            L1 = 0b11,
        },
        #[enum_bits(2)]
        version: enum MpegVersion {
            V2_5 = 0b00,
            V2 = 0b10,
            V1 = 0b11,
        },
        #[reserved]
        #[bits(11)]
        sync: u16,
    }
}

#[derive(Debug)]
pub enum FrequencyRange {
    Bands4To31,
    Bands8To31,
    Bands12To31,
    Bands16To31,
}

#[derive(Debug)]
pub enum ModeExtension {
    FrequencyRange(FrequencyRange),
    StereoMode { intensity: bool, ms: bool },
}

#[derive(Debug)]
pub enum Channel {
    Stereo,
    JointStereo(ModeExtension),
    Dual,
    Mono,
}

impl FrameHeader {
    pub fn channel(&self) -> Channel {
        use frame_header::{ChannelMode, Layer};
        match self.channel_mode() {
            ChannelMode::Stereo => Channel::Stereo,
            ChannelMode::JointStereo => {
                let mode = self.mode_extension();
                Channel::JointStereo(match self.layer() {
                    Layer::L3 => ModeExtension::StereoMode {
                        intensity: mode & 0b01 == 0b01,
                        ms: mode & 0b10 == 0b10,
                    },
                    Layer::L2 | Layer::L1 => ModeExtension::FrequencyRange(match mode {
                        0b00 => FrequencyRange::Bands4To31,
                        0b01 => FrequencyRange::Bands8To31,
                        0b10 => FrequencyRange::Bands12To31,
                        0b11 => FrequencyRange::Bands16To31,
                        _ => unreachable!(),
                    }),
                })
            }
            ChannelMode::Dual => Channel::Dual,
            ChannelMode::Mono => Channel::Mono,
        }
    }

    pub fn sample_count(&self) -> u16 {
        use frame_header::{Layer, MpegVersion as Version};
        match (self.layer(), self.version()) {
            (Layer::L3, Version::V1) => 1152,
            (Layer::L3, _) => 576,
            (Layer::L2, _) => 1152,
            (Layer::L1, _) => 384,
        }
    }

    pub fn allowed_bitrate(&self) -> bool {
        use frame_header::{ChannelMode, Layer};
        if !matches!(self.layer(), Layer::L2) {
            return true;
        }
        match (self.bitrate_kbps(), self.channel_mode()) {
            (None, _) => true,

            (Some(32 | 48 | 56 | 80), ChannelMode::Mono) => true,
            (Some(32 | 48 | 56 | 80), _) => false,

            (Some(224 | 256 | 320 | 384), ChannelMode::Mono) => false,
            (Some(224 | 256 | 320 | 384), _) => true,

            _ => true,
        }
    }

    pub fn bitrate_kbps(&self) -> Option<u16> {
        use frame_header::{Layer, MpegVersion as Version};
        let bits = self.bitrate_bits();
        Some(match (bits, self.version(), self.layer()) {
            (0b0000, _, _) => return None,

            (0b0001, Version::V2 | Version::V2_5, Layer::L2 | Layer::L3) => 8,
            (0b0001, _, _) => 32,

            (0b0010, Version::V1, Layer::L1) => 64,
            (0b0010, Version::V1, Layer::L2) | (0b0010, Version::V2 | Version::V2_5, Layer::L1) => {
                48
            }
            (0b0010, Version::V1, Layer::L3) => 40,
            (0b0010, Version::V2 | Version::V2_5, Layer::L2 | Layer::L3) => 16,

            (0b0011, Version::V1, Layer::L1) => 96,
            (0b0011, Version::V1, Layer::L2) | (0b0011, Version::V2 | Version::V2_5, Layer::L1) => {
                56
            }
            (0b0011, Version::V1, Layer::L3) => 48,
            (0b0011, Version::V2 | Version::V2_5, Layer::L2 | Layer::L3) => 24,

            (0b0100, Version::V1, Layer::L1) => 128,
            (0b0100, Version::V1, Layer::L2) | (0b0100, Version::V2 | Version::V2_5, Layer::L1) => {
                64
            }
            (0b0100, Version::V1, Layer::L3) => 56,
            (0b0100, Version::V2 | Version::V2_5, Layer::L2 | Layer::L3) => 32,

            (0b0101, Version::V1, Layer::L1) => 160,
            (0b0101, Version::V1, Layer::L2) | (0b0101, Version::V2 | Version::V2_5, Layer::L1) => {
                80
            }
            (0b0101, Version::V1, Layer::L3) => 64,
            (0b0101, Version::V2 | Version::V2_5, Layer::L2 | Layer::L3) => 40,

            (0b0110, Version::V1, Layer::L1) => 192,
            (0b0110, Version::V1, Layer::L2) | (0b0110, Version::V2 | Version::V2_5, Layer::L1) => {
                96
            }
            (0b0110, Version::V1, Layer::L3) => 80,
            (0b0110, Version::V2 | Version::V2_5, Layer::L2 | Layer::L3) => 48,

            (0b0111, Version::V1, Layer::L1) => 224,
            (0b0111, Version::V1, Layer::L2) | (0b0111, Version::V2 | Version::V2_5, Layer::L1) => {
                112
            }
            (0b0111, Version::V1, Layer::L3) => 96,
            (0b0111, Version::V2 | Version::V2_5, Layer::L2 | Layer::L3) => 56,

            (0b1000, Version::V1, Layer::L1) => 256,
            (0b1000, Version::V1, Layer::L2) | (0b1000, Version::V2 | Version::V2_5, Layer::L1) => {
                128
            }
            (0b1000, Version::V1, Layer::L3) => 112,
            (0b1000, Version::V2 | Version::V2_5, Layer::L2 | Layer::L3) => 64,

            (0b1001, Version::V1, Layer::L1) => 288,
            (0b1001, Version::V1, Layer::L2) => 160,
            (0b1001, Version::V1, Layer::L3) => 128,
            (0b1001, Version::V2 | Version::V2_5, Layer::L1) => 144,
            (0b1001, Version::V2 | Version::V2_5, Layer::L2 | Layer::L3) => 80,

            (0b1010, Version::V1, Layer::L1) => 320,
            (0b1010, Version::V1, Layer::L2) => 192,
            (0b1010, Version::V1, Layer::L3) => 160,
            (0b1010, Version::V2 | Version::V2_5, Layer::L1) => 160,
            (0b1010, Version::V2 | Version::V2_5, Layer::L2 | Layer::L3) => 96,

            (0b1011, Version::V1, Layer::L1) => 352,
            (0b1011, Version::V1, Layer::L2) => 224,
            (0b1011, Version::V1, Layer::L3) => 192,
            (0b1011, Version::V2 | Version::V2_5, Layer::L1) => 176,
            (0b1011, Version::V2 | Version::V2_5, Layer::L2 | Layer::L3) => 112,

            (0b1100, Version::V1, Layer::L1) => 384,
            (0b1100, Version::V1, Layer::L2) => 256,
            (0b1100, Version::V1, Layer::L3) => 224,
            (0b1100, Version::V2 | Version::V2_5, Layer::L1) => 192,
            (0b1100, Version::V2 | Version::V2_5, Layer::L2 | Layer::L3) => 128,

            (0b1101, Version::V1, Layer::L1) => 416,
            (0b1101, Version::V1, Layer::L2) => 320,
            (0b1101, Version::V1, Layer::L3) => 256,
            (0b1101, Version::V2 | Version::V2_5, Layer::L1) => 224,
            (0b1101, Version::V2 | Version::V2_5, Layer::L2 | Layer::L3) => 144,

            (0b1110, Version::V1, Layer::L1) => 448,
            (0b1110, Version::V1, Layer::L2) => 384,
            (0b1110, Version::V1, Layer::L3) => 320,
            (0b1110, Version::V2 | Version::V2_5, Layer::L1) => 256,
            (0b1110, Version::V2 | Version::V2_5, Layer::L2 | Layer::L3) => 160,

            (0b1111, _, _) => panic!("bad"),
            _ => unreachable!(),
        })
    }

    pub fn sample_rate(&self) -> u16 {
        use frame_header::MpegVersion as Version;
        match (self.sample_rate_bits(), self.version()) {
            (0b00, Version::V1) => 44100,
            (0b00, Version::V2) => 22050,
            (0b00, Version::V2_5) => 11025,

            (0b01, Version::V1) => 48000,
            (0b01, Version::V2) => 24000,
            (0b01, Version::V2_5) => 12000,

            (0b10, Version::V1) => 32000,
            (0b10, Version::V2) => 16000,
            (0b10, Version::V2_5) => 8000,

            (0b11, _) => panic!("reserved"),
            _ => unreachable!(),
        }
    }

    pub fn frame_size(&self) -> Option<u16> {
        let bytes_per_frame = u32::from(self.sample_count() / 8);
        // frame size includes header + crc (if it exists)
        //
        // max size is 144 * 448 / 8 + 1 < u16::MAX
        Some(
            (((bytes_per_frame * u32::from(self.bitrate_kbps()?) * 1000)
                / u32::from(self.sample_rate())) as u16)
                + u16::from(self.has_padding())
                - 4,
        )
    }
}

#[cfg(all(test, any(feature = "async_parsing", feature = "sync_parsing")))]
const TEST_FILE: &str = "../sample.mp3";

#[cfg(feature = "sync_parsing")]
#[test]
fn mp3() {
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

    let (tags, remaining_extent) = tags::parse_tags(&mut r, &opts).unwrap();
    println!("{tags:?}");
    let mut r = atom_parser::BacktrackReader::from_extent(&mut r, remaining_extent);

    let mp3 = Mp3File::parse(&mut r, &opts).unwrap();
    println!("{mp3:?}");
    let frame_iter = mp3.frames(&mut r, &opts).unwrap();
    let frames = frame_iter.collect::<Result<Vec<_>, _>>().unwrap();
    println!("frames: {frames:?} (len: {:?})", frames.len());
    panic!()
}

#[cfg(feature = "async_parsing")]
#[tokio::test]
async fn mp3_async() {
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

    let (tags, remaining_extent) = tags::parse_tags_async(&mut r, &opts).await.unwrap();
    println!("{tags:?}");
    let mut r = atom_parser::BacktrackReader::from_extent(&mut r, remaining_extent);

    let mp3 = Mp3File::parse_async(&mut r, &opts).await.unwrap();
    println!("{mp3:?}");
    let frame_iter = mp3.frames_async(&mut r, &opts).unwrap();
    use tokio_stream::StreamExt;
    let frames = frame_iter.collect::<Result<Vec<_>, _>>().await.unwrap();
    println!("frames: {frames:?} (len: {:?})", frames.len());
    panic!()
}
