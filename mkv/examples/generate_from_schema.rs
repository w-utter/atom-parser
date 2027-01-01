use std::collections::BTreeMap;

// FIXME: remove all `allow(dead_code)` attributes

// generates the ebml structure to parse mkv or webm files based on the ietf specification
// if the second argument in `as_written_impl` is true, it will only give webm definitions, otherwise it
// will give mkv definitions
fn main() {
    let nodes = get_xml_schema(
        "https://raw.githubusercontent.com/ietf-wg-cellar/matroska-specification/refs/heads/master/ebml_matroska.xml",
    );
    let mut output = String::new();
    for node in nodes.roots.values() {
        node.as_written_impl(&mut output, true);
    }
    println!("{output}")
}

fn get_xml_schema(url: &str) -> RootNodes {
    let xml = reqwest::blocking::get(url).unwrap().text().unwrap();
    let schema = serde_xml::from_str::<serde_definitions::EBMLSchema>(&xml).unwrap();

    let mut roots = RootNodes::default();

    for element in schema.element {
        if element.path.contains("EBML") {
            // not including ebml header info
            continue;
        }
        let (path, node) = element.parse_into_node();
        roots.insert_node(&path, node);
    }
    roots
}

#[derive(Debug)]
struct EnumVariant {
    name: String,
    value: u64,
    documentation: Vec<DocumentationString>,
}

#[allow(dead_code)]
#[derive(Debug)]
enum NumericRange<T> {
    NonZero,
    Exact(T),
    Range {
        min: T,
        min_inclusive: bool,
        max: T,
        max_inclusive: bool,
    },
    Min {
        inclusive: bool,
        val: T,
    },
    Max {
        inclusive: bool,
        val: T,
    },
}

impl<T: lexical::FromLexicalWithOptions> NumericRange<T> {
    fn parse_from_str<const FORMAT: u128>(range: &str, opts: &T::Options) -> Self {
        enum Cmp {
            Gt,
            Lt,
        }

        let parse_num_with_cmp = |offset: usize| {
            let start = &range[offset..];
            let (mut predicate_len, cmp) = if start.starts_with(">=") {
                (2, Some((Cmp::Gt, true)))
            } else if start.starts_with(">") {
                (1, Some((Cmp::Gt, false)))
            } else if start.starts_with("<=") {
                (2, Some((Cmp::Lt, true)))
            } else if start.starts_with("<") {
                (1, Some((Cmp::Lt, false)))
            } else {
                (0, None)
            };
            let mut chars = start[predicate_len..].chars();
            while let Some(c) = chars.next() {
                if c.is_whitespace() {
                    predicate_len += 1;
                } else {
                    break;
                }
            }
            let (num, len) = T::from_lexical_partial_with_options::<FORMAT>(
                &range.as_bytes()[offset + predicate_len..],
                opts,
            )
            .unwrap();
            (num, offset + len + predicate_len, cmp)
        };

        let range_has_next = |mut offset: usize| {
            let mut chars = range[offset..].chars();
            match chars.next() {
                Some(delim @ ',') | Some(delim @ '-') => {
                    offset += 1;
                    while let Some(c) = chars.next() {
                        if c.is_whitespace() {
                            offset += 1;
                        } else {
                            break;
                        }
                    }
                    Some((offset, delim))
                }
                None => None,
                Some(u) => panic!("unknown delimiter: {u}"),
            }
        };

        if matches!(range, "not 0") {
            return Self::NonZero;
        };

        let (num, len, cmp) = parse_num_with_cmp(0);
        if let Some((offset, delim)) = range_has_next(len) {
            let (num2, full_len, cmp2) = parse_num_with_cmp(offset);
            assert_eq!(full_len, range.len());
            match (cmp, cmp2, delim) {
                (Some((Cmp::Gt, min_inclusive)), Some((Cmp::Lt, max_inclusive)), ',') => {
                    Self::Range {
                        min: num,
                        min_inclusive,
                        max: num2,
                        max_inclusive,
                    }
                }
                (Some((Cmp::Lt, max_inclusive)), Some((Cmp::Gt, min_inclusive)), ',') => {
                    Self::Range {
                        min: num2,
                        min_inclusive,
                        max: num,
                        max_inclusive,
                    }
                }
                (None, None, '-') => Self::Range {
                    min: num,
                    min_inclusive: true,
                    max: num2,
                    max_inclusive: true,
                },
                _ => panic!("unknown layout"),
            }
        } else {
            assert_eq!(len, range.len());

            match cmp {
                Some((Cmp::Lt, inclusive)) => Self::Max {
                    val: num,
                    inclusive,
                },
                Some((Cmp::Gt, inclusive)) => Self::Min {
                    val: num,
                    inclusive,
                },
                None => Self::Exact(num),
            }
        }
    }
}

