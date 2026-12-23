//! BibTeX and BibLaTeX, as Zotero's export writes them: `@type{key,` then one `field = {value}`
//! a line, UTF-8 by default, and for every attachment its path in `file`
//! (`title:path:type`, each `\`, `:` and `;` escaped with a `\`), whether or not *Export Files*
//! is ticked. That path is what lets a reference be matched by its PDF's name.
//!
//! The file is cut into entries at each line that starts with `@`, where every exporter starts
//! one, so an entry whose braces never close, or which cannot be read past some point, is set
//! aside alone and the next one is read as if nothing happened.

use crate::latex::plain;
use crate::{
    Bibliography, BibliographyFormat, Name, Reference, SetAside, SetAsideReason, bare_doi,
    file_name_of, kept,
};

/// Whether a text holds a BibTeX entry: a line starting with `@` and a type then a brace.
pub fn looks_like(text: &str) -> bool {
    text.lines().any(|line| {
        let line = line.trim_start();
        line.strip_prefix('@').is_some_and(|rest| {
            let name: String = rest.chars().take_while(char::is_ascii_alphabetic).collect();
            !name.is_empty() && rest[name.len()..].trim_start().starts_with(['{', '('])
        })
    })
}

/// A BibTeX text read, entry by entry.
pub fn read(text: &str) -> Bibliography {
    let mut references = Vec::new();
    let mut set_aside = Vec::new();
    let mut place = 0u32;
    for (line, entry) in entries(text) {
        let read = match parse(&entry) {
            Ok(Some(read)) => read,
            // `@comment`, `@preamble`, `@string`: not references.
            Ok(None) => continue,
            Err((key, reason)) => {
                place += 1;
                set_aside.push(SetAside {
                    place,
                    line: Some(line),
                    key,
                    reason,
                });
                continue;
            }
        };
        place += 1;
        let reference = reference(read, place);
        if reference.title.is_none() && reference.authors.is_empty() && reference.editors.is_empty()
        {
            set_aside.push(SetAside {
                place,
                line: Some(line),
                key: reference.key,
                reason: SetAsideReason::Empty,
            });
        } else {
            references.push(reference);
        }
    }
    Bibliography {
        format: BibliographyFormat::Bibtex,
        references,
        set_aside,
    }
}

/// The entries of a text, each from a line starting with `@` to the next one, with its first
/// line's number from 1. What comes before the first is a comment.
fn entries(text: &str) -> Vec<(u32, String)> {
    let mut out: Vec<(u32, String)> = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim_start().starts_with('@') {
            out.push((u32::try_from(i + 1).unwrap_or(u32::MAX), String::new()));
        }
        if let Some((_, entry)) = out.last_mut() {
            entry.push_str(line);
            entry.push('\n');
        }
    }
    out
}

/// An entry as written: its type, key and fields, values still raw.
struct Entry {
    kind: String,
    key: Option<String>,
    fields: Vec<(String, String)>,
}

type Failed = (Option<String>, SetAsideReason);

/// One entry; `None` for one that holds no reference.
fn parse(entry: &str) -> Result<Option<Entry>, Failed> {
    let chars: Vec<char> = entry.trim_start().chars().collect();
    let mut at = 1; // after `@`
    let kind: String = chars[at..]
        .iter()
        .take_while(|c| c.is_ascii_alphabetic())
        .collect::<String>()
        .to_ascii_lowercase();
    at += kind.len();
    skip_spaces(&chars, &mut at);
    let close = match chars.get(at) {
        Some('{') => '}',
        Some('(') => ')',
        _ => return Err((None, SetAsideReason::Unreadable)),
    };
    at += 1;
    if matches!(kind.as_str(), "comment" | "preamble" | "string") {
        return Ok(None);
    }
    // The key, up to the first comma, or the end of an entry that is a key alone.
    let start = at;
    while at < chars.len() && chars[at] != ',' && chars[at] != close {
        at += 1;
    }
    let key = kept(&chars[start..at.min(chars.len())].iter().collect::<String>());
    if at >= chars.len() {
        return Err((key, SetAsideReason::Unclosed));
    }
    let mut fields = Vec::new();
    loop {
        while matches!(chars.get(at), Some(c) if c.is_whitespace() || *c == ',') {
            at += 1;
        }
        match chars.get(at) {
            None => return Err((key, SetAsideReason::Unclosed)),
            Some(c) if *c == close => break,
            _ => {}
        }
        let name_start = at;
        while matches!(chars.get(at), Some(c) if c.is_alphanumeric() || matches!(c, '_' | '-' | ':' | '.' | '+'))
        {
            at += 1;
        }
        let name: String = chars[name_start..at]
            .iter()
            .collect::<String>()
            .to_lowercase();
        skip_spaces(&chars, &mut at);
        if name.is_empty() || chars.get(at) != Some(&'=') {
            return Err((key, SetAsideReason::Unreadable));
        }
        at += 1;
        let value = value(&chars, &mut at, close).map_err(|reason| (key.clone(), reason))?;
        fields.push((name, value));
    }
    Ok(Some(Entry { kind, key, fields }))
}

