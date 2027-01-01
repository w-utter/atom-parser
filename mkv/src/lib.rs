mod ebml;
pub mod webm;
pub use ebml::{
    ByteData, Crc, Date, EbmlFile, EbmlHeader, EbmlId, Float, Id, Int, StringData, Uint, Vint,
    VintWithUnknown, Void,
};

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

pub type MkvFile<O> = EbmlFile<RootElement, O>;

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
          Attachments,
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
      #[tag(Id, Id::new(0x1941a469))]
      // Contains attached files.
      struct Attachments {
        #[trailing_array]
        entries: AttachmentsEntry,
      }

      #[derive(Debug)]
      struct AttachmentsEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          AttachedFile,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x61a7))]
      // An attached file.
      struct AttachedFile {
        #[trailing_array]
        entries: AttachedFileEntry,
      }

      #[derive(Debug)]
      struct AttachedFileEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x465c))]
          ByteData as FileData,
          #[override_tag(Id::new(0x467e))]
          StringData as FileDescription,
          #[override_tag(Id::new(0x4660))]
          StringData as FileMediaType,
          #[override_tag(Id::new(0x466e))]
          StringData as FileName,
          #[override_tag(Id::new(0x4675))]
          ByteData as FileReferral,
          #[override_tag(Id::new(0x46ae))]
          Uint as FileUID,
          #[override_tag(Id::new(0x4662))]
          Uint as FileUsedEndTime,
          #[override_tag(Id::new(0x4661))]
          Uint as FileUsedStartTime,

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
          EditionDisplay,
          #[override_tag(Id::new(0x45db))]
          Uint as EditionFlagDefault,
          #[override_tag(Id::new(0x45bd))]
          Uint as EditionFlagHidden,
          #[override_tag(Id::new(0x45dd))]
          Uint as EditionFlagOrdered,
          #[override_tag(Id::new(0x45bc))]
          Uint as EditionUID,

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
          ChapProcess,
          ChapterDisplay,
          #[override_tag(Id::new(0x4598))]
          Uint as ChapterFlagEnabled,
          #[override_tag(Id::new(0x98))]
          Uint as ChapterFlagHidden,
          #[override_tag(Id::new(0x63c3))]
          Uint as ChapterPhysicalEquiv,
          #[override_tag(Id::new(0x6ebc))]
          Uint as ChapterSegmentEditionUID,
          #[override_tag(Id::new(0x6e67))]
          atom_parser::Bytes<16> as ChapterSegmentUUID,
          #[override_tag(Id::new(0x4588))]
          ChapterSkipType as ChapterSkipType,
          #[override_tag(Id::new(0x5654))]
          StringData as ChapterStringUID,
          #[override_tag(Id::new(0x92))]
          Uint as ChapterTimeEnd,
          #[override_tag(Id::new(0x91))]
          Uint as ChapterTimeStart,
          ChapterTrack,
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
      #[tag(Id, Id::new(0x6944))]
      // Contains all the commands associated with the Atom.
      struct ChapProcess {
        #[trailing_array]
        entries: ChapProcessEntry,
      }

      #[derive(Debug)]
      struct ChapProcessEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x6955))]
          ChapProcessCodecID as ChapProcessCodecID,
          ChapProcessCommand,
          #[override_tag(Id::new(0x450d))]
          ByteData as ChapProcessPrivate,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum ChapProcessCodecID {
        // Chapter commands using the Matroska Script codec.
        MatroskaScript = 0,
        // Chapter commands using the DVD-like codec.
        DvdMenu = 1,
      }
    }

    impl ::core::default::Default for ChapProcessCodecID {
        fn default() -> Self {
            Self::MatroskaScript
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x6911))]
      // Contains all the commands associated with the Atom.
      struct ChapProcessCommand {
        #[trailing_array]
        entries: ChapProcessCommandEntry,
      }

      #[derive(Debug)]
      struct ChapProcessCommandEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x6933))]
          ByteData as ChapProcessData,
          #[override_tag(Id::new(0x6922))]
          ChapProcessTime as ChapProcessTime,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum ChapProcessTime {
        DuringTheWholeChapter = 0,
        BeforeStartingPlayback = 1,
        AfterPlaybackOfTheChapter = 2,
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
          #[override_tag(Id::new(0x437d))]
          StringData as ChapLanguageBCP47,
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
      #[tag(Id, Id::new(0x8f))]
      // List of tracks on which the chapter applies. If this element is not present, all tracks apply.
      struct ChapterTrack {
        #[trailing_array]
        entries: ChapterTrackEntry,
      }

      #[derive(Debug)]
      struct ChapterTrackEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x89))]
          Uint as ChapterTrackUID,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x4520))]
      // Contains a possible string to use for the edition display for the given languages.
      struct EditionDisplay {
        #[trailing_array]
        entries: EditionDisplayEntry,
      }

      #[derive(Debug)]
      struct EditionDisplayEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x45e4))]
          StringData as EditionLanguageBCP47,
          #[override_tag(Id::new(0x4521))]
          StringData as EditionString,

          Crc,
          Void,
        }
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
          #[override_tag(Id::new(0xaf))]
          ByteData as EncryptedBlock,
          #[override_tag(Id::new(0xa7))]
          Uint as Position,
          #[override_tag(Id::new(0xab))]
          Uint as PrevSize,
          SilentTracks,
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
          #[override_tag(Id::new(0xa2))]
          ByteData as BlockVirtual,
          #[override_tag(Id::new(0xa4))]
          ByteData as CodecState,
          #[override_tag(Id::new(0x75a2))]
          Int as DiscardPadding,
          #[override_tag(Id::new(0xfb))]
          Int as ReferenceBlock,
          ReferenceFrame,
          #[override_tag(Id::new(0xfa))]
          Uint as ReferencePriority,
          #[override_tag(Id::new(0xfd))]
          Int as ReferenceVirtual,
          Slices,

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
      #[tag(Id, Id::new(0xc8))]
      // Contains information about the last reference frame. See [@?DivXTrickTrack].
      struct ReferenceFrame {
        #[trailing_array]
        entries: ReferenceFrameEntry,
      }

      #[derive(Debug)]
      struct ReferenceFrameEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0xc9))]
          Uint as ReferenceOffset,
          #[override_tag(Id::new(0xca))]
          Uint as ReferenceTimestamp,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x8e))]
      // Contains slices description.
      struct Slices {
        #[trailing_array]
        entries: SlicesEntry,
      }

      #[derive(Debug)]
      struct SlicesEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          TimeSlice,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0xe8))]
      // Contains extra time information about the data contained in the `Block`.
      // Being able to interpret this element is not required for playback.
      struct TimeSlice {
        #[trailing_array]
        entries: TimeSliceEntry,
      }

      #[derive(Debug)]
      struct TimeSliceEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0xcb))]
          Uint as BlockAdditionID,
          #[override_tag(Id::new(0xce))]
          Uint as Delay,
          #[override_tag(Id::new(0xcd))]
          Uint as FrameNumber,
          #[override_tag(Id::new(0xcc))]
          Uint as LaceNumber,
          #[override_tag(Id::new(0xcf))]
          Uint as SliceDuration,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x5854))]
      // The list of tracks that are not used in that part of the stream.
      // It is useful when using overlay tracks for seeking or deciding what track to use.
      struct SilentTracks {
        #[trailing_array]
        entries: SilentTracksEntry,
      }

      #[derive(Debug)]
      struct SilentTracksEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x58d7))]
          Uint as SilentTrackNumber,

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
          #[override_tag(Id::new(0xea))]
          Uint as CueCodecState,
          #[override_tag(Id::new(0xb2))]
          Uint as CueDuration,
          CueReference,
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
      #[tag(Id, Id::new(0xdb))]
      // The `Clusters` containing the referenced `Blocks`.
      struct CueReference {
        #[trailing_array]
        entries: CueReferenceEntry,
      }

      #[derive(Debug)]
      struct CueReferenceEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x97))]
          Uint as CueRefCluster,
          #[override_tag(Id::new(0xeb))]
          Uint as CueRefCodecState,
          #[override_tag(Id::new(0x535f))]
          Uint as CueRefNumber,
          #[override_tag(Id::new(0x96))]
          Uint as CueRefTime,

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
          ChapterTranslate,
          #[override_tag(Id::new(0x4461))]
          Date as DateUTC,
          #[override_tag(Id::new(0x4489))]
          Float as Duration,
          #[override_tag(Id::new(0x4d80))]
          StringData as MuxingApp,
          #[override_tag(Id::new(0x3e83bb))]
          StringData as NextFilename,
          #[override_tag(Id::new(0x3eb923))]
          atom_parser::Bytes<16> as NextUUID,
          #[override_tag(Id::new(0x3c83ab))]
          StringData as PrevFilename,
          #[override_tag(Id::new(0x3cb923))]
          atom_parser::Bytes<16> as PrevUUID,
          #[override_tag(Id::new(0x4444))]
          atom_parser::Bytes<16> as SegmentFamily,
          #[override_tag(Id::new(0x7384))]
          StringData as SegmentFilename,
          #[override_tag(Id::new(0x73a4))]
          atom_parser::Bytes<16> as SegmentUUID,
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
      #[tag(Id, Id::new(0x6924))]
      // The mapping between this `Segment` and a
      //     segment value in the given Chapter Codec.
      // rationale: Chapter Codecs may need to address different segments, but they may not know of the way to identify such segments when stored in Matroska.
      // This element and its child elements add a way to map the internal segments known to the Chapter Codec to the `SegmentUUID`s in Matroska.
      // This allows remuxing a file with Chapter Codec without changing the content of the codec data, just the `Segment` mapping.
      struct ChapterTranslate {
        #[trailing_array]
        entries: ChapterTranslateEntry,
      }

      #[derive(Debug)]
      struct ChapterTranslateEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x69bf))]
          Uint as ChapterTranslateCodec,
          #[override_tag(Id::new(0x69fc))]
          Uint as ChapterTranslateEditionUID,
          #[override_tag(Id::new(0x69a5))]
          ByteData as ChapterTranslateID,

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
          #[override_tag(Id::new(0x44b4))]
          Uint as TagDefaultBogus,
          #[override_tag(Id::new(0x447a))]
          StringData as TagLanguage,
          #[override_tag(Id::new(0x447b))]
          StringData as TagLanguageBCP47,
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
          #[override_tag(Id::new(0x63c6))]
          Uint as TagAttachmentUID,
          #[override_tag(Id::new(0x63c7))]
          Uint as TagBlockAddIDValue,
          #[override_tag(Id::new(0x63c4))]
          Uint as TagChapterUID,
          #[override_tag(Id::new(0x63c9))]
          Uint as TagEditionUID,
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
          #[override_tag(Id::new(0x7446))]
          Uint as AttachmentLink,
          Audio,
          BlockAdditionMapping,
          #[override_tag(Id::new(0xaa))]
          Uint as CodecDecodeAll,
          #[override_tag(Id::new(0x56aa))]
          Uint as CodecDelay,
          #[override_tag(Id::new(0x26b240))]
          StringData as CodecDownloadURL,
          #[override_tag(Id::new(0x86))]
          StringData as CodecID,
          #[override_tag(Id::new(0x3b4040))]
          StringData as CodecInfoURL,
          #[override_tag(Id::new(0x258688))]
          StringData as CodecName,
          #[override_tag(Id::new(0x63a2))]
          ByteData as CodecPrivate,
          #[override_tag(Id::new(0x3a9697))]
          StringData as CodecSettings,
          ContentEncodings,
          #[override_tag(Id::new(0x234e7a))]
          Uint as DefaultDecodedFieldDuration,
          #[override_tag(Id::new(0x23e383))]
          Uint as DefaultDuration,
          #[override_tag(Id::new(0x55af))]
          Uint as FlagCommentary,
          #[override_tag(Id::new(0x88))]
          Uint as FlagDefault,
          #[override_tag(Id::new(0xb9))]
          Uint as FlagEnabled,
          #[override_tag(Id::new(0x55aa))]
          Uint as FlagForced,
          #[override_tag(Id::new(0x55ab))]
          Uint as FlagHearingImpaired,
          #[override_tag(Id::new(0x9c))]
          Uint as FlagLacing,
          #[override_tag(Id::new(0x55ae))]
          Uint as FlagOriginal,
          #[override_tag(Id::new(0x55ad))]
          Uint as FlagTextDescriptions,
          #[override_tag(Id::new(0x55ac))]
          Uint as FlagVisualImpaired,
          #[override_tag(Id::new(0x22b59c))]
          StringData as Language,
          #[override_tag(Id::new(0x22b59d))]
          StringData as LanguageBCP47,
          #[override_tag(Id::new(0x55ee))]
          Uint as MaxBlockAdditionID,
          #[override_tag(Id::new(0x6df8))]
          Uint as MaxCache,
          #[override_tag(Id::new(0x6de7))]
          Uint as MinCache,
          #[override_tag(Id::new(0x536e))]
          StringData as Name,
          #[override_tag(Id::new(0x56bb))]
          Uint as SeekPreRoll,
          #[override_tag(Id::new(0xd7))]
          Uint as TrackNumber,
          #[override_tag(Id::new(0x537f))]
          Int as TrackOffset,
          TrackOperation,
          #[override_tag(Id::new(0x6fab))]
          Uint as TrackOverlay,
          #[override_tag(Id::new(0x23314f))]
          Float as TrackTimestampScale,
          TrackTranslate,
          #[override_tag(Id::new(0x83))]
          TrackType as TrackType,
          #[override_tag(Id::new(0x73c5))]
          Uint as TrackUID,
          #[override_tag(Id::new(0xc4))]
          atom_parser::Bytes<16> as TrickMasterTrackSegmentUID,
          #[override_tag(Id::new(0xc7))]
          Uint as TrickMasterTrackUID,
          #[override_tag(Id::new(0xc6))]
          Uint as TrickTrackFlag,
          #[override_tag(Id::new(0xc1))]
          atom_parser::Bytes<16> as TrickTrackSegmentUID,
          #[override_tag(Id::new(0xc0))]
          Uint as TrickTrackUID,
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
          #[override_tag(Id::new(0x7d7b))]
          ByteData as ChannelPositions,
          #[override_tag(Id::new(0x9f))]
          Uint as Channels,
          #[override_tag(Id::new(0x52f1))]
          Emphasis as Emphasis,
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
      #[enum_repr(u8)]
      enum Emphasis {
        NoEmphasis = 0,
        // First order filter with zero point at 50 microseconds and a pole at 15 microseconds. Also found on DVD Audio and MPEG audio.
        CdAudio = 1,
        Reserved = 2,
        // Defined in [@!ITU-J.17].
        CcitJ17 = 3,
        // FM Radio in Europe. RC Filter with a time constant of 50 microseconds.
        Fm50 = 4,
        // FM Radio in the USA. RC Filter with a time constant of 75 microseconds.
        Fm75 = 5,
        // Phono filter with time constants of t1=3180, t2=318 and t3=75 microseconds. [@!NAB1964]
        PhonoRiaa = 10,
        // Phono filter with time constants of t1=3180, t2=450 and t3=50 microseconds.
        PhonoIecN78 = 11,
        // Phono filter with time constants of t1=3180, t2=318 and t3=50 microseconds.
        PhonoTeldec = 12,
        // Phono filter with time constants of t1=2500, t2=500 and t3=70 microseconds.
        PhonoEmi = 13,
        // Phono filter with time constants of t1=1590, t2=318 and t3=100 microseconds.
        PhonoColumbiaLp = 14,
        // Phono filter with time constants of t1=1590, t2=318 and t3=50 microseconds.
        PhonoLondon = 15,
        // Phono filter with time constants of t1=3180, t2=318 and t3=100 microseconds.
        PhonoNartb = 16,
      }
    }

    impl ::core::default::Default for Emphasis {
        fn default() -> Self {
            Self::NoEmphasis
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x41e4))]
      // Contains elements that extend the track format by adding content either to each frame,
      // with `BlockAddID` ((#blockaddid-element)), or to the track as a whole
      // with `BlockAddIDExtraData`.
      struct BlockAdditionMapping {
        #[trailing_array]
        entries: BlockAdditionMappingEntry,
      }

      #[derive(Debug)]
      struct BlockAdditionMappingEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x41ed))]
          ByteData as BlockAddIDExtraData,
          #[override_tag(Id::new(0x41a4))]
          StringData as BlockAddIDName,
          #[override_tag(Id::new(0x41e7))]
          Uint as BlockAddIDType,
          #[override_tag(Id::new(0x41f0))]
          Uint as BlockAddIDValue,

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
          ContentCompression,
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
      #[tag(Id, Id::new(0x5034))]
      // Settings describing the compression used.
      // This element **MUST** be present if the value of `ContentEncodingType` is 0 and absent otherwise.
      // Each block **MUST** be decompressable, even if no previous block is available in order to not prevent seeking.
      struct ContentCompression {
        #[trailing_array]
        entries: ContentCompressionEntry,
      }

      #[derive(Debug)]
      struct ContentCompressionEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x4254))]
          ContentCompAlgo as ContentCompAlgo,
          #[override_tag(Id::new(0x4255))]
          ByteData as ContentCompSettings,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum ContentCompAlgo {
        // zlib compression [@!RFC1950].
        Zlib = 0,
        // bzip2 compression [@?BZIP2] **SHOULD NOT** be used; see usage notes.
        Bzlib = 1,
        // Lempel-Ziv-Oberhumer compression [@?LZO] **SHOULD NOT** be used; see usage notes.
        Lzo1x = 2,
        // Octets in `ContentCompSettings` ((#contentcompsettings-element)) have been stripped from each frame.
        HeaderStripping = 3,
        // Zstandard (zstd) compression [@!RFC8878].
        Zstandard = 4,
      }
    }

    impl ::core::default::Default for ContentCompAlgo {
        fn default() -> Self {
            Self::Zlib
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
          #[override_tag(Id::new(0x47e5))]
          ContentSigAlgo as ContentSigAlgo,
          #[override_tag(Id::new(0x47e6))]
          ContentSigHashAlgo as ContentSigHashAlgo,
          #[override_tag(Id::new(0x47e4))]
          ByteData as ContentSigKeyID,
          #[override_tag(Id::new(0x47e3))]
          ByteData as ContentSignature,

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
      enum ContentSigAlgo {
        NotSigned = 0,
        Rsa = 1,
      }
    }

    impl ::core::default::Default for ContentSigAlgo {
        fn default() -> Self {
            Self::NotSigned
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum ContentSigHashAlgo {
        NotSigned = 0,
        Sha1160 = 1,
        Md5 = 2,
      }
    }

    impl ::core::default::Default for ContentSigHashAlgo {
        fn default() -> Self {
            Self::NotSigned
        }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0xe2))]
      // Operation that needs to be applied on tracks to create this virtual track. For more details, see (#track-operation).
      struct TrackOperation {
        #[trailing_array]
        entries: TrackOperationEntry,
      }

      #[derive(Debug)]
      struct TrackOperationEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          TrackCombinePlanes,
          TrackJoinBlocks,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0xe3))]
      // Contains the list of all video plane tracks that need to be combined to create this 3D track.
      struct TrackCombinePlanes {
        #[trailing_array]
        entries: TrackCombinePlanesEntry,
      }

      #[derive(Debug)]
      struct TrackCombinePlanesEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          TrackPlane,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0xe4))]
      // Contains a video plane track that needs to be combined to create this 3D track.
      struct TrackPlane {
        #[trailing_array]
        entries: TrackPlaneEntry,
      }

      #[derive(Debug)]
      struct TrackPlaneEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0xe6))]
          TrackPlaneType as TrackPlaneType,
          #[override_tag(Id::new(0xe5))]
          Uint as TrackPlaneUID,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[enum_repr(u8)]
      enum TrackPlaneType {
        LeftEye = 0,
        RightEye = 1,
        Background = 2,
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0xe9))]
      // Contains the list of all tracks whose `Blocks` need to be combined to create this virtual track.
      struct TrackJoinBlocks {
        #[trailing_array]
        entries: TrackJoinBlocksEntry,
      }

      #[derive(Debug)]
      struct TrackJoinBlocksEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0xed))]
          Uint as TrackJoinUID,

          Crc,
          Void,
        }
      }
    }
    make_atom! {
      #[derive(Debug)]
      #[tag(Id, Id::new(0x6624))]
      // The mapping between this `TrackEntry` and a track value in the given Chapter Codec.
      // rationale: Chapter Codecs may need to address content in a specific track, but they may not know of the way to identify tracks in Matroska.
      // This element and its child elements add a way to map the internal tracks known to the Chapter Codec to the track IDs in Matroska.
      // This allows remuxing a file with Chapter Codec without changing the content of the codec data, just the track mapping.
      struct TrackTranslate {
        #[trailing_array]
        entries: TrackTranslateEntry,
      }

      #[derive(Debug)]
      struct TrackTranslateEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
          #[override_tag(Id::new(0x66bf))]
          Uint as TrackTranslateCodec,
          #[override_tag(Id::new(0x66fc))]
          Uint as TrackTranslateEditionUID,
          #[override_tag(Id::new(0x66a5))]
          ByteData as TrackTranslateTrackID,

          Crc,
          Void,
        }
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
          #[override_tag(Id::new(0x54b3))]
          AspectRatioType as AspectRatioType,
          Colour,
          #[override_tag(Id::new(0x54ba))]
          Uint as DisplayHeight,
          #[override_tag(Id::new(0x54b2))]
          DisplayUnit as DisplayUnit,
          #[override_tag(Id::new(0x54b0))]
          Uint as DisplayWidth,
          #[override_tag(Id::new(0x9d))]
          FieldOrder as FieldOrder,
          #[override_tag(Id::new(0x9a))]
          FlagInterlaced as FlagInterlaced,
          #[override_tag(Id::new(0x2383e3))]
          Float as FrameRate,
          #[override_tag(Id::new(0x2fb523))]
          Float as GammaValue,
          #[override_tag(Id::new(0x53b9))]
          OldStereoMode as OldStereoMode,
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
          #[override_tag(Id::new(0x2eb524))]
          atom_parser::Bytes<4> as UncompressedFourCC,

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
      #[enum_repr(u8)]
      enum AspectRatioType {
        FreeResizing = 0,
        KeepAspectRatio = 1,
        Fixed = 2,
      }
    }

    impl ::core::default::Default for AspectRatioType {
        fn default() -> Self {
            Self::FreeResizing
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
      enum FieldOrder {
        // Interlaced frames.
        // note: This value **SHOULD** be avoided; setting `FlagInterlaced` to 2 is sufficient.
        Progressive = 0,
        // Top field displayed first. Top field stored first.
        Tff = 1,
        // Unknown field order.
        // note: This value **SHOULD** be avoided.
        Undetermined = 2,
        // Bottom field displayed first. Bottom field stored first.
        Bff = 6,
        // Top field displayed first. Fields are interleaved in storage with the top line of the top field stored first.
        TffInterleaved = 9,
        // Bottom field displayed first. Fields are interleaved in storage with the top line of the top field stored first.
        BffInterleaved = 14,
      }
    }

    impl ::core::default::Default for FieldOrder {
        fn default() -> Self {
            Self::Undetermined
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
      #[enum_repr(u8)]
      enum OldStereoMode {
        Mono = 0,
        RightEye = 1,
        LeftEye = 2,
        BothEyes = 3,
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
const TEST_FILE: &str = "../Jellyfish_360_10s_1MB.mkv";

#[cfg(feature = "sync_parsing")]
#[test]
fn mkv() {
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

    let file = MkvFile::parse(&mut r, &opts).unwrap();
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
                        segment_entry::Entry::Attachments(attachments) => {
                            let mut attachment_iter = attachments.entries(r, &opts).unwrap();
                            while let Some(attachment) = attachment_iter.next() {
                                let r = attachment_iter.reader();
                                let attachment = attachment.unwrap();
                                match attachment.entry {
                                    attachments_entry::Entry::AttachedFile(file) => {
                                        let mut file_iter = file.entries(r, &opts).unwrap();
                                        while let Some(file_info) = file_iter.next() {
                                            let file_info = file_info.unwrap();
                                            println!("attached file info: {file_info:?}");
                                        }
                                    }
                                    attachments_entry::Entry::Crc(crc) => println!("crc: {crc:?}"),
                                    _ => (),
                                }
                            }
                        }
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
                                                            chapter_atom_entry::Entry::ChapProcess(process) => {
                                                                let mut process_iter = process.entries(r, &opts).unwrap();
                                                                while let Some(process) = process_iter.next() {
                                                                    let r = process_iter.reader();
                                                                    let process = process.unwrap();
                                                                    match process.entry {
                                                                        chap_process_entry::Entry::ChapProcessCommand(cmds) => {
                                                                            let mut cmd_iter = cmds.entries(r, &opts).unwrap();
                                                                            while let Some(cmd) = cmd_iter.next() {
                                                                                let cmd = cmd.unwrap();
                                                                                println!("chapter process command: {cmd:?}");
                                                                            }
                                                                        }
                                                                        o => println!("chapter process: {o:?}"),
                                                                    }
                                                                }
                                                            }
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
                                                edition_entry_entry::Entry::EditionDisplay(
                                                    display,
                                                ) => {
                                                    let mut edition_iter =
                                                        display.entries(r, &opts).unwrap();
                                                    while let Some(edition_display) =
                                                        edition_iter.next()
                                                    {
                                                        let edition_display =
                                                            edition_display.unwrap();
                                                        println!(
                                                            "edition display: {edition_display:?}"
                                                        );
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
                                                block_group_entry::Entry::ReferenceFrame(
                                                    references,
                                                ) => {
                                                    let mut reference_iter =
                                                        references.entries(r, &opts).unwrap();
                                                    while let Some(reference) =
                                                        reference_iter.next()
                                                    {
                                                        let reference = reference.unwrap();
                                                        println!("reference frame: {reference:?}");
                                                    }
                                                }
                                                block_group_entry::Entry::Slices(slices) => {
                                                    let mut slice_iter =
                                                        slices.entries(r, &opts).unwrap();
                                                    while let Some(slice) = slice_iter.next() {
                                                        let r = slice_iter.reader();
                                                        let slice = slice.unwrap();
                                                        match slice.entry {
                                                            slices_entry::Entry::TimeSlice(
                                                                time,
                                                            ) => {
                                                                let mut time_iter =
                                                                    time.entries(r, &opts).unwrap();
                                                                while let Some(time) =
                                                                    time_iter.next()
                                                                {
                                                                    println!(
                                                                        "time slice: {time:?}"
                                                                    );
                                                                }
                                                            }
                                                            o => println!("slices: {o:?}"),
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
                                                        let r = positions_iter.reader();
                                                        let pos = pos.unwrap();
                                                        match pos.entry {
                                                          cue_track_positions_entry::Entry::CueReference(reference) => {
                                                              let mut reference_iter = reference.entries(r, &opts).unwrap();
                                                              while let Some(reference) = reference_iter.next() {
                                                                  let reference = reference.unwrap();
                                                                  println!("cue track position reference: {reference:?}");
                                                              }
                                                          }
                                                          o => println!("cue track position: {o:?}"),
                                                      }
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
                                                track_entry_entry::Entry::BlockAdditionMapping(
                                                    block_addition,
                                                ) => {
                                                    let mut mapping_iter =
                                                        block_addition.entries(r, &opts).unwrap();
                                                    while let Some(mapping) = mapping_iter.next() {
                                                        let mapping = mapping.unwrap();
                                                        println!(
                                                            "track block addition mapping: {mapping:?}"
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
                                                                      content_encoding_entry::Entry::ContentCompression(compression) => {
                                                                          let mut compression_iter = compression.entries(r, &opts).unwrap();
                                                                          while let Some(compression) = compression_iter.next() {
                                                                              let compression = compression.unwrap();
                                                                              println!("track content encoding compression: {compression:?}");
                                                                          }
                                                                      }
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
                                                track_entry_entry::Entry::TrackOperation(
                                                    operations,
                                                ) => {
                                                    let mut op_iter =
                                                        operations.entries(r, &opts).unwrap();
                                                    while let Some(op) = op_iter.next() {
                                                        let r = op_iter.reader();
                                                        let op = op.unwrap();
                                                        match op.entry {
                                                              track_operation_entry::Entry::TrackCombinePlanes(combine) => {
                                                                  let mut combine_iter = combine.entries(r, &opts).unwrap();
                                                                  while let Some(combine) = combine_iter.next() {
                                                                      let r = combine_iter.reader();
                                                                      let combine = combine.unwrap();
                                                                      match combine.entry {
                                                                          track_combine_planes_entry::Entry::TrackPlane(plane) => {
                                                                              let mut plane_iter = plane.entries(r, &opts).unwrap();
                                                                              while let Some(plane) = plane_iter.next() {
                                                                                  let plane = plane.unwrap();
                                                                                  println!("track combine plane: {plane:?}");
                                                                              }
                                                                          }
                                                                          o => println!("track combine planes: {o:?}"),
                                                                      }
                                                                  }
                                                              }
                                                              track_operation_entry::Entry::TrackJoinBlocks(join) => {
                                                                  let mut join_iter = join.entries(r, &opts).unwrap();
                                                                  while let Some(join) = join_iter.next() {
                                                                      let join = join.unwrap();
                                                                      println!("track join blocks operation: {join:?}");
                                                                  }
                                                              }
                                                              o => println!("track operation: {o:?}"),
                                                          }
                                                    }
                                                }
                                                track_entry_entry::Entry::TrackTranslate(
                                                    translate,
                                                ) => {
                                                    let mut translate_iter =
                                                        translate.entries(r, &opts).unwrap();
                                                    while let Some(translate) =
                                                        translate_iter.next()
                                                    {
                                                        let translate = translate.unwrap();
                                                        println!("track translate: {translate:?}");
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
async fn mkv_async() {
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

    let file = MkvFile::parse_async(&mut r, &opts).await.unwrap();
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
                        segment_entry::Entry::Attachments(attachments) => {
                            let mut attachment_iter = attachments.entries_async(r, &opts).unwrap();
                            while let Some(attachment) = attachment_iter.next().await {
                                let r = attachment_iter.reader();
                                let attachment = attachment.unwrap();
                                match attachment.entry {
                                    attachments_entry::Entry::AttachedFile(file) => {
                                        let mut file_iter = file.entries_async(r, &opts).unwrap();
                                        while let Some(file_info) = file_iter.next().await {
                                            let file_info = file_info.unwrap();
                                            println!("attached file info: {file_info:?}");
                                        }
                                    }
                                    attachments_entry::Entry::Crc(crc) => println!("crc: {crc:?}"),
                                    _ => (),
                                }
                            }
                        }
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
                                                            chapter_atom_entry::Entry::ChapProcess(process) => {
                                                                let mut process_iter = process.entries_async(r, &opts).unwrap();
                                                                while let Some(process) = process_iter.next().await {
                                                                    let r = process_iter.reader();
                                                                    let process = process.unwrap();
                                                                    match process.entry {
                                                                        chap_process_entry::Entry::ChapProcessCommand(cmds) => {
                                                                            let mut cmd_iter = cmds.entries_async(r, &opts).unwrap();
                                                                            while let Some(cmd) = cmd_iter.next().await {
                                                                                let cmd = cmd.unwrap();
                                                                                println!("chapter process command: {cmd:?}");
                                                                            }
                                                                        }
                                                                        o => println!("chapter process: {o:?}"),
                                                                    }
                                                                }
                                                            }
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
                                                edition_entry_entry::Entry::EditionDisplay(
                                                    display,
                                                ) => {
                                                    let mut edition_iter =
                                                        display.entries_async(r, &opts).unwrap();
                                                    while let Some(edition_display) =
                                                        edition_iter.next().await
                                                    {
                                                        let edition_display =
                                                            edition_display.unwrap();
                                                        println!(
                                                            "edition display: {edition_display:?}"
                                                        );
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
                                                block_group_entry::Entry::ReferenceFrame(
                                                    references,
                                                ) => {
                                                    let mut reference_iter =
                                                        references.entries_async(r, &opts).unwrap();
                                                    while let Some(reference) =
                                                        reference_iter.next().await
                                                    {
                                                        let reference = reference.unwrap();
                                                        println!("reference frame: {reference:?}");
                                                    }
                                                }
                                                block_group_entry::Entry::Slices(slices) => {
                                                    let mut slice_iter =
                                                        slices.entries_async(r, &opts).unwrap();
                                                    while let Some(slice) = slice_iter.next().await
                                                    {
                                                        let r = slice_iter.reader();
                                                        let slice = slice.unwrap();
                                                        match slice.entry {
                                                            slices_entry::Entry::TimeSlice(
                                                                time,
                                                            ) => {
                                                                let mut time_iter = time
                                                                    .entries_async(r, &opts)
                                                                    .unwrap();
                                                                while let Some(time) =
                                                                    time_iter.next().await
                                                                {
                                                                    println!(
                                                                        "time slice: {time:?}"
                                                                    );
                                                                }
                                                            }
                                                            o => println!("slices: {o:?}"),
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
                                                        let r = positions_iter.reader();
                                                        let pos = pos.unwrap();
                                                        match pos.entry {
                                                          cue_track_positions_entry::Entry::CueReference(reference) => {
                                                              let mut reference_iter = reference.entries_async(r, &opts).unwrap();
                                                              while let Some(reference) = reference_iter.next().await {
                                                                  let reference = reference.unwrap();
                                                                  println!("cue track position reference: {reference:?}");
                                                              }
                                                          }
                                                          o => println!("cue track position: {o:?}"),
                                                      }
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
                                                track_entry_entry::Entry::BlockAdditionMapping(
                                                    block_addition,
                                                ) => {
                                                    let mut mapping_iter = block_addition
                                                        .entries_async(r, &opts)
                                                        .unwrap();
                                                    while let Some(mapping) =
                                                        mapping_iter.next().await
                                                    {
                                                        let mapping = mapping.unwrap();
                                                        println!(
                                                            "track block addition mapping: {mapping:?}"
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
                                                                      content_encoding_entry::Entry::ContentCompression(compression) => {
                                                                          let mut compression_iter = compression.entries_async(r, &opts).unwrap();
                                                                          while let Some(compression) = compression_iter.next().await {
                                                                              let compression = compression.unwrap();
                                                                              println!("track content encoding compression: {compression:?}");
                                                                          }
                                                                      }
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
                                                track_entry_entry::Entry::TrackOperation(
                                                    operations,
                                                ) => {
                                                    let mut op_iter =
                                                        operations.entries_async(r, &opts).unwrap();
                                                    while let Some(op) = op_iter.next().await {
                                                        let r = op_iter.reader();
                                                        let op = op.unwrap();
                                                        match op.entry {
                                                              track_operation_entry::Entry::TrackCombinePlanes(combine) => {
                                                                  let mut combine_iter = combine.entries_async(r, &opts).unwrap();
                                                                  while let Some(combine) = combine_iter.next().await {
                                                                      let r = combine_iter.reader();
                                                                      let combine = combine.unwrap();
                                                                      match combine.entry {
                                                                          track_combine_planes_entry::Entry::TrackPlane(plane) => {
                                                                              let mut plane_iter = plane.entries_async(r, &opts).unwrap();
                                                                              while let Some(plane) = plane_iter.next().await {
                                                                                  let plane = plane.unwrap();
                                                                                  println!("track combine plane: {plane:?}");
                                                                              }
                                                                          }
                                                                          o => println!("track combine planes: {o:?}"),
                                                                      }
                                                                  }
                                                              }
                                                              track_operation_entry::Entry::TrackJoinBlocks(join) => {
                                                                  let mut join_iter = join.entries_async(r, &opts).unwrap();
                                                                  while let Some(join) = join_iter.next().await {
                                                                      let join = join.unwrap();
                                                                      println!("track join blocks operation: {join:?}");
                                                                  }
                                                              }
                                                              o => println!("track operation: {o:?}"),
                                                          }
                                                    }
                                                }
                                                track_entry_entry::Entry::TrackTranslate(
                                                    translate,
                                                ) => {
                                                    let mut translate_iter =
                                                        translate.entries_async(r, &opts).unwrap();
                                                    while let Some(translate) =
                                                        translate_iter.next().await
                                                    {
                                                        let translate = translate.unwrap();
                                                        println!("track translate: {translate:?}");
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
