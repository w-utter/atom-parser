#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::ValueRepr;
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::dictionary::DictionaryValue;
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::values::{ItemSequence, UnknownExplicitValue, UnknownImplicitValue};
#[cfg(feature = "async_parsing")]
use atom_parser::{AsyncParse, AsyncReader};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use atom_parser::{Offset, Options, Padded, ParseError, Parsed, Tag};
#[cfg(feature = "sync_parsing")]
use atom_parser::{Parse, Reader};

#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
pub struct TagLength<T: Tag<ValueRepr>>(core::marker::PhantomData<T>);

#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
impl<T: Tag<ValueRepr>> TagLength<T> {
    #[cfg(feature = "sync_parsing")]
    pub fn parse_explicit<O: Offset, R: Reader<O>, P: Options>(
        reader: &mut R,
        opts: &P,
    ) -> Result<DictionaryValue<T, O>, ParseError>
    where
        T: Parse<O>,
        <T as atom_parser::Parsed>::Output<O>: From<ItemSequence<O>>,
    {
        let vr = ValueRepr::parse(reader, opts)?;
        if vr != T::TAG && !matches!(T::TAG, ValueRepr::UnknownRepr) {
            let unexpected = UnknownExplicitValue::parse_from_vr(reader, opts, vr)?;
            return Ok(DictionaryValue::unexpected_explicit(unexpected));
        }

        let len = if T::TAG.uses_extended_len() {
            let _reserved = <[u8; 2]>::parse(reader, opts)?;

            let len = u32::parse(reader, opts)?;
            if len == u32::MAX {
                if !T::TAG.supports_undefined_len() {
                    panic!("{} does not support undefined length", stringify!(T::TAG))
                }
                let extent =
                    crate::sequence::parse_item_sequence_explicit_undefined_len(reader, opts)?;
                let sequence = ItemSequence::from_extent(extent);
                return Ok(DictionaryValue::Expected(sequence.into()));
            } else {
                len
            }
        } else {
            u16::parse(reader, opts)? as u32
        };
        Ok(DictionaryValue::Expected(
            <Padded<O, u32, T>>::parse_from_len(len, reader, opts)?,
        ))
    }

    #[cfg(feature = "async_parsing")]
    pub async fn parse_explicit_async<
        O: Offset + Unpin,
        R: AsyncReader<O> + Unpin,
        P: Options + Unpin,
    >(
        reader: &mut R,
        opts: &P,
    ) -> Result<DictionaryValue<T, O>, ParseError>
    where
        T: AsyncParse<O> + Unpin,
        <T as atom_parser::Parsed>::Output<O>: From<ItemSequence<O>> + Unpin,
    {
        let vr = ValueRepr::parse_async(reader, opts).await?;
        if vr != T::TAG && !matches!(T::TAG, ValueRepr::UnknownRepr) {
            // FIXME: statemachine can maybe avoid this box
            let unexpected =
                Box::pin(UnknownExplicitValue::parse_from_vr_async(reader, opts, vr)).await?;
            return Ok(DictionaryValue::unexpected_explicit(unexpected));
        }

        let len = if T::TAG.uses_extended_len() {
            let _reserved = <[u8; 2]>::parse_async(reader, opts).await?;

            let len = u32::parse_async(reader, opts).await?;
            if len == u32::MAX {
                if !T::TAG.supports_undefined_len() {
                    panic!("{} does not support undefined length", stringify!(T::TAG))
                }
                // FIXME: statemachine can maybe avoid this box
                let extent = Box::pin(
                    crate::sequence::parse_item_sequence_explicit_undefined_len_async(reader, opts),
                )
                .await?;
                let sequence = ItemSequence::from_extent(extent);
                return Ok(DictionaryValue::Expected(sequence.into()));
            } else {
                len
            }
        } else {
            u16::parse_async(reader, opts).await? as u32
        };
        Ok(DictionaryValue::Expected(
            <Padded<O, u32, T>>::create_fut_from_len(len, reader, opts).await?,
        ))
    }

    #[cfg(feature = "sync_parsing")]
    pub fn parse_implicit<O: Offset, R: Reader<O>, P: Options>(
        reader: &mut R,
        opts: &P,
    ) -> Result<DictionaryValue<T, O>, ParseError>
    where
        T: Parse<O>,
        <T as Parsed>::Output<O>: From<ItemSequence<O>>,
    {
        let len = u32::parse(reader, opts)?;
        if len == u32::MAX {
            if !T::TAG.supports_undefined_len() {
                let extent =
                    crate::sequence::parse_item_sequence_implicit_undefined_len(reader, opts)?;
                let sequence = ItemSequence::from_extent(extent);

                return Ok(DictionaryValue::unexpected_implicit(
                    UnknownImplicitValue::Sequence(sequence),
                ));
            }
            let extent = crate::sequence::parse_item_sequence_implicit_undefined_len(reader, opts)?;
            let sequence = ItemSequence::from_extent(extent);
            return Ok(DictionaryValue::Expected(sequence.into()));
        }
        Ok(DictionaryValue::Expected(
            <Padded<O, u32, T>>::parse_from_len(len, reader, opts)?,
        ))
    }

    #[cfg(feature = "async_parsing")]
    pub async fn parse_implicit_async<
        O: Offset + Unpin,
        R: AsyncReader<O> + Unpin,
        P: Options + Unpin,
    >(
        reader: &mut R,
        opts: &P,
    ) -> Result<DictionaryValue<T, O>, ParseError>
    where
        T: AsyncParse<O>,
        <T as Parsed>::Output<O>: From<ItemSequence<O>> + Unpin,
    {
        let len = u32::parse_async(reader, opts).await?;
        if len == u32::MAX {
            if !T::TAG.supports_undefined_len() {
                // FIXME: statemachine can maybe avoid this box
                let extent = Box::pin(
                    crate::sequence::parse_item_sequence_implicit_undefined_len_async(reader, opts),
                )
                .await?;
                let sequence = ItemSequence::from_extent(extent);

                return Ok(DictionaryValue::unexpected_implicit(
                    UnknownImplicitValue::Sequence(sequence),
                ));
            }
            // FIXME: statemachine can maybe avoid this box
            let extent = Box::pin(
                crate::sequence::parse_item_sequence_implicit_undefined_len_async(reader, opts),
            )
            .await?;
            let sequence = ItemSequence::from_extent(extent);
            return Ok(DictionaryValue::Expected(sequence.into()));
        }
        Ok(DictionaryValue::Expected(
            <Padded<O, u32, T>>::create_fut_from_len(len, reader, opts).await?,
        ))
    }
}