fn skip_spaces(chars: &[char], at: &mut usize) {
    while matches!(chars.get(*at), Some(c) if c.is_whitespace()) {
        *at += 1;
    }
}

/// A field's value, raw: its parts joined by `#`, a bare month as its number.
fn value(chars: &[char], at: &mut usize, close: char) -> Result<String, SetAsideReason> {
    let mut out = String::new();
    loop {
        skip_spaces(chars, at);
        match chars.get(*at) {
            Some('{') => out.push_str(&grouped(chars, at, '}')?),
            Some('"') => out.push_str(&grouped(chars, at, '"')?),
            Some(c) if c.is_alphanumeric() => {
                let start = *at;
                while matches!(chars.get(*at), Some(c) if c.is_alphanumeric() || matches!(c, '_' | '-' | ':' | '.'))
                {
                    *at += 1;
                }
                let word: String = chars[start..*at].iter().collect();
                out.push_str(&month(&word).map_or(word, |m| m.to_string()));
            }
            None => return Err(SetAsideReason::Unclosed),
            _ => return Err(SetAsideReason::Unreadable),
        }
        skip_spaces(chars, at);
        match chars.get(*at) {
            Some('#') => *at += 1,
            Some(',') => return Ok(out),
            Some(c) if *c == close => return Ok(out),
            None => return Err(SetAsideReason::Unclosed),
            _ => return Err(SetAsideReason::Unreadable),
        }
    }
}

/// The text after an opening brace or quote up to its `close`, inner braces kept, a `\` escaping the character
/// after it; `at` left after the closing one.
fn grouped(chars: &[char], at: &mut usize, close: char) -> Result<String, SetAsideReason> {
    *at += 1;
    let mut depth = 0usize;
    let mut out = String::new();
    while let Some(&c) = chars.get(*at) {
        *at += 1;
        match c {
            '\\' => {
                out.push(c);
                if let Some(&next) = chars.get(*at) {
                    out.push(next);
                    *at += 1;
                }
            }
            '{' => {
                depth += 1;
                out.push(c);
            }
            '}' if depth > 0 => {
                depth -= 1;
                out.push(c);
            }
            c if c == close && depth == 0 => return Ok(out),
            '}' => return Err(SetAsideReason::Unreadable),
            c => out.push(c),
        }
    }
    Err(SetAsideReason::Unclosed)
}

/// A month's number from the macro BibTeX writes bare (`mar`) or its English name.
fn month(word: &str) -> Option<u32> {
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let lower = word.to_ascii_lowercase();
    if lower.len() < 3 {
        return None;
    }
    MONTHS
        .iter()
        .position(|m| lower.starts_with(m))
        .and_then(|i| u32::try_from(i + 1).ok())
}

/// The reference an entry gives.
fn reference(entry: Entry, place: u32) -> Reference {
    let raw = |names: &[&str]| -> Option<&str> {
        names.iter().find_map(|name| {
            entry
                .fields
                .iter()
                .find(|(n, v)| n == name && !v.trim().is_empty())
                .map(|(_, v)| v.as_str())
        })
    };
    let text = |names: &[&str]| raw(names).map(plain).and_then(|v| kept(&v));
    // Addresses are written as they are: only braces and escapes come out.
    let address = |names: &[&str]| raw(names).and_then(|v| kept(&unescaped(v)));
    Reference {
        place,
        key: entry.key.clone(),
        kind: entry.kind.clone(),
        title: text(&["title"]),
        short_title: text(&["shorttitle"]),
        authors: raw(&["author"]).map(names).unwrap_or_default(),
        editors: raw(&["editor"]).map(names).unwrap_or_default(),
        date: text(&["date"]).or_else(|| {
            let year = text(&["year"])?;
            Some(
                match raw(&["month"])
                    .and_then(|m| m.trim().parse::<u32>().ok().or_else(|| month(m.trim())))
                {
                    Some(m) if (1..=12).contains(&m) => format!("{year}-{m:02}"),
                    _ => year,
                },
            )
        }),
        container: text(&["journaltitle", "journal", "booktitle"]),
        volume: text(&["volume"]),
        issue: text(&["number", "issue"]),
        pages: text(&["pages"]),
        publisher: text(&["publisher", "institution", "school"]),
        publisher_place: text(&["location", "address"]),
        doi: address(&["doi"]).as_deref().and_then(bare_doi),
        url: address(&["url"]),
        archive: None,
        archive_location: None,
        call_number: None,
        files: raw(&["file"]).map(files).unwrap_or_default(),
        item: None,
    }
}

