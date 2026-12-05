use crate::ValueRepr;
use crate::values::{ItemSequence, UnknownExplicitValue};
use atom_parser::{
    AsyncParse, Offset, Options, Padded, Parse, ParseError, Parsed, PollReader, Reader,
    SwapOffsets, Tag,
};

pub struct TagLength<T: Tag<ValueRepr>>(core::marker::PhantomData<T>);

impl<T: Tag<ValueRepr>> TagLength<T> {
    pub fn parse_explicit<O: Offset, R: Reader<O>, P: Options>(
        reader: &mut R,
        opts: &P,
    ) -> Result<Result<<T as Parsed>::Output<O>, UnknownExplicitValue<O>>, ParseError>
    where
        T: Parse<O>,
        <T as atom_parser::Parsed>::Output<O>: From<ItemSequence<O>>,
    {
        let vr = ValueRepr::parse(reader, opts)?;
        if vr != T::TAG && !matches!(T::TAG, ValueRepr::UnknownRepr) {
            return Ok(Err(UnknownExplicitValue::parse_from_vr(reader, opts, vr)?));
        }

        let len = if T::TAG.uses_extended_len() {
            let _reserved = <[u8; 2]>::parse(reader, opts)?;

            let len = u32::parse(reader, opts)?;
            if len == u32::MAX {
                if !T::TAG.supports_undefined_len() {
                    panic!()
                }
                let extent =
                    crate::sequence::parse_item_sequence_explicit_undefined_len(reader, opts)?;
                let sequence = ItemSequence::from_extent(extent);
                return Ok(Ok(sequence.into()));
            } else {
                len
            }
        } else {
            u16::parse(reader, opts)? as u32
        };
        Ok(Ok(<Padded<O, u32, T>>::parse_from_len(len, reader, opts)?))
    }

    pub async fn parse_explicit_async<
        O: Offset + Unpin,
        R: PollReader<O> + SwapOffsets<O> + Unpin,
        P: Options + Unpin,
    >(
        reader: &mut R,
        opts: &P,
    ) -> Result<<T as Parsed>::Output<O>, ParseError>
    where
        T: AsyncParse<O>,
        <T as Parsed>::Output<O>: Unpin + From<ItemSequence<O>>,
    {
        let vr = ValueRepr::parse_async(reader, opts).await?;
        if vr != T::TAG && !matches!(T::TAG, ValueRepr::UnknownRepr) {
            panic!("expected: {:?}, found {vr:?}", T::TAG);
        }

        let len = if T::TAG.uses_extended_len() {
            let _reserved = <[u8; 2]>::parse_async(reader, opts).await?;
            let len = u32::parse_async(reader, opts).await?;

            if len == u32::MAX {
                todo!("async impl")
            } else {
                len
            }
        } else {
            u16::parse_async(reader, opts).await? as u32
        };
        <Padded<O, u32, T>>::create_fut_from_len(len, reader, opts).await
    }

    pub fn parse_implicit<O: Offset, R: Reader<O>, P: Options>(
        reader: &mut R,
        opts: &P,
    ) -> Result<<T as Parsed>::Output<O>, ParseError>
    where
        T: Parse<O>,
        <T as Parsed>::Output<O>: From<ItemSequence<O>>,
    {
        let len = u32::parse(reader, opts)?;
        if len == u32::MAX {
            if !T::TAG.supports_undefined_len() {
                panic!();
            }
            let extent = crate::sequence::parse_item_sequence_implicit_undefined_len(reader, opts)?;
            let sequence = ItemSequence::from_extent(extent);
            return Ok(sequence.into());
        }
        <Padded<O, u32, T>>::parse_from_len(len, reader, opts)
    }

    pub async fn parse_implicit_async<
        O: Offset + Unpin,
        R: PollReader<O> + SwapOffsets<O> + Unpin,
        P: Options + Unpin,
    >(
        reader: &mut R,
        opts: &P,
    ) -> Result<<T as Parsed>::Output<O>, ParseError>
    where
        T: AsyncParse<O>,
        <T as Parsed>::Output<O>: Unpin,
    {
        let len = u32::parse_async(reader, opts).await?;
        if len == u32::MAX {
            todo!("async impl")
        }
        <Padded<O, u32, T>>::create_fut_from_len(len, reader, opts).await
    }
}
