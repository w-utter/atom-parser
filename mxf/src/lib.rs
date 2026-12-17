use atom_parser::make_atom;

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
mod length;

make_atom! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct Key([u8; 16]);

    #[derive(Debug)]
    struct Klv {
        #[tag]
        key: Key,
        #[payload_length]
        length: length::Length,
        #[tagged]
        value: enum Value {
            RandomIndexPack,
            PrimerPack,

            #[tag_pattern(Key([0x06, 0x0e, 0x2b, 0x34, 0x02, 0x05, 0x01, _, 0x0d, 0x01, 0x02, 0x01, 0x01, 0x02..=0x04, 0x01..=0x04, 0x00]))]
            #[rebind_tag((Version, PartitionPackKind, PartitionPackStatus), partition_pack_key)]
            PartitionPack,

            #[tag_pattern(Key([0x06, 0x0e, 0x2b, 0x34, 0x02, 0x53 | 0x13, 0x01, _, 0x0d, 0x01, 0x01, 0x01, 0x01, 0x01, _, 0x00]))]
            #[rebind_tag((Version, RegistryDesignator, MetadataSet), structural_metadata_key)]
            StructuralMetadataSet,
            #[tag_pattern(Key([0x06, 0x0e, 0x2b, 0x34, 0x02, 0x7f, 0x01, _, 0x0d, 0x01, 0x01, 0x01, 0x01, 0x01, _, 0x00]))]
            #[rebind_tag((Version, AbstractMetadataGroup), abstract_metadata_key)]
            AbstractStructuralMetadataGroup,
            #[tag_pattern(Key([0x06, 0x0e, 0x2b, 0x34, 0x04, 0x01, 0x01, _, 0x0d, 0x01, 0x06, 0x01, _, _, _, _]))]
            #[rebind_tag((Version, ApplicationSpecific), application_metadata_key)]
            ApplicationSpecificMetadata,
            #[tag_pattern(Key([0x06, 0x0e, 0x2b, 0x34, 0x02, 0x53 | 0x13, 0x01, _, 0x0d, 0x01, 0x04, 0x01, _, _, _, _]))]
            #[rebind_tag((Version, RegistryDesignator, DescriptiveMetadataInfo), descriptive_metadata_key)]
            DescriptiveMetadata,

            #[tag_pattern(Key([0x06, 0x0e, 0x2b, 0x34, 0x02, 0x53 | 0x13, 0x01, 0x01, 0x0d, 0x01, 0x02, 0x01, 0x01, 0x10, 0x01, 0x00]))]
            #[rebind_tag(RegistryDesignator, index_table_key)]
            IndexTable,

            Fill,

            #[tag_pattern(Key([0x06, 0x0e, 0x2b, 0x34, 0x02, 0x43 | 0x53 | 0x5b | 0x13 | 0x05 | 0x44 | 0x04, 0x01, _, 0x0d, 0x01, 0x03, 0x01, 0x04 | 0x14, _, _, _]))]
            #[rebind_tag((RegistryDesignator, Version, ItemCompatibility, SystemItemIdentifier), system_item_key)]
            SystemItem,

            #[tag_pattern(Key([0x06, 0x0e, 0x2b, 0x34, 0x01, 0x02, 0x01, _, 0x0d, 0x01, 0x03, 0x01, 0x05 | 0x06 | 0x07 | 0x15 | 0x16 | 0x17 | 0x18, _, _, _]))]
            #[rebind_tag((Version, EssenceType, EssenceData), essence_key)]
            Essence,
            #[tag_pattern(Key([0x06, 0x0e, 0x2b, 0x34, 0x04, 0x01, 0x01, _, 0x0d, 0x01, 0x03, 0x01, 0x02, _, _, _]))]
            #[rebind_tag((Version, EssenceContainerInfo), essence_container_key)]
            EssenceContainerLabel,
        }
    }

    #[derive(Debug)]
    struct RunIn {
        #[payload(until = take_run_in_until_partition_pack, advance_after_predicate = false, window_size = 11)]
        bytes: Vec<u8>,
    }

    #[derive(Debug)]
    struct MxfFile {
        run_in: RunIn,
        #[trailing_array]
        values: Klv,
    }
}

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
fn take_run_in_until_partition_pack(bytes: &[u8; 11]) -> bool {
    matches!(
        bytes,
        [
            0x06,
            0x0e,
            0x2b,
            0x34,
            0x02,
            0x05,
            0x01,
            _,
            0x0d,
            0x01,
            0x02
        ]
    )
}

