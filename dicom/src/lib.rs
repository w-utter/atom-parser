use atom_parser::{make_atom, CharacterCode, Tag};
mod explicit_len;

make_atom! {
    #[derive(Debug)]
    struct DicomFile {
        #[reserved]
        preable: [u8; 128],
        #[expected(*b"DICM")]
        magic: [u8; 4],
        /*
        #[trailing]
        elements: Element
        */
    }
}

make_atom! {
    #[derive(Debug, PartialEq)]
    #[enum_repr(CharacterCode<2>)]
    enum ValueRepr {
        ApplicationEntity = CharacterCode(*b"AE"),
        AgeString = CharacterCode(*b"AS"),
        AttributeTag = CharacterCode(*b"AT"),
        CodeString = CharacterCode(*b"CS"),
        Date = CharacterCode(*b"DA"),
        DecimalString = CharacterCode(*b"DS"),
        DateTime = CharacterCode(*b"DT"),
        FloatingPoint32 = CharacterCode(*b"FL"),
        FloatingPoint64 = CharacterCode(*b"FD"),
        IntegerString = CharacterCode(*b"IS"),
        LongString = CharacterCode(*b"LO"),
        LongText = CharacterCode(*b"LT"),
        OtherByte = CharacterCode(*b"OB"),
        OtherDouble = CharacterCode(*b"OD"),
        OtherFloat = CharacterCode(*b"OF"),
        OtherLong = CharacterCode(*b"OL"),
        OtherVeryLong = CharacterCode(*b"OV"),
        OtherWord = CharacterCode(*b"OW"),
        PersonName = CharacterCode(*b"PN"),
        ShortString = CharacterCode(*b"SH"),
        SignedLong = CharacterCode(*b"SL"),
        ItemSequence = CharacterCode(*b"SQ"),
        SignedShort = CharacterCode(*b"SS"),
        ShortText = CharacterCode(*b"ST"),
        SignedVeryLong = CharacterCode(*b"SV"),
        Time = CharacterCode(*b"TM"),
        UnlimitedCharacters = CharacterCode(*b"UC"),
        UniqueIdentifier = CharacterCode(*b"UI"),
        UnsignedLong = CharacterCode(*b"UL"),
        UnknownRepr = CharacterCode(*b"UN"),
        // uri / url
        UniversalResource = CharacterCode(*b"UR"),
        UnsignedShort = CharacterCode(*b"US"),
        UnlimitedText = CharacterCode(*b"UT"),
        UnsignedVeryLong = CharacterCode(*b"UT"),
    }
}

impl ValueRepr {
    pub const fn uses_extended_len(&self) -> bool {
        // Table 6.2-1
        // anything that has a max value of 2^32 - size_of<Self>()
        matches!(self, Self::OtherByte | Self::OtherDouble | Self::OtherFloat | Self::OtherLong | Self::OtherVeryLong | Self::OtherWord | Self::UnknownRepr | Self::ItemSequence | Self::UnlimitedCharacters | Self::UnlimitedText | Self::UniversalResource)
    }
}

