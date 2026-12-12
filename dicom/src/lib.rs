use atom_parser::make_atom;
mod explicit_len;

mod dictionary;
pub use dictionary::{DicomEntry, DicomMetaInfo, DictionaryValue};
mod values;
pub use values::{SmallStringStorage, ValueRepr};
mod sequence;

make_atom! {
    #[derive(Debug)]
    struct DicomFile {
        #[reserved]
        preable: [u8; 128],
        #[expected(*b"DICM")]
        magic: [u8; 4],
        // the layout of this data is ambiguous
        // e.g to transfer syntax & endianess
        #[payload]
        data: Vec<u8>,
    }
}

impl ValueRepr {
    pub const fn multi_is_delimited(&self) -> bool {
        matches!(
            self,
            Self::ApplicationEntity
                | Self::AgeString
                | Self::CodeString
                | Self::Date
                | Self::DecimalString
                | Self::DateTime
                | Self::IntegerString
                | Self::LongString
                | Self::LongText
                | Self::PersonName
                | Self::ShortString
                | Self::ShortText
                | Self::Time
                | Self::UnlimitedCharacters
                | Self::UniqueIdentifier
                | Self::UniversalResource
                | Self::UnlimitedText
        )
    }

    pub const fn uses_extended_len(&self) -> bool {
        // Table 6.2-1
        // anything that has a max value of 2^32 - size_of<Self>()
        matches!(
            self,
            Self::OtherByte
                | Self::OtherDouble
                | Self::OtherFloat
                | Self::OtherLong
                | Self::OtherVeryLong
                | Self::OtherWord
                | Self::UnknownRepr
                | Self::ItemSequence
                | Self::UnlimitedCharacters
                | Self::UnlimitedText
                | Self::UniversalResource
        )
    }

    pub const fn supports_undefined_len(&self) -> bool {
        matches!(
            self,
            Self::OtherByte | Self::ItemSequence | Self::UnknownRepr
        )
    }
}

pub struct TransferSyntaxCtx {
    transfer_syntax: TransferSyntax,
    endianess: atom_parser::Endianess,
}

pub struct WithTransferSyntax<'a, T> {
    pub ctx: &'a TransferSyntaxCtx,
    pub opts: T,
}

impl<'a, T: atom_parser::Options> atom_parser::Options for WithTransferSyntax<'a, T> {
    fn options(&self) -> &atom_parser::ParseOptions {
        self.opts.options()
    }
    fn endianess(&self) -> &atom_parser::Endianess {
        &self.ctx.endianess
    }
}

pub enum TransferSyntax {
    // default (endianess not included)
    Implicit,
    Explicit,
    DeflatedExplicit,

    // jpeg
    JpegBaseline8Bit,
    JpegBaseline12Bit,
    JpegLossless,
    JpegLosslessFOP,
    JpegLSLossless,
    JpegLSLossy,
    Jpeg2000Lossless,
    Jpeg2000Lossy,
    Jpeg2000P2Lossless,
    Jpeg2000P2Lossy,

    Jpip,
    JpipDeflate,
    Rle,
    Rfc2557Mime,

    Mpeg2MainProfile,
    Mpeg4AvcHighProfile,
    Mpeg4AvcBdHighProfile,

    HTJP2000Lossless,
    HTJP2000RPCLLossless,
    HTJP2000Lossy,
}

macro_rules! update_transfer_syntax_ctx_from_uid {
    ($([$uid:pat => $syntax:ident $(, $endianess:ident)?]),*$(,)?) => {
        pub fn update_from_transfer_syntax_uid(&mut self, uid: &[u8]) -> bool {
            match uid {
                $(
                    $uid => {
                        self.transfer_syntax = TransferSyntax::$syntax;
                        $(
                            self.endianess = atom_parser::Endianess::$endianess;
                        )?
                        true
                    }
                )*
                u => {
                    println!("unknown transfer syntax uid: {u:?}");
                    false
                }
            }
        }
    }
}