make_atom! {
    #[derive(Debug)]
    #[tag(Key, Key([0x06, 0x0e, 0x2b, 0x34, 0x02, 0x05, 0x01, 0x01, 0x0d, 0x01, 0x02, 0x01, 0x01, 0x11, 0x01, 0x00]))]
    struct RandomIndexPack {
        #[trailing_array(u64, <__Offset as TryInto<u64>>::try_into(reader.remaining_size()).map_err(|_| atom_parser::ParseError::IntegerConversion(atom_parser::TryFromIntError)).unwrap() - 4)]
        entries: PartitionArrayEntry,
        // trailing 'len' field that isnt used here
        // len: u32,
    }

    struct PartitionArrayEntry {
        body_sid: u32,
        byte_offset: u64,
    }
}

make_atom! {
    #[derive(Debug)]
    struct Version(u8);

    #[derive(Debug)]
    struct OperationalPattern {
        #[expected([0x06, 0x0e, 0x2b, 0x34, 0x04, 0x01, 0x01])]
        expected1: [u8; 7],
        version: Version,
        #[expected([0x0d, 0x01, 0x02, 0x01])]
        expected2: [u8; 4],
        item_complexity: OpPatternItemComplexity,
        package_complexity: OpPatternPackageComplexity,
        qualifier: OpPatternQualifierBits,
        op_documents_spec: u8,
    }

    #[derive(Debug)]
    #[enum_repr(u8)]
    enum OpPatternItemComplexity {
        SingleItem = 0x01,
        Playlist = 0x02,
        Edit = 0x03,
    }

    #[derive(Debug)]
    #[enum_repr(u8)]
    enum OpPatternPackageComplexity {
        Single = 0x01,
        Ganged = 0x02,
        Alternate = 0x03,
    }

    #[bitfield_repr(u8)]
    struct OpPatternQualifierBits {
        #[reserved]
        #[bits(1)]
        value: u8,
        #[flag]
        external_essence: bool,
        #[flag]
        cannot_stream: bool,
        #[flag]
        multi_track: bool,
        #[reserved]
        #[bits(4)]
        reserved: u8,
    }

    #[derive(Debug)]
    struct UniversalLabel([u8; 16]);
}

make_atom! {
    struct Batched<T, const EXPECTED_SIZE: u32> {
        elem_count: u32,
        //#[expected(EXPECTED_SIZE)]
        size: u32,
        #[trailing_array(u32, elem_count * size)]
        batch: T,
    }
}

impl<T: atom_parser::Parsed, const N: u32, O: core::fmt::Debug> core::fmt::Debug
    for Batched<T, N, O>
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Batched")
            .field("count", &self.elem_count)
            .field("batch", &self.batch)
            .finish()
    }
}

make_atom! {
    #[derive(Debug)]
    struct PartitionPack {
        major_version: u16,
        minor_version: u16,
        kag_size: u32,
        this_partition: u64,
        previous_partition: u64,
        footer_partition: u64,
        header_byte_count: u64,
        index_byte_count: u64,
        index_sid: u32,
        body_offset: u64,
        body_sid: u32,
        op_pattern: OperationalPattern,
        elements: Batched<UniversalLabel, 16>,
    }

    #[derive(Debug)]
    #[enum_repr(u8)]
    enum PartitionPackStatus {
        OpenAndIncomplete = 0x01,
        ClosedAndIncomplete = 0x02,
        OpenAndComplete = 0x03,
        ClosedAndComplete = 0x04,
    }

    #[derive(Debug)]
    #[enum_repr(u8)]
    enum PartitionPackKind {
        Header = 0x02,
        BodyPartition = 0x03,
        Footer = 0x04,
    }
}

