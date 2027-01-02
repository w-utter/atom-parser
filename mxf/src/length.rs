use atom_parser::{Offset, ParseError, Parsed, Readable, make_atom};

make_atom! {
    struct RawLength {
        first: u8,
        #[padded(u8, if first >= 0x80 { first & (!0x80) } else { 0 })]
        bytes: atom_parser::WithHashedOutput<Bytes, LengthHash>,
    }

    struct Bytes {
        #[payload]
        bytes: Vec<u8>,
    }
}

#[derive(Default)]
struct LengthHash {
    len: u64,
}

impl atom_parser::FullHasher for LengthHash {
    type Hash = u64;
    fn hash(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.len = (self.len << 8) | (*byte as u64);
        }
    }

    fn finish(self) -> Self::Hash {
        self.len
    }
}

pub struct LengthMap;

impl atom_parser::TryMapOnce for LengthMap {
    type Input = RawLength;
    type Output = u64;
    fn try_map<O: Offset, R: Readable<O>>(
        arg: <RawLength as Parsed>::Output<O>,
        _: &R,
    ) -> Result<u64, ParseError> {
        Ok(if arg.first >= 0x80 {
            let len = arg.first & (!0x80);
            if len == 0 || len > 8 {
                panic!("unsupported len");
            }
            arg.bytes.hash
        } else {
            arg.first as u64
        })
    }
}

pub type Length = atom_parser::TryMap<LengthMap>;
