use atom_parser::{Bytes, CharacterCode, FourCC, make_atom};

pub mod id3 {
    use super::*;
    make_atom! {
        #[derive(PartialEq, Debug)]
        #[enum_repr(u8)]
        enum Id3V2TagVersion {
            V2 = 2,
            V3 = 3,
            V4 = 4,
        }

        #[flags_repr(u8)]
        struct Id3v2Flags {
            const UNSYNCHRONIZATION = 1 << 7;
            const EXTENDED_HEADER = 1 << 6;
            const EXPERIMENTAL = 1 << 5;
            const FOOTER = 1<< 4;
        }

        #[derive(Debug)]
        struct Id3V2TagHeader {
            #[expected(*b"ID3")]
            ident: Bytes<3>,
            major_version: Id3V2TagVersion,
            #[expected(0)]
            revision: u8,
            flags: Id3v2Flags,
            #[payload_length]
            size: Id3v2MetadataSize,
            #[conditional(ExtendedHeader)]
            extended_header: {
                if matches!(major_version, Id3V2TagVersion::V3) && flags & Id3v2Flags::EXTENDED_HEADER == Id3v2Flags::EXTENDED_HEADER {
                    V3 {
                        extended: v2::v3::ExtendedHeader,
                    }
                } else if matches!(major_version, Id3V2TagVersion::V4) && flags & Id3v2Flags::EXTENDED_HEADER == Id3v2Flags::EXTENDED_HEADER {
                    V4 {
                        extended: v2::v4::ExtendedHeader,
                    }
                }
            },
            // layout is dependent on version
            // - e.g id3v2 has 3cc's, id3v3 & id3v4 have 4cc's
            #[payload]
            tags: Vec<u8>,
            // unimportant
            #[conditional]
            footer: {
                if matches!(major_version, Id3V2TagVersion::V4) && flags & Id3v2Flags::FOOTER == Id3v2Flags::FOOTER {
                    Footer {
                        bytes: Bytes<10>,
                    }
                }
            }
        }

        #[derive(Debug)]
        struct Id3V2TagFooter {
            #[payload_length]
            size: Id3v2MetadataSize,
            flags: Id3v2Flags,
            #[expected(0)]
            revision: u8,
            #[expected(Id3V2TagVersion::V4)]
            major_version: Id3V2TagVersion,
            #[expected(*b"3DI")]
            ident: Bytes<3>,
            #[payload]
            tags: Vec<u8>,
            // unimportant
            header: Bytes<10>,
        }
    }

    pub mod v2 {
        // shared elements between tag versions
        atom_parser::make_atom! {
            #[derive(Debug)]
            struct UniqueFileIdentifier {
                #[null_terminated_string]
                owner_ident: String,
                #[payload]
                identifier: Vec<u8>,
            }

            #[derive(Debug)]
            struct StringData {
                encoding: u8,
                #[payload]
                data: String,
            }

            #[derive(Debug)]
            struct NullTerminatedString {
                #[null_terminated_string]
                string: String,
            }

            #[derive(Debug)]
            struct StringDataWithDescription {
                encoding: u8,
                #[null_terminated_string]
                description: String,
                #[payload]
                data: String,
            }

            #[derive(Debug)]
            struct UrlData {
                #[payload]
                url: String,
            }

            #[derive(Debug)]
            struct BinaryData {
                #[payload]
                bytes: Vec<u8>,
            }

            #[derive(Debug)]
            #[enum_repr(u8)]
            enum EventTiming {
                AbsoluteMpegFrames = 1,
                AbsoluteMs = 2,
            }

            #[derive(Debug)]
            struct EventTimingCodes<T> {
                timing: EventTiming,
                #[trailing_array]
                events: EventTimingCode<T>,
            }

            struct EventTimingCode<T> {
                // kind is dependent on version
                kind: T,
                ts: u32,
            }

            #[derive(Debug)]
            struct LocationLookupTable {
                frame_size: Id3v2TagSize,
                frames_between_reference: u16,
                bytes_between_reference: Id3v2TagSize,
                ms_between_reference: Id3v2TagSize,
                bits_for_bytes_deviation: u8,
                bits_for_ms_deviation: u8,
                // layout dependent on bit width in prev 2 fields
                #[payload]
                deviation: Vec<u8>,
            }

            #[derive(Debug)]
            struct SyncedTempoCodes {
                format: EventTiming,
                #[payload]
                tempos: Vec<u8>,
            }

            #[derive(Debug)]
            struct TempoCode {
                // if 0xff, take next byte & add them together, otherwise just first byte
                bpm: u16,
                ts: u32,
            }

            #[derive(Debug)]
            struct UnsynchronizedLyrics {
                encoding: u8,
                language: CharacterCode<3>,
                #[null_terminated_string]
                content_descriptor: String,
                #[payload]
                text: String,
            }

            struct SynchronizedLyrics<T> {
                encoding: u8,
                language: CharacterCode<3>,
                timing: EventTiming,
                // interpretation of the text content
                // e.g v2::SyncedLyricsContent or v3::SyncedLyricsContent
                content: T,
                #[null_terminated_string]
                description: String,
                #[trailing]
                synced: SyncedLyric
            }

            #[derive(Debug)]
            struct SyncedLyric {
                #[null_terminated_string]
                text: String,
                ts: u32,
            }

            #[derive(Debug)]
            struct Comments {
                encoding: u8,
                language: CharacterCode<3>,
                #[null_terminated_string]
                description: String,
                #[payload]
                text: String,
            }

            #[derive(Debug)]
            struct VolumeAdjustment {
                #[flags(u8)]
                adjustment_flags: struct VolumeAdjustment {
                    const INCREMENT_RIGHT = 1 << 0;
                    const INCREMENT_LEFT = 1 << 1;
                },
                bit_width: core::num::NonZero<u8>,
                // layout dependent on bit_width and version
                #[payload]
                adjustments: Vec<u8>,
            }

            #[derive(Debug)]
            struct Equalization {
                adjustment_bits: core::num::NonZero<u8>,
                frequency: Frequency,
                // layout dependent on adjustment_bits
                #[payload]
                adjustment: Vec<u8>,
            }

            #[bitfield_repr(u16)]
            struct Frequency {
                #[bits(15)]
                frequency: u16,
                #[flag]
                increment: bool,
            }

            #[derive(Debug)]
            struct Reverb {
                left_ms: u16,
                right_ms: u16,
                left_bounces: u8,
                right_bounces: u8,
                feedback_left_to_left: u8,
                feedback_left_to_right: u8,
                feedback_right_to_right: u8,
                feedback_right_to_left: u8,
                premix_left_to_right: u8,
                premix_right_to_left: u8,
            }

            struct AttachedPicture<T> {
                encoding: u8,
                // either a three character code ('PNG', 'JPG', etc)
                // or the mime type of the picture
                // depending on the version
                format: T,
                ty: PictureType,
                #[null_terminated_string]
                description: String,
                #[payload]
                picture_data: Vec<u8>,
            }

            #[derive(Debug)]
            #[enum_repr(u8)]
            enum PictureType {
                Other = 0x0,
                FileIcon = 0x1,
                OtherFileIcon = 0x2,
                FrontCover = 0x3,
                BackCover = 0x4,
                Leaflet = 0x5,
                Media = 0x6,
                Lead = 0x7,
                Performer = 0x8,
                Conductor = 0x9,
                Band = 0xa,
                Composer = 0xb,
                Lyricist = 0xc,
                RecordingLocation = 0xd,
                DuringRecording = 0xe,
                DuringPerformance = 0xf,
                ScreenCapture = 0x10,
                BrightColoredFish = 0x11,
                Illustration = 0x12,
                ArtistLogotype = 0x13,
                PublisherLogotype = 0x14,
            }

            #[derive(Debug)]
            struct GeneralObject {
                encoding: u8,
                #[null_terminated_string]
                mime: String,
                #[null_terminated_string]
                filename: String,
                #[null_terminated_string]
                content_description: String,
                #[payload]
                object: Vec<u8>,
            }

            #[derive(Debug)]
            struct PlayCounter {
                // variable sized integer
                // must be at least 4 bits wide
                #[payload]
                count: Vec<u8>,
            }

            #[derive(Debug)]
            struct Popularimeter {
                #[null_terminated_string]
                email: String,
                rating: u8,
                #[payload]
                count: Vec<u8>,
            }

            #[derive(Debug)]
            struct RecommendedBufferSize {
                buffer_size: Id3v2TagSize,
                embedded_info: bool,
                offset_to_next_tag: u32,
            }

            #[derive(Debug)]
            struct AudioEncryption {
                #[null_terminated_string]
                owner_ident: String,
                preview_start: u16,
                preview_len: u16,
                #[payload]
                encryption_info: Vec<u8>,
            }

            #[derive(Debug)]
            struct LinkedInformation {
                ident: CharacterCode<3>,
                #[null_terminated_string]
                url: String,
                #[payload]
                id_data: Vec<u8>,
            }
        }