make_atom! {
    #[derive(Debug)]
    #[enum_repr(u8)]
    enum RegistryDesignator {
        // local sets (6.3.5)
        LocalU8 = 0x43,
        LocalU16 = 0x53,
        LocalU32 = 0x5B,
        LocalBerEncoded = 0x13,
        // variable length packs (6.3.6)
        VbeU16 = 0x44,
        VbeBerEncoded = 0x04,
        // fixed/defined length
        DefinedLength = 0x05,
    }

    #[derive(Debug)]
    struct StructuralMetadataSet {
        #[payload]
        metadata: Vec<u8>
    }

    #[derive(Debug)]
    #[enum_repr(u8)]
    enum  MetadataSet {
        Preface = 0x2f,
        Identification = 0x30,
        ContentStorage = 0x18,
        EssenceContainerData = 0x23,
        MaterialPackage = 0x36,
        SourcePackage = 0x37,
        TimelineTrack = 0x3b,
        EventTrack = 0x39,
        StaticTrack = 0x3a,
        Sequence = 0x0f,
        SourceClip = 0x11,
        TimecodeComponent = 0x14,
        DmSegment = 0x41,
        DmSourceClip = 0x45,
        Filler = 0x09,
        PackageMarkerObject = 0x60,
        FileDescriptor = 0x25,
        GenericPictureEssenceDescriptor = 0x27,
        CdciEssenceDescriptor = 0x28,
        RgbaEssenceDescriptor = 0x29,
        GenericSoundEssenceDescriptor = 0x42,
        GenericDataEssenceDescriptor = 0x43,
        MultipleDescriptor = 0x44,
        NetworkLocator = 0x32,
        TextLocator = 0x33,
        ApplicationPlugIn = 0x61,
        ApplicationReferenced = 0x61,
    }

    #[derive(Debug)]
    struct AbstractStructuralMetadataGroup {
        #[payload]
        metadata: Vec<u8>
    }

    #[derive(Debug)]
    #[enum_repr(u8)]
    enum AbstractMetadataGroup {
        Interchange = 0x01,
        GenericPackage = 0x34,
        GenericDescriptor = 0x24,
        SubDescriptor = 0x59,
        GenericTrack = 0x38,
        StructuralComponent = 0x02,
        Segment = 0x03,
        Event = 0x06,
        CommentMarker = 0x08,
        ApplicationObject = 0x66,
        FileDescriptor = 0x25,
    }

    #[derive(Debug)]
    struct ApplicationSpecificMetadata {
        #[payload]
        metadata: Vec<u8>
    }

    #[derive(Debug)]
    struct DescriptiveMetadata  {
        #[payload]
        metadata: Vec<u8>
    }
}

make_atom! {
    #[derive(Debug)]
    #[enum_repr(u8)]
    enum ItemCompatibility {
        Cp = 0x04,
        Gc = 0x14,
    }

    #[derive(Debug)]
    struct SystemItem {
        #[payload]
        bytes: Vec<u8>,
    }
}

make_atom! {
    #[derive(Debug)]
    #[enum_repr(u8)]
    enum EssenceType {
        CpPicture = 0x05,
        CpSound = 0x06,
        CpData = 0x07,
        GcPicture = 0x15,
        GcSound = 0x16,
        GcData = 0x17,
        GcCompound = 0x18,
    }

    #[derive(Debug)]
    struct MediaElement {
        #[payload]
        bytes: Vec<u8>,
    }
}

#[derive(Debug)]
pub struct EssenceContainerInfo {
    pub mapping_kind: u8,
    pub application_specific_1: u8,
    pub application_specific_2: u8,
}

make_atom! {
    #[derive(Debug)]
    struct Essence {
        #[payload]
        bytes: Vec<u8>,
    }

    #[derive(Debug)]
    struct EssenceContainerLabel {
        #[payload]
        bytes: Vec<u8>,
    }
}

make_atom! {
    #[derive(Debug)]
    struct IndexTable {
        #[payload]
        bytes: Vec<u8>,
    }

    #[derive(Debug)]
    struct DeltaEntry {
        pos_table_idx: i8,
        slice_number: u8,
        element_data: u32,
    }
}