make_atom! {
    #[tag(ValueRepr, ValueRepr::ApplicationEntity)]
    struct ApplicationEntity {
        #[payload]
        string: String,
    }

    #[tag(ValueRepr, ValueRepr::AgeString)]
    struct AgeString {
        #[payload]
        string: String,
    }

    #[tag(ValueRepr, ValueRepr::AttributeTag)]
    struct AttributeTag {
        attr_tag: u32,
    }

    #[tag(ValueRepr, ValueRepr::CodeString)]
    struct CodeString {
        #[payload]
        string: String,
    }

    #[tag(ValueRepr, ValueRepr::Date)]
    struct Date {
        #[payload]
        date: String,
    }

    #[tag(ValueRepr, ValueRepr::DecimalString)]
    struct DecimalString {
        #[payload]
        string: String,
    }

    #[tag(ValueRepr, ValueRepr::DateTime)]
    struct DateTime {
        #[payload]
        datetime: String,
    }

    // TODO: need to support floating point in number parse
    #[tag(ValueRepr, ValueRepr::FloatingPoint32)]
    struct FloatingPoint32 {
        val: u32,
    }

    #[tag(ValueRepr, ValueRepr::FloatingPoint64)]
    struct FloatingPoint64 {
        val: u64,
    }

    #[tag(ValueRepr, ValueRepr::IntegerString)]
    struct IntegerString {
        #[payload]
        val: String,
    }

    #[tag(ValueRepr, ValueRepr::LongString)]
    struct LongString {
        #[payload]
        val: String,
    }

    #[tag(ValueRepr, ValueRepr::LongText)]
    struct LongText {
        #[payload]
        val: String,
    }

    #[tag(ValueRepr, ValueRepr::OtherByte)]
    struct OtherByte {
        #[payload]
        val: Vec<u8>,
    }

    // TODO: again, floating point parse
    #[tag(ValueRepr, ValueRepr::OtherDouble)]
    struct OtherDouble {
        #[trailing]
        f64s: u64,
    }

    #[tag(ValueRepr, ValueRepr::OtherFloat)]
    struct OtherFloat {
        #[trailing]
        f32s: u32,
    }

    #[tag(ValueRepr, ValueRepr::OtherLong)]
    struct OtherLong {
        #[trailing]
        u32s: u32,
    }

    #[tag(ValueRepr, ValueRepr::OtherVeryLong)]
    struct OtherVeryLong {
        #[trailing]
        u64s: u64,
    }

    #[tag(ValueRepr, ValueRepr::OtherWord)]
    struct OtherWord {
        #[trailing]
        u16s: u16,
    }

    #[tag(ValueRepr, ValueRepr::PersonName)]
    struct PersonName {
        #[payload]
        name: String,
    }

    #[tag(ValueRepr, ValueRepr::ShortString)]
    struct ShortString {
        #[payload]
        val: String,
    }

    #[tag(ValueRepr, ValueRepr::SignedLong)]
    struct SignedLong {
        val: i32,
    }

    // TODO: item sequence

    #[tag(ValueRepr, ValueRepr::SignedShort)]
    struct SignedShort {
        val: i16,
    }

    #[tag(ValueRepr, ValueRepr::ShortText)]
    struct ShortText {
        #[payload]
        val: String,
    }

    #[tag(ValueRepr, ValueRepr::SignedVeryLong)]
    struct SignedVeryLong {
        val: i64,
    }

    #[tag(ValueRepr, ValueRepr::Time)]
    struct Time {
        #[payload]
        val: String,
    }

    #[tag(ValueRepr, ValueRepr::UnlimitedCharacters)]
    struct UnlimitedCharacters {
        #[payload]
        val: String,
    }

    #[tag(ValueRepr, ValueRepr::UniqueIdentifier)]
    struct UniqueIdentifier {
        #[payload]
        val: String,
    }

    #[tag(ValueRepr, ValueRepr::UnsignedLong)]
    struct UnsignedLong {
        val: u32,
    }

    #[tag(ValueRepr, ValueRepr::UnknownRepr)]
    struct UnknownValue {
        #[payload]
        bytes: Vec<u8>,
    }

    #[tag(ValueRepr, ValueRepr::UniversalResource)]
    struct UniversalResource {
        #[payload]
        val: String,
    }

    #[tag(ValueRepr, ValueRepr::UnsignedShort)]
    struct UnsignedShort {
        val: u16,
    }

    #[tag(ValueRepr, ValueRepr::UniqueIdentifier)]
    struct UnlimitedText {
        #[payload]
        val: String,
    }

    #[tag(ValueRepr, ValueRepr::UnsignedVeryLong)]
    struct UnsignedVeryLong {
        val: u64,
    }
}

macro_rules! predefined_tags {
    ($([$tag:pat, $name:ident => $underlying:ident]),*,) => {
        
    }
}

// Table 7.1-1

// TODO: provide a type for repeated types
//  - or, just have the default be repeating types ????
//      - this is stupid af

// could use a build.rs to generate them
// - does the exact same thing as below except that it fetches from https://dicom.nema.org/dicom/2013/output/chtml/part06/chapter_6.html#table_6-1
// - this could also help with generating the repeat count
//   - if the range can be statically parsed and > 1, use [<ty>; N]
//   - if 1, just use <ty>
//   - otherwise, use #[trailing] and mark the range of sizes

