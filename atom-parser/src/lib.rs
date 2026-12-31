#![feature(maybe_uninit_array_assume_init)]
#![feature(core_io)]
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "alloc")]
extern crate alloc;

pub mod atom_size;
pub use atom_size::AtomSize;
#[cfg(feature = "async_parsing")]
pub use atom_size::AtomSizeParse;

pub mod integer_parse;
#[cfg(feature = "async_parsing")]
pub use integer_parse::IntegerParse;

pub mod array;
#[cfg(feature = "sync_parsing")]
pub use array::DynamicArrayIter;
pub use array::{
    ArrayBounds, ArrayGuard, ArraySize, DynamicArray, NullTerminated, PredicatedArray,
    TryFromArraySize,
};
#[cfg(feature = "async_parsing")]
pub use array::{ArrayParse, AsyncDynamicArrayIter, AsyncPredicatedParse, DynamicArrayParse};

#[cfg(feature = "async_parsing")]
pub mod async_iter_state;
#[cfg(feature = "async_parsing")]
pub use async_iter_state::AsyncIterState;

pub mod fourcc;
pub use fourcc::FourCC;
#[cfg(feature = "async_parsing")]
pub use fourcc::FourCCParse;

pub mod atom_header;
pub use atom_header::AtomHeader;
#[cfg(feature = "async_parsing")]
pub use atom_header::AtomHeaderParse;

pub mod reader;
pub use reader::{Offset, Readable, SwapOffsets};
// impl_take_reader is also exported from here
#[cfg(all(
    feature = "provided_readers",
    feature = "std",
    unix,
    feature = "async_parsing"
))]
pub use reader::AsyncFileReader;
#[cfg(all(
    feature = "provided_readers",
    feature = "std",
    unix,
    feature = "sync_parsing"
))]
pub use reader::FileReader;
#[cfg(all(feature = "provided_readers", feature = "sync_parsing"))]
pub use reader::FromBytes;
#[cfg(all(feature = "provided_readers", feature = "async_parsing"))]
pub use reader::FromBytesAsync;
#[cfg(all(
    feature = "provided_readers",
    any(feature = "sync_parsing", feature = "async_parsing")
))]
pub use reader::InMemoryReader;
#[cfg(feature = "async_parsing")]
pub use reader::{
    AsyncRandomAccessReader, AsyncReadCstr, AsyncReader, AsyncSeek, BackwardsPollReader,
    PollReader, RandomAccessPollReader, TakeReader,
};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
pub use reader::{BacktrackReader, TrailingReader};
#[cfg(feature = "sync_parsing")]
pub use reader::{BackwardsReader, RandomAccessReader, Reader};

pub mod parse_options;
pub use parse_options::{Endianess, Options, ParseOptions};
pub mod error;
#[cfg(feature = "alloc")]
pub use error::ExtentError;
pub use error::{IoError, ParseError, TryFromIntError};

pub mod children;
#[cfg(feature = "sync_parsing")]
pub use children::ChildrenIter;
#[cfg(feature = "async_parsing")]
pub use children::{AsyncChildrenIter, ChildrenParse, SizedChildrenParse};
pub use children::{Children, SizedChildren};

pub mod string;
pub use string::{NullTerminatedString, PascalString};
#[cfg(feature = "async_parsing")]
pub use string::{NullTerminatedStringParse, PascalStringParse};

pub mod payload;
pub use payload::Payload;
#[cfg(feature = "async_parsing")]
pub use payload::PayloadParse;

pub mod trailing;
pub use trailing::Trailing;
#[cfg(feature = "sync_parsing")]
pub use trailing::TrailingIterator;
#[cfg(feature = "async_parsing")]
pub use trailing::{AsyncTrailingIterator, TrailingParse};

pub mod parse;
#[cfg(feature = "async_parsing")]
pub use parse::AsyncParse;
#[cfg(feature = "sync_parsing")]
pub use parse::Parse;
pub use parse::Parsed;

pub mod flags;
pub use flags::{Flags, FlagsParse};
pub mod version;
pub use version::UnknownVersion;
pub mod atom;
pub use atom::AnonymousAtom;
pub mod bits;
pub use bits::Bits;
pub mod padded;
pub use padded::Padded;
pub mod tag;
pub use tag::{Atom, Tag};
pub mod character_code;
pub use character_code::CharacterCode;

pub mod hash;
pub use hash::{CombinedHasher, FullHasher, Hasher, WithHashedOutput};

pub mod varint;
pub use varint::{Varint, ZigZag};

pub mod zst;

pub mod map;
pub use map::{Map, MapOnce, TryMap, TryMapOnce};

#[cfg(feature = "derive")]
pub use atom_parser_derive::make_atom;
#[cfg(feature = "async_parsing")]
pub use futures_core::Stream as AsyncIterator;

pub mod bytes;
pub use bytes::Bytes;

/// offset + Size
#[derive(Debug, Clone, Copy)]
pub struct Extent<O, S> {
    pub offset: O,
    pub len: S,
}