macro_rules! local_tagged_enum {
    ($name:ident, <$($len_ty:ty,)*>, $([$tag:expr, $field_name:ident => $t:ty],)*) => {
        pub enum $name<L, O = usize> {
            $(
                $field_name(<$t as atom_parser::Parsed>::Output<O>),
            )*
            Unknown(atom_parser::children::UnknownChild<O, u16>),
            _Marker(core::convert::Infallible, core::marker::PhantomData<L>),
        }

        impl <L> atom_parser::Parsed for $name<L> {
            type Output<O> = $name<L, O>;
        }

        local_tagged_enum!(@inner $name, <$($len_ty,)*>, $([$tag, $field_name => $t],)*);
    };
    (@inner $name:ident, <$len_ty:ty, $($len_tys:ty,)*>, $([$tag:expr, $field_name:ident => $t:ty],)*) => {
        local_tagged_enum!(@inner $name, <$($len_tys,)*>, $([$tag, $field_name => $t],)*);

        #[cfg(feature = "sync_parsing")]
        impl <O: atom_parser::Offset> atom_parser::Parse<O> for $name<$len_ty> {
            fn parse<R: atom_parser::Reader<O>, P: atom_parser::Options>(
                reader: &mut R,
                options: P,
            ) -> Result<<Self as atom_parser::Parsed>::Output<O>, atom_parser::ParseError> {
                let tag = u16::parse(reader, &options)?;
                let len = <$len_ty>::parse(reader, &options)?;

                let offset = atom_parser::reader::Readable::offset(&reader);
                let size: O = len
                    .try_into()
                    .map_err(|_| atom_parser::ParseError::IntegerConversion(atom_parser::TryFromIntError))?;

                let max_offset = offset + size;
                let mut reader = atom_parser::TrailingReader::new(reader, max_offset);

                Ok(match tag {
                    $(
                        $tag => {
                            let variant = <$t>::parse(&mut reader, &options)?;
                            $name::$field_name(variant)
                        }
                    )*
                    unknown => {
                        let extent = atom_parser::Readable::extent(&reader);
                        atom_parser::Reader::seek_remaining(&mut reader)?;
                        $name::Unknown(atom_parser::children::UnknownChild::new(unknown, extent))
                    }
                })
            }
        }

        #[cfg(feature = "async_parsing")]
        impl $name<$len_ty> {
            // FIXME: this should be replaced with an AsyncParse<O> impl,
            // but generating the statemachine requires indent concat, which either
            // needs a proc macro, or is nightly only
            // this also makes the async impl ineligible for using Trailing<> & hence an async iterator
            pub async fn parse_async<O: atom_parser::Offset + Unpin, R: atom_parser::PollReader<O> + Unpin, P: atom_parser::Options + Unpin>(
                reader: &mut R,
                options: P,
            ) -> Result<<Self as atom_parser::Parsed>::Output<O>, atom_parser::ParseError> {
                use atom_parser::AsyncParse;
                let tag = u16::parse_async(reader, &options).await?;
                let len = <$len_ty>::parse_async(reader, &options).await?;

                let offset = atom_parser::reader::Readable::offset(&reader);
                let size: O = len
                    .try_into()
                    .map_err(|_| atom_parser::ParseError::IntegerConversion(atom_parser::TryFromIntError))?;

                let max_offset = offset + size;
                let mut reader = atom_parser::TrailingReader::new(reader, max_offset);

                Ok(match tag {
                    $(
                        $tag => {
                            let variant = <$t>::parse_async(&mut reader, &options).await?;
                            $name::$field_name(variant)
                        }
                    )*
                    unknown => {
                        let extent = atom_parser::Readable::extent(&reader);
                        atom_parser::AsyncReader::seek_remaining(&mut reader).await?;
                        $name::Unknown(atom_parser::children::UnknownChild::new(unknown, extent))
                    }
                })
            }
        }
    };
    (@inner $name:ident, <>, $([$tag:expr, $field_name:ident => $t:ty],)*) => {
    }
}