// table 6.1 data element registry
predefined_tags! {
    [(Group::IdentifyingInfo, 0x0001), LengthToEnd => UnsignedLong],
    // this is repeating with a delimeter
    [(Group::IdentifyingInfo, 0x0005), SpecificCharacterSet => CodeString],
    [(Group::IdentifyingInfo, 0x0006), LanguageCodeSequence => ItemSequence],
    // this is repeating with a delimeter
    [(Group::IdentifyingInfo, 0x0008), ImageType => CodeString],
    [(Group::IdentifyingInfo, 0x0010), RecognitionCode => ShortString],
    [(Group::IdentifyingInfo, 0x0012), InstanceCreationDate => Date],
    [(Group::IdentifyingInfo, 0x0013), InstanceCreationTime => Time],
    [(Group::IdentifyingInfo, 0x0014), InstanceCreationUid => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x0015), InstanceCoercionDateTime => DateTime],
    [(Group::IdentifyingInfo, 0x0016), SopClassUid => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x0018), SopInstanceUid => UniqueIdentifier],
    // repeating with a delimeter
    [(Group::IdentifyingInfo, 0x001a), RelatedGeneralSopUid => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x001b), OriginalSpecializedSopClassUid => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x0020), StudyDate => Date],
    [(Group::IdentifyingInfo, 0x0021), SeriesDate => Date],
    [(Group::IdentifyingInfo, 0x0022), AcquisitionDate => Date],
    [(Group::IdentifyingInfo, 0x0023), ContentDate => Date],
    [(Group::IdentifyingInfo, 0x0024), OverlayDate => Date],
    [(Group::IdentifyingInfo, 0x0025), CurveDate => Date],
    [(Group::IdentifyingInfo, 0x002a), AcquisitionDateTime => DateTime],
    [(Group::IdentifyingInfo, 0x0030), StudyTime => Time],
    [(Group::IdentifyingInfo, 0x0031), SeriesTime => Time],
    [(Group::IdentifyingInfo, 0x0032), AcquisitionTime => Time],
    [(Group::IdentifyingInfo, 0x0033), ContentTime => Time],
    [(Group::IdentifyingInfo, 0x0034), OverlayTime => Time],
    [(Group::IdentifyingInfo, 0x0035), CurveTime => Time],
    [(Group::IdentifyingInfo, 0x0040), DataSetType => UnsignedShort],
    [(Group::IdentifyingInfo, 0x0041), DataSetSubtype => LongString],
    [(Group::IdentifyingInfo, 0x0042), NuclearMedicineSeriesType => CodeString],
    [(Group::IdentifyingInfo, 0x0050), AccessionNumber => ShortString],
    [(Group::IdentifyingInfo, 0x0051), IssuerOfAccessionNumberSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x0052), QueryRetrieveLevel => CodeString],
    [(Group::IdentifyingInfo, 0x0053), QueryRetrieveView => CodeString],
    [(Group::IdentifyingInfo, 0x0054), RetrieveAETitle => ApplicationEntity],
    [(Group::IdentifyingInfo, 0x0056), InstanceAvailability => CodeString],
    [(Group::IdentifyingInfo, 0x0058), FailedSOPInstanceUIDList => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x0060), Modality => CodeString],
    [(Group::IdentifyingInfo, 0x0061), ModalitiesInStudy => CodeString],
    [(Group::IdentifyingInfo, 0x0062), SopClassesInStudy => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x0064), ConversionType => CodeString],
    [(Group::IdentifyingInfo, 0x0068), PresentationIntentType => CodeString],
    [(Group::IdentifyingInfo, 0x0070), Manufacturer => LongString],
    [(Group::IdentifyingInfo, 0x0080), InstitutionName => LongString],
    [(Group::IdentifyingInfo, 0x0081), InstitutionAddress => ShortText],
    [(Group::IdentifyingInfo, 0x0082), InstitutionCodeSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x0090), ReferringPhysicianName => PersonName],
    [(Group::IdentifyingInfo, 0x0092), ReferringPhysicianAddress => ShortText],
    [(Group::IdentifyingInfo, 0x0094), ReferringPhysicianTelephoneNumbers => ShortString],
    [(Group::IdentifyingInfo, 0x0096), ReferringPhysicianIdentificationSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x0100), CodeValue => ShortString],
    [(Group::IdentifyingInfo, 0x0101), ExtendedCodeValue => LongString],
    [(Group::IdentifyingInfo, 0x0102), CodingSchemeDesignator => ShortString],
    [(Group::IdentifyingInfo, 0x0103), CodingSchemeVersion => ShortString],
    [(Group::IdentifyingInfo, 0x0104), CodeMeaning => LongString],
    [(Group::IdentifyingInfo, 0x0105), MappingResource => CodeString],
    [(Group::IdentifyingInfo, 0x0106), ContextGroupVersion => DateTime],
    [(Group::IdentifyingInfo, 0x0107), ContextGroupLocalVersion => DateTime],
    [(Group::IdentifyingInfo, 0x0108), ExtendedCodeMeaning => LongText],
    [(Group::IdentifyingInfo, 0x010b), ContextGroupExtensionFlag => CodeString],
    [(Group::IdentifyingInfo, 0x010c), CodingSchemeUid => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x010d), ContextGroupExtensionCreatorUid => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x010f), ContextIdentifier => CodeString],
    [(Group::IdentifyingInfo, 0x0110), CodingSchemeIdentificationSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x0112), CodingSchemeRegistry => LongString],
    [(Group::IdentifyingInfo, 0x0114), CodingSchemeExternalID => ShortText],
    [(Group::IdentifyingInfo, 0x0115), CodingSchemeName => ShortText],
    [(Group::IdentifyingInfo, 0x0116), CodingSchemeResponsibleOrganization => ShortText],
    [(Group::IdentifyingInfo, 0x0117), ContextUid => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x0117), ContextUid => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x0201), TimezoneOffsetFromUTC => ShortString],
    [(Group::IdentifyingInfo, 0x1000), NetworkId => ApplicationEntity],
    [(Group::IdentifyingInfo, 0x1010), StationName => ShortString],
    [(Group::IdentifyingInfo, 0x1030), StudyDescription => LongString],
    [(Group::IdentifyingInfo, 0x1032), ProcedureCodeSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x103e), SeriesDescription => LongString],
    [(Group::IdentifyingInfo, 0x103f), SeriesDescriptionCodeSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1040), InstitutionalDepartmentName => LongString],
    [(Group::IdentifyingInfo, 0x1048), PhysiciansOfRecord => PersonName],
    [(Group::IdentifyingInfo, 0x1049), PhysiciansOfRecordIdentificationSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1050), PerformingPhysicianName => PersonName],
    [(Group::IdentifyingInfo, 0x1050), PerformingPhysicianIdentificationSequence => PersonName],
}



