// proc macro generates features that arent used in the
// core crate (e.g store_unused_flags, error_detection, etc)
#![allow(unexpected_cfgs)]

use atom_parser::make_atom;

make_atom! {
    struct A {
        f1: u8,
        f2: u16,
        f3: u32,
        f4: u64,
    }
}

make_atom! {
    struct B {
        #[dynamic_array(size_type = u16, zero_relative = false)]
        f: u64,
        #[pascal_string(u16)]
        pascal: String,
        #[null_terminated_string]
        null_terminated: String,
        #[reserved]
        reserved: [u8; 10],
        #[payload]
        payload: Vec<u8>,
    }

    struct B2 {
        #[dynamic_array(size_type = u16, zero_relative = false)]
        f: u64,
        #[pascal_string(u16)]
        pascal: String,
        #[null_terminated_string]
        null_terminated: String,
        #[reserved]
        reserved: [u8; 10],
        #[trailing_array]
        trailing: u32,
    }
}

make_atom! {
    #[version(0)]
    struct C {
        #[version]
        version: u16,
        b: u32,
    }
}

make_atom! {
    struct E {
        #[flags(u32)]
        flags: struct Flags {},
    }
}

make_atom! {
    #[version(0)]
    #[atom("efgh")]
    struct F {
        #[full_box]
        struct Flags { },
    }
}

make_atom! {
    #[atom("hijk")]
    struct G {
        #[children]
        enum Child { }
    }
}

make_atom! {
    #[atom("lmno")]
    struct H {
        #[children(u32)]
        enum Child {}
    }
}

make_atom! {
    struct I {
        #[payload_length]
        len: u32,
        #[payload]
        payload: Vec<u8>,
    }
}

make_atom! {
    struct J {
        #[payload_length]
        len: u32,
        #[trailing_array]
        payload: u32,
    }
}

#[test]
fn test_compile() {}

#[cfg(all(feature = "alloc", feature = "provided_readers"))]
#[test]
fn null_terminated() {
    make_atom! {
        struct A {
            #[null_terminated_array]
            null_terminated: u32,
            after: u8,
        }
    }
    #[cfg(feature = "sync_parsing")]
    {
        let bytes = vec![
            0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 4, 0, 0, 0, 0, 128,
        ];
        let mut r = atom_parser::InMemoryReader::from_buf(bytes);
        let opts = atom_parser::ParseOptions::default();
        use atom_parser::Parse;
        let a = A::parse(&mut r, &opts).unwrap();
        let nums = a
            .null_terminated(&mut r, &opts)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(nums, vec![1, 2, 3, 4]);
        assert_eq!(a.after, 128);
    }
}

#[cfg(all(feature = "alloc", feature = "provided_readers"))]
#[test]
fn padding() {
    make_atom! {
        struct Padded {
            padded: WithPadding,
            after: u16,
        }

        struct WithPadding {
            #[payload_length]
            len: u32,
            #[padded]
            padded: u8,
        }
    }

    #[cfg(feature = "sync_parsing")]
    {
        let bytes = vec![0, 0, 0, 2, 100, 123, 0, 200];

        let mut r = atom_parser::InMemoryReader::from_buf(bytes);
        let opts = atom_parser::ParseOptions::default();
        use atom_parser::Parse;
        let padded = Padded::parse(&mut r, &opts).unwrap();
        assert_eq!(padded.padded.padded, 100);
        assert_eq!(padded.after, 200);
    }
}

#[cfg(all(feature = "alloc", feature = "provided_readers"))]
#[test]
fn varint() {
    use atom_parser::Varint;
    make_atom! {
        #[derive(PartialEq, Debug)]
        struct Varints {
            #[endianess(little)]
            v1: Varint<u16>,
            #[endianess(big)]
            v2: Varint<u16>,
        }
    }

    #[cfg(feature = "sync_parsing")]
    {
        let bytes = vec![0x7f, 0x7f];
        let mut r = atom_parser::InMemoryReader::from_buf(bytes);
        let opts = atom_parser::ParseOptions::default();
        use atom_parser::Parse;
        let varints = Varints::parse(&mut r, &opts).unwrap();
        assert_eq!(varints, Varints { v1: 127, v2: 127 });

        let bytes = vec![0xf0, 0x7f, 0xf0, 0x7f];
        let mut r = atom_parser::InMemoryReader::from_buf(bytes);
        let opts = atom_parser::ParseOptions::default();
        let varints = Varints::parse(&mut r, &opts).unwrap();
        assert_eq!(
            varints,
            Varints {
                v1: 16368,
                v2: 14463,
            }
        );
    }
}

#[cfg(all(feature = "alloc", feature = "provided_readers"))]
#[test]
fn zigzag() {
    use atom_parser::ZigZag;
    make_atom! {
        #[derive(PartialEq, Debug)]
        struct ZigZagEncoded {
            #[endianess(little)]
            v1: ZigZag<i32>,
            #[endianess(big)]
            v2: ZigZag<i32>,
        }
    }

    #[cfg(feature = "sync_parsing")]
    {
        use atom_parser::Parse;

        let bytes = vec![0x7f, 0x7f];
        let mut r = atom_parser::InMemoryReader::from_buf(bytes);
        let opts = atom_parser::ParseOptions::default();
        let zigzag = ZigZagEncoded::parse(&mut r, &opts).unwrap();
        assert_eq!(zigzag, ZigZagEncoded { v1: -64, v2: -64 });

        let bytes = vec![0xac, 0x02, 0xac, 0x02];
        let mut r = atom_parser::InMemoryReader::from_buf(bytes);
        let opts = atom_parser::ParseOptions::default();
        let zigzag = ZigZagEncoded::parse(&mut r, &opts).unwrap();
        assert_eq!(zigzag, ZigZagEncoded { v1: 150, v2: 2817 });

        let bytes = vec![0xab, 0x02, 0xab, 0x02];
        let mut r = atom_parser::InMemoryReader::from_buf(bytes);
        let opts = atom_parser::ParseOptions::default();
        let zigzag = ZigZagEncoded::parse(&mut r, &opts).unwrap();
        assert_eq!(zigzag, ZigZagEncoded { v1: -150, v2: 2753 });
    }
}

#[cfg(all(feature = "alloc", feature = "provided_readers"))]
#[test]
fn dynamic_array() {
    make_atom! {
        #[derive(Debug)]
        struct NonzeroDynamicArray {
            #[dynamic_array(size_type = core::num::NonZero<u8>, zero_relative = false)]
            items: u16,
        }

        #[derive(Debug)]
        struct DynamicArray {
            #[dynamic_array(size_type = u8, zero_relative = false)]
            items: u16,
        }
    }

    #[cfg(feature = "sync_parsing")]
    {
        use atom_parser::Parse;

        let bytes = vec![0x01, 0x00, 0x02, 0x00, 0x01];
        let mut r1 = atom_parser::InMemoryReader::from_bytes(&bytes);
        let mut r2 = atom_parser::InMemoryReader::from_bytes(&bytes);
        let opts = atom_parser::ParseOptions::default();
        let nonzero = NonzeroDynamicArray::parse(&mut r1, &opts).unwrap();
        let zeroable = DynamicArray::parse(&mut r2, &opts).unwrap();
        let nonzero = nonzero
            .items(&mut r1, &opts)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let zeroable = zeroable
            .items(&mut r2, &opts)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(nonzero, zeroable);
    }
}