local_tagged_enum! {
    IndexTableSegmentEntry,
    <u16, length::Length,>,
    [0x3c0a, Uuid => [u8; 16]],
    [0x3f0b, IndexEditRate => u64],
    [0x3f0c, IndexStartPosition => u64],
    [0x3f0d, IndexDuration => u64],
    [0x3f05, EditUnitByteCount => u32],
    [0x3f06, IndexSid => u32],
    [0x3f07, BodySid => u32],
    [0x3f08, SliceCount => u8],
    [0x3f0e, PosTableCount => u8],
    [0x3f09, DeltaEntries => DeltaEntries],
    [0x3f0a, IndexEntries => IndexEntries],
    [0x3f0f, ExtStartOffset => u64],
    [0x3f10, VbeByteCount => u64],
    [0x3f11, SingleIndexLocation => bool],
    [0x3f12, SingleEssenceLocation => bool],
    [0x3f13, ForwardIndexDirection => bool],
}

local_tagged_enum! {
    InterchangeObject,
    <u16, length::Length,>,
    [0x3c0a, InstanceUid => [u8; 16]],
    [0x0102, GenereationUid => [u8; 16]],
    [0x0101, ObjectClass => [u8; 16]],
}

local_tagged_enum! {
    Preface,
    <u16, length::Length,>,
    [0x3b02, LastModifiedDate => u64],
    [0x3b05, VersionType => u16],
    [0x3b07, ObjectModelVersion => u32],
    [0x3b08, PrimaryPackage => [u8; 16]],
    [0x3b06, Identifications => Batched<[u8; 16], 16>],
    [0x3b03, ContentStorage => [u8; 16]],
    [0x3b09, OperationalPattern => [u8; 16]],
    [0x3b0a, EssenceContainers => Batched<[u8; 16], 16>],
    [0x3b0b, DmSchemes => Batched<[u8; 16], 16>],
}

make_atom! {
    struct StringData {
        #[payload]
        str: String,
    }

    struct ByteData {
        #[payload]
        bytes: Vec<u8>,
    }
}

local_tagged_enum! {
    Identification,
    <u16, length::Length,>,
    [0x3c09, ThisGenUid => [u8; 16]],
    [0x3c01, CompanyName => StringData],
    [0x3c02, ProductName => StringData],
    [0x3c03, ProductVersion => [u8; 10]],
    [0x3c04, VersionString => StringData],
    [0x3c05, ProductUid => [u8; 16]],
    [0x3c06, ModificationDate => u64],
    [0x3c07, ToolkitVersion => [u8; 10]],
    [0x3c08, Platform => StringData],
}

local_tagged_enum! {
    ContentStorage,
    <u16, length::Length,>,
    [0x1901, Packages => Batched<[u8; 16], 16>],
    [0x1902, EssenceContainerData => Batched<[u8; 16], 16>],
}

local_tagged_enum! {
    EssenceContainerData,
    <u16, length::Length,>,
    [0x2701, LinkedPackageUid => [u8; 32]],
    [0x3f06, IndexSid => u32],
    [0x3f07, BodySid => u32],
}

local_tagged_enum! {
    GenericPackage,
    <u16, length::Length,>,
    [0x4401, PackageUid => [u8; 32]],
    [0x4402, Name => StringData],
    [0x4405, PackageCreationDate => u64],
    [0x4404, PackageModifiedDate => u64],
    [0x4403, Tracks => Batched<[u8; 16], 16>],
}

local_tagged_enum! {
    GenericDescriptor,
    <u16, length::Length,>,
    [0x2f01, Locators => Batched<[u8; 16], 16>],
}

local_tagged_enum! {
    SubDescriptor,
    <u16, length::Length,>,
}

local_tagged_enum! {
    NetworkLocator,
    <u16, length::Length,>,
    [0x4001, Url => StringData],
}

local_tagged_enum! {
    TextLocator,
    <u16, length::Length,>,
    [0x4101, LocatorName => StringData],
}

local_tagged_enum! {
    GenericTrack,
    <u16, length::Length,>,
    [0x4801, TrackId => u32],
    [0x4804, TrackNumber => u32],
    [0x4802, TrackName => StringData],
    [0x4803, Sequence => [u8; 16]],
}

local_tagged_enum! {
    StructuralComponent,
    <u16, length::Length,>,
    [0x0201, DataDefinition => [u8; 16]],
    [0x0202, Duration => u64],
}

