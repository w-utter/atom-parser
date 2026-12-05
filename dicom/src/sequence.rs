use crate::{DicomEntry, Group, GroupAndElement};
// TODO: async
pub fn parse_item_sequence_implicit_undefined_len<
    O: atom_parser::Offset,
    R: atom_parser::Reader<O>,
    P: atom_parser::Options,
>(
    reader: &mut R,
    opts: &P,
) -> Result<atom_parser::Extent<O, O>, atom_parser::ParseError> {
    use atom_parser::Parse;
    let offset = reader.offset();

    let GroupAndElement(group, tag) = GroupAndElement::parse(reader, opts)?;
    assert_eq!((group, tag), (Group::ItemIdentifiers, 0xe000));

    loop {
        let len = u32::parse(reader, opts)?;
        if len == u32::MAX {
            loop {
                let GroupAndElement(group, tag) = GroupAndElement::parse(reader, opts)?;
                if matches!((group, tag), (Group::ItemIdentifiers, 0xe00d)) {
                    let len = u32::parse(reader, opts)?;
                    assert_eq!(len, 0);
                    break;
                }
                let _ = DicomEntry::parse_implicit_from_tag(group, tag, reader, opts)?;
            }
        } else {
            match len.try_into() {
                Ok(len) => {
                    reader.seek(len)?;
                }
                Err(_) => {
                    return Err(atom_parser::ParseError::IntegerConversion(
                        atom_parser::TryFromIntError,
                    ));
                }
            }
        }
        let GroupAndElement(group, tag) = GroupAndElement::parse(reader, opts)?;
        if matches!((group, tag), (Group::ItemIdentifiers, 0xe0dd)) {
            let len = u32::parse(reader, opts)?;
            assert_eq!(len, 0);
            break;
        }
        assert_eq!((group, tag), (Group::ItemIdentifiers, 0xe000));
    }
    let final_offset = reader.offset();
    let len = final_offset - offset;
    Ok(atom_parser::Extent { offset, len })
}

pub fn parse_item_sequence_explicit_undefined_len<
    O: atom_parser::Offset,
    R: atom_parser::Reader<O>,
    P: atom_parser::Options,
>(
    reader: &mut R,
    opts: &P,
) -> Result<atom_parser::Extent<O, O>, atom_parser::ParseError> {
    use atom_parser::Parse;
    let offset = reader.offset();

    let GroupAndElement(group, tag) = GroupAndElement::parse(reader, opts)?;
    assert_eq!((group, tag), (Group::ItemIdentifiers, 0xe000));

    loop {
        let len = u32::parse(reader, opts)?;
        if len == u32::MAX {
            loop {
                let GroupAndElement(group, tag) = GroupAndElement::parse(reader, opts)?;
                if matches!((group, tag), (Group::ItemIdentifiers, 0xe00d)) {
                    let len = u32::parse(reader, opts)?;
                    assert_eq!(len, 0);
                    break;
                }

                let _ = DicomEntry::parse_explicit_from_tag(group, tag, reader, opts)?;
            }
        } else {
            match len.try_into() {
                Ok(len) => {
                    reader.seek(len)?;
                }
                Err(_) => {
                    return Err(atom_parser::ParseError::IntegerConversion(
                        atom_parser::TryFromIntError,
                    ));
                }
            }
        }
        let GroupAndElement(group, tag) = GroupAndElement::parse(reader, opts)?;
        if matches!((group, tag), (Group::ItemIdentifiers, 0xe0dd)) {
            let len = u32::parse(reader, opts)?;
            assert_eq!(len, 0);
            break;
        }
        assert_eq!((group, tag), (Group::ItemIdentifiers, 0xe000));
    }
    let final_offset = reader.offset();
    let len = final_offset - offset;
    Ok(atom_parser::Extent { offset, len })
}
