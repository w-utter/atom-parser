use atom_parser::{CharacterCode, Tag, make_atom};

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
        UnsignedVeryLong = CharacterCode(*b"UV"),
    }
}

make_atom! {
    struct Delimited<T> {
        delimited: T,
    }

    struct Repeated<T, const N: usize> {
        items: [T; N],
    }

    struct Trailing<T> {
        #[trailing_array]
        items: T,
    }
}

impl<T: atom_parser::Parsed, O> core::fmt::Debug for Delimited<T, O>
where
    <T as atom_parser::Parsed>::Output<O>: core::fmt::Debug,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Delimited")
            .field("delimited", &self.delimited)
            .finish()
    }
}

impl<T: atom_parser::Parsed, O> From<ItemSequence<O>> for Delimited<T, O> {
    fn from(_: ItemSequence<O>) -> Self {
        unreachable!()
    }
}

impl<T: atom_parser::Parsed, O, const N: usize> core::fmt::Debug for Repeated<T, N, O>
where
    <T as atom_parser::Parsed>::Output<O>: core::fmt::Debug,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Repeated")
            .field("items", &self.items)
            .finish()
    }
}

impl<T: atom_parser::Parsed, O, const N: usize> From<ItemSequence<O>> for Repeated<T, N, O> {
    fn from(_: ItemSequence<O>) -> Self {
        unreachable!()
    }
}

impl<T: atom_parser::Parsed + core::fmt::Debug, O: core::fmt::Debug> core::fmt::Debug
    for Trailing<T, O>
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Trailing")
            .field("items", &self.items)
            .finish()
    }
}

impl<T: atom_parser::Parsed, O> From<ItemSequence<O>> for Trailing<T, O> {
    fn from(_: ItemSequence<O>) -> Self {
        unreachable!()
    }
}

impl<T: Tag<ValueRepr> + atom_parser::Parsed> Tag<ValueRepr> for Delimited<T> {
    const TAG: ValueRepr = T::TAG;
}

impl<T: Tag<ValueRepr> + atom_parser::Parsed, const N: usize> Tag<ValueRepr> for Repeated<T, N> {
    const TAG: ValueRepr = T::TAG;
}

impl<T: Tag<ValueRepr> + atom_parser::Parsed> Tag<ValueRepr> for Trailing<T> {
    const TAG: ValueRepr = T::TAG;
}

make_atom! {
    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::ApplicationEntity)]
    struct ApplicationEntity {
        #[payload]
        string: String,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::AgeString)]
    struct AgeString {
        #[payload]
        string: String,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::AttributeTag)]
    struct AttributeTag {
        attr_tag: u32,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::CodeString)]
    struct CodeString {
        #[payload]
        string: String,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::Date)]
    struct Date {
        #[payload]
        date: String,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::DecimalString)]
    struct DecimalString {
        #[payload]
        string: String,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::DateTime)]
    struct DateTime {
        #[payload]
        datetime: String,
    }

    // TODO: need to support floating point in number parse
    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::FloatingPoint32)]
    struct FloatingPoint32 {
        val: u32,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::FloatingPoint64)]
    struct FloatingPoint64 {
        val: u64,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::IntegerString)]
    struct IntegerString {
        #[payload]
        val: String,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::LongString)]
    struct LongString {
        #[payload]
        val: String,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::LongText)]
    struct LongText {
        #[payload]
        val: String,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::OtherByte)]
    struct OtherByte {
        #[payload]
        val: Vec<u8>,
    }

    #[derive(Debug)]
    // TODO: again, floating point parse
    #[tag(ValueRepr, ValueRepr::OtherDouble)]
    struct OtherDouble {
        #[trailing]
        f64s: u64,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::OtherFloat)]
    struct OtherFloat {
        #[trailing]
        f32s: u32,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::OtherLong)]
    struct OtherLong {
        #[trailing]
        u32s: u32,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::OtherVeryLong)]
    struct OtherVeryLong {
        #[trailing]
        u64s: u64,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::OtherWord)]
    struct OtherWord {
        #[trailing]
        u16s: u16,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::PersonName)]
    struct PersonName {
        #[payload]
        name: String,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::ShortString)]
    struct ShortString {
        #[payload]
        val: String,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::SignedLong)]
    struct SignedLong {
        val: i32,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::ItemSequence)]
    struct ItemSequence {
        #[payload]
        bytes: Vec<u8>,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::SignedShort)]
    struct SignedShort {
        val: i16,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::ShortText)]
    struct ShortText {
        #[payload]
        val: String,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::SignedVeryLong)]
    struct SignedVeryLong {
        val: i64,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::Time)]
    struct Time {
        #[payload]
        val: String,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::UnlimitedCharacters)]
    struct UnlimitedCharacters {
        #[payload]
        val: String,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::UniqueIdentifier)]
    struct UniqueIdentifier {
        #[payload]
        val: String,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::UnsignedLong)]
    struct UnsignedLong {
        val: u32,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::UnknownRepr)]
    struct UnknownValue {
        #[payload]
        bytes: Vec<u8>,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::UniversalResource)]
    struct UniversalResource {
        #[payload]
        val: String,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::UnsignedShort)]
    struct UnsignedShort {
        val: u16,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::UniqueIdentifier)]
    struct UnlimitedText {
        #[payload]
        val: String,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::UnsignedVeryLong)]
    struct UnsignedVeryLong {
        val: u64,
    }
}