local_tagged_enum! {
    Sequence,
    <u16, length::Length,>,
    [0x1001, StructuralComponents => Batched<[u8; 16], 16>],
}

local_tagged_enum! {
    SourceClip,
    <u16, length::Length,>,
    [0x1201, StartPosition => u64],
    [0x1101, SourcePackageId => [u8; 32]],
    [0x1102, SourceTrackId => u32],
}

local_tagged_enum! {
    TimelineTrack,
    <u16, length::Length,>,
    [0x4b01, EditRate => u64],
    [0x4b02, Origin => u64],
}

local_tagged_enum! {
    TrackEvent,
    <u16, length::Length,>,
    [0x4901, EventEditRate => u64],
    [0x4902, EventOrigin => u64],
}

local_tagged_enum! {
    TimecodeComponent,
    <u16, length::Length,>,
    [0x1501, StartTimecode => u64],
    [0x1502, RoundTimecodeBase => u16],
    [0x1503, DropFrame => bool],
}

local_tagged_enum! {
    SoundSourceClip,
    <u16, length::Length,>,
    [0x1103, ChannelIds => Batched<u32, 4>],
    [0x1104, MonoSourceTrackIds => Batched<u32, 4>],
}

local_tagged_enum! {
    Event,
    <u16, length::Length,>,
    [0x0601, StartPosition => u64],
    [0x0602, EventComment => StringData],
}

local_tagged_enum! {
    DmSegment,
    <u16, length::Length,>,
    [0x6102, TrackIds => Batched<u32, 4>],
    [0x6101, DmFramework => [u8; 16]],
}

local_tagged_enum! {
    DmSourceClip,
    <u16, length::Length,>,
    [0x6103, TrackIds => Batched<u32, 4>],
}

local_tagged_enum! {
    PackageMarkerObject,
    <u16, length::Length,>,
}

local_tagged_enum! {
    FileDescriptor,
    <u16, length::Length,>,
    [0x3006, LinkedTrackId => u32],
    [0x3001, SampleRate => u64],
    [0x3002, ContainerDuration => u64],
    [0x3004, EssenceContainer => [u8; 16]],
    [0x3005, Codec => [u8; 16]],
}

local_tagged_enum! {
    MultipleDescriptor,
    <u16, length::Length,>,
    [0x3f01, SubDescriptorUid => Batched<[u8; 16], 16>],
}

local_tagged_enum! {
    GenericPictureEssenceDescriptor,
    <u16, length::Length,>,
    [0x3215, SignalStandard => u8],
    [0x320c, FrameLayout => u8],
    [0x3203, StoredWidth => u32],
    [0x3202, StoredHeight => u32],
    [0x3216, StoredF2Offset => u32],
    [0x3205, SampledWidth => u32],
    [0x3204, SampledHeight => u32],
    [0x3206, SampledXOffset => i32],
    [0x3207, SampledYOffset => i32],
    [0x3208, DisplayHeight => u32],
    [0x3209, DisplayWidth => u32],
    [0x320a, DisplayXOffset => i32],
    [0x320b, DisplayYOffset => i32],
    [0x3217, DisplayF2Offset => i32],
    [0x320e, AspectRatio => u64],
    [0x3218, ActiveFormatDescriptor => u8],
    [0x320d, VideoLineMap => [i32; 4]],
    [0x320f, AlphaTransparency => u8],
    [0x3210, TransferCharacteristic => [u8; 16]],
    [0x3211, ImageAlignmentOffset => u32],
    [0x3213, ImageStartOffset => u32],
    [0x3214, ImageEndOffset => u32],
    [0x3212, FieldDominance => u8],
    [0x3201, PictureEssenceCoding => [u8; 16]],
    [0x321a, CodingEquations => [u8; 16]],
    [0x3219, ColorPrimaries => [u8; 16]],
}

local_tagged_enum! {
    ColorDifferencePictureEssenceDescriptor,
    <u16, length::Length,>,
    [0x3301, ComponentDepth => u32],
    [0x3302, HorizontalSubsampling => u32],
    [0x3308, VerticalSubsampling => u32],
    [0x3303, ColorSiting => u8],
    [0x330b, ReversedByteOrder => bool],
    [0x3307, PaddingBits => i16],
    [0x3309, AlphaSampleDepth => u32],
    [0x3304, BlackRefLevel => u32],
    [0x3305, WhiteRefLevel => u32],
    [0x3306, ColorRange => u32],
}