        // shared tags between v3 & v4
        make_atom! {
            #[derive(Debug)]
            #[tag(FourCC, FourCC::new(*b"POSS"))]
            struct PositionSyncrhonization {
                format: EventTiming,
                #[payload]
                position: Vec<u8>,
            }

            #[derive(Debug)]
            #[tag(FourCC, FourCC::new(*b"USER"))]
            struct TermsOfUse {
                encoding: u8,
                language: CharacterCode<3>,
                #[payload]
                text: Vec<u8>,
            }

            #[derive(Debug)]
            #[tag(FourCC, FourCC::new(*b"OWNE"))]
            struct Ownership {
                encoding: u8,
                #[null_terminated_string]
                price: String,
                date: CharacterCode<8>,
                #[payload]
                seller:String,
            }

            #[derive(Debug)]
            #[enum_repr(u8)]
            enum ReceivedAs {
                Other = 0,
                CdWithOtherSongs = 1,
                CompressedCdAudio = 2,
                FileOverInternet = 3,
                StreamOverInternet = 4,
                NoteSheets = 5,
                NoteSheetsWithOtherSheets = 6,
                MusicOnOtherMedia = 7,
                NonMusicalMerch = 8,
            }

            #[derive(Debug)]
            #[tag(FourCC, FourCC::new(*b"COMR"))]
            struct Commercial {
                encoding: u8,
                #[null_terminated_string]
                price: String,
                valid_until: CharacterCode<8>,
                #[null_terminated_string]
                contact_url: String,
                received_as: ReceivedAs,
                #[null_terminated_string]
                seller_name: String,
                #[null_terminated_string]
                description: String,
                #[null_terminated_string]
                picture_mime: String,
                #[payload]
                seller_logo: Vec<u8>,
            }

            #[derive(Debug)]
            #[tag(FourCC, FourCC::new(*b"ENCR"))]
            struct EncryptionMethod {
                #[null_terminated_string]
                owner_ident: String,
                method: u8,
                #[payload]
                data: Vec<u8>,
            }

            #[derive(Debug)]
            #[tag(FourCC, FourCC::new(*b"GRID"))]
            struct GroupIdentification {
                #[null_terminated_string]
                owner_ident: String,
                group: u8,
                #[payload]
                data: Vec<u8>
            }

            #[derive(Debug)]
            #[tag(FourCC, FourCC::new(*b"PRIV"))]
            struct Private {
                #[null_terminated_string]
                owner_ident: String,
                #[payload]
                data: Vec<u8>,
            }
        }

        impl<T: atom_parser::Parsed, O: core::fmt::Debug> core::fmt::Debug for AttachedPicture<T, O>
        where
            <T as atom_parser::Parsed>::Output<O>: core::fmt::Debug,
        {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.debug_struct("AttachedPicture")
                    .field("encoding", &self.encoding)
                    .field("format", &self.format)
                    .field("ty", &self.ty)
                    .field("description", &self.description)
                    .field("picture_data", &self.picture_data)
                    .finish()
            }
        }

