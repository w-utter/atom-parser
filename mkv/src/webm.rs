use crate::{
    ByteData, Crc, Date, EbmlFile, EbmlHeader, EbmlId, Float, Id, Int, StringData, Uint, Void,
};

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
use crate::{Vint, VintWithUnknown};

use atom_parser::make_atom;

make_atom! {
    #[derive(Debug)]
    struct RootElement {
        #[trailing_array]
        elements: RootEntry
    }

    #[derive(Debug)]
    struct RootEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
            EbmlHeader,
            Segment,

            Void,
        }
    }
}

pub type WebmFile<O> = EbmlFile<RootElement, O>;

mod generated {
    use super::*;
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x18538067))]
      // The `Root Element` that contains all other `Top-Level Elements`; see (#data-layout).
      struct Segment {
        #[trailing_array]
        entries: SegmentEntry,
      }

      #[derive(Debug)]
      struct SegmentEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: VintWithUnknown,
        #[tagged]
        entry: enum Entry {
          Chapters,
          Cluster,
          Cues,
          Info,
          SeekHead,
          Tags,
          Tracks,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x1043a770))]
      // A system to define basic menus and partition data.
      // For more detailed information, see (#chapters).
      struct Chapters {
        #[trailing_array]
        entries: ChaptersEntry,
      }

      #[derive(Debug)]
      struct ChaptersEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          EditionEntry,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x45b9))]
      // Contains all information about a `Segment` edition.
      struct EditionEntry {
        #[trailing_array]
        entries: EditionEntryEntry,
      }

      #[derive(Debug)]
      struct EditionEntryEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          ChapterAtom,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0xb6))]
      // Contains the atom information to use as the chapter atom (applies to all tracks).
      struct ChapterAtom {
        #[trailing_array]
        entries: ChapterAtomEntry,
      }

      #[derive(Debug)]
      struct ChapterAtomEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          ChapterDisplay,
          #[override_tag(Id::new(0x4588))]
          ChapterSkipType as ChapterSkipType,
          #[override_tag(Id::new(0x5654))]
          StringData as ChapterStringUID,
          #[override_tag(Id::new(0x92))]
          Uint as ChapterTimeEnd,
          #[override_tag(Id::new(0x91))]
          Uint as ChapterTimeStart,
          #[override_tag(Id::new(0x73c4))]
          Uint as ChapterUID,
          ChapterAtom,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x80))]
      // Contains all possible strings to use for the chapter display.
      struct ChapterDisplay {
        #[trailing_array]
        entries: ChapterDisplayEntry,
      }

      #[derive(Debug)]
      struct ChapterDisplayEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x437e))]
          StringData as ChapCountry,
          #[override_tag(Id::new(0x437c))]
          StringData as ChapLanguage,
          #[override_tag(Id::new(0x85))]
          StringData as ChapString,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum ChapterSkipType {
        // Content which should not be skipped.
        NoSkipping = 0,
        // Credits usually found at the beginning of the content.
        OpeningCredits = 1,
        // Credits usually found at the end of the content.
        EndCredits = 2,
        // Recap of previous episodes of the content, usually found around the beginning.
        Recap = 3,
        // Preview of the next episode of the content, usually found around the end. It may contain spoilers the user wants to avoid.
        NextPreview = 4,
        // Preview of the current episode of the content, usually found around the beginning. It may contain spoilers the user want to avoid.
        Preview = 5,
        // Advertisement within the content.
        Advertisement = 6,
        // A pause of content between main parts of the content.
        Intermission = 7,
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x1f43b675))]
      // The `Top-Level Element` containing the (monolithic) `Block` structure.
      struct Cluster {
        #[trailing_array]
        entries: ClusterEntry,
      }

      #[derive(Debug)]
      struct ClusterEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: VintWithUnknown,
        #[tagged]
        entry: enum Entry {
          BlockGroup,
          #[override_tag(Id::new(0xab))]
          Uint as PrevSize,
          #[override_tag(Id::new(0xa3))]
          ByteData as SimpleBlock,
          #[override_tag(Id::new(0xe7))]
          Uint as Timestamp,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0xa0))]
      // Basic container of information containing a single `Block` and information specific to that `Block`.
      struct BlockGroup {
        #[trailing_array]
        entries: BlockGroupEntry,
      }

      #[derive(Debug)]
      struct BlockGroupEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0xa1))]
          ByteData as Block,
          BlockAdditions,
          #[override_tag(Id::new(0x9b))]
          Uint as BlockDuration,
          #[override_tag(Id::new(0x75a2))]
          Int as DiscardPadding,
          #[override_tag(Id::new(0xfb))]
          Int as ReferenceBlock,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x75a1))]
      // Contains additional binary data to complete the `Block` element; see [@?I-D.ietf-cellar-codec, section 4.1.5] for more information.
      // An EBML parser that has no knowledge of the `Block` structure could still see and use/skip these data.
      struct BlockAdditions {
        #[trailing_array]
        entries: BlockAdditionsEntry,
      }

      #[derive(Debug)]
      struct BlockAdditionsEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          BlockMore,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0xa6))]
      // Contains the `BlockAdditional` and some parameters.
      struct BlockMore {
        #[trailing_array]
        entries: BlockMoreEntry,
      }

      #[derive(Debug)]
      struct BlockMoreEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0xee))]
          Uint as BlockAddID,
          #[override_tag(Id::new(0xa5))]
          ByteData as BlockAdditional,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x1c53bb6b))]
      // A `Top-Level Element` to speed seeking access.  All entries are
      //     local to the `Segment`.
      // note: This element **SHOULD** be set when the `Segment` is not transmitted as a live stream; see (#livestreaming).
      struct Cues {
        #[trailing_array]
        entries: CuesEntry,
      }

      #[derive(Debug)]
      struct CuesEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          CuePoint,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0xbb))]
      // Contains all information relative to a seek point in the `Segment`.
      struct CuePoint {
        #[trailing_array]
        entries: CuePointEntry,
      }

      #[derive(Debug)]
      struct CuePointEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0xb3))]
          Uint as CueTime,
          CueTrackPositions,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0xb7))]
      // Contains positions for different tracks corresponding to the timestamp.
      struct CueTrackPositions {
        #[trailing_array]
        entries: CueTrackPositionsEntry,
      }

      #[derive(Debug)]
      struct CueTrackPositionsEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x5378))]
          Uint as CueBlockNumber,
          #[override_tag(Id::new(0xf1))]
          Uint as CueClusterPosition,
          #[override_tag(Id::new(0xb2))]
          Uint as CueDuration,
          #[override_tag(Id::new(0xf0))]
          Uint as CueRelativePosition,
          #[override_tag(Id::new(0xf7))]
          Uint as CueTrack,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x1549a966))]
      // Contains general information about the `Segment`.
      struct Info {
        #[trailing_array]
        entries: InfoEntry,
      }

      #[derive(Debug)]
      struct InfoEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x4461))]
          Date as DateUTC,
          #[override_tag(Id::new(0x4489))]
          Float as Duration,
          #[override_tag(Id::new(0x4d80))]
          StringData as MuxingApp,
          #[override_tag(Id::new(0x2ad7b1))]
          Uint as TimestampScale,
          #[override_tag(Id::new(0x7ba9))]
          StringData as Title,
          #[override_tag(Id::new(0x5741))]
          StringData as WritingApp,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x114d9b74))]
      // Contains seeking information of `Top-Level Elements`; see (#data-layout).
      struct SeekHead {
        #[trailing_array]
        entries: SeekHeadEntry,
      }

      #[derive(Debug)]
      struct SeekHeadEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          Seek,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x4dbb))]
      // Contains a single seek entry to an EBML Element.
      struct Seek {
        #[trailing_array]
        entries: SeekEntry,
      }

      #[derive(Debug)]
      struct SeekEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x53ab))]
          atom_parser::Bytes<4> as SeekID,
          #[override_tag(Id::new(0x53ac))]
          Uint as SeekPosition,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x1254c367))]
      // Element containing metadata describing `Tracks`, `Editions`, `Chapters`, `Attachments`, or the `Segment` as a whole.
      // A list of valid tags can be found in [@?I-D.ietf-cellar-tags].
      struct Tags {
        #[trailing_array]
        entries: TagsEntry,
      }

      #[derive(Debug)]
      struct TagsEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          Tag,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x7373))]
      // A single metadata descriptor.
      struct Tag {
        #[trailing_array]
        entries: TagEntry,
      }

      #[derive(Debug)]
      struct TagEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          SimpleTag,
          Targets,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x67c8))]
      // Contains general information about the target.
      struct SimpleTag {
        #[trailing_array]
        entries: SimpleTagEntry,
      }

      #[derive(Debug)]
      struct SimpleTagEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x4485))]
          ByteData as TagBinary,
          #[override_tag(Id::new(0x4484))]
          Uint as TagDefault,
          #[override_tag(Id::new(0x447a))]
          StringData as TagLanguage,
          #[override_tag(Id::new(0x45a3))]
          StringData as TagName,
          #[override_tag(Id::new(0x4487))]
          StringData as TagString,
          SimpleTag,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x63c0))]
      // Specifies which other elements the metadata represented by the tag value applies to.
      // If empty or omitted, then the tag value describes everything in the `Segment`.
      struct Targets {
        #[trailing_array]
        entries: TargetsEntry,
      }

      #[derive(Debug)]
      struct TargetsEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x63c5))]
          Uint as TagTrackUID,
          #[override_tag(Id::new(0x63ca))]
          StringData as TargetType,
          #[override_tag(Id::new(0x68ca))]
          TargetTypeValue as TargetTypeValue,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum TargetTypeValue {
        // The lowest hierarchy found in music or movies.
        Shot = 10,
        // Corresponds to parts of a track for audio, such as a movement or scene in a movie.
        SubtrackMovementScene = 20,
        // The common parts of an album or movie.
        TrackSongChapter = 30,
        // When an album or episode has different logical parts.
        PartSession = 40,
        // The most common grouping level of music and video (e.g., an episode for TV series).
        AlbumOperaConcertMovieEpisode = 50,
        // A list of lower levels grouped together.
        EditionIssueVolumeOpusSeasonSequel = 60,
        // The highest hierarchical level that tags can describe.
        Collection = 70,
      }
    }

    impl ::core::default::Default for TargetTypeValue {
        fn default() -> Self {
            Self::AlbumOperaConcertMovieEpisode
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x1654ae6b))]
      // A `Top-Level Element` of information with many tracks described.
      struct Tracks {
        #[trailing_array]
        entries: TracksEntry,
      }

      #[derive(Debug)]
      struct TracksEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          TrackEntry,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0xae))]
      // Describes a track with all elements.
      struct TrackEntry {
        #[trailing_array]
        entries: TrackEntryEntry,
      }

      #[derive(Debug)]
      struct TrackEntryEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          Audio,
          #[override_tag(Id::new(0x56aa))]
          Uint as CodecDelay,
          #[override_tag(Id::new(0x86))]
          StringData as CodecID,
          #[override_tag(Id::new(0x258688))]
          StringData as CodecName,
          #[override_tag(Id::new(0x63a2))]
          ByteData as CodecPrivate,
          ContentEncodings,
          #[override_tag(Id::new(0x23e383))]
          Uint as DefaultDuration,
          #[override_tag(Id::new(0x88))]
          Uint as FlagDefault,
          #[override_tag(Id::new(0xb9))]
          Uint as FlagEnabled,
          #[override_tag(Id::new(0x55aa))]
          Uint as FlagForced,
          #[override_tag(Id::new(0x9c))]
          Uint as FlagLacing,
          #[override_tag(Id::new(0x22b59c))]
          StringData as Language,
          #[override_tag(Id::new(0x536e))]
          StringData as Name,
          #[override_tag(Id::new(0x56bb))]
          Uint as SeekPreRoll,
          #[override_tag(Id::new(0xd7))]
          Uint as TrackNumber,
          #[override_tag(Id::new(0x83))]
          TrackType as TrackType,
          #[override_tag(Id::new(0x73c5))]
          Uint as TrackUID,
          Video,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0xe1))]
      // Audio settings.
      struct Audio {
        #[trailing_array]
        entries: AudioEntry,
      }

      #[derive(Debug)]
      struct AudioEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x6264))]
          Uint as BitDepth,
          #[override_tag(Id::new(0x9f))]
          Uint as Channels,
          #[override_tag(Id::new(0x78b5))]
          Float as OutputSamplingFrequency,
          #[override_tag(Id::new(0xb5))]
          Float as SamplingFrequency,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x6d80))]
      // Settings for several content encoding mechanisms like compression or encryption.
      struct ContentEncodings {
        #[trailing_array]
        entries: ContentEncodingsEntry,
      }

      #[derive(Debug)]
      struct ContentEncodingsEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          ContentEncoding,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x6240))]
      // Settings for one content encoding like compression or encryption.
      struct ContentEncoding {
        #[trailing_array]
        entries: ContentEncodingEntry,
      }

      #[derive(Debug)]
      struct ContentEncodingEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x5031))]
          Uint as ContentEncodingOrder,
          #[override_tag(Id::new(0x5032))]
          ContentEncodingScope as ContentEncodingScope,
          #[override_tag(Id::new(0x5033))]
          ContentEncodingType as ContentEncodingType,
          ContentEncryption,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum ContentEncodingScope {
        // All frame contents, excluding lacing data.
        Block = 1,
        // The track's `CodecPrivate` data.
        Private = 2,
        // The next ContentEncoding (next `ContentEncodingOrder`; the data inside `ContentCompression` and/or `ContentEncryption`).
        // note: This value **SHOULD NOT** be used, as it's not supported by players.
        Next = 4,
      }
    }

    impl ::core::default::Default for ContentEncodingScope {
        fn default() -> Self {
            Self::Block
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum ContentEncodingType {
        Compression = 0,
        Encryption = 1,
      }
    }

    impl ::core::default::Default for ContentEncodingType {
        fn default() -> Self {
            Self::Compression
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x5035))]
      // Settings describing the encryption used.
      // This element **MUST** be present if the value of `ContentEncodingType` is 1 (encryption) and **MUST** be ignored otherwise.
      // A `Matroska Player` **MAY** support encryption.
      struct ContentEncryption {
        #[trailing_array]
        entries: ContentEncryptionEntry,
      }

      #[derive(Debug)]
      struct ContentEncryptionEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          ContentEncAESSettings,
          #[override_tag(Id::new(0x47e1))]
          ContentEncAlgo as ContentEncAlgo,
          #[override_tag(Id::new(0x47e2))]
          ByteData as ContentEncKeyID,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x47e7))]
      // Settings describing the encryption algorithm used.
      // note: ContentEncAESSettings **MUST NOT** be set (maxOccurs=0) if ContentEncAlgo is not AES (5).
      struct ContentEncAESSettings {
        #[trailing_array]
        entries: ContentEncAESSettingsEntry,
      }

      #[derive(Debug)]
      struct ContentEncAESSettingsEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x47e8))]
          AESSettingsCipherMode as AESSettingsCipherMode,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum AESSettingsCipherMode {
        // Counter [@?SP800-38A]
        AesCtr = 1,
        // Cipher Block Chaining [@?SP800-38A]
        AesCbc = 2,
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum ContentEncAlgo {
        // The data are not encrypted.
        NotEncrypted = 0,
        // Data Encryption Standard (DES) [@?FIPS46-3].
        // note: This value **SHOULD** be avoided.
        Des = 1,
        // Triple Data Encryption Algorithm [@?SP800-67].
        // note: This value **SHOULD** be avoided.
        _3des = 2,
        // Twofish Encryption Algorithm [@?Twofish].
        Twofish = 3,
        // Blowfish Encryption Algorithm [@?Blowfish].
        // note: This value **SHOULD** be avoided.
        Blowfish = 4,
        // Advanced Encryption Standard (AES) [@?FIPS197].
        Aes = 5,
      }
    }

    impl ::core::default::Default for ContentEncAlgo {
        fn default() -> Self {
            Self::NotEncrypted
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum TrackType {
        // An image.
        Video = 1,
        // Audio samples.
        Audio = 2,
        // A mix of different other `TrackType`. The codec needs to define how the `Matroska Player` should interpret such data.
        Complex = 3,
        // An image to be rendered over the video track(s).
        Logo = 16,
        // Subtitle or closed caption data to be rendered over the video track(s).
        Subtitle = 17,
        // Interactive button(s) to be rendered over the video track(s).
        Buttons = 18,
        // Metadata used to control the player of the `Matroska Player`.
        Control = 32,
        // Timed metadata that can be passed on to the `Matroska Player`.
        Metadata = 33,
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0xe0))]
      // Video settings.
      struct Video {
        #[trailing_array]
        entries: VideoEntry,
      }

      #[derive(Debug)]
      struct VideoEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x53c0))]
          AlphaMode as AlphaMode,
          Colour,
          #[override_tag(Id::new(0x54ba))]
          Uint as DisplayHeight,
          #[override_tag(Id::new(0x54b2))]
          DisplayUnit as DisplayUnit,
          #[override_tag(Id::new(0x54b0))]
          Uint as DisplayWidth,
          #[override_tag(Id::new(0x9a))]
          FlagInterlaced as FlagInterlaced,
          #[override_tag(Id::new(0x54aa))]
          Uint as PixelCropBottom,
          #[override_tag(Id::new(0x54cc))]
          Uint as PixelCropLeft,
          #[override_tag(Id::new(0x54dd))]
          Uint as PixelCropRight,
          #[override_tag(Id::new(0x54bb))]
          Uint as PixelCropTop,
          #[override_tag(Id::new(0xba))]
          Uint as PixelHeight,
          #[override_tag(Id::new(0xb0))]
          Uint as PixelWidth,
          Projection,
          #[override_tag(Id::new(0x53b8))]
          StereoMode as StereoMode,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum AlphaMode {
        // The `BlockAdditional` element with `BlockAddID` of "1" does not exist or **SHOULD NOT** be considered as containing such data.
        None = 0,
        // The `BlockAdditional` element with `BlockAddID` of "1" contains alpha channel data.
        Present = 1,
      }
    }

    impl ::core::default::Default for AlphaMode {
        fn default() -> Self {
            Self::None
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x55b0))]
      // Settings describing the color format.
      struct Colour {
        #[trailing_array]
        entries: ColourEntry,
      }

      #[derive(Debug)]
      struct ColourEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x55b2))]
          Uint as BitsPerChannel,
          #[override_tag(Id::new(0x55b5))]
          Uint as CbSubsamplingHorz,
          #[override_tag(Id::new(0x55b6))]
          Uint as CbSubsamplingVert,
          #[override_tag(Id::new(0x55b7))]
          ChromaSitingHorz as ChromaSitingHorz,
          #[override_tag(Id::new(0x55b8))]
          ChromaSitingVert as ChromaSitingVert,
          #[override_tag(Id::new(0x55b3))]
          Uint as ChromaSubsamplingHorz,
          #[override_tag(Id::new(0x55b4))]
          Uint as ChromaSubsamplingVert,
          MasteringMetadata,
          #[override_tag(Id::new(0x55b1))]
          MatrixCoefficients as MatrixCoefficients,
          #[override_tag(Id::new(0x55bc))]
          Uint as MaxCLL,
          #[override_tag(Id::new(0x55bd))]
          Uint as MaxFALL,
          #[override_tag(Id::new(0x55bb))]
          Primaries as Primaries,
          #[override_tag(Id::new(0x55b9))]
          Range as Range,
          #[override_tag(Id::new(0x55ba))]
          TransferCharacteristics as TransferCharacteristics,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum ChromaSitingHorz {
        Unspecified = 0,
        LeftCollocated = 1,
        Half = 2,
      }
    }

    impl ::core::default::Default for ChromaSitingHorz {
        fn default() -> Self {
            Self::Unspecified
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum ChromaSitingVert {
        Unspecified = 0,
        TopCollocated = 1,
        Half = 2,
      }
    }

    impl ::core::default::Default for ChromaSitingVert {
        fn default() -> Self {
            Self::Unspecified
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x55d0))]
      // SMPTE 2086 mastering data.
      struct MasteringMetadata {
        #[trailing_array]
        entries: MasteringMetadataEntry,
      }

      #[derive(Debug)]
      struct MasteringMetadataEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x55d9))]
          Float as LuminanceMax,
          #[override_tag(Id::new(0x55da))]
          Float as LuminanceMin,
          #[override_tag(Id::new(0x55d5))]
          Float as PrimaryBChromaticityX,
          #[override_tag(Id::new(0x55d6))]
          Float as PrimaryBChromaticityY,
          #[override_tag(Id::new(0x55d3))]
          Float as PrimaryGChromaticityX,
          #[override_tag(Id::new(0x55d4))]
          Float as PrimaryGChromaticityY,
          #[override_tag(Id::new(0x55d1))]
          Float as PrimaryRChromaticityX,
          #[override_tag(Id::new(0x55d2))]
          Float as PrimaryRChromaticityY,
          #[override_tag(Id::new(0x55d7))]
          Float as WhitePointChromaticityX,
          #[override_tag(Id::new(0x55d8))]
          Float as WhitePointChromaticityY,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum MatrixCoefficients {
        Identity = 0,
        ItuRBt709 = 1,
        Unspecified = 2,
        Reserved = 3,
        UsFcc73682 = 4,
        ItuRBt470bg = 5,
        Smpte170m = 6,
        Smpte240m = 7,
        YCoCg = 8,
        Bt2020NonConstantLuminance = 9,
        Bt2020ConstantLuminance = 10,
        SmpteSt2085 = 11,
        ChromaDerivedNonConstantLuminance = 12,
        ChromaDerivedConstantLuminance = 13,
        ItuRBt21000 = 14,
      }
    }

    impl ::core::default::Default for MatrixCoefficients {
        fn default() -> Self {
            Self::Unspecified
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum Primaries {
        Reserved = 0,
        ItuRBt709 = 1,
        Unspecified = 2,
        Reserved2 = 3,
        ItuRBt470m = 4,
        ItuRBt470bgBt601625 = 5,
        ItuRBt601525Smpte170m = 6,
        Smpte240m = 7,
        Film = 8,
        ItuRBt2020 = 9,
        SmpteSt4281 = 10,
        SmpteRp4322 = 11,
        SmpteEg4322 = 12,
        EbuTech3213EJedecP22Phosphors = 22,
      }
    }

    impl ::core::default::Default for Primaries {
        fn default() -> Self {
            Self::Unspecified
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum Range {
        Unspecified = 0,
        BroadcastRange = 1,
        FullRangeNoClipping = 2,
        DefinedByMatrixCoefficientsTransferCharacteristics = 3,
      }
    }

    impl ::core::default::Default for Range {
        fn default() -> Self {
            Self::Unspecified
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum TransferCharacteristics {
        Reserved = 0,
        ItuRBt709 = 1,
        Unspecified = 2,
        Reserved2 = 3,
        Gamma22CurveBt470m = 4,
        Gamma28CurveBt470bg = 5,
        Smpte170m = 6,
        Smpte240m = 7,
        Linear = 8,
        Log = 9,
        LogSqrt = 10,
        Iec6196624 = 11,
        ItuRBt1361ExtendedColourGamut = 12,
        Iec6196621 = 13,
        ItuRBt202010Bit = 14,
        ItuRBt202012Bit = 15,
        ItuRBt2100PerceptualQuantization = 16,
        SmpteSt4281 = 17,
        AribStdB67Hlg = 18,
      }
    }

    impl ::core::default::Default for TransferCharacteristics {
        fn default() -> Self {
            Self::Unspecified
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum DisplayUnit {
        Pixels = 0,
        Centimeters = 1,
        Inches = 2,
        DisplayAspectRatio = 3,
        UnknownDisplayUnit = 4,
      }
    }

    impl ::core::default::Default for DisplayUnit {
        fn default() -> Self {
            Self::Pixels
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum FlagInterlaced {
        // Unknown status.
        // note: This value **SHOULD** be avoided.
        Undetermined = 0,
        // Interlaced frames.
        Interlaced = 1,
        // No interlacing.
        Progressive = 2,
      }
    }

    impl ::core::default::Default for FlagInterlaced {
        fn default() -> Self {
            Self::Undetermined
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x7670))]
      // Describes the video projection details. Used to render spherical or VR videos or to flip videos horizontally or vertically.
      struct Projection {
        #[trailing_array]
        entries: ProjectionEntry,
      }

      #[derive(Debug)]
      struct ProjectionEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x7674))]
          Float as ProjectionPosePitch,
          #[override_tag(Id::new(0x7675))]
          Float as ProjectionPoseRoll,
          #[override_tag(Id::new(0x7673))]
          Float as ProjectionPoseYaw,
          #[override_tag(Id::new(0x7672))]
          ByteData as ProjectionPrivate,
          #[override_tag(Id::new(0x7671))]
          ProjectionType as ProjectionType,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum ProjectionType {
        Rectangular = 0,
        Equirectangular = 1,
        Cubemap = 2,
        Mesh = 3,
      }
    }

    impl ::core::default::Default for ProjectionType {
        fn default() -> Self {
            Self::Rectangular
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum StereoMode {
        Mono = 0,
        SideBySideLeftEyeFirst = 1,
        TopBottomRightEyeIsFirst = 2,
        TopBottomLeftEyeIsFirst = 3,
        CheckboardRightEyeIsFirst = 4,
        CheckboardLeftEyeIsFirst = 5,
        RowInterleavedRightEyeIsFirst = 6,
        RowInterleavedLeftEyeIsFirst = 7,
        ColumnInterleavedRightEyeIsFirst = 8,
        ColumnInterleavedLeftEyeIsFirst = 9,
        AnaglyphCyanRed = 10,
        SideBySideRightEyeFirst = 11,
        AnaglyphGreenMagenta = 12,
        BothEyesLacedInOneBlockLeftEyeIsFirst = 13,
        BothEyesLacedInOneBlockRightEyeIsFirst = 14,
      }
    }

    impl ::core::default::Default for StereoMode {
        fn default() -> Self {
            Self::Mono
        }
    }
}
pub use generated::*;