impl<O: atom_parser::Offset> ItemSequence<O> {
    pub fn from_extent(extent: atom_parser::Extent<O, O>) -> Self {
        Self {
            bytes: atom_parser::Payload::from_extent(extent),
            _offset: core::marker::PhantomData,
        }
    }
}

// used for conversion for types that can also be sequences
// see `ValueRepr::supports_undefined_len`
macro_rules! unreachable_sequence_impl {
    ($($t:ident),*$(,)?) => {
        $(
            impl <O> From<ItemSequence<O>> for $t<O> {
                fn from(_: ItemSequence<O>) -> Self {
                    unreachable!()
                }
            }
        )*
    }
}
unreachable_sequence_impl! {
    ApplicationEntity,
    AgeString,
    AttributeTag,
    CodeString,
    Date,
    DecimalString,
    DateTime,
    FloatingPoint32,
    FloatingPoint64,
    IntegerString,
    LongString,
    LongText,
    OtherDouble,
    OtherFloat,
    OtherLong,
    OtherVeryLong,
    OtherWord,
    PersonName,
    ShortString,
    SignedLong,
    SignedShort,
    ShortText,
    SignedVeryLong,
    Time,
    UnlimitedCharacters,
    UniqueIdentifier,
    UnsignedLong,
    UniversalResource,
    UnsignedShort,
    UnlimitedText,
    UnsignedVeryLong,
}

#[derive(Debug)]
pub enum UnknownExplicitValue<O> {
    ApplicationEntity(Delimited<ApplicationEntity, O>),
    AgeString(Delimited<AgeString, O>),
    AttributeTag(Delimited<AttributeTag, O>),
    CodeString(Delimited<CodeString, O>),
    Date(Delimited<Date, O>),
    DecimalString(Delimited<DecimalString, O>),
    DateTime(Delimited<DateTime, O>),
    FloatingPoint32(Trailing<FloatingPoint32, O>),
    FloatingPoint64(Trailing<FloatingPoint64, O>),
    IntegerString(Delimited<IntegerString, O>),
    LongString(Delimited<LongString, O>),
    LongText(Delimited<LongText, O>),
    OtherByte(MaybeSequenced<OtherByte<O>, O>),
    OtherDouble(OtherDouble<O>),
    OtherFloat(OtherFloat<O>),
    OtherLong(OtherLong<O>),
    OtherVeryLong(OtherVeryLong<O>),
    OtherWord(OtherWord<O>),
    PersonName(Delimited<PersonName, O>),
    ShortString(Delimited<ShortString, O>),
    SignedLong(Trailing<SignedLong, O>),
    ItemSequence(ItemSequence<O>),
    SignedShort(Trailing<SignedShort, O>),
    ShortText(Delimited<ShortText, O>),
    SignedVeryLong(Trailing<SignedVeryLong, O>),
    Time(Delimited<Time, O>),
    UnlimitedCharacters(Delimited<UnlimitedCharacters, O>),
    UniqueIdentifier(Delimited<UniqueIdentifier, O>),
    UnsignedLong(Trailing<UnsignedLong, O>),
    Unknown(MaybeSequenced<UnknownValue<O>, O>),
    UniversalResource(Delimited<UniversalResource, O>),
    UnsignedShort(Trailing<UnsignedShort, O>),
    UnlimitedText(Delimited<UnlimitedText, O>),
    UnsignedVeryLong(Trailing<UnsignedVeryLong, O>),
}