#[allow(dead_code)]
#[derive(Debug)]
enum Ty {
    Master {
        recursive: bool,
        allow_unknown_size: bool,
        children: BTreeMap<String, Node>,
        recurring: bool,
    },
    Enum {
        // index into `variants` that is the default
        default_value_index: Option<usize>,
        variants: Vec<EnumVariant>,
    },
    Uint {
        default: Option<u64>,
        range: Option<NumericRange<u64>>,
    },
    Int {
        default: Option<i64>,
        range: Option<NumericRange<i64>>,
    },
    Float {
        default: Option<f64>,
        range: Option<NumericRange<f64>>,
    },
    String {
        default: Option<String>,
        utf8: bool,
    },
    Binary {
        len: Option<u64>,
    },
    Date,
}

#[derive(Debug)]
enum DocumentationPurpose {
    Definition,
    UsageNotes,
    Rationale,
    ImplementationNote,
}

#[derive(Debug)]
struct DocumentationString {
    purpose: DocumentationPurpose,
    text: String,
}

impl DocumentationString {
    fn write_docs<W: core::fmt::Write>(&self, w: &mut W, indentation: usize) {
        for _ in 0..indentation {
            write!(w, "\t").unwrap();
        }
        write!(w, "// ").unwrap();
        let purpose = match self.purpose {
            DocumentationPurpose::Definition => None,
            DocumentationPurpose::UsageNotes | DocumentationPurpose::ImplementationNote => {
                Some("note: ")
            }
            DocumentationPurpose::Rationale => Some("rationale: "),
        };
        if let Some(p) = purpose {
            write!(w, "{p}").unwrap();
        }
        let mut line_iter = self.text.lines();
        match line_iter.next() {
            Some(line) => {
                writeln!(w, "{line}").unwrap();
                while let Some(line) = line_iter.next() {
                    for _ in 0..indentation {
                        write!(w, "\t").unwrap();
                    }
                    writeln!(w, "// {line}").unwrap();
                }
            }
            None => {
                writeln!(w, "{}", self.text).unwrap();
            }
        }
    }
}

#[allow(dead_code)]
#[derive(Debug)]
struct Node {
    name: String,
    ty: Ty,
    id: u64,
    min_occurs: Option<u64>,
    max_occurs: Option<u64>,
    min_version: Option<u64>,
    max_version: Option<u64>,
    documentation: Vec<DocumentationString>,
    webm_supported: bool,
}

impl Node {
    fn default_placeholder() -> Self {
        Self {
            name: "_PLACEHOLDER_".to_string(),
            ty: Ty::Master {
                recursive: false,
                children: Default::default(),
                allow_unknown_size: false,
                recurring: false,
            },
            id: 0,
            min_occurs: None,
            max_occurs: None,
            min_version: None,
            max_version: None,
            documentation: vec![],
            webm_supported: false,
        }
    }

    fn swap_fields(&mut self, node: Node) {
        assert!(matches!(node.ty, Ty::Master { .. }));
        panic!("all nodes in the specification should be topologically sorted")
    }

    fn insert_node(&mut self, path: &str, node: Self) {
        match &mut self.ty {
            Ty::Master { children, .. } => {
                if let Some((name, remaining)) = path.split_once('\\') {
                    if !children.contains_key(name) {
                        children.insert(name.to_string(), Self::default_placeholder());
                    }
                    children.get_mut(name).unwrap().insert_node(remaining, node);
                } else {
                    if let Some(entry) = children.get_mut(path) {
                        entry.swap_fields(node);
                    } else {
                        children.insert(path.to_string(), node);
                    }
                }
            }
            _ => panic!("invalid state"),
        }
    }
}