#[cfg(all(test, any(feature = "async_parsing", feature = "sync_parsing")))]
const TEST_FILE: &str = "../Big_Buck_Bunny_720_10s_1MB.webm";

#[cfg(feature = "sync_parsing")]
#[test]
fn webm() {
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

    let file = WebmFile::parse(&mut r, &opts).unwrap();
    println!("file: {file:?}");
    {
        let mut header_iter = file.header.header.entries(&mut r, &opts).unwrap();
        while let Some(header) = header_iter.next() {
            let header = header.unwrap();
            println!("{header:?}");
        }
    }

    let mut root_iter = file.root.elements(&mut r, &opts).unwrap();

    while let Some(root) = root_iter.next() {
        let root = root.unwrap();
        match root.entry {
            root_entry::Entry::Segment(segment) => {
                println!("segment: {segment:x?}");
                let r = root_iter.reader();
                let mut segment_iter = segment.entries(r, &opts).unwrap();

                while let Some(segment) = segment_iter.next() {
                    let r = segment_iter.reader();
                    let segment = segment.unwrap();
                    println!("segment entry: {segment:x?}");
                    match segment.entry {
                        segment_entry::Entry::Chapters(chapters) => {
                            let mut chapters_iter = chapters.entries(r, &opts).unwrap();
                            while let Some(chapter) = chapters_iter.next() {
                                let chapter = chapter.unwrap();
                                let r = chapters_iter.reader();
                                match chapter.entry {
                                    chapters_entry::Entry::EditionEntry(edition) => {
                                        let mut edition_entry_iter =
                                            edition.entries(r, &opts).unwrap();
                                        while let Some(edition_entry) = edition_entry_iter.next() {
                                            let edition_entry = edition_entry.unwrap();
                                            let r = edition_entry_iter.reader();
                                            match edition_entry.entry {
                                                edition_entry_entry::Entry::ChapterAtom(
                                                    chapter,
                                                ) => {
                                                    let mut chapter_iter =
                                                        chapter.entries(r, &opts).unwrap();
                                                    while let Some(chapter) = chapter_iter.next() {
                                                        let chapter = chapter.unwrap();
                                                        let r = chapter_iter.reader();
                                                        match chapter.entry {
                                                            chapter_atom_entry::Entry::ChapterDisplay(display) => {
                                                                let mut display_iter = display.entries(r, &opts).unwrap();
                                                                while let Some(display) = display_iter.next() {
                                                                    let display = display.unwrap();
                                                                    println!("chapter display: {display:?}")
                                                                }
                                                            }
                                                            o => println!("chapter atom: {o:?}"),
                                                        }
                                                    }
                                                }
                                                o => println!("edition entry: {o:?}"),
                                            }
                                        }
                                    }
                                    chapters_entry::Entry::Crc(crc) => println!("crc: {crc:?}"),
                                    o => println!("chapters: {o:?}"),
                                }
                            }
                        }
                        segment_entry::Entry::Cluster(clusters) => {
                            let mut cluster_iter = clusters.entries(r, &opts).unwrap();
                            while let Some(cluster) = cluster_iter.next() {
                                let r = cluster_iter.reader();
                                let cluster = cluster.unwrap();
                                match cluster.entry {
                                    cluster_entry::Entry::BlockGroup(group) => {
                                        let mut block_iter = group.entries(r, &opts).unwrap();
                                        while let Some(block_group) = block_iter.next() {
                                            let r = block_iter.reader();
                                            let block_group = block_group.unwrap();
                                            match block_group.entry {
                                                block_group_entry::Entry::BlockAdditions(
                                                    additions,
                                                ) => {
                                                    let mut additions_iter =
                                                        additions.entries(r, &opts).unwrap();
                                                    while let Some(addition) = additions_iter.next()
                                                    {
                                                        let r = additions_iter.reader();
                                                        let addition = addition.unwrap();
                                                        match addition.entry {
                                                        block_additions_entry::Entry::BlockMore(more) => {
                                                            let mut more_iter = more.entries(r, &opts).unwrap();
                                                            while let Some(block_more) = more_iter.next() {
                                                                let block_more = block_more.unwrap();
                                                                println!("block more: {block_more:?}");
                                                            }
                                                        }
                                                        o => println!("block addition: {o:?}"),
                                                    }
                                                    }
                                                }
                                                o => println!("block group: {o:?}"),
                                            }
                                        }
                                    }
                                    o => println!("cluster: {o:?}"),
                                }
                            }
                        }
                        segment_entry::Entry::Cues(cues) => {
                            let mut cue_iter = cues.entries(r, &opts).unwrap();
                            while let Some(cue) = cue_iter.next() {
                                let r = cue_iter.reader();
                                let cue = cue.unwrap();
                                match cue.entry {
                                    cues_entry::Entry::CuePoint(point) => {
                                        let mut point_iter = point.entries(r, &opts).unwrap();
                                        while let Some(point) = point_iter.next() {
                                            let r = point_iter.reader();
                                            let point = point.unwrap();
                                            match point.entry {
                                                cue_point_entry::Entry::CueTrackPositions(
                                                    cue_pos,
                                                ) => {
                                                    let mut positions_iter =
                                                        cue_pos.entries(r, &opts).unwrap();
                                                    while let Some(pos) = positions_iter.next() {
                                                        let pos = pos.unwrap();
                                                        println!("cue track position: {pos:?}")
                                                    }
                                                }
                                                o => println!("cue point: {o:?}"),
                                            }
                                        }
                                    }
                                    o => println!("cue: {o:?}"),
                                }
                            }
                        }
                        segment_entry::Entry::Info(info) => {
                            let mut info_iter = info.entries(r, &opts).unwrap();
                            while let Some(info) = info_iter.next() {
                                let info = info.unwrap();
                                println!("info: {info:?}");
                            }
                        }
                        segment_entry::Entry::SeekHead(seek) => {
                            println!("seek head: {seek:?}");
                            let mut seek_iter = seek.entries(r, &opts).unwrap();
                            while let Some(seek) = seek_iter.next() {
                                let seek = seek.unwrap();
                                let r = seek_iter.reader();
                                println!("seek head entry: {seek:?}");
                                match seek.entry {
                                    seek_head_entry::Entry::Seek(seek) => {
                                        let mut seek_iter = seek.entries(r, &opts).unwrap();
                                        while let Some(seek) = seek_iter.next() {
                                            let seek = seek.unwrap();
                                            println!("seek: {seek:?}");
                                        }
                                    }
                                    seek_head_entry::Entry::Crc(crc) => println!("crc: {crc:?}"),
                                    _ => (),
                                }
                            }
                        }
                        segment_entry::Entry::Tags(tags) => {
                            let mut tag_iter = tags.entries(r, &opts).unwrap();
                            while let Some(tag) = tag_iter.next() {
                                println!("tag: {tag:?}");
                            }
                        }
                        segment_entry::Entry::Tracks(tracks) => {
                            let mut track_iter = tracks.entries(r, &opts).unwrap();
                            while let Some(track) = track_iter.next() {
                                let r = track_iter.reader();
                                let track = track.unwrap();
                                match track.entry {
                                    tracks_entry::Entry::TrackEntry(track) => {
                                        let mut info_iter = track.entries(r, &opts).unwrap();
                                        while let Some(track_info) = info_iter.next() {
                                            let r = info_iter.reader();
                                            let track_info = track_info.unwrap();
                                            match track_info.entry {
                                                track_entry_entry::Entry::Audio(audio) => {
                                                    let mut audio_iter =
                                                        audio.entries(r, &opts).unwrap();
                                                    while let Some(audio_info) = audio_iter.next() {
                                                        let audio_info = audio_info.unwrap();
                                                        println!(
                                                            "audio track info: {audio_info:?}"
                                                        );
                                                    }
                                                }
                                                track_entry_entry::Entry::ContentEncodings(
                                                    encoding,
                                                ) => {
                                                    let mut encoding_iter =
                                                        encoding.entries(r, &opts).unwrap();
                                                    while let Some(encoding) = encoding_iter.next()
                                                    {
                                                        let r = encoding_iter.reader();
                                                        let encoding = encoding.unwrap();
                                                        match encoding.entry {
                                                          content_encodings_entry::Entry::ContentEncoding(encoding) => {
                                                              let mut encoding_iter = encoding.entries(r, &opts).unwrap();
                                                              while let Some(encoding) = encoding_iter.next() {
                                                                  let r = encoding_iter.reader();
                                                                  let encoding = encoding.unwrap();
                                                                  match encoding.entry {
                                                                      content_encoding_entry::Entry::ContentEncryption(encryption) => {
                                                                          let mut encryption_iter = encryption.entries(r, &opts).unwrap();
                                                                          while let Some(enc) = encryption_iter.next() {
                                                                              let r = encryption_iter.reader();
                                                                              let enc = enc.unwrap();
                                                                              match enc.entry {
                                                                                  content_encryption_entry::Entry::ContentEncAESSettings(aes) => {
                                                                                      let mut aes_iter = aes.entries(r, &opts).unwrap();
                                                                                      while let Some(aes) = aes_iter.next() {
                                                                                          println!("track content encoding encryption aes setting: {aes:?}");
                                                                                      }
                                                                                  }
                                                                                  o => println!("content encoding encryption: {o:?}"),
                                                                              }
                                                                          }
                                                                      }
                                                                      o => println!("content encoding: {o:?}"),
                                                                  }
                                                              }
                                                          }
                                                          o => println!("track encoding: {o:?}"),
                                                      }
                                                    }
                                                }
                                                track_entry_entry::Entry::Video(video) => {
                                                    let mut video_iter =
                                                        video.entries(r, &opts).unwrap();
                                                    while let Some(video) = video_iter.next() {
                                                        let r = video_iter.reader();
                                                        let video = video.unwrap();
                                                        match video.entry {
                                                            video_entry::Entry::Colour(color) => {
                                                                let mut color_iter = color
                                                                    .entries(r, &opts)
                                                                    .unwrap();
                                                                while let Some(color) =
                                                                    color_iter.next()
                                                                {
                                                                    let r = color_iter.reader();
                                                                    let color = color.unwrap();
                                                                    match color.entry {
                                                                      colour_entry::Entry::MasteringMetadata(mastering) => {
                                                                          let mut mastering_iter = mastering.entries(r, &opts).unwrap();
                                                                          while let Some(mastering) = mastering_iter.next() {
                                                                              let mastering = mastering.unwrap();
                                                                              println!("video track mastering metadata: {mastering:?}");
                                                                          }
                                                                      }
                                                                      o => println!("video track color info: {o:?}"),
                                                                  }
                                                                }
                                                            }
                                                            video_entry::Entry::Projection(
                                                                proj,
                                                            ) => {
                                                                let mut proj_iter =
                                                                    proj.entries(r, &opts).unwrap();
                                                                while let Some(proj) =
                                                                    proj_iter.next()
                                                                {
                                                                    let proj = proj.unwrap();
                                                                    println!(
                                                                        "video track projection info: {proj:?}"
                                                                    );
                                                                }
                                                            }
                                                            o => {
                                                                println!("video track info: {o:?}")
                                                            }
                                                        }
                                                    }
                                                }
                                                o => println!("track info: {o:?}"),
                                            }
                                        }
                                    }
                                    o => println!("track: {o:?}"),
                                }
                            }
                        }
                        segment_entry::Entry::Crc(crc) => println!("crc: {crc:?}"),
                        segment_entry::Entry::Void(..) => (),
                        u => println!("unknown segment: {u:?}"),
                    }
                }
            }
            root_entry::Entry::EbmlHeader(..) | root_entry::Entry::Void(..) => (),
            u => println!("unknown entry: {u:?}"),
        }
    }

    panic!();
}