        impl<T: atom_parser::Parsed, O: core::fmt::Debug> core::fmt::Debug for SynchronizedLyrics<T, O>
        where
            <T as atom_parser::Parsed>::Output<O>: core::fmt::Debug,
        {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.debug_struct("SynchronizedLyrics")
                    .field("encoding", &self.encoding)
                    .field("language", &self.language)
                    .field("timing", &self.timing)
                    .field("content", &self.content)
                    .field("description", &self.description)
                    .field("synced", &self.synced)
                    .finish()
            }
        }

        impl<T: atom_parser::Parsed, O: core::fmt::Debug> core::fmt::Debug for EventTimingCode<T, O>
        where
            <T as atom_parser::Parsed>::Output<O>: core::fmt::Debug,
        {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.debug_struct("EventTimingCode")
                    .field("kind", &self.kind)
                    .field("ts", &self.ts)
                    .finish()
            }
        }

        pub struct MapId3v2TagSize;

        impl atom_parser::MapOnce for MapId3v2TagSize {
            type Input = Bytes<3>;
            type Output = u32;
            fn map<O: atom_parser::Offset>(
                arg: <Bytes<3> as atom_parser::Parsed>::Output<O>,
            ) -> u32 {
                let [b0, b1, b2] = arg;
                u32::from_be_bytes([b0, b1, b2, 0])
            }
        }

        pub type Id3v2TagSize = atom_parser::Map<MapId3v2TagSize>;

        use super::*;
        // specified in https://web.archive.org/web/20261108203557/https://id3.org/id3v2-00
        pub mod v2 {
            use super::*;
            pub type ThreeCC = atom_parser::CharacterCode<3>;

            atom_parser::make_atom! {
                #[derive(Debug)]
                struct Id3v2Tag {
                    #[tag]
                    tag: ThreeCC,
                    #[payload_length]
                    size: Id3v2TagSize,
                    #[tagged]
                    kind: enum Tag {
                        #[override_tag(CharacterCode(*b"UFI"))]
                        UniqueFileIdentifier,
                        #[override_tag(CharacterCode(*b"TT1"))]
                        StringData as ContentGroupDescription,
                        #[override_tag(CharacterCode(*b"TT2"))]
                        StringData as PieceName,
                        #[override_tag(CharacterCode(*b"TT3"))]
                        StringData as ContentInfo,
                        #[override_tag(CharacterCode(*b"TP1"))]
                        StringData as Performers,
                        #[override_tag(CharacterCode(*b"TP2"))]
                        StringData as AdditionalPerformerInfo,
                        #[override_tag(CharacterCode(*b"TP3"))]
                        StringData as Conductor,
                        #[override_tag(CharacterCode(*b"TP4"))]
                        StringData as Remixers,
                        #[override_tag(CharacterCode(*b"TCM"))]
                        StringData as Composers,
                        #[override_tag(CharacterCode(*b"TXT"))]
                        StringData as Writers,
                        #[override_tag(CharacterCode(*b"TLA"))]
                        StringData as Languages,
                        #[override_tag(CharacterCode(*b"TCO"))]
                        StringData as ContentType,
                        #[override_tag(CharacterCode(*b"TAL"))]
                        StringData as Title,
                        #[override_tag(CharacterCode(*b"TPA"))]
                        StringData as SetOrigin,
                        #[override_tag(CharacterCode(*b"TRK"))]
                        StringData as Track,
                        #[override_tag(CharacterCode(*b"TRC"))]
                        StringData as RecordingCode,
                        #[override_tag(CharacterCode(*b"TYE"))]
                        StringData as RecordingYear,
                        #[override_tag(CharacterCode(*b"TDA"))]
                        StringData as RecordingDate,
                        #[override_tag(CharacterCode(*b"TIM"))]
                        StringData as RecordingTime,
                        #[override_tag(CharacterCode(*b"TRD"))]
                        StringData as RecordingDates,
                        #[override_tag(CharacterCode(*b"TMT"))]
                        StringData as MediaType,
                        #[override_tag(CharacterCode(*b"TFT"))]
                        StringData as FileType,
                        #[override_tag(CharacterCode(*b"TBP"))]
                        StringData as Bpm,
                        #[override_tag(CharacterCode(*b"TCR"))]
                        StringData as Copyright,
                        #[override_tag(CharacterCode(*b"TPB"))]
                        StringData as Publisher,
                        #[override_tag(CharacterCode(*b"TEN"))]
                        StringData as Encoder,
                        #[override_tag(CharacterCode(*b"TSS"))]
                        StringData as EncoderSettings,
                        #[override_tag(CharacterCode(*b"TOF"))]
                        StringData as OriginalFilename,
                        #[override_tag(CharacterCode(*b"TLE"))]
                        StringData as DurationMs,
                        #[override_tag(CharacterCode(*b"TSI"))]
                        StringData as Size,
                        #[override_tag(CharacterCode(*b"TDY"))]
                        StringData as PlaylistDelay,
                        #[override_tag(CharacterCode(*b"TKE"))]
                        StringData as InitialKey,
                        #[override_tag(CharacterCode(*b"TOT"))]
                        StringData as OriginalTitle,
                        #[override_tag(CharacterCode(*b"TOA"))]
                        StringData as OriginalArtists,
                        #[override_tag(CharacterCode(*b"TOL"))]
                        StringData as OriginalWriters,
                        #[override_tag(CharacterCode(*b"TOR"))]
                        StringData as OriginalReleaseYear,
                        #[override_tag(CharacterCode(*b"TXX"))]
                        StringDataWithDescription as UserDefinedTextFrame,
                        #[tag_pattern(atom_parser::CharacterCode([b'T', b'0'..=b'Z', b'0'..b'Z']))]
                        #[rebind_tag(atom_parser::CharacterCode<2>, atom_parser::CharacterCode::subslice::<1, 2>)]
                        StringData as GenericTextFrame,

                        #[override_tag(CharacterCode(*b"WAF"))]
                        UrlData as FileWebpage,
                        #[override_tag(CharacterCode(*b"WAR"))]
                        UrlData as ArtistWebpage,
                        #[override_tag(CharacterCode(*b"WAS"))]
                        UrlData as AudioSourceWebpage,
                        #[override_tag(CharacterCode(*b"WCM"))]
                        UrlData as CommercialWebpage,
                        #[override_tag(CharacterCode(*b"WCP"))]
                        UrlData as CopyrightWebpage,
                        #[override_tag(CharacterCode(*b"WPB"))]
                        UrlData as PublisherWebpage,
                        #[override_tag(CharacterCode(*b"WXX"))]
                        StringDataWithDescription as UserDefinedUrlFrame,
                        #[tag_pattern(atom_parser::CharacterCode([b'W', b'0'..=b'Z', b'0'..b'Z']))]
                        #[rebind_tag(atom_parser::CharacterCode<2>, atom_parser::CharacterCode::subslice::<1, 2>)]
                        UrlData as GenericUrlFrame,

                        #[override_tag(CharacterCode(*b"IPL"))]
                        StringData as InvolvedPeopleList,
                        #[override_tag(CharacterCode(*b"MCI"))]
                        BinaryData as MusicCdIdentifier,

                        #[override_tag(CharacterCode(*b"ETC"))]
                        EventTimingCodes<EventKind> as EventTimingCodes,
                        #[override_tag(CharacterCode(*b"MLL"))]
                        LocationLookupTable,
                        #[override_tag(CharacterCode(*b"STC"))]
                        SyncedTempoCodes,
                        #[override_tag(CharacterCode(*b"ULT"))]
                        UnsynchronizedLyrics,
                        #[override_tag(CharacterCode(*b"SLT"))]
                        SynchronizedLyrics<SyncedLyricsContent> as SynchronizedLyrics,
                        #[override_tag(CharacterCode(*b"COM"))]
                        Comments,
                        RelativeVolumeAdjustment,
                        #[override_tag(CharacterCode(*b"EQU"))]
                        Equalization,
                        #[override_tag(CharacterCode(*b"REV"))]
                        Reverb,
                        #[override_tag(CharacterCode(*b"PIC"))]
                        AttachedPicture<CharacterCode<3>> as AttachedPicture,
                        #[override_tag(CharacterCode(*b"GEO"))]
                        GeneralObject,
                        #[override_tag(CharacterCode(*b"CNT"))]
                        PlayCounter,
                        #[override_tag(CharacterCode(*b"POP"))]
                        Popularimeter,
                        #[override_tag(CharacterCode(*b"BUF"))]
                        RecommendedBufferSize,
                        EncryptedMetaFrame,
                        #[override_tag(CharacterCode(*b"CRA"))]
                        AudioEncryption,
                        #[override_tag(CharacterCode(*b"LNK"))]
                        LinkedInformation,
                    }
                }

                #[derive(Debug)]
                #[enum_repr(u8)]
                enum EventKind {
                    Padding = 0x0,
                    EndOfInitialSilence = 0x1,
                    IntroStart = 0x2,
                    MainpartStart = 0x3,
                    OutroStart = 0x4,
                    OutroEnd = 0x5,
                    VerseBegin = 0x6,
                    RefrainBegin = 0x7,
                    Interlude = 0x8,
                    ThemeStart = 0x9,
                    Variation = 0xa,
                    KeyChange = 0xb,
                    TimeChange = 0xc,
                    UnwantedNoise = 0xd,

                    AudioEnd = 0xfd,
                    AudioFileEnds = 0xfe,
                }

                #[derive(Debug)]
                #[enum_repr(u8)]
                enum SyncedLyricsContent {
                    Other = 0,
                    Lyrics = 1,
                    TextTranscription = 2,
                    Movement = 3,
                    Events = 4,
                    Chord = 5,
                }

                #[derive(Debug)]
                #[tag(ThreeCC, ThreeCC::new(*b"RVA"))]
                struct RelativeVolumeAdjustment {
                    adjustment: VolumeAdjustment,
                }

                #[derive(Debug)]
                #[tag(ThreeCC, ThreeCC::new(*b"CRM"))]
                struct EncryptedMetaFrame {
                    #[null_terminated_string]
                    owner_ident: String,
                    #[null_terminated_string]
                    content: String,
                    #[payload]
                    encrypted_data: Vec<u8>,
                }
            }
        }

        // specified in https://web.archive.org/web/20261022055645/https://id3.org/id3v2.3.0
        pub mod v3 {
            use super::*;
            atom_parser::make_atom! {
                #[derive(Debug)]
                struct ExtendedHeader {
                    #[payload_size(offset = 6)]
                    size: u32,
                    #[flags(u16)]
                    flags: struct Flags {
                        const CRC = 1 << 0;
                    },
                    padding_size: u32,
                    #[payload]
                    data: Vec<u8>,
                }

                #[derive(Debug)]
                struct Id3v3Tag {
                    #[tag]
                    tag: FourCC,
                    #[payload_length]
                    size: u32,
                    #[flags(u16)]
                    flags: struct Flags {
                        const DISCARD_ALTERED_TAG = 1 << 0;
                        const DISCARD_ALTERED_FRAME = 1 << 1;
                        const READ_ONLY = 1 << 3;
                        const COMPRESSED = 1 << 8;
                        const ENCRYPTED = 1 << 9;
                        const GROUPED = 1 << 10;
                    },
                    #[tagged]
                    kind: enum Tag {
                        #[override_tag(CharacterCode(*b"UFID"))]
                        UniqueFileIdentifier,

                        #[override_tag(CharacterCode(*b"TALB"))]
                        StringData as Title,
                        #[override_tag(CharacterCode(*b"TBPM"))]
                        StringData as Bpm,
                        #[override_tag(CharacterCode(*b"TCOM"))]
                        StringData as Composers,
                        #[override_tag(CharacterCode(*b"TCON"))]
                        StringData as ContentType,
                        #[override_tag(CharacterCode(*b"TCOP"))]
                        StringData as Copyright,
                        #[override_tag(CharacterCode(*b"TDAT"))]
                        StringData as Date,
                        #[override_tag(CharacterCode(*b"TDLY"))]
                        StringData as PlaylistDelay,
                        #[override_tag(CharacterCode(*b"TENC"))]
                        StringData as Encoder,
                        #[override_tag(CharacterCode(*b"TEXT"))]
                        StringData as Writers,
                        #[override_tag(CharacterCode(*b"TFLT"))]
                        StringData as FileType,
                        #[override_tag(CharacterCode(*b"TIME"))]
                        StringData as Time,
                        #[override_tag(CharacterCode(*b"TIT1"))]
                        StringData as ContentGroupDescription,
                        #[override_tag(CharacterCode(*b"TIT2"))]
                        StringData as ContentDescription,
                        #[override_tag(CharacterCode(*b"TIT3"))]
                        StringData as DescriptionRefinement,
                        #[override_tag(CharacterCode(*b"TKEY"))]
                        StringData as InitialKey,
                        #[override_tag(CharacterCode(*b"TLAN"))]
                        StringData as Languages,
                        #[override_tag(CharacterCode(*b"TLEN"))]
                        StringData as DurationMs,
                        #[override_tag(CharacterCode(*b"TMED"))]
                        StringData as MediaType,
                        #[override_tag(CharacterCode(*b"TOAL"))]
                        StringData as OriginalTitle,
                        #[override_tag(CharacterCode(*b"TOFN"))]
                        StringData as OriginalFilename,
                        #[override_tag(CharacterCode(*b"TOLY"))]
                        StringData as OriginalWriters,
                        #[override_tag(CharacterCode(*b"TOPE"))]
                        StringData as OriginalArtists,
                        #[override_tag(CharacterCode(*b"TORY"))]
                        StringData as OriginalReleaseYear,
                        #[override_tag(CharacterCode(*b"TOWN"))]
                        StringData as FileOwner,
                        #[override_tag(CharacterCode(*b"TPE1"))]
                        StringData as LeadArtists,
                        #[override_tag(CharacterCode(*b"TPE2"))]
                        StringData as Band,
                        #[override_tag(CharacterCode(*b"TPE3"))]
                        StringData as Conductor,
                        #[override_tag(CharacterCode(*b"TPE4"))]
                        StringData as Remixers,
                        #[override_tag(CharacterCode(*b"TPOS"))]
                        StringData as PartOfSet,
                        #[override_tag(CharacterCode(*b"TPUB"))]
                        StringData as Publisher,
                        #[override_tag(CharacterCode(*b"TRCK"))]
                        StringData as Track,
                        #[override_tag(CharacterCode(*b"TRDA"))]
                        StringData as RecordingDates,
                        #[override_tag(CharacterCode(*b"TRSN"))]
                        StringData as InternetRadioStationName,
                        #[override_tag(CharacterCode(*b"TRSO"))]
                        StringData as InternetRadioStationOwner,
                        #[override_tag(CharacterCode(*b"TSIZ"))]
                        StringData as Size,
                        #[override_tag(CharacterCode(*b"TSRC"))]
                        StringData as RecordingCode,
                        #[override_tag(CharacterCode(*b"TSSE"))]
                        StringData as EncoderSettings,
                        #[override_tag(CharacterCode(*b"TYER"))]
                        StringData as RecordingYear,
                        #[override_tag(CharacterCode(*b"TXXX"))]
                        StringDataWithDescription as UserDefinedTextFrame,
                        #[tag_pattern(atom_parser::CharacterCode([b'T', b'0'..=b'Z', b'0'..b'Z', b'0'..b'Z']))]
                        #[rebind_tag(atom_parser::CharacterCode<3>, atom_parser::CharacterCode::subslice::<1, 3>)]
                        StringData as GenericTextFrame,


                        #[override_tag(CharacterCode(*b"WCOM"))]
                        UrlData as CommercialWebpage,
                        #[override_tag(CharacterCode(*b"WCOP"))]
                        UrlData as CopyrightWebpage,
                        #[override_tag(CharacterCode(*b"WOAF"))]
                        UrlData as FileWebpage,
                        #[override_tag(CharacterCode(*b"WOAR"))]
                        UrlData as ArtistWebpage,
                        #[override_tag(CharacterCode(*b"WOAS"))]
                        UrlData as AudioSourceWebpage,
                        #[override_tag(CharacterCode(*b"WORS"))]
                        UrlData as InternetRadioStationWebpage,
                        #[override_tag(CharacterCode(*b"WPAY"))]
                        UrlData as PaymentWebpage,
                        #[override_tag(CharacterCode(*b"WPUB"))]
                        UrlData as PublisherWebpage,
                        #[override_tag(CharacterCode(*b"WXXX"))]
                        StringDataWithDescription as UserDefinedUrlFrame,
                        #[tag_pattern(atom_parser::CharacterCode([b'W', b'0'..=b'Z', b'0'..b'Z', b'0'..b'Z']))]
                        #[rebind_tag(atom_parser::CharacterCode<3>, atom_parser::CharacterCode::subslice::<1, 3>)]
                        StringData as GenericUrlFrame,

                        #[override_tag(CharacterCode(*b"IPLS"))]
                        StringData as InvolvedPeopleList,
                        #[override_tag(CharacterCode(*b"MCDI"))]
                        BinaryData as MusicCdIdentifier,
                        #[override_tag(CharacterCode(*b"ETCO"))]
                        EventTimingCodes<EventKind> as EventTimingCodes,
                        #[override_tag(CharacterCode(*b"MLLT"))]
                        LocationLookupTable,
                        #[override_tag(CharacterCode(*b"SYTC"))]
                        SyncedTempoCodes,
                        #[override_tag(CharacterCode(*b"USLT"))]
                        UnsynchronizedLyrics,
                        #[override_tag(CharacterCode(*b"SYLT"))]
                        SynchronizedLyrics<SyncedLyricsContent> as SynchronizedLyrics,
                        #[override_tag(CharacterCode(*b"COMM"))]
                        Comments,
                        RelativeVolumeAdjustment,
                        #[override_tag(CharacterCode(*b"EQUA"))]
                        Equalization,
                        #[override_tag(CharacterCode(*b"RVRB"))]
                        Reverb,
                        #[override_tag(CharacterCode(*b"APIC"))]
                        AttachedPicture<NullTerminatedString> as AttachedPicture,
                        #[override_tag(CharacterCode(*b"GEOB"))]
                        GeneralObject,
                        #[override_tag(CharacterCode(*b"PCNT"))]
                        PlayCounter,
                        #[override_tag(CharacterCode(*b"POPM"))]
                        Popularimeter,
                        #[override_tag(CharacterCode(*b"RBUF"))]
                        RecommendedBufferSize,
                        #[override_tag(CharacterCode(*b"AENC"))]
                        AudioEncryption,
                        #[override_tag(CharacterCode(*b"LINK"))]
                        LinkedInformation,
                        PositionSyncrhonization,
                        TermsOfUse,
                        Ownership,
                        Commercial,
                        EncryptionMethod,
                        GroupIdentification,
                        Private,
                    }
                }

                #[derive(Debug)]
                #[enum_repr(u8)]
                enum EventKind {
                    Padding = 0x0,
                    EndOfInitialSilence = 0x1,
                    IntroStart = 0x2,
                    MainpartStart = 0x3,
                    OutroStart = 0x4,
                    OutroEnd = 0x5,
                    VerseBegin = 0x6,
                    RefrainBegin = 0x7,
                    Interlude = 0x8,
                    ThemeStart = 0x9,
                    Variation = 0xa,
                    KeyChange = 0xb,
                    TimeChange = 0xc,
                    UnwantedNoise = 0xd,
                    SustainedNoise = 0xe,
                    SustainedNoiseEnd = 0xf,
                    IntroEnd = 0x10,
                    MainpartEnd = 0x11,
                    VerseEnd = 0x12,
                    RefrainEnd = 0x13,
                    ThemeEnd = 0x14,

                    AudioEnd = 0xfd,
                    AudioFileEnds = 0xfe,
                }

                #[derive(Debug)]
                #[enum_repr(u8)]
                enum SyncedLyricsContent {
                    Other = 0,
                    Lyrics = 1,
                    TextTranscription = 2,
                    Movement = 3,
                    Events = 4,
                    Chord = 5,
                    Trivia = 6,
                }

                #[derive(Debug)]
                #[tag(FourCC, FourCC::new(*b"RVAD"))]
                struct RelativeVolumeAdjustment {
                    adjustment: VolumeAdjustment,
                }
            }
        }

        // specified in https://github.com/id3/ID3v2.4/blob/master/id3v2.4.0-frames.txt
        pub mod v4 {
            use super::*;
            use atom_parser::FourCC;
            make_atom! {
                #[derive(Debug)]
                struct ExtendedHeader {
                    #[payload_length(offset = 4)]
                    header_size: Id3v2MetadataSize,
                    #[expected(1)]
                    flag_bytes: u8,
                    #[flags(u8)]
                    flags: struct Flags {
                        const RESTRICTIONS = 1 << 4;
                        const CRC = 1 << 5;
                        const UPDATE = 1 << 6;
                    },
                    #[payload]
                    data: Vec<u8>,
                }

                #[derive(Debug)]
                struct Id3v3Tag {
                    #[tag]
                    tag: FourCC,
                    #[payload_length]
                    size: u32,
                    #[flags(u16)]
                    flags: struct Flags {
                        const DATA_LENGTH_INDICATOR = 1 << 0;
                        const UNSYNCHRONIZATION = 1 << 1;
                        const ENCRYPED = 1 << 2;
                        const COMPRESSED = 1 << 3;

                        const GROUPED = 1 << 6;

                        const READ_ONLY = 1 << 12;
                        const DISCARD_ALTERED_FRAME = 1 << 13;
                        const DISCARD_ALTERED_TAG = 1 << 14;
                    },
                    #[tagged]
                    kind: enum Tag {
                        #[override_tag(CharacterCode(*b"UFID"))]
                        UniqueFileIdentifier,

                        #[override_tag(CharacterCode(*b"TIT1"))]
                        StringData as ContentGroupDescription,
                        #[override_tag(CharacterCode(*b"TIT2"))]
                        StringData as ContentDescription,
                        #[override_tag(CharacterCode(*b"TIT3"))]
                        StringData as DescriptionRefinement,
                        #[override_tag(CharacterCode(*b"TALB"))]
                        StringData as Title,
                        #[override_tag(CharacterCode(*b"TOAL"))]
                        StringData as OriginalTitle,
                        #[override_tag(CharacterCode(*b"TRCK"))]
                        StringData as Track,
                        #[override_tag(CharacterCode(*b"TPOS"))]
                        StringData as PartOfSet,
                        #[override_tag(CharacterCode(*b"TSST"))]
                        StringData as Subtitle,
                        #[override_tag(CharacterCode(*b"TSRC"))]
                        StringData as RecordingCode,

                        #[override_tag(CharacterCode(*b"TPE1"))]
                        StringData as LeadArtists,
                        #[override_tag(CharacterCode(*b"TPE2"))]
                        StringData as Band,
                        #[override_tag(CharacterCode(*b"TPE3"))]
                        StringData as Conductor,
                        #[override_tag(CharacterCode(*b"TPE4"))]
                        StringData as Remixers,
                        #[override_tag(CharacterCode(*b"TOPE"))]
                        StringData as OriginalArtists,
                        #[override_tag(CharacterCode(*b"TEXT"))]
                        StringData as Writers,
                        #[override_tag(CharacterCode(*b"TOLY"))]
                        StringData as OriginalWriters,
                        #[override_tag(CharacterCode(*b"TCOM"))]
                        StringData as Composers,
                        #[override_tag(CharacterCode(*b"TMCL"))]
                        StringData as Musician,
                        #[override_tag(CharacterCode(*b"TIPL"))]
                        StringData as InvolvedPeople,
                        #[override_tag(CharacterCode(*b"TENC"))]
                        StringData as Encoder,

                        #[override_tag(CharacterCode(*b"TBPM"))]
                        StringData as Bpm,
                        #[override_tag(CharacterCode(*b"TLEN"))]
                        StringData as DurationMs,
                        #[override_tag(CharacterCode(*b"TKEY"))]
                        StringData as InitialKey,
                        #[override_tag(CharacterCode(*b"TLAN"))]
                        StringData as Languages,
                        #[override_tag(CharacterCode(*b"TCON"))]
                        StringData as ContentType,
                        #[override_tag(CharacterCode(*b"TFLT"))]
                        StringData as FileType,
                        #[override_tag(CharacterCode(*b"TMED"))]
                        StringData as MediaType,
                        #[override_tag(CharacterCode(*b"TMOO"))]
                        StringData as Mood,

                        #[override_tag(CharacterCode(*b"TCOP"))]
                        StringData as Copyright,
                        #[override_tag(CharacterCode(*b"TPRO"))]
                        StringData as ProducedNotice,
                        #[override_tag(CharacterCode(*b"TPUB"))]
                        StringData as Publisher,
                        #[override_tag(CharacterCode(*b"TOWN"))]
                        StringData as FileOwner,
                        #[override_tag(CharacterCode(*b"TRSN"))]
                        StringData as InternetRadioStationName,
                        #[override_tag(CharacterCode(*b"TRSO"))]
                        StringData as InternetRadioStationOwner,

                        #[override_tag(CharacterCode(*b"TOFN"))]
                        StringData as OriginalFilename,
                        #[override_tag(CharacterCode(*b"TDLY"))]
                        StringData as PlaylistDelay,
                        #[override_tag(CharacterCode(*b"TDEN"))]
                        StringData as EncodingTime,
                        #[override_tag(CharacterCode(*b"TDOR"))]
                        StringData as OriginalReleaseTime,
                        #[override_tag(CharacterCode(*b"TDRC"))]
                        StringData as RecordingTime,
                        #[override_tag(CharacterCode(*b"TDRL"))]
                        StringData as ReleaseTime,
                        #[override_tag(CharacterCode(*b"TDTG"))]
                        StringData as TaggingTime,
                        #[override_tag(CharacterCode(*b"TSSE"))]
                        StringData as EncoderSettings,
                        #[override_tag(CharacterCode(*b"TSOA"))]
                        StringData as AlbumSortOrder,
                        #[override_tag(CharacterCode(*b"TSOP"))]
                        StringData as PerformerSortOrder,
                        #[override_tag(CharacterCode(*b"TSOT"))]
                        StringData as TitleSortOrder,
                        #[override_tag(CharacterCode(*b"TXXX"))]
                        StringDataWithDescription as UserDefinedTextFrame,
                        #[tag_pattern(atom_parser::CharacterCode([b'T', b'0'..=b'Z', b'0'..b'Z', b'0'..b'Z']))]
                        #[rebind_tag(atom_parser::CharacterCode<3>, atom_parser::CharacterCode::subslice::<1, 3>)]
                        StringData as GenericTextFrame,


                        #[override_tag(CharacterCode(*b"WCOM"))]
                        UrlData as CommercialWebpage,
                        #[override_tag(CharacterCode(*b"WCOP"))]
                        UrlData as CopyrightWebpage,
                        #[override_tag(CharacterCode(*b"WOAF"))]
                        UrlData as FileWebpage,
                        #[override_tag(CharacterCode(*b"WOAR"))]
                        UrlData as ArtistWebpage,
                        #[override_tag(CharacterCode(*b"WOAS"))]
                        UrlData as AudioSourceWebpage,
                        #[override_tag(CharacterCode(*b"WORS"))]
                        UrlData as InternetRadioStationWebpage,
                        #[override_tag(CharacterCode(*b"WPAY"))]
                        UrlData as PaymentWebpage,
                        #[override_tag(CharacterCode(*b"WPUB"))]
                        UrlData as PublisherWebpage,
                        #[override_tag(CharacterCode(*b"WXXX"))]
                        StringDataWithDescription as UserDefinedUrlFrame,
                        #[tag_pattern(atom_parser::CharacterCode([b'W', b'0'..=b'Z', b'0'..b'Z', b'0'..b'Z']))]
                        #[rebind_tag(atom_parser::CharacterCode<3>, atom_parser::CharacterCode::subslice::<1, 3>)]
                        StringData as GenericUrlFrame,

                        #[override_tag(CharacterCode(*b"MCDI"))]
                        BinaryData as MusicCdIdentifier,
                        #[override_tag(CharacterCode(*b"ETCO"))]
                        EventTimingCodes<EventKind> as EventTimingCodes,
                        #[override_tag(CharacterCode(*b"MLLT"))]
                        LocationLookupTable,
                        #[override_tag(CharacterCode(*b"SYTC"))]
                        SyncedTempoCodes,
                        #[override_tag(CharacterCode(*b"USLT"))]
                        UnsynchronizedLyrics,
                        #[override_tag(CharacterCode(*b"SYLT"))]
                        SynchronizedLyrics<SyncedLyricsContent> as SynchronizedLyrics,
                        #[override_tag(CharacterCode(*b"COMM"))]
                        Comments,
                        RelativeVolumeAdjustment,
                        Equalization,
                        #[override_tag(CharacterCode(*b"RVRB"))]
                        Reverb,
                        #[override_tag(CharacterCode(*b"APIC"))]
                        AttachedPicture<NullTerminatedString> as AttachedPicture,
                        #[override_tag(CharacterCode(*b"GEOB"))]
                        GeneralObject,
                        #[override_tag(CharacterCode(*b"PCNT"))]
                        PlayCounter,
                        #[override_tag(CharacterCode(*b"POPM"))]
                        Popularimeter,
                        #[override_tag(CharacterCode(*b"RBUF"))]
                        RecommendedBufferSize,
                        #[override_tag(CharacterCode(*b"AENC"))]
                        AudioEncryption,
                        #[override_tag(CharacterCode(*b"LINK"))]
                        LinkedInformation,
                        PositionSyncrhonization,
                        TermsOfUse,
                        Ownership,
                        Commercial,
                        EncryptionMethod,
                        GroupIdentification,
                        Private,

                        Signature,
                        AudioSeek,
                        AudioSeekPointIndex,
                    }
                }

                #[derive(Debug)]
                #[enum_repr(u8)]
                enum EventKind {
                    Padding = 0x0,
                    EndOfInitialSilence = 0x1,
                    IntroStart = 0x2,
                    MainpartStart = 0x3,
                    OutroStart = 0x4,
                    OutroEnd = 0x5,
                    VerseBegin = 0x6,
                    RefrainBegin = 0x7,
                    Interlude = 0x8,
                    ThemeStart = 0x9,
                    Variation = 0xa,
                    KeyChange = 0xb,
                    TimeChange = 0xc,
                    UnwantedNoise = 0xd,
                    SustainedNoise = 0xe,
                    SustainedNoiseEnd = 0xf,
                    IntroEnd = 0x10,
                    MainpartEnd = 0x11,
                    VerseEnd = 0x12,
                    RefrainEnd = 0x13,
                    ThemeEnd = 0x14,
                    ProfanityStart = 0x15,
                    ProfanityEnd = 0x16,

                    AudioEnd = 0xfd,
                    AudioFileEnds = 0xfe,
                }

                #[derive(Debug)]
                #[enum_repr(u8)]
                enum SyncedLyricsContent {
                    Other = 0,
                    Lyrics = 1,
                    TextTranscription = 2,
                    Movement = 3,
                    Events = 4,
                    Chord = 5,
                    Trivia = 6,
                    WebpageUrl = 7,
                    ImageUrl = 8,
                }

                #[derive(Debug)]
                #[tag(FourCC, FourCC::new(*b"RVA2"))]
                struct RelativeVolumeAdjustment {
                    #[null_terminated_string]
                    identifier: String,
                    #[trailing_array]
                    channels: ChannelVolumeAdjustment,
                }

                #[derive(Debug)]
                struct ChannelVolumeAdjustment {
                    channel: Channel,
                    volume_adjustment: i16,
                    peak_bit_width: core::num::NonZero<u8>,
                    #[payload(u8, peak_bit_width.get().div_ceil(8))]
                    peak: Vec<u8>,
                }

                #[derive(Debug)]
                #[enum_repr(u8)]
                enum Channel {
                    Other = 0,
                    Master = 1,
                    FrontRight = 2,
                    FrontLeft = 3,
                    BackRight = 4,
                    BackLeft = 5,
                    FrontCenter = 6,
                    BackCenter = 7,
                    Subwoofer = 8,
                }

                #[derive(Debug)]
                #[tag(FourCC, FourCC::new(*b"EQU2"))]
                struct Equalization {
                    interpolation: InterpolationMethod,
                    #[null_terminated_string]
                    identifier: String,
                    #[trailing_array]
                    curve_points: AdjustmentPoint,
                }

                #[derive(Debug)]
                #[enum_repr(u8)]
                enum InterpolationMethod {
                    Band = 0,
                    Linear = 1,
                }

                #[derive(Debug)]
                struct AdjustmentPoint {
                    frequency: u16,
                    volume_adjustment: i16,
                }

                #[derive(Debug)]
                #[tag(FourCC, FourCC::new(*b"SIGN"))]
                struct Signature {
                    group: u8,
                    #[payload]
                    signature: Vec<u8>,
                }

                #[derive(Debug)]
                #[tag(FourCC, FourCC::new(*b"SEEK"))]
                struct AudioSeek {
                    min_offset_to_next_tag: u32,
                }

                #[derive(Debug)]
                #[tag(FourCC, FourCC::new(*b"ASPI"))]
                struct AudioSeekPointIndex {
                    indexed_data_start: Id3v2TagSize,
                    indexed_data_len: Id3v2TagSize,
                    index_point_count: u16,
                    index_point_bit_width: core::num::NonZero<u8>,
                    // layout dependent on bit width
                    #[payload]
                    fractions: Vec<u8>,
                }
            }
        }
    }

    impl Id3V2TagVersion {
        pub fn supports_extended_header(&self) -> bool {
            matches!(self, Self::V3 | Self::V4)
        }
    }

    make_atom! {
        #[derive(Debug)]
        struct Id3V1StringEntry {
            // this is most likely null terminated
            string: Bytes<30>,
        }
        #[derive(Debug)]
        struct Id3V1Comment {
            // if bytes[28] == 0x0 && bytes[29] !=0, then byte 29 is the track num (id3v1.1)
            // otherwise its just the rest of the comment (id3v1.0)
            bytes: Bytes<30>,
        }

        // note: this order is reversed, since that is the order that it appears when reading
        // backwards
        #[derive(Debug)]
        struct Id3V1Tag {
            genre: u8,
            comment: Id3V1Comment,
            year: CharacterCode<4>,
            album: Id3V1StringEntry,
            artist: Id3V1StringEntry,
            title: Id3V1StringEntry,
            #[expected(*b"TAG")]
            ident: Bytes<3>,
        }

        #[derive(Debug)]
        struct Id3V1ExtendedStringEntry {
            extension: Bytes<60>,
        }

        #[derive(Debug)]
        #[enum_repr(u8)]
        enum Id3V1ExtendedTagSpeed {
            Unset = 0,
            Slow = 1,
            Medium = 2,
            Fast = 3,
            Hardcore = 4,
        }

        #[derive(Debug)]
        struct Id3V1ExtendedTime {
            // formatted as mmm:ss
            time: Bytes<6>,
        }

        // note: order is reversed
        #[derive(Debug)]
        struct Id3V1ExtendedTag {
            end_time: Id3V1ExtendedTime,
            start_time: Id3V1ExtendedTime,
            genre: Id3V1StringEntry,
            speed: Id3V1ExtendedTagSpeed,
            album: Id3V1ExtendedStringEntry,
            artist: Id3V1ExtendedStringEntry,
            title: Id3V1ExtendedStringEntry,
            #[expected(*b"TAG+")]
            ident: Bytes<4>,
        }
    }

    pub mod lyrics {
        use super::*;
        pub mod v1 {
            #[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
            fn take_lyrics3v1_until_start(bytes: &[u8; 11]) -> bool {
                matches!(bytes, b"LYRICSBEGIN")
            }

            use super::*;
            make_atom! {
                #[derive(Debug)]
                struct Id3V1Lyrics3V1Tag {
                    #[expected(*b"LYRICSEND")]
                    ident: Bytes<9>,

                    data: Id3V1Lyrics3V1TagData,

                    #[expected(*b"LYRICSBEGIN")]
                    ident: Bytes<11>
                }

                #[derive(Debug)]
                struct Id3V1Lyrics3V1TagData {
                    #[payload(until = take_lyrics3v1_until_start, advance_after_predicate = true, window_size = 11)]
                    lyrics_v1: Vec<u8>,
                }
            }
        }

        // specified in https://web.archive.org/web/20260513124049/https://www.id3.org/Lyrics3v2
        pub mod v2 {
            use super::*;
            type ThreeCC = CharacterCode<3>;
            make_atom! {
                #[derive(Debug)]
                struct Id3V1Lyrics3V2Tag {
                    #[expected(*b"LYRICS200")]
                    ident: Bytes<9>,

                    data: Id3V1Lyrics3V2TagData,

                    #[expected(*b"LYRICSBEGIN")]
                    ident: Bytes<11>,
                }

                #[derive(Debug)]
                struct Id3V1Lyrics3V2TagData {
                    #[payload_length(offset = 11)]
                    size: Lyrics3V2Size,
                    #[payload]
                    lyrics_tags: Vec<u8>,
                }

                #[derive(Debug)]
                struct Lyric3v2Tag {
                    #[tag]
                    tag: ThreeCC,
                    #[payload_length]
                    size: Lyrics3V2Size,
                    #[tagged]
                    tag: enum Tag {
                        Indications,
                        #[override_tag(CharacterCode(*b"LYR"))]
                        StringData as Lyrics,
                        #[override_tag(CharacterCode(*b"INF"))]
                        StringData as AdditionalInformation,
                        #[override_tag(CharacterCode(*b"AUT"))]
                        StringData as Author,
                        #[override_tag(CharacterCode(*b"EAL"))]
                        StringData as ExtendedAlbumName,
                        #[override_tag(CharacterCode(*b"EAR"))]
                        StringData as ExtendedArtistName,
                        #[override_tag(CharacterCode(*b"ETT"))]
                        StringData as ExtendedTrackTitle,
                        #[override_tag(CharacterCode(*b"IMG"))]
                        StringData as ImageLink,
                    }
                }

                #[derive(Debug)]
                #[tag(ThreeCC, ThreeCC::new(*b"IND"))]
                struct Indications {
                    lyrics_present: StringEncodedBool,
                    lyrics_contain_timestamps: StringEncodedBool,
                    inhibit_random_track_selection: StringEncodedBool,
                }

                #[derive(Debug)]
                struct StringData {
                    #[payload]
                    text: String,
                }
            }

            struct MapStringEncodedBool;
            impl atom_parser::TryMapOnce for MapStringEncodedBool {
                type Input = u8;
                type Output = bool;
                fn try_map<O: atom_parser::Offset, R: atom_parser::Readable<O>>(
                    data: <u8 as atom_parser::Parsed>::Output<O>,
                    _: &R,
                ) -> Result<bool, atom_parser::ParseError> {
                    Ok(match data {
                        b'0' => false,
                        b'1' => true,
                        _ => return Err(atom_parser::ParseError::UnexpectedValue),
                    })
                }
            }
            type StringEncodedBool = atom_parser::TryMap<MapStringEncodedBool>;
        }
    }

    struct MapId3v2MetadataSize;
    impl atom_parser::MapOnce for MapId3v2MetadataSize {
        type Input = Bytes<4>;
        type Output = u32;

        fn map<O: atom_parser::Offset>(arg: <Bytes<4> as atom_parser::Parsed>::Output<O>) -> u32 {
            let [b0, b1, b2, b3] = arg;
            (b3 as u32) | ((b2 as u32) << 7) | ((b1 as u32) << 14) | ((b0 as u32) << 21)
        }
    }
    type Id3v2MetadataSize = atom_parser::Map<MapId3v2MetadataSize>;
}

