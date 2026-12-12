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

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::FloatingPoint32)]
    struct FloatingPoint32 {
        val: f32,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::FloatingPoint64)]
    struct FloatingPoint64 {
        val: f64,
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
    #[tag(ValueRepr, ValueRepr::OtherDouble)]
    struct OtherDouble {
        #[trailing]
        f64s: f64,
    }

    #[derive(Debug)]
    #[tag(ValueRepr, ValueRepr::OtherFloat)]
    struct OtherFloat {
        #[trailing]
        f32s: f32,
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
    #[cfg(feature = "sync_parsing")]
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

    #[cfg(feature = "sync_parsing")]
    pub fn parse<R: atom_parser::Reader<O>, P: atom_parser::Options>(
        reader: &mut R,
        opts: &P,
    ) -> Result<Self, atom_parser::ParseError> {
        use atom_parser::Parse;
        let vr = ValueRepr::parse(reader, opts)?;
        Self::parse_from_vr(reader, opts, vr)
    }

    #[cfg(feature = "async_parsing")]
    pub async fn parse_from_vr_async<
        R: atom_parser::AsyncReader<O> + Unpin,
        P: atom_parser::Options + Unpin,
    >(
        reader: &mut R,
        opts: &P,
        vr: ValueRepr,
    ) -> Result<Self, atom_parser::ParseError>
    where
        O: Unpin,
    {
        use atom_parser::{AsyncParse, Padded};
        let len = if vr.uses_extended_len() {
            let _reserved = <[u8; 2]>::parse_async(reader, opts).await?;
            u32::parse_async(reader, opts).await?
        } else {
            u16::parse_async(reader, opts).await? as u32
        };

        if len == u32::MAX {
            if !vr.supports_undefined_len() {
                panic!()
            }
            // FIXME: statemachine can maybe avoid this box
            let extent = Box::pin(
                crate::sequence::parse_item_sequence_explicit_undefined_len_async(reader, opts),
            )
            .await?;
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
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::AgeString => Self::AgeString(
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::AttributeTag => Self::AttributeTag(
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::CodeString => Self::CodeString(
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::Date => Self::Date(
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::DecimalString => Self::DecimalString(
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::DateTime => Self::DateTime(
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::FloatingPoint32 => Self::FloatingPoint32(
                <Padded<O, u32, Trailing<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::FloatingPoint64 => Self::FloatingPoint64(
                <Padded<O, u32, Trailing<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::IntegerString => Self::IntegerString(
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::LongString => Self::LongString(
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::LongText => Self::LongText(
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::OtherByte => Self::OtherByte(MaybeSequenced::Normal(
                <Padded<O, u32, OtherByte>>::create_fut_from_len(len, reader, opts).await?,
            )),
            ValueRepr::OtherDouble => Self::OtherDouble(
                <Padded<O, u32, OtherDouble>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::OtherFloat => Self::OtherFloat(
                <Padded<O, u32, OtherFloat>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::OtherLong => Self::OtherLong(
                <Padded<O, u32, OtherLong>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::OtherVeryLong => Self::OtherVeryLong(
                <Padded<O, u32, OtherVeryLong>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::OtherWord => Self::OtherWord(
                <Padded<O, u32, OtherWord>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::PersonName => Self::PersonName(
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::ShortString => Self::ShortString(
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::SignedLong => Self::SignedLong(
                <Padded<O, u32, Trailing<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::ItemSequence => Self::ItemSequence(
                <Padded<O, u32, ItemSequence>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::SignedShort => Self::SignedShort(
                <Padded<O, u32, Trailing<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::ShortText => Self::ShortText(
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::SignedVeryLong => Self::SignedVeryLong(
                <Padded<O, u32, Trailing<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::Time => Self::Time(
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::UnlimitedCharacters => Self::UnlimitedCharacters(
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::UniqueIdentifier => Self::UniqueIdentifier(
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::UnsignedLong => Self::UnsignedLong(
                <Padded<O, u32, Trailing<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::UnknownRepr => Self::Unknown(MaybeSequenced::Normal(
                <Padded<O, u32, UnknownValue>>::create_fut_from_len(len, reader, opts).await?,
            )),
            ValueRepr::UniversalResource => Self::UniversalResource(
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::UnsignedShort => Self::UnsignedShort(
                <Padded<O, u32, Trailing<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::UnlimitedText => Self::UnlimitedCharacters(
                <Padded<O, u32, Delimited<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::UnsignedVeryLong => Self::UnsignedVeryLong(
                <Padded<O, u32, Trailing<_>>>::create_fut_from_len(len, reader, opts).await?,
            ),
            ValueRepr::Unknown(u) => panic!("found unknown value repr: {u:?}"),
        })
    }

    #[cfg(feature = "async_parsing")]
    pub async fn parse_async<
        R: atom_parser::AsyncReader<O> + Unpin,
        P: atom_parser::Options + Unpin,
    >(
        reader: &mut R,
        opts: &P,
    ) -> Result<Self, atom_parser::ParseError>
    where
        O: Unpin,
    {
        use atom_parser::AsyncParse;
        let vr = ValueRepr::parse_async(reader, opts).await?;
        Self::parse_from_vr_async(reader, opts, vr).await
    }
}

#[derive(Debug)]
pub enum UnknownImplicitValue<O> {
    Value(<UnknownValue as atom_parser::Parsed>::Output<O>),
    Sequence(ItemSequence<O>),
}

#[derive(Debug)]
pub enum UnknownDicomEntry<O> {
    Explicit(UnknownExplicitValue<O>),
    Implicit(UnknownImplicitValue<O>),
}

#[derive(Debug)]
pub enum MaybeSequenced<T, O = usize> {
    Normal(T),
    Sequenced(ItemSequence<O>),
}

#[cfg(feature = "async_parsing")]
pub struct AsyncMaybeSequencedParse<
    T: atom_parser::AsyncParse<O>,
    R: atom_parser::PollReader<O> + Unpin,
    P: atom_parser::Options + Unpin,
    O: atom_parser::Offset + Unpin,
>(T::Fut<P, R>)
where
    <T as atom_parser::Parsed>::Output<O>: Unpin;

#[cfg(feature = "async_parsing")]
impl<
    T: atom_parser::AsyncParse<O>,
    R: atom_parser::PollReader<O> + Unpin,
    P: atom_parser::Options + Unpin,
    O: atom_parser::Offset + Unpin,
> Future for AsyncMaybeSequencedParse<T, R, P, O>
where
    <T as atom_parser::Parsed>::Output<O>: Unpin,
{
    type Output =
        Result<MaybeSequenced<<T as atom_parser::Parsed>::Output<O>, O>, atom_parser::ParseError>;
    fn poll(
        mut self: core::pin::Pin<&mut Self>,
        cx: &mut core::task::Context<'_>,
    ) -> core::task::Poll<Self::Output> {
        let res = core::task::ready!(core::pin::Pin::new(&mut self.0).poll(cx))?;
        core::task::Poll::Ready(Ok(MaybeSequenced::Normal(res)))
    }
}

#[cfg(feature = "async_parsing")]
impl<
    T: atom_parser::AsyncParse<O>,
    R: atom_parser::PollReader<O> + Unpin,
    P: atom_parser::Options + Unpin,
    O: atom_parser::Offset + Unpin,
> atom_parser::TakeReader<P, R> for AsyncMaybeSequencedParse<T, R, P, O>
where
    <T as atom_parser::Parsed>::Output<O>: Unpin,
{
    fn take_reader(self) -> (R, P) {
        self.0.take_reader()
    }
    fn borrow_reader(&mut self) -> (&mut R, &P) {
        self.0.borrow_reader()
    }
}

#[cfg(feature = "async_parsing")]
impl<O: atom_parser::Offset + Unpin, T: atom_parser::AsyncParse<O>> atom_parser::AsyncParse<O>
    for MaybeSequenced<T>
where
    <T as atom_parser::Parsed>::Output<O>: Unpin,
{
    type Fut<P: atom_parser::Options + Unpin, R: atom_parser::PollReader<O> + Unpin> =
        AsyncMaybeSequencedParse<T, R, P, O>;
    fn create_fut<P: atom_parser::Options + Unpin, R: atom_parser::PollReader<O> + Unpin>(
        reader: R,
        options: P,
    ) -> Self::Fut<P, R> {
        AsyncMaybeSequencedParse(T::create_fut(reader, options))
    }
}

impl<T: Tag<ValueRepr>, O> Tag<ValueRepr> for MaybeSequenced<T, O> {
    const TAG: ValueRepr = T::TAG;
}

impl<T: atom_parser::Parsed> atom_parser::Parsed for MaybeSequenced<T> {
    type Output<O> = MaybeSequenced<<T as atom_parser::Parsed>::Output<O>, O>;
}

#[cfg(feature = "sync_parsing")]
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
    #[cfg(feature = "sync_parsing")]
    fn read<R: atom_parser::Reader<O>>(
        &self,
        reader: &mut R,
        buf: &mut [u8],
    ) -> Result<usize, atom_parser::IoError>;

    #[allow(async_fn_in_trait)]
    #[cfg(feature = "async_parsing")]
    async fn async_read<R: atom_parser::AsyncReader<O>>(
        &self,
        reader: &mut R,
        buf: &mut [u8],
    ) -> Result<usize, atom_parser::IoError>
    where
        O: Unpin;
}

macro_rules! small_string_storage {
    ($([$name:ident, $field:ident, $size:expr]),*$(,)?) => {
        $(
            impl<O: atom_parser::Offset> SmallStringStorage<O> for $name<O> {
                const MAX_SIZE: usize = $size;
                #[cfg(feature = "sync_parsing")]
                fn read<R: atom_parser::Reader<O>>(
                    &self,
                    reader: &mut R,
                    buf: &mut [u8],
                ) -> Result<usize, atom_parser::IoError> {
                    assert!(buf.len() >= Self::MAX_SIZE);
                    let extent = self.$field.extent();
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

                #[cfg(feature = "async_parsing")]
                async fn async_read<R: atom_parser::AsyncReader<O>>(
                    &self,
                    reader: &mut R,
                    buf: &mut [u8],
                ) -> Result<usize, atom_parser::IoError> where O: Unpin {
                    assert!(buf.len() >= Self::MAX_SIZE);
                    let extent = self.$field.extent();
                    let Ok(extent_len) = extent.len.try_into() else {
                        panic!()
                    };

                    if extent_len > Self::MAX_SIZE {
                        panic!()
                    } else {
                        reader.async_read_extent(extent, buf).await?;
                        Ok(extent_len)
                    }
                }
            }
        )*
    }
}

small_string_storage! {
    [ApplicationEntity, string, 16],
    [AgeString, string, 4],
    [CodeString, string, 16],
    [Date, date, 8],
    [DecimalString, string, 16],
    [DateTime, datetime, 26],
    [IntegerString, val, 12],
    [LongString, val, 64],
    [PersonName, name, 64],
    [ShortString, val, 16],
    [ShortText, val, 1024],
    [Time, val, 16],
    [UniqueIdentifier, val, 64],
}
