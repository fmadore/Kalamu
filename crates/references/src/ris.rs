//! RIS, as Zotero, EndNote and library catalogues write it: one `TAG  - value` a line, an entry
//! from its `TY` line to its `ER` line, a tag repeated for each author, keyword or attachment.
//! An attachment's path is in `L1` (EndNote's also in `L2`, often an `internal-pdf://` address),
//! which is what lets a reference be matched by its PDF's name; Zotero writes it only when
//! *Export Files* is ticked, as `files/12/name.pdf`, beside the copy it makes.
//!
//! Written by many tools, the format is read leniently: the separator with one space or three,
//! or none after its dash; a line that is not a tag continues the value before it; an entry
//! whose `ER` is missing ends at the next `TY` or at the end of the file; a type Kalamu does not
//! know is read as `GEN`, RIS's general one. Lines outside an entry (a catalogue's header) are
//! passed over, unless they hold tags and end in an `ER`: an entry whose `TY` line is missing,
//! set aside alone.

use crate::{
    Bibliography, BibliographyFormat, Name, Reference, SetAside, SetAsideReason, bare_doi,
    file_name_of, kept,
};

/// The types RIS defines, and `UNPD`, which some tools write for its `UNPB`, an unpublished work;
/// any other is read as `GEN`.
const TYPES: &[&str] = &[
    "ABST", "ADVS", "AGGR", "ANCIENT", "ART", "BILL", "BLOG", "BOOK", "CASE", "CHAP", "CHART",
    "CLSWK", "COMP", "CONF", "CPAPER", "CTLG", "DATA", "DBASE", "DICT", "EBOOK", "ECHAP", "EDBOOK",
    "EJOUR", "ELEC", "ENCYC", "EQUA", "FIGURE", "GEN", "GOVDOC", "GRANT", "HEAR", "ICOMM", "INPR",
    "JFULL", "JOUR", "LEGAL", "MANSCPT", "MAP", "MGZN", "MPCT", "MULTI", "MUSIC", "NEWS", "PAMP",
    "PAT", "PCOMM", "RPRT", "SER", "SLIDE", "SOUND", "STAND", "STAT", "THES", "UNBILL", "UNPB",
    "UNPD", "VIDEO", "WEB",
];

/// A line's tag and value: two characters, a capital then a capital or digit, then spaces, a
/// dash and the value (`TY  - JOUR`, `TY - JOUR`, `ER  -`, `TY  -JOUR`); `None` for a line
/// that continues the one before.
fn tagged(line: &str) -> Option<(&str, &str)> {
    let bytes = line.as_bytes();
    let tag_ok = bytes.len() >= 3
        && bytes[0].is_ascii_uppercase()
        && (bytes[1].is_ascii_uppercase() || bytes[1].is_ascii_digit());
    if !tag_ok {
        return None;
    }
    let rest = &line[2..];
    let spaces = rest.len() - rest.trim_start_matches([' ', '\t']).len();
    let after = rest[spaces..].strip_prefix('-')?;
    // `XX-value` with no space either side is a word with a hyphen (`UK-based`), not a tag.
    if spaces == 0 && !after.starts_with([' ', '\t']) {
        return None;
    }
    if spaces > 3 {
        return None;
    }
    Some((&line[..2], after.trim()))
}

/// Whether a text is RIS: the first line that is a tag, or starts a BibTeX entry, is a `TY`.
pub fn looks_like(text: &str) -> bool {
    text.lines()
        .map(|line| line.trim_start_matches('\u{feff}'))
        .find(|line| tagged(line).is_some() || line.trim_start().starts_with('@'))
        .and_then(tagged)
        .is_some_and(|(tag, _)| tag == "TY")
}

/// One entry as written: its first line's number and its tags in order, values joined with
/// the lines that continue them.
struct Entry {
    line: u32,
    /// Whether it began with a `TY` line.
    typed: bool,
    tags: Vec<(String, String)>,
}

/// A RIS text read, entry by entry.
pub fn read(text: &str) -> Bibliography {
    let mut references = Vec::new();
    let mut set_aside = Vec::new();
    let mut place = 0u32;
    for entry in entries(text) {
        place += 1;
        if !entry.typed {
            set_aside.push(SetAside {
                place,
                line: Some(entry.line),
                key: value(&entry, &["ID"]),
                reason: SetAsideReason::Unreadable,
            });
            continue;
        }
        let reference = reference(&entry, place);
        if reference.title.is_none() && reference.authors.is_empty() && reference.editors.is_empty()
        {
            set_aside.push(SetAside {
                place,
                line: Some(entry.line),
                key: reference.key,
                reason: SetAsideReason::Empty,
            });
        } else {
            references.push(reference);
        }
    }
    Bibliography {
        format: BibliographyFormat::Ris,
        references,
        set_aside,
    }
}