// apev1 & apev2 have the same general layout,
// with the main difference being support for headers,
// more encoding options, & use the flags
pub mod ape {
    use super::*;
    make_atom! {
        #[derive(Debug)]
        #[enum_repr(u32)]
        enum ApeTagVersion {
            V1 = 1000,
            V2 = 2000,
        }

        #[bitfield_repr(u32)]
        struct ApeTagFlags {
            #[flag]
            read_only: bool,
            #[enum_bits(2)]
            content_type: enum ContentType {
                Utf8 = 0,
                Binary = 1,
                ExternalLocator = 2,
            },
            #[reserved]
            #[bits(26)]
            reserved: u32,
            #[flag]
            is_header: bool,
            #[flag]
            has_no_footer: bool,
            #[flag]
            has_header: bool,
        }

        #[derive(Debug)]
        #[endianess(little)]
        struct ApeTagHeader {
            #[expected(*b"APETAGEX")]
            ident: Bytes<8>,
            version: ApeTagVersion,
            #[payload_length(offset = 32)]
            size: u32,
            item_count: u32,
            flags: ApeTagFlags,
            #[reserved]
            reserved: Bytes<8>,
            #[payload]
            tags: Vec<ApeTag>,
        }

        // note: order is reversed
        #[derive(Debug)]
        #[endianess(little)]
        struct ApeTagFooter {
            #[reserved]
            reserved: Bytes<8>,
            flags: ApeTagFlags,
            item_count: u32,
            #[payload_length(offset = 32)]
            size: u32,
            version: ApeTagVersion,
            #[expected(*b"APETAGEX")]
            ident: Bytes<8>,
            #[payload]
            tags: Vec<ApeTag>
        }

        #[derive(Debug)]
        #[endianess(little)]
        struct ApeTag {
            #[payload_length]
            len: u32,
            flags: ApeTagFlags,
            #[null_terminated_string]
            key: String,
            #[payload]
            value: Vec<u8>,
        }
    }
}