local_tagged_enum! {
    RgbaPictureEssenceDescriptor,
    <u16, length::Length,>,
    [0x3406, ComponentMaxRef => u32],
    [0x3407, ComponentMinRef => u32],
    [0x3408, AlphaMaxRef => u32],
    [0x3409, AlphaMinRef => u32],
    [0x3405, ScanningDirection => u8],
    [0x3401, PixelLayout => [u8; 16]],
    [0x3403, Palette => ByteData],
    [0x3404, PaletteLayout => ByteData],
}

local_tagged_enum! {
    GenericSoundEssenceDescriptor,
    <u16, length::Length,>,
    [0x3d03, SamplingRate => u64],
    [0x3d02, SamplesPerFrameLocked => bool],
    [0x3d04, AudioRefLevel => i8],
    [0x3d05, ElectroSpatialFormulation => u8],
    [0x3d07, ChannelCount => u32],
    [0x3d01, QuantizationBits => u32],
    [0x3d0c, DialNorm => i8],
    [0x3d06, SoundEssenceCoding => [u8; 16]],
}

local_tagged_enum! {
    GenericDataEssenceDescriptor,
    <u16, length::Length,>,
    [0x3e01, DataEssenceCoding => [u8; 16]],
}

make_atom! {
    #[derive(Debug)]
    #[tag(u16, 0x3f09)]
    struct DeltaEntries {
        #[trailing]
        entries: DeltaEntry,
    }

    #[derive(Debug)]
    #[tag(u16, 0x3f0a)]
    struct IndexEntries {
        #[payload]
        bytes: Vec<u8>,
    }
}

make_atom! {
    #[derive(Debug)]
    struct LocalTagToUniversalLabel {
        local_tag: u16,
        label: UniversalLabel,
    }

    #[derive(Debug)]
    #[tag(Key, Key([0x06, 0x0e, 0x2b, 0x34, 0x02, 0x05, 0x01, 0x01, 0x0d, 0x01, 0x02, 0x01, 0x01, 0x05, 0x01, 0x00]))]
    struct PrimerPack {
        tag_entries: Batched<LocalTagToUniversalLabel, 18>,
    }
}

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
fn partition_pack_key(key: Key) -> (Version, PartitionPackKind, PartitionPackStatus) {
    let Key([_, _, _, _, _, _, _, version, _, _, _, _, _, kind, status, _]) = key;
    use atom_parser::Bits;
    (
        Version(version),
        PartitionPackKind::from_bits(kind),
        PartitionPackStatus::from_bits(status),
    )
}

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
fn structural_metadata_key(key: Key) -> (Version, RegistryDesignator, MetadataSet) {
    let Key(
        [
            _,
            _,
            _,
            _,
            _,
            registry,
            _,
            version,
            _,
            _,
            _,
            _,
            _,
            _,
            set,
            _,
        ],
    ) = key;
    use atom_parser::Bits;
    (
        Version(version),
        RegistryDesignator::from_bits(registry),
        MetadataSet::from_bits(set),
    )
}

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
fn abstract_metadata_key(key: Key) -> (Version, AbstractMetadataGroup) {
    let Key([_, _, _, _, _, _, _, version, _, _, _, _, _, _, group, _]) = key;
    use atom_parser::Bits;
    (Version(version), AbstractMetadataGroup::from_bits(group))
}

#[derive(Debug)]
pub struct ApplicationSpecific {
    pub scheme_kind: u8,
    pub scheme_specific: [u8; 3],
}

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
fn application_metadata_key(key: Key) -> (Version, ApplicationSpecific) {
    let Key(
        [
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            version,
            _,
            _,
            _,
            _,
            scheme_kind,
            s1,
            s2,
            s3,
        ],
    ) = key;
    (
        Version(version),
        ApplicationSpecific {
            scheme_kind,
            scheme_specific: [s1, s2, s3],
        },
    )
}