// TODO:
// probably want a macro to be able to parse predefined tags for both explicit and implicit
// - everything in https://www.dicomlibrary.com/dicom/dicom-tags/

make_atom! {
    #[derive(Clone, Copy, Debug)]
    #[enum_repr(u16)]
    enum Group {
        Metadata = 0x2,
        IdentifyingInfo = 0x8,
    }

    #[derive(Debug, Clone, Copy)]
    struct GroupAndElement(Group, u16);
}

// file metadata
make_atom! {
    #[tag(GroupAndElement, GroupAndElement(Group::Metadata, 0x0))]
    struct GroupLength {

    }
    
    #[tag(GroupAndElement, GroupAndElement(Group::Metadata, 0x1))]
    struct Version {
        bits: u16,
    }

    #[tag(GroupAndElement, GroupAndElement(Group::Metadata, 0x2))]
    struct SopClassUid {
    }

    #[tag(GroupAndElement, GroupAndElement(Group::Metadata, 0x3))]
    struct SopInstanceUid {

    }

    #[tag(GroupAndElement, GroupAndElement(Group::Metadata, 0x10))]
    struct TransferSyntaxUid {

    }

    #[tag(GroupAndElement, GroupAndElement(Group::Metadata, 0x12))]
    struct ImplementationClassUid {

    }

    #[tag(GroupAndElement, GroupAndElement(Group::Metadata, 0x13))]
    struct ImplementationVersionName {

    }

    #[tag(GroupAndElement, GroupAndElement(Group::Metadata, 0x16))]
    struct SourceApplicationEntityTitle {

    }

    #[tag(GroupAndElement, GroupAndElement(Group::Metadata, 0x17))]
    struct SendingApplicationEntityTitle {

    }

    #[tag(GroupAndElement, GroupAndElement(Group::Metadata, 0x18))]
    struct ReceivingApplicationEntityTitle {

    }

    #[tag(GroupAndElement, GroupAndElement(Group::Metadata, 0x26))]
    struct SourcePresentationAddress {

    }

    #[tag(GroupAndElement, GroupAndElement(Group::Metadata, 0x27))]
    struct SendingPresentationAddress {

    }

    #[tag(GroupAndElement, GroupAndElement(Group::Metadata, 0x28))]
    struct ReceivingPresentationAddress {

    }

    #[tag(GroupAndElement, GroupAndElement(Group::Metadata, 0x100))]
    struct PrivateInformationCreatorUid {

    }

    #[tag(GroupAndElement, GroupAndElement(Group::Metadata, 0x102))]
    struct PrivateInformation {

    }
}