#[derive(Debug)]
pub struct HeaderTags<O> {
    pub id3: Option<id3::Id3V2TagHeader<O>>,
    pub ape: Option<ape::ApeTagHeader<O>>,
}

struct MapLyrics3V2Size;

impl atom_parser::TryMapOnce for MapLyrics3V2Size {
    type Input = Bytes<6>;
    type Output = u32;
    fn try_map<O: atom_parser::Offset, R: atom_parser::Readable<O>>(
        data: <Bytes<6> as atom_parser::Parsed>::Output<O>,
        _: &R,
    ) -> Result<u32, atom_parser::ParseError> {
        let mut sum = 0u32;
        for byte in data {
            if !(b'0'..b'9').contains(&byte) {
                return Err(atom_parser::ParseError::UnexpectedValue);
            }
            // cannot overflow, since max is 10^6 - 1 < 2^32 - 1
            sum *= 10;
            sum += (byte - b'0') as u32;
        }
        Ok(sum)
    }
}

type Lyrics3V2Size = atom_parser::TryMap<MapLyrics3V2Size>;

#[derive(Debug)]
pub enum Lyrics3<O> {
    V1(id3::lyrics::v1::Id3V1Lyrics3V1Tag<O>),
    V2(id3::lyrics::v2::Id3V1Lyrics3V2Tag<O>),
}