#[cfg(feature = "async_parsing")]
#[tokio::test]
async fn webm_async() {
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
    use tokio_stream::StreamExt;

    let file = WebmFile::parse_async(&mut r, &opts).await.unwrap();
    println!("file: {file:?}");
    {
        let mut header_iter = file.header.header.entries_async(&mut r, &opts).unwrap();
        while let Some(header) = header_iter.next().await {
            let header = header.unwrap();
            println!("{header:?}");
        }
    }

    let mut root_iter = file.root.elements_async(&mut r, &opts).unwrap();

    while let Some(root) = root_iter.next().await {
        let root = root.unwrap();
        match root.entry {
            root_entry::Entry::Segment(segment) => {
                println!("segment: {segment:x?}");
                let r = root_iter.reader();
                let mut segment_iter = segment.entries_async(r, &opts).unwrap();

                while let Some(segment) = segment_iter.next().await {
                    let r = segment_iter.reader();
                    let segment = segment.unwrap();
                    println!("segment entry: {segment:x?}");
                    match segment.entry {
                        segment_entry::Entry::Chapters(chapters) => {
                            let mut chapters_iter = chapters.entries_async(r, &opts).unwrap();
                            while let Some(chapter) = chapters_iter.next().await {
                                let chapter = chapter.unwrap();
                                let r = chapters_iter.reader();
                                match chapter.entry {
                                    chapters_entry::Entry::EditionEntry(edition) => {
                                        let mut edition_entry_iter =
                                            edition.entries_async(r, &opts).unwrap();
                                        while let Some(edition_entry) =
                                            edition_entry_iter.next().await
                                        {
                                            let edition_entry = edition_entry.unwrap();
                                            let r = edition_entry_iter.reader();
                                            match edition_entry.entry {
                                                edition_entry_entry::Entry::ChapterAtom(
                                                    chapter,
                                                ) => {
                                                    let mut chapter_iter =
                                                        chapter.entries_async(r, &opts).unwrap();
                                                    while let Some(chapter) =
                                                        chapter_iter.next().await
                                                    {
                                                        let chapter = chapter.unwrap();
                                                        let r = chapter_iter.reader();
                                                        match chapter.entry {
                                                            chapter_atom_entry::Entry::ChapterDisplay(display) => {
                                                                let mut display_iter = display.entries_async(r, &opts).unwrap();
                                                                while let Some(display) = display_iter.next().await {
                                                                    let display = display.unwrap();
                                                                    println!("chapter display: {display:?}")
                                                                }
                                                            }
                                                            o => println!("chapter atom: {o:?}"),
                                                        }
                                                    }
                                                }
                                                o => println!("edition entry: {o:?}"),
                                            }
                                        }
                                    }
                                    chapters_entry::Entry::Crc(crc) => println!("crc: {crc:?}"),
                                    o => println!("chapters: {o:?}"),
                                }
                            }
                        }
                        segment_entry::Entry::Cluster(clusters) => {
                            let mut cluster_iter = clusters.entries_async(r, &opts).unwrap();
                            while let Some(cluster) = cluster_iter.next().await {
                                let r = cluster_iter.reader();
                                let cluster = cluster.unwrap();
                                match cluster.entry {
                                    cluster_entry::Entry::BlockGroup(group) => {
                                        let mut block_iter = group.entries_async(r, &opts).unwrap();
                                        while let Some(block_group) = block_iter.next().await {
                                            let r = block_iter.reader();
                                            let block_group = block_group.unwrap();
                                            match block_group.entry {
                                                block_group_entry::Entry::BlockAdditions(
                                                    additions,
                                                ) => {
                                                    let mut additions_iter =
                                                        additions.entries_async(r, &opts).unwrap();
                                                    while let Some(addition) =
                                                        additions_iter.next().await
                                                    {
                                                        let r = additions_iter.reader();
                                                        let addition = addition.unwrap();
                                                        match addition.entry {
                                                        block_additions_entry::Entry::BlockMore(more) => {
                                                            let mut more_iter = more.entries_async(r, &opts).unwrap();
                                                            while let Some(block_more) = more_iter.next().await {
                                                                let block_more = block_more.unwrap();
                                                                println!("block more: {block_more:?}");
                                                            }
                                                        }
                                                        o => println!("block addition: {o:?}"),
                                                    }
                                                    }
                                                }
                                                o => println!("block group: {o:?}"),
                                            }
                                        }
                                    }
                                    o => println!("cluster: {o:?}"),
                                }
                            }
                        }
                        segment_entry::Entry::Cues(cues) => {
                            let mut cue_iter = cues.entries_async(r, &opts).unwrap();
                            while let Some(cue) = cue_iter.next().await {
                                let r = cue_iter.reader();
                                let cue = cue.unwrap();
                                match cue.entry {
                                    cues_entry::Entry::CuePoint(point) => {
                                        let mut point_iter = point.entries_async(r, &opts).unwrap();
                                        while let Some(point) = point_iter.next().await {
                                            let r = point_iter.reader();
                                            let point = point.unwrap();
                                            match point.entry {
                                                cue_point_entry::Entry::CueTrackPositions(
                                                    cue_pos,
                                                ) => {
                                                    let mut positions_iter =
                                                        cue_pos.entries_async(r, &opts).unwrap();
                                                    while let Some(pos) =
                                                        positions_iter.next().await
                                                    {
                                                        let pos = pos.unwrap();
                                                        println!("cue track position: {pos:?}")
                                                    }
                                                }
                                                o => println!("cue point: {o:?}"),
                                            }
                                        }
                                    }
                                    o => println!("cue: {o:?}"),
                                }
                            }
                        }
                        segment_entry::Entry::Info(info) => {
                            let mut info_iter = info.entries_async(r, &opts).unwrap();
                            while let Some(info) = info_iter.next().await {
                                let info = info.unwrap();
                                println!("info: {info:?}");
                            }
                        }
                        segment_entry::Entry::SeekHead(seek) => {
                            println!("seek head: {seek:?}");
                            let mut seek_iter = seek.entries_async(r, &opts).unwrap();
                            while let Some(seek) = seek_iter.next().await {
                                let seek = seek.unwrap();
                                let r = seek_iter.reader();
                                println!("seek head entry: {seek:?}");
                                match seek.entry {
                                    seek_head_entry::Entry::Seek(seek) => {
                                        let mut seek_iter = seek.entries_async(r, &opts).unwrap();
                                        while let Some(seek) = seek_iter.next().await {
                                            let seek = seek.unwrap();
                                            println!("seek: {seek:?}");
                                        }
                                    }
                                    seek_head_entry::Entry::Crc(crc) => println!("crc: {crc:?}"),
                                    _ => (),
                                }
                            }
                        }
                        segment_entry::Entry::Tags(tags) => {
                            let mut tag_iter = tags.entries_async(r, &opts).unwrap();
                            while let Some(tag) = tag_iter.next().await {
                                println!("tag: {tag:?}");
                            }
                        }
                        segment_entry::Entry::Tracks(tracks) => {
                            let mut track_iter = tracks.entries_async(r, &opts).unwrap();
                            while let Some(track) = track_iter.next().await {
                                let r = track_iter.reader();
                                let track = track.unwrap();
                                match track.entry {
                                    tracks_entry::Entry::TrackEntry(track) => {
                                        let mut info_iter = track.entries_async(r, &opts).unwrap();
                                        while let Some(track_info) = info_iter.next().await {
                                            let r = info_iter.reader();
                                            let track_info = track_info.unwrap();
                                            match track_info.entry {
                                                track_entry_entry::Entry::Audio(audio) => {
                                                    let mut audio_iter =
                                                        audio.entries_async(r, &opts).unwrap();
                                                    while let Some(audio_info) =
                                                        audio_iter.next().await
                                                    {
                                                        let audio_info = audio_info.unwrap();
                                                        println!(
                                                            "audio track info: {audio_info:?}"
                                                        );
                                                    }
                                                }
                                                track_entry_entry::Entry::ContentEncodings(
                                                    encoding,
                                                ) => {
                                                    let mut encoding_iter =
                                                        encoding.entries_async(r, &opts).unwrap();
                                                    while let Some(encoding) =
                                                        encoding_iter.next().await
                                                    {
                                                        let r = encoding_iter.reader();
                                                        let encoding = encoding.unwrap();
                                                        match encoding.entry {
                                                          content_encodings_entry::Entry::ContentEncoding(encoding) => {
                                                              let mut encoding_iter = encoding.entries_async(r, &opts).unwrap();
                                                              while let Some(encoding) = encoding_iter.next().await {
                                                                  let r = encoding_iter.reader();
                                                                  let encoding = encoding.unwrap();
                                                                  match encoding.entry {
                                                                      content_encoding_entry::Entry::ContentEncryption(encryption) => {
                                                                          let mut encryption_iter = encryption.entries_async(r, &opts).unwrap();
                                                                          while let Some(enc) = encryption_iter.next().await {
                                                                              let r = encryption_iter.reader();
                                                                              let enc = enc.unwrap();
                                                                              match enc.entry {
                                                                                  content_encryption_entry::Entry::ContentEncAESSettings(aes) => {
                                                                                      let mut aes_iter = aes.entries_async(r, &opts).unwrap();
                                                                                      while let Some(aes) = aes_iter.next().await {
                                                                                          println!("track content encoding encryption aes setting: {aes:?}");
                                                                                      }
                                                                                  }
                                                                                  o => println!("content encoding encryption: {o:?}"),
                                                                              }
                                                                          }
                                                                      }
                                                                      o => println!("content encoding: {o:?}"),
                                                                  }
                                                              }
                                                          }
                                                          o => println!("track encoding: {o:?}"),
                                                      }
                                                    }
                                                }
                                                track_entry_entry::Entry::Video(video) => {
                                                    let mut video_iter =
                                                        video.entries_async(r, &opts).unwrap();
                                                    while let Some(video) = video_iter.next().await
                                                    {
                                                        let r = video_iter.reader();
                                                        let video = video.unwrap();
                                                        match video.entry {
                                                            video_entry::Entry::Colour(color) => {
                                                                let mut color_iter = color
                                                                    .entries_async(r, &opts)
                                                                    .unwrap();
                                                                while let Some(color) =
                                                                    color_iter.next().await
                                                                {
                                                                    let r = color_iter.reader();
                                                                    let color = color.unwrap();
                                                                    match color.entry {
                                                                      colour_entry::Entry::MasteringMetadata(mastering) => {
                                                                          let mut mastering_iter = mastering.entries_async(r, &opts).unwrap();
                                                                          while let Some(mastering) = mastering_iter.next().await {
                                                                              let mastering = mastering.unwrap();
                                                                              println!("video track mastering metadata: {mastering:?}");
                                                                          }
                                                                      }
                                                                      o => println!("video track color info: {o:?}"),
                                                                  }
                                                                }
                                                            }
                                                            video_entry::Entry::Projection(
                                                                proj,
                                                            ) => {
                                                                let mut proj_iter = proj
                                                                    .entries_async(r, &opts)
                                                                    .unwrap();
                                                                while let Some(proj) =
                                                                    proj_iter.next().await
                                                                {
                                                                    let proj = proj.unwrap();
                                                                    println!(
                                                                        "video track projection info: {proj:?}"
                                                                    );
                                                                }
                                                            }
                                                            o => {
                                                                println!("video track info: {o:?}")
                                                            }
                                                        }
                                                    }
                                                }
                                                o => println!("track info: {o:?}"),
                                            }
                                        }
                                    }
                                    o => println!("track: {o:?}"),
                                }
                            }
                        }
                        segment_entry::Entry::Crc(crc) => println!("crc: {crc:?}"),
                        segment_entry::Entry::Void(..) => (),
                        u => println!("unknown segment: {u:?}"),
                    }
                }
            }
            root_entry::Entry::EbmlHeader(..) | root_entry::Entry::Void(..) => (),
            u => println!("unknown entry: {u:?}"),
        }
    }

    panic!();
}
