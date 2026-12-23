#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
use atom_parser::{Offset, ParseError, Parsed, Readable, TryMap, TryMapOnce};
#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
pub struct MapChunkSize;

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
impl TryMapOnce for MapChunkSize {
    type Input = i64;
    type Output = u64;
    fn try_map<O: Offset, R: Readable<O>>(
        len: <i64 as Parsed>::Output<O>,
        reader: &R,
    ) -> Result<Self::Output, ParseError> {
        Ok(if len < -1 {
            return Err(ParseError::UnexpectedValue);
        } else if len == -1 {
            let len: u64 = match reader.remaining_size().try_into() {
                Ok(len) => len,
                Err(_) => return Err(ParseError::IntegerConversion(atom_parser::TryFromIntError)),
            };
            len
        } else {
            len as u64
        })
    }
}

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
pub type ChunkSize = TryMap<MapChunkSize>;