#[derive(Debug)]
pub struct FooterTags<O> {
    pub id3v1: Option<(id3::Id3V1Tag<O>, Option<id3::Id3V1ExtendedTag<O>>)>,
    pub id3v2: Option<id3::Id3V2TagFooter<O>>,
    pub lyrics: Option<Lyrics3<O>>,
    pub ape: Option<ape::ApeTagFooter<O>>,
}

#[derive(Debug)]
pub struct Mp3Tags<O> {
    pub header: HeaderTags<O>,
    pub footer: FooterTags<O>,
}

#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
enum HeaderTagKind {
    Ape,
    Id3,
}

#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
impl HeaderTagKind {
    fn from_bytes(bytes: &[u8; 8]) -> Option<Self> {
        match bytes {
            b"APETAGEX" => Some(Self::Ape),
            [b'I', b'D', b'3', ..] => Some(Self::Id3),
            _ => return None,
        }
    }
}

#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
enum FooterTagKind {
    Ape,
    Id3,
    LyricsV1,
    LyricsV2,
}

#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
impl FooterTagKind {
    fn from_bytes(bytes: &[u8; 32]) -> Option<Self> {
        if matches!(bytes.first_chunk().unwrap(), b"APETAGEX") {
            Some(FooterTagKind::Ape)
        } else if matches!(
            bytes.last_chunk::<10>().unwrap().first_chunk().unwrap(),
            b"3DI"
        ) {
            Some(FooterTagKind::Id3)
        } else if matches!(bytes.last_chunk().unwrap(), b"LYRICSEND") {
            Some(FooterTagKind::LyricsV1)
        } else if matches!(bytes.last_chunk().unwrap(), b"LYRICS200") {
            Some(FooterTagKind::LyricsV2)
        } else {
            None
        }
    }
}

