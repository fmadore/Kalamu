//! BibTeX and BibLaTeX, as Zotero's export writes them: `@type{key,` then one `field = {value}`
//! a line, UTF-8 by default, and for every attachment its path in `file`
//! (`title:path:type`, each `\`, `:` and `;` escaped with a `\`), whether or not *Export Files*
//! is ticked. That path is what lets a reference be matched by its PDF's name.
//!
//! The file is cut into entries at each line that starts one (`@`, a type, a brace), where every
//! exporter does, so an entry whose braces never close, or which cannot be read past some point,
//! is set aside alone and the next one is read as if nothing happened. One that closes before its
//! lines end leaves the rest to an entry that follows it there.
//!
//! An abbreviation (`@string{jwah = {Journal of West African History}}`) stands for its text in
//! the entries after it, as BibTeX reads it; one the file does not define is kept as written.

use std::collections::HashMap;

use crate::latex::plain;
use crate::{
    Bibliography, BibliographyFormat, Name, Reference, SetAside, SetAsideReason, bare_doi,
    file_name_of, kept,
};

/// Whether a text holds a BibTeX entry: a line starting with `@` and a type then a brace
/// (which may stand on the next line, as `lines_of_entries` allows).
pub fn looks_like(text: &str) -> bool {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let indent = line.len() - line.trim_start().len();
        if line[indent..].starts_with('@') && starts_entry(&text[at + indent..]) {
            return true;
        }
        at += line.len();
    }
    false
}

/// How far into a parenthesis its first field is looked for, so that a file of parentheses never
/// closed is still read once.
const FIRST_FIELD: usize = 500;

/// Whether an entry starts here: `@`, a type, then a brace. One in parentheses, which no exporter
/// writes, gives a field before it closes: `@rfi (Paris)`, in an abstract, names an account.
fn starts_entry(text: &str) -> bool {
    text.strip_prefix('@').is_some_and(|rest| {
        let after = rest.trim_start_matches(|c: char| c.is_ascii_alphabetic());
        let opened = after.trim_start();
        let closes_first = || {
            let mut near = opened.chars().take(FIRST_FIELD);
            near.find(|c| matches!(c, '=' | ')')) == Some(')')
        };
        after.len() < rest.len()
            && (opened.starts_with('{') || opened.starts_with('(') && !closes_first())
    })
}

/// What a file's `@string`s define, each abbreviation in small letters with its text still raw.
type Abbreviations = HashMap<String, String>;