#[derive(Debug)]
pub struct DescriptiveMetadataInfo {
    pub scheme_specific: [u8; 3],
}

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
fn descriptive_metadata_key(key: Key) -> (Version, RegistryDesignator, DescriptiveMetadataInfo) {
    let Key(
        [
            _,
            _,
            _,
            _,
            _,
            registry,
            _,
            version,
            _,
            _,
            _,
            _,
            _,
            s1,
            s2,
            s3,
        ],
    ) = key;

    use atom_parser::Bits;
    (
        Version(version),
        RegistryDesignator::from_bits(registry),
        DescriptiveMetadataInfo {
            scheme_specific: [s1, s2, s3],
        },
    )
}

#[derive(Debug)]
pub struct SystemItemIdentifier {
    pub scheme_identifier: u8,
    pub control_element: u8,
    pub metadata_specific: u8,
}

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
fn system_item_key(
    key: Key,
) -> (
    RegistryDesignator,
    Version,
    ItemCompatibility,
    SystemItemIdentifier,
) {
    let Key(
        [
            _,
            _,
            _,
            _,
            _,
            registry,
            _,
            version,
            _,
            _,
            _,
            _,
            compatibility,
            scheme_identifier,
            control_element,
            metadata_specific,
        ],
    ) = key;
    use atom_parser::Bits;

    (
        RegistryDesignator::from_bits(registry),
        Version(version),
        ItemCompatibility::from_bits(compatibility),
        SystemItemIdentifier {
            scheme_identifier,
            control_element,
            metadata_specific,
        },
    )
}

#[derive(Debug)]
pub struct EssenceData {
    pub elem_count: u8,
    pub element_ty: u8,
    pub element_num: u8,
}

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
fn essence_key(key: Key) -> (Version, EssenceType, EssenceData) {
    let Key(
        [
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            version,
            _,
            _,
            _,
            _,
            kind,
            elem_count,
            element_ty,
            element_num,
        ],
    ) = key;
    use atom_parser::Bits;
    (
        Version(version),
        EssenceType::from_bits(kind),
        EssenceData {
            elem_count,
            element_ty,
            element_num,
        },
    )
}

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
fn essence_container_key(key: Key) -> (Version, EssenceContainerInfo) {
    let Key(
        [
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            version,
            _,
            _,
            _,
            _,
            _,
            mapping_kind,
            application_specific_1,
            application_specific_2,
        ],
    ) = key;
    (
        Version(version),
        EssenceContainerInfo {
            mapping_kind,
            application_specific_1,
            application_specific_2,
        },
    )
}

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
fn index_table_key(key: Key) -> RegistryDesignator {
    let Key([_, _, _, _, _, registry, _, _, _, _, _, _, _, _, _, _]) = key;
    use atom_parser::Bits;
    RegistryDesignator::from_bits(registry)
}

make_atom! {
    #[derive(Debug)]
    #[tag(Key, Key([0x6, 0x0e, 0x2b, 0x34, 0x01, 0x01, 0x01, 0x02, 0x03, 0x01, 0x02, 0x10, 0x01, 0x00, 0x00, 0x00]))]
    struct Fill {
        #[payload]
        bytes: Vec<u8>,
    }
}

#[cfg(all(test, any(feature = "async_parsing", feature = "sync_parsing")))]
const TEST_FILE: &str = "../sample_1280x720_surfing_with_audio.mxf";

#[cfg(feature = "sync_parsing")]
#[test]
fn mxf() {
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
    let file = MxfFile::parse(&mut r, &opts).unwrap();
    let mut val_iter = file.values(&mut r, &opts).unwrap();

    while let Some(val) = val_iter.next() {
        let val = val.unwrap();
        println!("{val:x?}");
    }
    panic!()
}

#[cfg(feature = "async_parsing")]
#[tokio::test]
async fn mxf_async() {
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
    let file = MxfFile::parse_async(&mut r, &opts).await.unwrap();
    let mut val_iter = file.values_async(&mut r, &opts).unwrap();

    use tokio_stream::StreamExt;

    while let Some(val) = val_iter.next().await {
        let val = val.unwrap();
        println!("{val:?}");
    }
    panic!()
}