/// The entries of a text. One ends at its `ER`, at the next `TY`, or at the end of the file;
/// tags before any `TY` make an entry only if an `ER` closes them.
fn entries(text: &str) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    let mut open: Option<Entry> = None;
    for (i, line) in text.lines().enumerate() {
        let number = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let line = line.trim_start_matches('\u{feff}').trim_end();
        match tagged(line) {
            Some(("TY", kind)) => {
                out.extend(open.take().filter(|e| e.typed));
                open = Some(Entry {
                    line: number,
                    typed: true,
                    tags: vec![("TY".into(), kind.to_string())],
                });
            }
            Some(("ER", _)) => {
                if let Some(entry) = open.take() {
                    out.push(entry);
                }
            }
            Some((tag, value)) => {
                let entry = open.get_or_insert_with(|| Entry {
                    line: number,
                    typed: false,
                    tags: Vec::new(),
                });
                entry.tags.push((tag.to_string(), value.to_string()));
            }
            None => {
                let line = line.trim();
                if let Some((_, value)) = open.as_mut().and_then(|e| e.tags.last_mut())
                    && !line.is_empty()
                {
                    if !value.is_empty() {
                        value.push(' ');
                    }
                    value.push_str(line);
                }
            }
        }
    }
    out.extend(open.filter(|e| e.typed));
    out
}

/// The values of the first of `tags` the entry has, in order.
fn values<'a>(entry: &'a Entry, tags: &[&str]) -> Vec<&'a str> {
    tags.iter()
        .map(|tag| {
            entry
                .tags
                .iter()
                .filter(|(t, v)| t == tag && !v.trim().is_empty())
                .map(|(_, v)| v.as_str())
                .collect::<Vec<_>>()
        })
        .find(|found| !found.is_empty())
        .unwrap_or_default()
}

/// The first value of the first of `tags` the entry has.
fn value(entry: &Entry, tags: &[&str]) -> Option<String> {
    values(entry, tags).first().and_then(|v| kept(v))
}

/// The reference an entry gives.
fn reference(entry: &Entry, place: u32) -> Reference {
    let text = |tags: &[&str]| value(entry, tags);
    let kind = text(&["TY"])
        .map(|k| k.to_ascii_uppercase())
        .filter(|k| TYPES.contains(&k.as_str()))
        .unwrap_or_else(|| "GEN".to_string());
    let names = |tags: &[&str]| -> Vec<Name> {
        tags.iter()
            .flat_map(|tag| values(entry, &[tag]))
            .filter_map(one_name)
            .collect()
    };
    // A book's `A2` are its series' editors when it has an `A3`, its own.
    let editors: &[&str] = if kind == "BOOK" && text(&["A3"]).is_some() {
        &["A3", "ED"]
    } else {
        &["A2", "ED"]
    };
    let pages = match (text(&["SP"]), text(&["EP"])) {
        (Some(start), Some(end)) if start != end => Some(format!("{start}\u{2013}{end}")),
        (Some(start), _) => Some(start),
        (None, end) => end,
    };
    // Every attachment's file name, never a web address's last part.
    let files = ["L1", "L2"]
        .iter()
        .flat_map(|tag| values(entry, &[tag]))
        .flat_map(|v| v.split(';'))
        .filter(|path| {
            let lower = path.trim().to_ascii_lowercase();
            !lower.starts_with("http://") && !lower.starts_with("https://")
        })
        .filter_map(file_name_of)
        .collect();
    Reference {
        place,
        key: text(&["ID"]),
        kind,
        title: text(&["TI", "T1", "CT"]),
        short_title: text(&["ST"]),
        authors: names(&["AU", "A1"]),
        editors: names(editors),
        date: date(entry),
        container: text(&["T2", "JF", "JO", "JA", "BT"]),
        volume: text(&["VL"]),
        issue: text(&["IS"]),
        pages,
        publisher: text(&["PB"]),
        publisher_place: text(&["CY", "PP"]),
        doi: text(&["DO"]).as_deref().and_then(bare_doi),
        url: values(entry, &["UR"])
            .iter()
            .flat_map(|v| v.split_whitespace())
            .find(|u| u.contains("://"))
            .map(str::to_string),
        archive: None,
        archive_location: None,
        call_number: text(&["CN"]),
        files,
        item: None,
    }
}

