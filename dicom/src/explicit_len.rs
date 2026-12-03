use atom_parser::{Parsed, Parse, AsyncParse, SwapOffsets, Reader, PollReader, Options, Tag, ParseError, Offset, Padded};
use crate::ValueRepr;

pub struct TagLength<T: Tag<ValueRepr>>(core::marker::PhantomData<T>);

impl <T: Tag<ValueRepr>> TagLength<T> {
    pub fn parse_explicit<O: Offset, R: Reader<O>, P: Options>(reader: &mut R, opts: &P) -> Result<<T as Parsed>::Output<O>, ParseError> where T: Parse<O> {
        let vr = ValueRepr::parse(reader, opts)?;
        if vr != T::TAG {
            panic!()
        }

        let len = if T::TAG.uses_extended_len() {
            let _reserved = <[u8; 2]>::parse(reader, opts)?;
            u32::parse(reader, opts)?
        } else {
            u16::parse(reader, opts)? as u32
        };
        <Padded<O, u32, T>>::parse_from_len(len, reader, opts)
    }

    pub async fn parse_explicit_async<O: Offset + Unpin, R: PollReader<O> + SwapOffsets<O> + Unpin, P: Options + Unpin>(reader: &mut R, opts: &P) -> Result<<T as Parsed>::Output<O>, ParseError> where T: AsyncParse<O>, <T as Parsed>::Output<O>: Unpin {
        let vr = ValueRepr::parse_async(reader, opts).await?;
        if vr != T::TAG {
            panic!()
        }

        let len = if T::TAG.uses_extended_len() {
            let _reserved = <[u8; 2]>::parse_async(reader, opts).await?;
            u32::parse_async(reader, opts).await?
            // TODO: should check if its equal to 0xFFFFFFFF
            // if it is, use the delimeter until the end of whatever,
            // otherwise do whats being done currently
        } else {
            u16::parse_async(reader, opts).await? as u32
        };
        <Padded<O, u32, T>>::create_fut_from_len(len, reader, opts).await
    }

    pub fn parse_implicit<O: Offset, R: Reader<O>, P: Options>(reader: &mut R, opts: &P) -> Result<<T as Parsed>::Output<O>, ParseError> where T: Parse<O> {
        let len = u32::parse(reader, opts)?;
        <Padded<O, u32, T>>::parse_from_len(len, reader, opts)
    }

    pub async fn parse_implicit_async<O: Offset + Unpin, R: PollReader<O> + SwapOffsets<O> + Unpin, P: Options + Unpin>(reader: &mut R, opts: &P) -> Result<<T as Parsed>::Output<O>, ParseError> where T: AsyncParse<O>, <T as Parsed>::Output<O>: Unpin {
        let len = u32::parse_async(reader, opts).await?;
        <Padded<O, u32, T>>::create_fut_from_len(len, reader, opts).await
    }
}