#[cfg(feature = "sync_parsing")]
mod sync {
    pub use super::*;
    pub fn parse_tags<
        O: atom_parser::Offset,
        R: atom_parser::BackwardsReader<O> + atom_parser::SwapOffsets<O>,
        P: atom_parser::Options,
    >(
        r: &mut R,
        opts: P,
    ) -> Result<(Mp3Tags<O>, atom_parser::Extent<O, O>), atom_parser::ParseError> {
        use atom_parser::Readable;
        let (footer, len) = parse_footer_tags(r, &opts)?;
        let mut r = atom_parser::TrailingReader::new(r, len);
        let header = parse_header_tags(&mut r, &opts)?;
        let extent = r.extent();
        Ok((Mp3Tags { header, footer }, extent))
    }

    pub fn parse_footer_tags<
        O: atom_parser::Offset,
        R: atom_parser::BackwardsReader<O> + atom_parser::SwapOffsets<O>,
        P: atom_parser::Options,
    >(
        r: &mut R,
        opts: P,
    ) -> Result<(FooterTags<O>, O), atom_parser::ParseError> {
        use atom_parser::{Parse, Readable, Reader};

        let mut r = atom_parser::BacktrackReader::from_end(r);
        let mut id3v1 = None;
        if r.peek::<_, _, 128>(|bytes| matches!(bytes.first_chunk().unwrap(), b"TAG"))? {
            println!("have tag");
            let v1 = id3::Id3V1Tag::parse(&mut r, &opts)?;
            println!("parsed tag");
            let mut id3v1_extended = None;
            if r.peek::<_, _, 227>(|bytes| matches!(bytes.first_chunk().unwrap(), b"TAG+"))? {
                id3v1_extended = Some(id3::Id3V1ExtendedTag::parse(&mut r, &opts)?);
            }
            id3v1 = Some((v1, id3v1_extended));
        }

        let mut id3v2 = None;
        let mut ape = None;
        let mut lyrics = None;

        loop {
            match r.peek(FooterTagKind::from_bytes)? {
                Some(FooterTagKind::Ape) => {
                    if ape.is_some() {
                        panic!("duplicate ape tags")
                    }
                    ape = Some(ape::ApeTagFooter::parse(&mut r, &opts)?);
                }
                Some(FooterTagKind::Id3) => {
                    if id3v2.is_some() {
                        panic!("duplicate id3v2 tags")
                    }
                    id3v2 = Some(id3::Id3V2TagFooter::parse(&mut r, &opts)?);
                }
                Some(FooterTagKind::LyricsV1) => {
                    if lyrics.is_some() {
                        panic!("duplicate lyrics tags")
                    }
                    lyrics = Some(Lyrics3::V1(id3::lyrics::v1::Id3V1Lyrics3V1Tag::parse(
                        &mut r, &opts,
                    )?));
                }
                Some(FooterTagKind::LyricsV2) => {
                    if lyrics.is_some() {
                        panic!("duplicate lyrics tags")
                    }
                    lyrics = Some(Lyrics3::V2(id3::lyrics::v2::Id3V1Lyrics3V2Tag::parse(
                        &mut r, &opts,
                    )?));
                }
                None => break,
            }
        }

        let len = r.remaining_size();

        Ok((
            FooterTags {
                id3v1,
                id3v2,
                ape,
                lyrics,
            },
            len,
        ))
    }