impl Node {
    fn as_written_impl<W: core::fmt::Write>(&self, w: &mut W, webm: bool) {
        if webm && !self.webm_supported {
            return;
        }

        match &self.ty {
            Ty::Master {
                children,
                recursive,
                allow_unknown_size,
                ..
            } => {
                let name = &self.name;
                let tag = &self.id;

                let size_ty = if *allow_unknown_size {
                    "VintWithUnknown"
                } else {
                    "Vint"
                };

                writeln!(
                    w,
                    "make_atom! {{
\t#[derive(Debug)]
\t#[tag(Id, Id::new({tag:#x?}))]"
                )
                .unwrap();

                for doc in &self.documentation {
                    doc.write_docs(w, 1)
                }

                writeln!(
                    w,
                    "\tstruct {name} {{
\t\t#[trailing_array]
\t\tentries: {name}Entry,
\t}}

\t#[derive(Debug)]
\tstruct {name}Entry {{
\t\t#[tag]
\t\ttag: EbmlId,
\t\t#[payload_length]
\t\tlen: {size_ty},
\t\t#[tagged]
\t\tentry: enum Entry {{"
                )
                .unwrap();
                for child in children.values() {
                    child.as_tag_variant(w, webm)
                }

                if *recursive {
                    writeln!(w, "\t\t\t{name},").unwrap();
                }

                writeln!(w, "").unwrap();
                writeln!(w, "\t\t\tCrc,").unwrap();
                write!(w, "\t\t\tVoid,").unwrap();

                writeln!(
                    w,
                    "
\t\t}}
\t}}
}}"
                )
                .unwrap();

                for child in children.values() {
                    child.as_written_impl(w, webm)
                }
            }
            Ty::Enum {
                default_value_index,
                variants,
            } => {
                let name = &self.name;

                let max_enum_val = variants.iter().map(|v| v.value).max().unwrap_or(0);
                let repr = if max_enum_val < u8::MAX as u64 {
                    "u8"
                } else if max_enum_val < u16::MAX as u64 {
                    "u16"
                } else if max_enum_val < u32::MAX as u64 {
                    "u32"
                } else {
                    "u64"
                };

                writeln!(
                    w,
                    "make_atom! {{
\t#[derive(Debug)]
\t#[enum_repr({repr})]
\tenum {name} {{"
                )
                .unwrap();

                for variant in variants {
                    let vname = &variant.name;
                    let vname = if matches!(vname.as_str(), "Unknown") {
                        format!("Unknown{name}")
                    } else if vname.starts_with(|c: char| c.is_ascii_digit()) {
                        format!("_{vname}")
                    } else {
                        vname.clone()
                    };
                    let value = &variant.value;
                    for doc in &variant.documentation {
                        doc.write_docs(w, 2);
                    }
                    writeln!(w, "\t\t{vname} = {value},").unwrap();
                }
                writeln!(
                    w,
                    "\t}}
}}"
                )
                .unwrap();
                if let Some(idx) = default_value_index {
                    let variant = &variants[*idx];
                    let vname = &variant.name;
                    write!(
                        w,
                        "
impl ::core::default::Default for {name} {{
    fn default() -> Self {{
        Self::{vname}
    }}
}}
"
                    )
                    .unwrap();
                }
            }
            _ => (),
        }
    }

    fn as_tag_variant<W: core::fmt::Write>(&self, w: &mut W, webm: bool) {
        if webm && !self.webm_supported {
            return;
        }

        if !self.needs_tag_override() {
            let name = &self.name;
            writeln!(w, "\t\t\t{name},").unwrap();

            return;
        }
        let id = &self.id;

        let ty = match self.ty {
            Ty::Uint { .. } => "Uint".into(),
            Ty::Int { .. } => "Int".into(),
            Ty::Float { .. } => "Float".into(),
            Ty::String { .. } => "StringData".into(),
            Ty::Binary { len } => {
                if let Some(len) = len {
                    format!("atom_parser::Bytes<{len}>")
                } else {
                    "ByteData".into()
                }
            }
            Ty::Date => "Date".into(),
            Ty::Master { .. } => unreachable!(),
            Ty::Enum { .. } => self.name.clone(),
        };

        let name = &self.name;
        writeln!(
            w,
            "\t\t\t#[override_tag(Id::new({id:#x?}))]
\t\t\t{ty} as {name},"
        )
        .unwrap();
    }

    fn needs_tag_override(&self) -> bool {
        match &self.ty {
            Ty::Master { .. } => false,
            Ty::Enum { .. } => true,
            // FIXME: add newtypes for fields that have defaults/ranges
            _ => true,
        }
    }
}

#[derive(Default, Debug)]
struct RootNodes {
    roots: BTreeMap<String, Node>,
}

impl RootNodes {
    fn insert_node(&mut self, path: &str, node: Node) {
        let (empty, remaining) = path.split_once('\\').unwrap();
        assert!(empty.is_empty());
        if let Some((name, remaining)) = remaining.split_once('\\') {
            if !self.roots.contains_key(name) {
                self.roots
                    .insert(name.to_string(), Node::default_placeholder());
            }
            self.roots
                .get_mut(name)
                .unwrap()
                .insert_node(remaining, node);
        } else {
            if let Some(entry) = self.roots.get_mut(remaining) {
                entry.swap_fields(node);
            } else {
                self.roots.insert(remaining.to_string(), node);
            }
        }
    }
}

