use atom_parser::CharacterCode;
use core::ops::RangeInclusive;
use scraper::{Html, Selector};

// this takes a u16 repr hex str with a range and turns it into an range
// e.g "60xx" turns into 6000..=60ff
fn u16_range(str: &str) -> RangeInclusive<u16> {
    let lower = str.replace('x', "0");
    let upper = str.replace('x', "f");
    let lower = u16::from_str_radix(&lower, 16).unwrap();
    let upper = u16::from_str_radix(&upper, 16).unwrap();
    lower..=upper
}

struct TagEntry {
    // if err, then most likely has a range
    group: Result<dicom::Group, RangeInclusive<u16>>,
    tag: Result<u16, RangeInclusive<u16>>,
    name: String,
    reprs: Vec<dicom::ValueRepr>,
    count: Result<u32, String>,
    note: Option<String>,
}

impl TagEntry {
    fn write_as_macro_entry(&self) -> Result<String, core::fmt::Error> {
        for repr in &self.reprs {
            assert!(!matches!(repr, dicom::ValueRepr::Unknown(_)));
        }

        use core::fmt::Write;
        let mut s = String::new();

        if let Some(note) = &self.note {
            writeln!(s, "/// NOTE: {note}")?;
        }

        if self.reprs.len() > 1 {
            let reprs = self
                .reprs
                .iter()
                .map(|r| format!("{:?}", r))
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(s, "/// Multiple reprs specified: {reprs}")?;
            write!(s, "/// Multiplicity is ")?;
            match &self.count {
                Ok(o) => write!(s, "{o}")?,
                Err(e) => write!(s, "{e}")?,
            }
            writeln!(s)?;
        } else if let Err(e) = &self.count {
            writeln!(s, "/// Multiplicity is {e}")?;
        }
        write!(s, "[(")?;
        match &self.group {
            Ok(dicom::Group::Unknown(u)) => write!(s, "Group::Unknown({:#x?})", u)?,
            Ok(g) => write!(s, "Group::{:?}", g)?,
            Err(e) => write!(s, "@<group> Group::Unknown({:#x?})", e)?,
        }
        write!(s, ", ")?;
        match &self.tag {
            Ok(t) => write!(s, "{:#x?}", t)?,
            Err(e) => write!(s, "@<tag> {:#x?}", e)?,
        }
        write!(s, "), ")?;
        write!(s, "{} => ", self.name)?;

        if self.reprs.len() > 1 {
            // value is ambiguous to the current context,
            // let the user parse it separately
            write!(s, "MaybeSequenced<UnknownValue>")?;
        } else {
            let repr = &self.reprs[0];
            match (&self.count, repr.multi_is_delimited()) {
                (Ok(1), _) => {
                    use dicom::ValueRepr;
                    match repr {
                        ValueRepr::UnknownRepr => write!(s, "MaybeSequenced<UnknownValue>")?,
                        ValueRepr::OtherByte => write!(s, "MaybeSequenced<OtherByte>")?,
                        _ => write!(s, "{:?}", repr)?,
                    }
                }
                (Ok(c), false) => write!(s, "Repeated<{:?}, {}>", repr, c)?,
                (Err(_), false) => write!(s, "Trailing<{:?}>", repr)?,
                (_, true) => write!(s, "Delimited<{:?}>", repr)?,
            }
        }
        write!(s, "],")?;
        Ok(s)
    }
}

fn get_table_rows(url: &str) -> Vec<TagEntry> {
    let html = reqwest::blocking::get(url).unwrap().text().unwrap();

    let document = Html::parse_document(&html);

    let table = document
        .select(&Selector::parse("body div div table tbody").unwrap())
        .next()
        .unwrap();

    table
        .select(&Selector::parse("tr").unwrap())
        .filter_map(|row| {
            let mut cols = row
                .select(&Selector::parse("td").unwrap())
                .map(|cell| cell.text().collect::<Vec<_>>().join(" ").trim().to_string())
                .collect::<Vec<_>>();

            let (group, tag) = {
                let group_and_tag = core::mem::take(&mut cols[0]);
                let group_and_tag = group_and_tag.replace("(", "").replace(")", "");
                let (group, tag) = group_and_tag.split_once(",").unwrap();
                let group = u16::from_str_radix(group.trim(), 16)
                    .map(|g| dicom::Group::try_from_bits(g))
                    .map_err(|_| u16_range(group));
                let tag = tag.trim();

                let tag = u16::from_str_radix(tag.trim(), 16).map_err(|_| u16_range(tag));

                // special case - these are markers used for variable length
                if matches!(group, Ok(dicom::Group::ItemIdentifiers)) {
                    return None;
                }
                (group, tag)
            };
            let name = {
                let mut keyword = core::mem::take(&mut cols[2]);
                // if no name is specified, then its reserved but not used
                let Some(first) = keyword.chars().next() else {
                    return None;
                };
                if first.is_lowercase() {
                    keyword.replace_range(..first.len_utf8(), &first.to_uppercase().to_string());
                }

                keyword.replace('\u{200B}', "")
            };

            let reprs = {
                let repr = core::mem::take(&mut cols[3]);

                let reprs = repr
                    .split_terminator("or")
                    .filter(|t| !t.is_empty())
                    .map(|repr| {
                        let repr = repr.trim();
                        let bytes: Vec<u8> = repr.to_owned().into();

                        let bytes: [u8; 2] = bytes.try_into().unwrap();
                        dicom::ValueRepr::try_from_bits(CharacterCode::new(bytes))
                    })
                    .collect::<Vec<_>>();
                assert!(!reprs.is_empty());
                reprs
            };

            let count = {
                let rep = core::mem::take(&mut cols[4]);
                rep.parse::<u32>().map_err(|_| rep.to_string())
            };

            let note = {
                let note = core::mem::take(&mut cols[5]);

                if note.is_empty() { None } else { Some(note) }
            };

            Some(TagEntry {
                group,
                tag,
                name,
                reprs,
                count,
                note,
            })
        })
        .collect::<Vec<_>>()
}

// this generates the impl for the macro from existing registered tags
fn main() {
    let entries = get_table_rows(
        "https://dicom.nema.org/medical/dicom/current/output/chtml/part06/chapter_6.html",
    );
    entries.iter().for_each(|row| {
        let entry = row.write_as_macro_entry().unwrap();
        println!("{entry}");
    });
}
