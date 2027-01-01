#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
use atom_parser::Tag;
use atom_parser::{Offset, ParseError, Parsed, Readable, make_atom};

#[derive(Default, Debug)]
pub struct VarintHasher {
    len: Option<u8>,
    output: u64,
}

impl atom_parser::FullHasher for VarintHasher {
    type Hash = (u8, u64);
    fn hash(&mut self, bytes: &[u8]) {
        if self.len.is_none() {
            self.len = Some((bytes[0].leading_zeros()) as u8);
        }

        for byte in bytes {
            self.output = (self.output << 8) | (*byte as u64);
        }
    }

    fn finish(self) -> Self::Hash {
        (self.len.unwrap(), self.output)
    }
}

make_atom! {
    struct RawVariableInt {
        first: core::num::NonZero<u8>,

        #[payload(u8, first.get().leading_zeros() as u8)]
        bytes: Vec<u8>,
    }
}
type VariableInt = atom_parser::WithHashedOutput<RawVariableInt, VarintHasher>;

pub struct MapVint<K>(core::marker::PhantomData<K>);

pub mod vint_kind {
    pub struct AllowUnknownSize;
    pub struct OnlyKnownSizes;
}

impl<K> MapVint<K> {
    fn output_len(len: u8, output: u64) -> Option<u64> {
        if matches!(
            // reserved codelengths for unknown sizes
            (len, output),
            (0, 0xff)
                | (1, 0x7f_ff)
                | (2, 0x3f_ff_ff)
                | (3, 0x1f_ff_ff_ff)
                | (4, 0x0f_ff_ff_ff_ff)
                | (5, 0x07_ff_ff_ff_ff_ff)
                | (6, 0x03_ff_ff_ff_ff_ff_ff)
                | (7, 0x01_ff_ff_ff_ff_ff_ff_ff)
        ) {
            None
        } else {
            // clear the data start marker bit
            let shift = (8 * len) + (8 - len - 1);
            Some(output ^ (1 << shift))
        }
    }
}

impl atom_parser::TryMapOnce for MapVint<vint_kind::OnlyKnownSizes> {
    type Input = VariableInt;
    type Output = u64;
    fn try_map<O: Offset, R: Readable<O>>(
        arg: <VariableInt as Parsed>::Output<O>,
        _: &R,
    ) -> Result<u64, ParseError> {
        let (len, output) = arg.hash;
        Self::output_len(len, output).ok_or(ParseError::UnexpectedValue)
    }
}

impl atom_parser::TryMapOnce for MapVint<vint_kind::AllowUnknownSize> {
    type Input = VariableInt;
    type Output = u64;
    fn try_map<O: Offset, R: Readable<O>>(
        arg: <VariableInt as Parsed>::Output<O>,
        reader: &R,
    ) -> Result<u64, ParseError> {
        let (len, output) = arg.hash;
        Ok(match Self::output_len(len, output) {
            Some(len) => len,
            None => match reader.remaining_size().try_into() {
                Ok(len) => len,
                Err(_) => return Err(ParseError::IntegerConversion(atom_parser::TryFromIntError)),
            },
        })
    }
}

pub type Vint = atom_parser::TryMap<MapVint<vint_kind::OnlyKnownSizes>>;
pub type VintWithUnknown = atom_parser::TryMap<MapVint<vint_kind::AllowUnknownSize>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Id(u64);

impl Id {
    pub const fn new(id: u64) -> Self {
        Self(id)
    }
}

pub struct MapEbmlId;
impl atom_parser::MapOnce for MapEbmlId {
    type Input = VariableInt;
    type Output = Id;
    fn map<O: Offset>(arg: <VariableInt as Parsed>::Output<O>) -> Id {
        Id::new(arg.hash.1)
    }
}

pub type EbmlId = atom_parser::Map<MapEbmlId>;

make_atom! {
    #[derive(Debug)]
    #[tag(Id, Id::new(0x1A45DFA3))]
    struct EbmlHeader {
        #[trailing_array]
        entries: EbmlHeaderEntry,
    }

    #[derive(Debug)]
    struct EbmlHeaderEntry {
        #[tag]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[tagged]
        entry: enum Entry {
            #[override_tag(Id::new(0x4286))]
            Uint as EbmlVersion,
            #[override_tag(Id::new(0x42F7))]
            Uint as EbmlReadVersion,
            #[override_tag(Id::new(0x42F2))]
            Uint as EBMLMaxIDLength,
            #[override_tag(Id::new(0x42F3))]
            Uint as EBMLMaxSizeLength,

            #[override_tag(Id::new(0x4282))]
            StringData as DocType,
            #[override_tag(Id::new(0x4287))]
            Uint as DocTypeVersion,
            #[override_tag(Id::new(0x4285))]
            Uint as DocTypeReadVersion,

            #[override_tag(Id::new(0x4281))]
            ByteData as DocTypeExtension,
            #[override_tag(Id::new(0x4283))]
            StringData as DocTypeExtensionName,
            #[override_tag(Id::new(0x4285))]
            Uint as DocTypeExtensionVersion,

            Crc,
            Void,
        }
    }

    #[derive(Debug)]
    struct StringData {
        #[payload]
        string: String,
    }

    #[derive(Debug)]
    struct ByteData {
        #[payload]
        bytes: String,
    }
}

// global types
make_atom! {
    #[derive(Debug)]
    #[tag(Id, Id::new(0xBF))]
    struct Crc {
        val: u32,
    }

    #[derive(Debug)]
    #[tag(Id, Id::new(0xEC))]
    struct Void {
        #[payload]
        bytes: Vec<u8>,
    }
}

// base types
// FIXME: these all need to be parsed
make_atom! {
    #[derive(Debug)]
    struct Uint {
        #[payload]
        bytes: Vec<u8>,
    }

    #[derive(Debug)]
    struct Int {
        #[payload]
        bytes: Vec<u8>,
    }

    #[derive(Debug)]
    struct Float {
        #[payload]
        bytes: Vec<u8>,
    }

    #[derive(Debug)]
    struct Date {
        #[payload]
        bytes: Vec<u8>,
    }
}

make_atom! {
    struct EbmlFile<T> {
        header: Header,
        root: T,
    }

    #[derive(Debug)]
    struct Header {
        #[expected(EbmlHeader::TAG)]
        tag: EbmlId,
        #[payload_length]
        len: Vint,
        #[padded]
        header: EbmlHeader,
    }
}

impl<T: Parsed, O: core::fmt::Debug> core::fmt::Debug for EbmlFile<T, O>
where
    <T as Parsed>::Output<O>: core::fmt::Debug,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("EbmlFile")
            .field("header", &self.header)
            .finish()
    }
}