mod serde_definitions {
    use serde::Deserialize;

    #[derive(Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct EBMLSchema {
        #[serde(rename = "@xmlns")]
        _xmlns: String,
        #[serde(rename = "@docType")]
        _ty: String,
        #[serde(rename = "@version")]
        _version: String,
        pub element: Vec<Element>,
    }

    #[derive(Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct Element {
        #[serde(rename = "@name")]
        pub name: String,
        #[serde(rename = "@path")]
        pub path: String,
        #[serde(rename = "@id")]
        pub id: String,
        #[serde(rename = "@type")]
        pub ty: String,
        #[serde(rename = "@length")]
        pub length: Option<String>,
        #[serde(rename = "@minOccurs")]
        pub min_occurs: Option<String>,
        #[serde(rename = "@maxOccurs")]
        pub max_occurs: Option<String>,
        #[serde(rename = "@recurring")]
        pub recurring: Option<String>,
        #[serde(rename = "@unknownsizeallowed")]
        pub unknown_size_allowed: Option<String>,
        #[serde(rename = "@range")]
        pub range: Option<String>,
        #[serde(rename = "@minver")]
        pub minver: Option<String>,
        #[serde(rename = "@maxver")]
        pub maxver: Option<String>,
        #[serde(rename = "@default")]
        pub default: Option<String>,
        #[serde(rename = "@update")]
        pub _update: Option<String>,
        #[serde(rename = "@added")]
        pub _added: Option<String>,
        #[serde(rename = "@recursive")]
        pub recursive: Option<String>,
        #[serde(default)]
        pub documentation: Vec<Documentation>,
        #[serde(default)]
        pub implementation_note: Vec<ImplementationNote>,
        #[serde(rename = "restriction")]
        pub enum_decl: Option<Enum>,
        #[serde(default)]
        pub extension: Vec<Extension>,
    }

    #[derive(Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct Documentation {
        #[serde(rename = "@lang")]
        pub _lang: String,
        #[serde(rename = "@purpose")]
        pub purpose: String,
        #[serde(rename = "$value")]
        pub text: String,
    }

    #[derive(Deserialize, Debug)]
    pub struct Extension {
        #[serde(rename = "@type")]
        pub ty: String,
        // all other attributes are dependent on the type of extension
        #[serde(flatten)]
        _rest: std::collections::BTreeMap<String, String>,
    }

    #[derive(Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct ImplementationNote {
        #[serde(rename = "@note_attribute")]
        _note_attribute: String,
        #[serde(rename = "$value")]
        pub text: String,
    }

    #[derive(Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct Enum {
        #[serde(rename = "enum")]
        pub variants: Vec<EnumVariant>,
    }

    #[derive(Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct EnumVariant {
        #[serde(rename = "@value")]
        pub value: String,
        #[serde(rename = "@label")]
        pub label: String,
        #[serde(rename = "@update")]
        _update: Option<String>,
        #[serde(rename = "@added")]
        _added: Option<String>,
        #[serde(default)]
        pub documentation: Vec<Documentation>,
    }
}