    pub fn parse_header_tags<
        O: atom_parser::Offset,
        R: atom_parser::Reader<O>,
        P: atom_parser::Options,
    >(
        reader: &mut R,
        opts: &P,
    ) -> Result<HeaderTags<O>, atom_parser::ParseError> {
        let mut id3 = None;
        let mut ape = None;

        use atom_parser::Parse;
        loop {
            match reader.peek(HeaderTagKind::from_bytes)? {
                Some(HeaderTagKind::Ape) => {
                    if ape.is_some() {
                        panic!("duplicate ape header tags")
                    }
                    ape = Some(ape::ApeTagHeader::parse(reader, opts)?);
                }
                Some(HeaderTagKind::Id3) => {
                    if id3.is_some() {
                        panic!("duplicate id3 header tags")
                    }
                    id3 = Some(id3::Id3V2TagHeader::parse(reader, opts)?);
                }
                None => break,
            }
        }
        Ok(HeaderTags { ape, id3 })
    }
}
#[cfg(feature = "sync_parsing")]
pub use sync::*;

#[cfg(feature = "async_parsing")]
mod not_sync {
    pub use super::*;
    pub async fn parse_tags_async<
        O: atom_parser::Offset + Unpin,
        R: atom_parser::BackwardsPollReader<O> + atom_parser::SwapOffsets<O> + Unpin,
        P: atom_parser::Options + Unpin,
    >(
        r: &mut R,
        opts: P,
    ) -> Result<(Mp3Tags<O>, atom_parser::Extent<O, O>), atom_parser::ParseError> {
        use atom_parser::Readable;
        let (footer, len) = parse_footer_tags_async(r, &opts).await?;
        let mut r = atom_parser::TrailingReader::new(r, len);
        let header = parse_header_tags_async(&mut r, &opts).await?;
        let extent = r.extent();
        Ok((Mp3Tags { header, footer }, extent))
    }

    pub async fn parse_footer_tags_async<
        O: atom_parser::Offset + Unpin,
        R: atom_parser::BackwardsPollReader<O> + atom_parser::SwapOffsets<O> + Unpin,
        P: atom_parser::Options + Unpin,
    >(
        r: &mut R,
        opts: P,
    ) -> Result<(FooterTags<O>, O), atom_parser::ParseError> {
        use atom_parser::{AsyncParse, AsyncReader, Readable};

        let mut r = atom_parser::BacktrackReader::from_end(r);
        let mut id3v1 = None;
        if r.async_peek::<_, _, 128>(|bytes| matches!(bytes.first_chunk().unwrap(), b"TAG"))
            .await?
        {
            println!("have tag");
            let v1 = id3::Id3V1Tag::parse_async(&mut r, &opts).await?;
            println!("parsed tag");
            let mut id3v1_extended = None;
            if r.async_peek::<_, _, 227>(|bytes| matches!(bytes.first_chunk().unwrap(), b"TAG+"))
                .await?
            {
                id3v1_extended = Some(id3::Id3V1ExtendedTag::parse_async(&mut r, &opts).await?);
            }
            id3v1 = Some((v1, id3v1_extended));
        }

        let mut id3v2 = None;
        let mut ape = None;
        let mut lyrics = None;

        loop {
            match r.async_peek(FooterTagKind::from_bytes).await? {
                Some(FooterTagKind::Ape) => {
                    if ape.is_some() {
                        panic!("duplicate ape tags")
                    }
                    ape = Some(ape::ApeTagFooter::parse_async(&mut r, &opts).await?);
                }
                Some(FooterTagKind::Id3) => {
                    if id3v2.is_some() {
                        panic!("duplicate id3v2 tags")
                    }
                    id3v2 = Some(id3::Id3V2TagFooter::parse_async(&mut r, &opts).await?);
                }
                Some(FooterTagKind::LyricsV1) => {
                    if lyrics.is_some() {
                        panic!("duplicate lyrics tags")
                    }
                    lyrics = Some(Lyrics3::V1(
                        id3::lyrics::v1::Id3V1Lyrics3V1Tag::parse_async(&mut r, &opts).await?,
                    ));
                }
                Some(FooterTagKind::LyricsV2) => {
                    if lyrics.is_some() {
                        panic!("duplicate lyrics tags")
                    }
                    lyrics = Some(Lyrics3::V2(
                        id3::lyrics::v2::Id3V1Lyrics3V2Tag::parse_async(&mut r, &opts).await?,
                    ));
                }
                None => break,
            }
        }

        let len = r.remaining_size();

        Ok((
            FooterTags {
                id3v1,
                id3v2,
                ape,
                lyrics,
            },
            len,
        ))
    }

    pub async fn parse_header_tags_async<
        O: atom_parser::Offset + Unpin,
        R: atom_parser::PollReader<O> + Unpin,
        P: atom_parser::Options + Unpin,
    >(
        reader: &mut R,
        opts: &P,
    ) -> Result<HeaderTags<O>, atom_parser::ParseError> {
        let mut id3 = None;
        let mut ape = None;

        use atom_parser::{AsyncParse, AsyncReader};
        loop {
            match reader.async_peek(HeaderTagKind::from_bytes).await? {
                Some(HeaderTagKind::Ape) => {
                    if ape.is_some() {
                        panic!("duplicate ape header tags")
                    }
                    ape = Some(ape::ApeTagHeader::parse_async(reader, opts).await?);
                }
                Some(HeaderTagKind::Id3) => {
                    if id3.is_some() {
                        panic!("duplicate id3 header tags")
                    }
                    id3 = Some(id3::Id3V2TagHeader::parse_async(reader, opts).await?);
                }
                None => break,
            }
        }
        Ok(HeaderTags { ape, id3 })
    }
}
#[cfg(feature = "async_parsing")]
pub use not_sync::*;