impl TransferSyntaxCtx {
    update_transfer_syntax_ctx_from_uid! {
        // default syntaxes
        [b"1.2.840.10008.1.2" => Implicit],
        [b"1.2.840.10008.1.2.1" => Explicit],
        [b"1.2.840.10008.1.2.1.99" => DeflatedExplicit],
        [b"1.2.840.10008.1.2.2" => Explicit, Big],
        // jpeg
        [b"1.2.840.10008.1.2.4.50" => JpegBaseline8Bit],
        [b"1.2.840.10008.1.2.4.51" => JpegBaseline12Bit],
        [b"1.2.840.10008.1.2.4.57" => JpegLossless],
        [b"1.2.840.10008.1.2.4.70" => JpegLosslessFOP],
        [b"1.2.840.10008.1.2.4.80" => JpegLSLossless],
        [b"1.2.840.10008.1.2.4.81" => JpegLSLossy],
        [b"1.2.840.10008.1.2.4.90" => Jpeg2000Lossless],
        [b"1.2.840.10008.1.2.4.91" => Jpeg2000Lossy],
        [b"1.2.840.10008.1.2.4.92" => Jpeg2000P2Lossless],
        [b"1.2.840.10008.1.2.4.93" => Jpeg2000P2Lossy],
        // other image formats
        [b"1.2.840.10008.1.2.4.94" => Jpip],
        [b"1.2.840.10008.1.2.4.95" => JpipDeflate],
        [b"1.2.840.10008.1.2.5" => Rle],
        [b"1.2.840.10008.1.2.6.1" => Rfc2557Mime],
        // video
        [b"1.2.840.10008.1.2.4.100" => Mpeg2MainProfile],
        [b"1.2.840.10008.1.2.4.102" => Mpeg4AvcHighProfile],
        [b"1.2.840.10008.1.2.4.103" => Mpeg4AvcBdHighProfile],
        // high throughput jpeg 2000
        [b"1.2.840.10008.1.2.4.201" => HTJP2000Lossless],
        [b"1.2.840.10008.1.2.4.202" => HTJP2000RPCLLossless],
        [b"1.2.840.10008.1.2.4.203" => HTJP2000Lossy],
    }
}

impl TransferSyntax {
    pub fn is_implicit(&self) -> bool {
        matches!(self, Self::Implicit)
    }
    pub fn is_explicit(&self) -> bool {
        !self.is_implicit()
    }
}

make_atom! {
    #[derive(Clone, Copy, Debug, PartialEq)]
    #[enum_repr(u16)]
    enum Group {
        Metadata = 0x0002,
        DicomDir = 0x0004,
        IdentifyingInfo = 0x0008,

        ItemIdentifiers = 0xfffe,
    }

    #[derive(Debug, Clone, Copy)]
    struct GroupAndElement(Group, u16);
}

#[cfg(all(test, any(feature = "async_parsing", feature = "sync_parsing")))]
const TEST_FILE: &str = "../0002.DCM";

#[cfg(feature = "sync_parsing")]
#[test]
fn dicom() {
    #[cfg(feature = "std")]
    let mut r = atom_parser::FileReader::<_, 1024>::from_path(TEST_FILE).unwrap();
    #[cfg(not(feature = "std"))]
    let mut r = {
        let bytes = std::fs::read(TEST_FILE).unwrap();
        atom_parser::InMemoryReader::from_buf(bytes)
    };

    let opts = atom_parser::ParseOptions {
        endianess: atom_parser::Endianess::Little,
        ..Default::default()
    };
    use atom_parser::{Parse, Readable};
    let dicom = DicomFile::parse(&mut r, &opts).unwrap();
    let mut r = atom_parser::BacktrackReader::from_extent(&mut r, dicom.data.extent());
    let mut ctx = TransferSyntaxCtx {
        transfer_syntax: TransferSyntax::Explicit,
        endianess: atom_parser::Endianess::Little,
    };
    let mut string_buf = [0u8; 128];
    while r.remaining_size() > 0 {
        let entry = DicomEntry::parse(&mut r, &opts, &mut ctx).unwrap();
        match entry {
            DicomEntry::Meta(DicomMetaInfo::TransferSyntaxUID(uid)) => {
                use values::SmallStringStorage;
                let len = uid.unwrap().read(&mut r, &mut string_buf).unwrap();
                ctx.update_from_transfer_syntax_uid(&string_buf[..len]);
            }
            o => println!("entry: {o:?}"),
        }
    }
    panic!()
}

// FIXME: this needs increased default stack size (4mb seems to work)
// otherwise this will overflow the stack
#[cfg(feature = "async_parsing")]
#[tokio::test]
async fn dicom_async() {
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
        endianess: atom_parser::Endianess::Little,
        ..Default::default()
    };
    use atom_parser::{AsyncParse, Readable};
    let dicom = DicomFile::parse_async(&mut r, &opts).await.unwrap();
    let mut r = atom_parser::BacktrackReader::from_extent(&mut r, dicom.data.extent());
    let mut ctx = TransferSyntaxCtx {
        transfer_syntax: TransferSyntax::Explicit,
        endianess: atom_parser::Endianess::Little,
    };
    let mut string_buf = [0u8; 128];
    while r.remaining_size() > 0 {
        let entry = DicomEntry::parse_async(&mut r, &opts, &mut ctx)
            .await
            .unwrap();
        match entry {
            DicomEntry::Meta(DicomMetaInfo::TransferSyntaxUID(uid)) => {
                use values::SmallStringStorage;
                let len = uid
                    .unwrap()
                    .async_read(&mut r, &mut string_buf)
                    .await
                    .unwrap();
                ctx.update_from_transfer_syntax_uid(&string_buf[..len]);
            }
            o => println!("entry: {o:?}"),
        }
    }
    panic!()
}