/// A raw value with its braces taken out and its escapes undone, nothing else changed.
fn unescaped(raw: &str) -> String {
    let mut out = String::new();
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            }
            '{' | '}' => {}
            c => out.push(c),
        }
    }
    out
}

/// The names of `author` or `editor`, split at ` and ` outside braces. A long list goes over
/// several lines, so any run of spaces, tabs and line breaks is read as one space.
fn names(raw: &str) -> Vec<Name> {
    let raw = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    split_outside_braces(
        &raw,
        |rest| {
            let lower = rest.get(..5).map(str::to_ascii_lowercase);
            lower.as_deref() == Some(" and ")
        },
        5,
    )
    .into_iter()
    .filter_map(|name| one_name(name.trim()))
    .collect()
}

/// `raw` cut where `at` says a separator of `len` bytes starts, outside braces.
fn split_outside_braces(raw: &str, at: impl Fn(&str) -> bool, len: usize) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0;
    let mut i = 0;
    let bytes = raw.as_bytes();
    while i < raw.len() {
        match bytes[i] {
            b'\\' => {
                i += 2;
                continue;
            }
            b'{' => depth += 1,
            b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if depth == 0 && raw.is_char_boundary(i) && at(&raw[i..]) {
            parts.push(&raw[start..i]);
            i += len;
            start = i;
            continue;
        }
        i += 1;
    }
    if start <= raw.len() {
        parts.push(raw.get(start..).unwrap_or_default());
    }
    parts
}

/// One name: `{Whole}`, `Family, Given`, `Family, Jr, Given`, or `Given Family`.
fn one_name(raw: &str) -> Option<Name> {
    if raw.is_empty() {
        return None;
    }
    if is_one_group(raw) {
        return kept(&plain(raw)).map(|n| Name::whole(&n));
    }
    let parts = split_outside_braces(raw, |rest| rest.starts_with(','), 1);
    let text = |s: &str| kept(&plain(s)).unwrap_or_default();
    match parts.as_slice() {
        [family, given] => Some(Name::person(&text(family), &text(given))),
        [family, suffix, given, ..] => Some(Name::person(
            &text(family),
            &[text(given), text(suffix)]
                .into_iter()
                .filter(|p| !p.is_empty())
                .collect::<Vec<_>>()
                .join(", "),
        )),
        _ => {
            let words = split_outside_braces(raw, |rest| rest.starts_with(' '), 1);
            let words: Vec<&str> = words.into_iter().filter(|w| !w.is_empty()).collect();
            match words.split_last() {
                Some((family, given)) if !given.is_empty() => {
                    Some(Name::person(&text(family), &text(&given.join(" "))))
                }
                _ => kept(&plain(raw)).map(|n| Name::whole(&n)),
            }
        }
    }
}

/// Whether `raw` is one braced group from its first character to its last.
fn is_one_group(raw: &str) -> bool {
    if !raw.starts_with('{') || !raw.ends_with('}') {
        return false;
    }
    let mut depth = 0usize;
    let mut escaped = false;
    for (i, c) in raw.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match c {
            '\\' => escaped = true,
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 && i + 1 < raw.len() {
                    return false;
                }
            }
            _ => {}
        }
    }
    true
}

/// The file names of `file`: attachments split at `;`, each `title:path:type` at `:`, a `\`
/// escaping the character after it; a path alone is read too, as other tools write it.
fn files(raw: &str) -> Vec<String> {
    let mut attachments: Vec<Vec<String>> = vec![vec![String::new()]];
    let mut chars = raw.chars();
    let push = |attachments: &mut Vec<Vec<String>>, c: char| {
        if let Some(part) = attachments.last_mut().and_then(|a| a.last_mut()) {
            part.push(c);
        }
    };
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(next) = chars.next() {
                    push(&mut attachments, next);
                }
            }
            ':' => {
                if let Some(a) = attachments.last_mut() {
                    a.push(String::new());
                }
            }
            ';' => attachments.push(vec![String::new()]),
            '{' | '}' => {}
            c => push(&mut attachments, c),
        }
    }
    attachments
        .iter()
        .filter_map(|parts| {
            let path = match parts.as_slice() {
                [path] => path.clone(),
                // `title:path:type`, as Zotero and JabRef write it.
                [_, path, _, ..] => path.clone(),
                // `title:path` or a path with a drive's colon not escaped (`C:\…`).
                [a, b] if a.len() == 1 => format!("{a}:{b}"),
                [_, path] => path.clone(),
                [] => return None,
            };
            file_name_of(&path)
        })
        .collect()
}