/// A name as RIS writes it: `Family, Given` or `Family, Given, Suffix`; without a comma, a
/// name written whole (a corporate author, as Zotero writes one).
fn one_name(raw: &str) -> Option<Name> {
    let raw = kept(raw)?;
    let parts: Vec<&str> = raw.split(',').map(str::trim).collect();
    match parts.as_slice() {
        [family, given] if !family.is_empty() => Some(Name::person(family, given)),
        [family, given, suffix, ..] if !family.is_empty() => {
            let given: Vec<&str> = [*given, *suffix]
                .into_iter()
                .filter(|p| !p.is_empty())
                .collect();
            Some(Name::person(family, &given.join(", ")))
        }
        _ => Some(Name::whole(&raw)),
    }
}

/// The most precise date of `DA`, `PY` and `Y1`, each `YYYY/MM/DD/other` (any part may be
/// empty) written `YYYY-MM-DD`, `YYYY-MM` or `YYYY`; a date not written so is kept as given.
fn date(entry: &Entry) -> Option<String> {
    let given: Vec<String> = ["DA", "PY", "Y1"]
        .iter()
        .filter_map(|tag| value(entry, &[tag]))
        .collect();
    given
        .iter()
        .filter_map(|d| iso(d))
        .max_by_key(String::len)
        .or_else(|| given.first().cloned())
}

/// `2019/03/05/`, `2019/03//`, `2019///Spring` or `2019-03-05` as `2019-03-05`, `2019-03` or
/// `2019`; `None` when it does not start with a year.
fn iso(date: &str) -> Option<String> {
    let mut parts = date.split(['/', '-']).map(str::trim);
    let year = parts.next()?;
    if year.len() != 4 || !year.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let number = |part: Option<&str>, max: u32| -> Option<u32> {
        part.and_then(|p| p.parse::<u32>().ok())
            .filter(|n| (1..=max).contains(n))
    };
    Some(match number(parts.next(), 12) {
        Some(month) => match number(parts.next(), 31) {
            Some(day) => format!("{year}-{month:02}-{day:02}"),
            None => format!("{year}-{month:02}"),
        },
        None => year.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_year_is_four_digits_written_together() {
        let year = |date: &str| {
            crate::Reference {
                date: Some(date.into()),
                ..Default::default()
            }
            .year()
        };
        for (date, said) in [
            ("3 mai 1957", Some("1957")),
            ("1957-05-03", Some("1957")),
            ("03/05/1957", Some("1957")),
            ("19570503", Some("1957")),
            ("vers 1957", Some("1957")),
            ("s. d., 12", None),
        ] {
            assert_eq!(year(date).as_deref(), said, "{date}");
        }
    }

    #[test]
    fn a_tag_line_is_read_with_its_usual_malformations() {
        assert_eq!(tagged("TY  - JOUR"), Some(("TY", "JOUR")));
        assert_eq!(tagged("TY - JOUR"), Some(("TY", "JOUR")));
        assert_eq!(tagged("TY\t- JOUR"), Some(("TY", "JOUR")));
        assert_eq!(tagged("TY  -JOUR"), Some(("TY", "JOUR")));
        assert_eq!(tagged("ER  -"), Some(("ER", "")));
        assert_eq!(tagged("ER  - "), Some(("ER", "")));
        assert_eq!(
            tagged("A1  - Traoré, Aminata"),
            Some(("A1", "Traoré, Aminata"))
        );
        // Words that continue a value.
        assert_eq!(tagged("UK-based researchers"), None);
        assert_eq!(tagged("and the state"), None);
        assert_eq!(tagged("Mali - a history"), None);
        assert_eq!(tagged("TY"), None);
    }

    #[test]
    fn dates_are_written_as_the_other_formats_write_them() {
        assert_eq!(iso("2019/03/05/").as_deref(), Some("2019-03-05"));
        assert_eq!(iso("2019/03//").as_deref(), Some("2019-03"));
        assert_eq!(iso("2019///Spring").as_deref(), Some("2019"));
        assert_eq!(iso("2019").as_deref(), Some("2019"));
        assert_eq!(iso("2019-06-15").as_deref(), Some("2019-06-15"));
        assert_eq!(iso("printemps 1956"), None);
    }

    #[test]
    fn names_are_split_at_their_commas_or_kept_whole() {
        assert_eq!(
            one_name("Traoré, Aminata"),
            Some(Name::person("Traoré", "Aminata"))
        );
        assert_eq!(
            one_name("King, Martin Luther, Jr."),
            Some(Name::person("King", "Martin Luther, Jr."))
        );
        assert_eq!(
            one_name("Comité régional d’hygiène"),
            Some(Name::whole("Comité régional d’hygiène"))
        );
        assert_eq!(one_name("  "), None);
    }
}