impl serde_definitions::Element {
    fn parse_into_node(&self) -> (String, Node) {
        let ty = match self.ty.as_str() {
            "uinteger" => {
                let default = self.default.as_ref().map(|def| def.parse::<u64>().unwrap());
                if let Some(decl) = self.enum_decl.as_ref() {
                    let mut variants = decl
                        .variants
                        .iter()
                        .map(|v| v.parse_into_variant())
                        .collect::<Vec<_>>();
                    variants.sort_by(|lhs, rhs| lhs.value.cmp(&rhs.value));
                    let default_value_index = default
                        .map(|default| variants.iter().position(|v| v.value == default).unwrap());

                    Ty::Enum {
                        variants,
                        default_value_index,
                    }
                } else {
                    let range = self.range.as_ref().map(|range| {
                        NumericRange::<u64>::parse_from_str::<{ lexical::format::STANDARD }>(
                            range.as_str(),
                            &Default::default(),
                        )
                    });
                    Ty::Uint { default, range }
                }
            }
            "integer" => {
                let default = self.default.as_ref().map(|def| def.parse::<i64>().unwrap());
                let range = self.range.as_ref().map(|range| {
                    NumericRange::<i64>::parse_from_str::<{ lexical::format::STANDARD }>(
                        range.as_str(),
                        &Default::default(),
                    )
                });
                Ty::Int { default, range }
            }
            "float" => {
                use lexical::NumberFormatBuilder;
                const HEX_FLOAT: u128 = NumberFormatBuilder::new()
                    .mantissa_radix(16)
                    .exponent_base(core::num::NonZeroU8::new(2))
                    .exponent_radix(core::num::NonZeroU8::new(10))
                    .base_prefix(core::num::NonZeroU8::new(b'x'))
                    .build_strict();
                const OPTIONS: lexical::parse_float_options::Options =
                    lexical::parse_float_options::Options::builder()
                        .exponent(b'p')
                        .build_strict();

                let range = self.range.as_ref().map(|range| {
                    NumericRange::<f64>::parse_from_str::<HEX_FLOAT>(range.as_str(), &OPTIONS)
                });
                let default = self.default.as_ref().map(|def| {
                    use lexical::FromLexicalWithOptions;
                    f64::from_lexical_with_options::<HEX_FLOAT>(def.as_bytes(), &OPTIONS).unwrap()
                });
                Ty::Float { default, range }
            }

            "master" => {
                let recursive = self
                    .recursive
                    .as_ref()
                    .map(|r| match r.as_str() {
                        "1" => true,
                        "0" => false,
                        u => panic!("unknown bool repr: {u:?}"),
                    })
                    .unwrap_or(false);

                let allow_unknown_size = self
                    .unknown_size_allowed
                    .as_ref()
                    .map(|r| match r.as_str() {
                        "1" => true,
                        "0" => false,
                        u => panic!("unknown bool repr: {u:?}"),
                    })
                    .unwrap_or(false);

                let recurring = self
                    .recurring
                    .as_ref()
                    .map(|r| match r.as_str() {
                        "1" => true,
                        "0" => false,
                        u => panic!("unknown bool repr: {u:?}"),
                    })
                    .unwrap_or(false);

                Ty::Master {
                    children: Default::default(),
                    recursive,
                    recurring,
                    allow_unknown_size,
                }
            }

            "binary" => {
                let len = self.length.as_ref().map(|len| len.parse::<u64>().unwrap());
                Ty::Binary { len }
            }
            str @ ("string" | "utf-8") => {
                let utf8 = matches!(str, "utf-8");
                let default = self.default.clone();
                Ty::String { utf8, default }
            }
            "date" => Ty::Date,
            missed => panic!("missed element type {missed:?}"),
        };

        let without_prefix = self.id.trim_start_matches("0x");
        let id = u64::from_str_radix(without_prefix, 16).unwrap();

        let map_u64 = |val: Option<&String>| val.map(|v| v.parse::<u64>().unwrap());
        let min_occurs = map_u64(self.min_occurs.as_ref());
        let max_occurs = map_u64(self.max_occurs.as_ref());
        let min_version = map_u64(self.minver.as_ref());
        let max_version = map_u64(self.maxver.as_ref());

        let webm_supported = self
            .extension
            .iter()
            .any(|ext| matches!(ext.ty.as_str(), "webmproject.org"));

        let documentation = self
            .documentation
            .iter()
            .map(|d| d.parse_into_docs())
            .chain(
                self.implementation_note
                    .iter()
                    .map(|i| DocumentationString {
                        purpose: DocumentationPurpose::ImplementationNote,
                        text: i.text.clone(),
                    }),
            )
            .collect::<Vec<_>>();

        (
            self.path.clone(),
            Node {
                name: self.name.clone(),
                ty,
                id,
                min_occurs,
                max_occurs,
                min_version,
                max_version,
                documentation,
                webm_supported,
            },
        )
    }
}

impl serde_definitions::EnumVariant {
    fn parse_into_variant(&self) -> EnumVariant {
        let value = if self.value.starts_with("0x") {
            u64::from_str_radix(&self.value[2..], 16).unwrap()
        } else {
            self.value.parse::<u64>().unwrap()
        };

        use heck::ToUpperCamelCase;
        let name = self.label.to_upper_camel_case();
        let documentation = self
            .documentation
            .iter()
            .map(|d| d.parse_into_docs())
            .collect::<Vec<_>>();
        EnumVariant {
            name,
            value,
            documentation,
        }
    }
}

impl serde_definitions::Documentation {
    fn parse_into_docs(&self) -> DocumentationString {
        let purpose = match self.purpose.as_str() {
            "definition" => DocumentationPurpose::Definition,
            "usage notes" => DocumentationPurpose::UsageNotes,
            "rationale" => DocumentationPurpose::Rationale,
            o => panic!("unknown purpose: {o:?}"),
        };

        DocumentationString {
            purpose,
            text: self.text.clone(),
        }
    }
}