/// A BibTeX text read, entry by entry.
pub fn read(text: &str) -> Bibliography {
    let mut references = Vec::new();
    let mut set_aside = Vec::new();
    let mut place = 0u32;
    let mut abbreviations = Abbreviations::new();
    for (line, entry) in entries(text) {
        let read = match parse(&entry, &mut abbreviations) {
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

/// The entries of a text, each with its first line's number from 1: those of the lines from one
/// that starts an entry to the next. What comes before the first is a comment.
fn entries(text: &str) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    for (mut line, lines) in lines_of_entries(text) {
        let mut rest = lines.as_str();
        while let Some((entry, next)) = first_of_two(rest) {
            out.push((line, entry.to_string()));
            let passed = &rest[..rest.len() - next.len()];
            line += u32::try_from(passed.matches('\n').count()).unwrap_or(0);
            rest = next;
        }
        out.push((line, rest.to_string()));
    }
    out
}

/// An entry and what follows it, when another starts after its closing brace: `None` when it is
/// alone, and when it never closes.
fn first_of_two(lines: &str) -> Option<(&str, &str)> {
    let (entry, rest) = lines.split_at(end_of(lines)?);
    let next = rest
        .match_indices('@')
        .find(|(at, _)| starts_entry(&rest[*at..]))?
        .0;
    Some((entry, &rest[next..]))
}

/// Where the entry `text` starts with ends, past its closing brace; `None` when it never closes.
fn end_of(text: &str) -> Option<usize> {
    let open = text.find(['{', '('])?;
    let close = if text[open..].starts_with('{') {
        '}'
    } else {
        ')'
    };
    let (mut depth, mut quoted, mut escaped) = (0usize, false, false);
    for (i, c) in text[open + 1..].char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '"' if depth == 0 => quoted = !quoted,
            c if c == close && depth == 0 && !quoted => return Some(open + 1 + i + c.len_utf8()),
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    None
}

/// The lines from each one that starts an entry to the next, with the first one's number from 1.
/// A line of an abstract may start with `@` too, as the name of an account does: it is told from
/// an entry by what follows, which may be on the next line.
fn lines_of_entries(text: &str) -> Vec<(u32, String)> {
    let mut out: Vec<(u32, String)> = Vec::new();
    let mut at = 0;
    for (i, line) in text.split_inclusive('\n').enumerate() {
        let indent = line.len() - line.trim_start().len();
        if line[indent..].starts_with('@') && starts_entry(&text[at + indent..]) {
            out.push((u32::try_from(i + 1).unwrap_or(u32::MAX), String::new()));
        }
        at += line.len();
        if let Some((_, entry)) = out.last_mut() {
            entry.push_str(line.trim_end_matches(['\n', '\r']));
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

/// One entry; `None` for one that holds no reference, whose abbreviations are added to
/// `abbreviations`.
fn parse(entry: &str, abbreviations: &mut Abbreviations) -> Result<Option<Entry>, Failed> {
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
    match kind.as_str() {
        "comment" | "preamble" => return Ok(None),
        // One that cannot be read defines nothing: what uses it keeps its name.
        "string" => {
            let defined = fields(&chars, &mut at, close, abbreviations).unwrap_or_default();
            abbreviations.extend(defined);
            return Ok(None);
        }
        _ => {}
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
    match fields(&chars, &mut at, close, abbreviations) {
        Ok(fields) => Ok(Some(Entry { kind, key, fields })),
        Err(reason) => Err((key, reason)),
    }
}

/// The `name = value` pairs up to the entry's `close`, names in small letters.
fn fields(
    chars: &[char],
    at: &mut usize,
    close: char,
    abbreviations: &Abbreviations,
) -> Result<Vec<(String, String)>, SetAsideReason> {
    let mut fields = Vec::new();
    loop {
        while matches!(chars.get(*at), Some(c) if c.is_whitespace() || *c == ',') {
            *at += 1;
        }
        match chars.get(*at) {
            None => return Err(SetAsideReason::Unclosed),
            Some(c) if *c == close => return Ok(fields),
            _ => {}
        }
        let name = word(chars, at).to_lowercase();
        skip_spaces(chars, at);
        if name.is_empty() || chars.get(*at) != Some(&'=') {
            return Err(SetAsideReason::Unreadable);
        }
        *at += 1;
        fields.push((name, value(chars, at, close, abbreviations)?));
    }
}

/// The word at `at`, a field's or an abbreviation's name or a number: every character but those
/// BibTeX gives a meaning.
fn word(chars: &[char], at: &mut usize) -> String {
    let start = *at;
    while matches!(chars.get(*at), Some(c) if !c.is_whitespace()
        && !matches!(c, '"' | '#' | '%' | '\'' | '(' | ')' | ',' | '=' | '{' | '}' | '\\'))
    {
        *at += 1;
    }
    chars[start..*at].iter().collect()
}

fn skip_spaces(chars: &[char], at: &mut usize) {
    while matches!(chars.get(*at), Some(c) if c.is_whitespace()) {
        *at += 1;
    }
}

/// A field's value, raw: its parts joined by `#`, an abbreviation as the text it stands for.
fn value(
    chars: &[char],
    at: &mut usize,
    close: char,
    abbreviations: &Abbreviations,
) -> Result<String, SetAsideReason> {
    let mut out = String::new();
    loop {
        skip_spaces(chars, at);
        match chars.get(*at) {
            Some('{') => out.push_str(&grouped(chars, at, '}')?),
            Some('"') => out.push_str(&grouped(chars, at, '"')?),
            None => return Err(SetAsideReason::Unclosed),
            Some(_) => {
                let word = word(chars, at);
                if word.is_empty() {
                    return Err(SetAsideReason::Unreadable);
                }
                let known = abbreviations.get(&word.to_lowercase());
                out.push_str(known.unwrap_or(&word));
            }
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

/// A `month` field's number, from the abbreviation BibTeX defines (`mar`) or its English name.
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