impl<O: atom_parser::Offset> UnknownExplicitValue<O> {
    pub fn parse_from_vr<R: atom_parser::Reader<O>, P: atom_parser::Options>(
        reader: &mut R,
        opts: &P,
        vr: ValueRepr,
    ) -> Result<Self, atom_parser::ParseError> {
        use atom_parser::{Padded, Parse};
        let len = if vr.uses_extended_len() {
            let _reserved = <[u8; 2]>::parse(reader, opts)?;
            u32::parse(reader, opts)?
        } else {
            u16::parse(reader, opts)? as u32
        };

        if len == u32::MAX {
            if !vr.supports_undefined_len() {
                panic!()
            }
            let extent = crate::sequence::parse_item_sequence_explicit_undefined_len(reader, opts)?;
            let sequence = ItemSequence::from_extent(extent);

            return Ok(match vr {
                ValueRepr::OtherByte => Self::OtherByte(MaybeSequenced::Sequenced(sequence)),
                ValueRepr::ItemSequence => Self::ItemSequence(sequence),
                ValueRepr::UnknownRepr => Self::Unknown(MaybeSequenced::Sequenced(sequence)),
                _ => unreachable!(),
            });
        }

        Ok(match vr {
            ValueRepr::ApplicationEntity => Self::ApplicationEntity(
                <Padded<O, u32, Delimited<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::AgeString => Self::AgeString(
                <Padded<O, u32, Delimited<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::AttributeTag => Self::AttributeTag(
                <Padded<O, u32, Delimited<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::CodeString => Self::CodeString(
                <Padded<O, u32, Delimited<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::Date => Self::Date(<Padded<O, u32, Delimited<_>>>::parse_from_len(
                len, reader, opts,
            )?),
            ValueRepr::DecimalString => Self::DecimalString(
                <Padded<O, u32, Delimited<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::DateTime => Self::DateTime(<Padded<O, u32, Delimited<_>>>::parse_from_len(
                len, reader, opts,
            )?),
            ValueRepr::FloatingPoint32 => Self::FloatingPoint32(
                <Padded<O, u32, Trailing<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::FloatingPoint64 => Self::FloatingPoint64(
                <Padded<O, u32, Trailing<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::IntegerString => Self::IntegerString(
                <Padded<O, u32, Delimited<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::LongString => Self::LongString(
                <Padded<O, u32, Delimited<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::LongText => Self::LongText(<Padded<O, u32, Delimited<_>>>::parse_from_len(
                len, reader, opts,
            )?),
            ValueRepr::OtherByte => {
                Self::OtherByte(MaybeSequenced::Normal(
                    <Padded<O, u32, OtherByte>>::parse_from_len(len, reader, opts)?,
                ))
            }
            ValueRepr::OtherDouble => Self::OtherDouble(
                <Padded<O, u32, OtherDouble>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::OtherFloat => Self::OtherFloat(
                <Padded<O, u32, OtherFloat>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::OtherLong => Self::OtherLong(<Padded<O, u32, OtherLong>>::parse_from_len(
                len, reader, opts,
            )?),
            ValueRepr::OtherVeryLong => Self::OtherVeryLong(
                <Padded<O, u32, OtherVeryLong>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::OtherWord => Self::OtherWord(<Padded<O, u32, OtherWord>>::parse_from_len(
                len, reader, opts,
            )?),
            ValueRepr::PersonName => Self::PersonName(
                <Padded<O, u32, Delimited<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::ShortString => Self::ShortString(
                <Padded<O, u32, Delimited<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::SignedLong => Self::SignedLong(
                <Padded<O, u32, Trailing<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::ItemSequence => Self::ItemSequence(
                <Padded<O, u32, ItemSequence>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::SignedShort => Self::SignedShort(
                <Padded<O, u32, Trailing<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::ShortText => Self::ShortText(
                <Padded<O, u32, Delimited<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::SignedVeryLong => Self::SignedVeryLong(
                <Padded<O, u32, Trailing<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::Time => Self::Time(<Padded<O, u32, Delimited<_>>>::parse_from_len(
                len, reader, opts,
            )?),
            ValueRepr::UnlimitedCharacters => {
                Self::UnlimitedCharacters(<Padded<O, u32, Delimited<_>>>::parse_from_len(
                    len, reader, opts,
                )?)
            }
            ValueRepr::UniqueIdentifier => Self::UniqueIdentifier(
                <Padded<O, u32, Delimited<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::UnsignedLong => Self::UnsignedLong(
                <Padded<O, u32, Trailing<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::UnknownRepr => {
                Self::Unknown(MaybeSequenced::Normal(
                    <Padded<O, u32, UnknownValue>>::parse_from_len(len, reader, opts)?,
                ))
            }
            ValueRepr::UniversalResource => Self::UniversalResource(
                <Padded<O, u32, Delimited<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::UnsignedShort => Self::UnsignedShort(
                <Padded<O, u32, Trailing<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::UnlimitedText => Self::UnlimitedCharacters(
                <Padded<O, u32, Delimited<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::UnsignedVeryLong => Self::UnsignedVeryLong(
                <Padded<O, u32, Trailing<_>>>::parse_from_len(len, reader, opts)?,
            ),
            ValueRepr::Unknown(u) => panic!("found unknown value repr: {u:?}"),
        })
    }

    pub fn parse<R: atom_parser::Reader<O>, P: atom_parser::Options>(
        reader: &mut R,
        opts: &P,
    ) -> Result<Self, atom_parser::ParseError> {
        use atom_parser::Parse;
        let vr = ValueRepr::parse(reader, opts)?;
        Self::parse_from_vr(reader, opts, vr)
    }
}

#[derive(Debug)]
pub enum UnknownDicomEntry<O> {
    Explicit(UnknownExplicitValue<O>),
    Implicit(<UnknownValue as atom_parser::Parsed>::Output<O>),
}

#[derive(Debug)]
pub enum MaybeSequenced<T, O = usize> {
    Normal(T),
    Sequenced(ItemSequence<O>),
}

impl<T: Tag<ValueRepr>, O> Tag<ValueRepr> for MaybeSequenced<T, O> {
    const TAG: ValueRepr = T::TAG;
}

impl<T: atom_parser::Parsed> atom_parser::Parsed for MaybeSequenced<T> {
    type Output<O> = MaybeSequenced<<T as atom_parser::Parsed>::Output<O>, O>;
}

impl<T: atom_parser::Parse<O>, O: atom_parser::Offset> atom_parser::Parse<O> for MaybeSequenced<T> {
    fn parse<R: atom_parser::Reader<O>, P: atom_parser::Options>(
        reader: &mut R,
        options: P,
    ) -> Result<<Self as atom_parser::Parsed>::Output<O>, atom_parser::ParseError> {
        Ok(MaybeSequenced::Normal(T::parse(reader, options)?))
    }
}

impl<T, O> From<ItemSequence<O>> for MaybeSequenced<T, O> {
    fn from(f: ItemSequence<O>) -> Self {
        Self::Sequenced(f)
    }
}

pub trait SmallStringStorage<O: atom_parser::Offset> {
    const MAX_SIZE: usize;
    // FIXME: &mut [u8; Self::SIZE] would be preferred, but is gated behind a const generics flag
    fn read<R: atom_parser::Reader<O>>(
        &self,
        reader: &mut R,
        buf: &mut [u8],
    ) -> Result<usize, atom_parser::IoError>;
}

impl<O: atom_parser::Offset> SmallStringStorage<O> for UniqueIdentifier<O> {
    const MAX_SIZE: usize = 64;
    fn read<R: atom_parser::Reader<O>>(
        &self,
        reader: &mut R,
        buf: &mut [u8],
    ) -> Result<usize, atom_parser::IoError> {
        assert!(buf.len() >= Self::MAX_SIZE);
        let extent = self.val.extent();
        let Ok(extent_len) = extent.len.try_into() else {
            panic!()
        };

        if extent_len > Self::MAX_SIZE {
            panic!()
        } else {
            reader.read_extent(extent, buf)?;
            Ok(extent_len)
        }
    }
}
// TODO: impl for rest of string based types
// - then support for Delimited<T: SmallStringStorage>
