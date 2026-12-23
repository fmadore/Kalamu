//! Pseudonymisation by the project dictionary (#214): the names the researcher gave a
//! replacement, found in a text and replaced, every replacement placed and listed so each can be
//! checked or left as written.
//!
//! This is replacement, not anonymisation. Only the spellings an entry holds are found (its
//! forms and its label), with capitals, accents, curly or straight apostrophes and the spaces
//! between words set aside; a name spelt another way, a name the dictionary does not hold, and
//! every detail that points to someone without naming them stay as they were written. The
//! interface says so wherever the copy is shown.
//!
//! The text is read once, left to right: a match starts and ends where neither side is a letter
//! or a digit, the longest spelling wins where two start at one place, and a spelling two entries
//! hold is replaced by the entry made first. Nothing here reads or writes anything.

use std::collections::{BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::timed::unspaced;
use crate::{Entry, EntryId};

/// An entry the researcher gave a replacement: every spelling of it, replaced by one text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub entry: EntryId,
    pub namespace: String,
    /// The entry's forms and its label, each once.
    pub spellings: Vec<String>,
    pub replacement: String,
}

/// The rules of a project: each entry with a replacement, in the order the entries were made,
/// so a spelling two entries hold goes to the one made first.
pub fn rules(entries: &[Entry], replacements: &[(EntryId, String)]) -> Vec<Rule> {
    let by_entry: HashMap<EntryId, &String> = replacements.iter().map(|(e, r)| (*e, r)).collect();
    entries
        .iter()
        .filter_map(|e| {
            let replacement = by_entry.get(&e.id)?;
            let mut spellings: Vec<String> = Vec::new();
            for s in e.forms.iter().chain(std::iter::once(&e.label)) {
                if !spellings.contains(s) {
                    spellings.push(s.clone());
                }
            }
            Some(Rule {
                entry: e.id,
                namespace: e.namespace.clone(),
                spellings,
                replacement: (*replacement).clone(),
            })
        })
        .collect()
}

/// A stretch of the copy: text as written, or a name found, replaced unless the researcher
/// left it as written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum Piece {
    Text {
        text: String,
    },
    Name {
        /// Numbered from 0 in the text's order.
        occurrence: u32,
        /// The byte where the name starts in the text the copy was made from: with the entry
        /// and the spelling, where a name left as written is kept ([`LeftAsWritten`]).
        at: u32,
        /// As the text writes it.
        written: String,
        replacement: String,
        entry: EntryId,
        /// Left as written by the researcher: the copy keeps `written`.
        kept: bool,
    },
}

/// An entry found in the text: the spellings found, and how many times each was replaced or
/// left as written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Found {
    pub entry: EntryId,
    pub namespace: String,
    pub replacement: String,
    /// The spellings found, as the text writes them, each once, in the order first found.
    pub written: Vec<String>,
    pub replaced: u32,
    pub kept: u32,
}

/// A text with the rules applied.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Applied {
    pub pieces: Vec<Piece>,
    /// The entries found, in the order of the rules.
    pub found: Vec<Found>,
}

impl Applied {
    /// The copy's text: each name replaced, or as written where the researcher left it.
    pub fn text(&self) -> String {
        let mut out = String::new();
        for piece in &self.pieces {
            match piece {
                Piece::Text { text } => out.push_str(text),
                Piece::Name {
                    written,
                    replacement,
                    kept,
                    ..
                } => out.push_str(if *kept { written } else { replacement }),
            }
        }
        out
    }

    /// How many names were found, replaced or left as written.
    pub fn names(&self) -> u32 {
        self.found.iter().map(|f| f.replaced + f.kept).sum()
    }
}

/// A name the researcher left as written in a document's pseudonymised copy, kept where it
/// stands: in the text whose fingerprint is `sha256`, at the byte `at`, found as `entry` and
/// written `written`. It applies only while all four are true of the copy made now, so a choice
/// made on one text never leaves a name in place on another, nor on a name the dictionary now
/// reads differently.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftAsWritten {
    pub sha256: String,
    pub at: u32,
    pub entry: EntryId,
    pub written: String,
}

impl LeftAsWritten {
    /// Whether this choice is the name `piece` of a copy made from the text `sha256`.
    pub fn is(&self, sha256: &str, piece: &Piece) -> bool {
        match piece {
            Piece::Name {
                at, entry, written, ..
            } => {
                self.sha256 == sha256
                    && self.at == *at
                    && self.entry == *entry
                    && self.written == *written
            }
            Piece::Text { .. } => false,
        }
    }
}

/// The fingerprint of what made a copy from its text: every rule (entry, field, spellings,
/// replacement, in the order they apply) and the names left as written. A copy exported is
/// refused when it differs from the copy shown's, so the file is the copy the researcher read.
pub fn fingerprint(rules: &[Rule], kept: &BTreeSet<u32>) -> String {
    let rules: Vec<serde_json::Value> = rules
        .iter()
        .map(|r| serde_json::json!([r.entry.to_string(), r.namespace, r.spellings, r.replacement]))
        .collect();
    let material = serde_json::json!({ "rules": rules, "kept": kept });
    crate::fingerprint::sha256_hex(material.to_string().as_bytes())
}

/// One character of a text as matching compares it, with the bytes of the text it stands for.
#[derive(Debug, Clone, Copy)]
struct Folded {
    c: char,
    start: usize,
    end: usize,
}

/// A character as matching compares it: lower case, its accents set aside, a curly apostrophe
/// straight. A combining mark gives nothing.
fn fold_char(c: char, out: &mut impl FnMut(char)) {
    let c = match c {
        '\u{2019}' | '\u{2018}' | '\u{02BC}' | '\u{2032}' => '\'',
        _ => c,
    };
    for d in std::iter::once(c).nfd() {
        if is_combining_mark(d) {
            continue;
        }
        for l in d.to_lowercase() {
            out(l);
        }
    }
}

/// A text folded character by character, each run of spaces and line breaks one space, every
/// folded character keeping the bytes it came from so a match is cut from the text as written.
fn folded(text: &str) -> Vec<Folded> {
    let mut out: Vec<Folded> = Vec::with_capacity(text.len());
    for (start, c) in text.char_indices() {
        let end = start + c.len_utf8();
        if c.is_whitespace() {
            match out.last_mut() {
                Some(last) if last.c == ' ' => last.end = end,
                _ => out.push(Folded { c: ' ', start, end }),
            }
            continue;
        }
        let before = out.len();
        fold_char(c, &mut |f| out.push(Folded { c: f, start, end }));
        if out.len() == before
            && let Some(last) = out.last_mut()
        {
            // A combining mark written apart from its letter belongs to it.
            last.end = end;
        }
    }
    out
}

/// A spelling as matching compares it: folded, its spaces trimmed and made one.
pub fn spelling_key(spelling: &str) -> String {
    let chars: String = folded(spelling).iter().map(|f| f.c).collect();
    chars.trim().to_string()
}

/// Whether two spellings are the same once folded: a replacement that is one of its entry's
/// spellings would hide nothing.
pub fn same_spelling(a: &str, b: &str) -> bool {
    spelling_key(a) == spelling_key(b)
}

/// A spelling matching looks for: its folded characters and its rule.
struct Wanted {
    chars: Vec<char>,
    rule: usize,
}

fn word_char(c: char) -> bool {
    c.is_alphanumeric()
}

/// Whether two characters side by side are of one word, so that a name does not start or end
/// between them. In a script written without spaces (Chinese, Japanese, Thai, Lao, Khmer,
/// Burmese, Tibetan) a name's neighbours are letters of other words and nothing marks where it
/// ends, so next to such a character it always may.
fn same_word(a: char, b: char) -> bool {
    word_char(a) && word_char(b) && !unspaced(a) && !unspaced(b)
}

/// Applies the rules to a text. `kept` are the occurrences (numbered from 0 in the text's order)
/// the researcher left as written.
pub fn apply(text: &str, rules: &[Rule], kept: &BTreeSet<u32>) -> Applied {
    // Every spelling of every rule, by its first character, the longest first and, at one
    // length, the entry made first.
    let mut by_first: HashMap<char, Vec<Wanted>> = HashMap::new();
    for (rule, r) in rules.iter().enumerate() {
        for spelling in &r.spellings {
            let chars: Vec<char> = spelling_key(spelling).chars().collect();
            // One letter alone would replace a word of the language wherever it stands.
            if chars.iter().filter(|c| word_char(**c)).count() < 2 {
                continue;
            }
            if let Some(first) = chars.first() {
                by_first
                    .entry(*first)
                    .or_default()
                    .push(Wanted { chars, rule });
            }
        }
    }
    for wanted in by_first.values_mut() {
        wanted.sort_by(|a, b| b.chars.len().cmp(&a.chars.len()).then(a.rule.cmp(&b.rule)));
    }

    let f = folded(text);
    let mut pieces: Vec<Piece> = Vec::new();
    let mut found: Vec<Option<Found>> = vec![None; rules.len()];
    let mut written_to = 0usize;
    let mut occurrence = 0u32;
    let mut i = 0usize;
    while i < f.len() {
        let at_start = i == 0 || !same_word(f[i - 1].c, f[i].c);
        let matched = at_start
            .then(|| by_first.get(&f[i].c))
            .flatten()
            .and_then(|wanted| {
                wanted.iter().find(|w| {
                    let end = i + w.chars.len();
                    end <= f.len()
                        && f[i..end].iter().zip(&w.chars).all(|(a, b)| a.c == *b)
                        && (end == f.len() || !same_word(f[end - 1].c, f[end].c))
                })
            });
        let Some(w) = matched else {
            i += 1;
            continue;
        };
        let end = i + w.chars.len();
        let (start_byte, end_byte) = (f[i].start, f[end - 1].end);
        if start_byte > written_to {
            pieces.push(Piece::Text {
                text: text[written_to..start_byte].to_string(),
            });
        }
        let rule = &rules[w.rule];
        let written = text[start_byte..end_byte].to_string();
        let left = kept.contains(&occurrence);
        let entry = found[w.rule].get_or_insert_with(|| Found {
            entry: rule.entry,
            namespace: rule.namespace.clone(),
            replacement: rule.replacement.clone(),
            written: Vec::new(),
            replaced: 0,
            kept: 0,
        });
        if !entry.written.contains(&written) {
            entry.written.push(written.clone());
        }
        if left {
            entry.kept += 1;
        } else {
            entry.replaced += 1;
        }
        pieces.push(Piece::Name {
            occurrence,
            at: u32::try_from(start_byte).unwrap_or(u32::MAX),
            written,
            replacement: rule.replacement.clone(),
            entry: rule.entry,
            kept: left,
        });
        occurrence += 1;
        written_to = end_byte;
        i = end;
    }
    if written_to < text.len() {
        pieces.push(Piece::Text {
            text: text[written_to..].to_string(),
        });
    }
    Applied {
        pieces,
        found: found.into_iter().flatten().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ProjectId, Timestamp};

    fn entry(namespace: &str, label: &str, forms: &[&str]) -> Entry {
        Entry {
            id: EntryId::new(),
            project_id: ProjectId::new(),
            namespace: namespace.into(),
            label: label.into(),
            forms: forms.iter().map(|f| f.to_string()).collect(),
            reviewed: true,
            translations: Default::default(),
            created_at: Timestamp(0),
            updated_at: Timestamp(0),
        }
    }

    fn applied(text: &str, entries: &[(Entry, &str)], kept: &[u32]) -> Applied {
        let list: Vec<Entry> = entries.iter().map(|(e, _)| e.clone()).collect();
        let replacements: Vec<(EntryId, String)> =
            entries.iter().map(|(e, r)| (e.id, r.to_string())).collect();
        apply(
            text,
            &rules(&list, &replacements),
            &kept.iter().copied().collect(),
        )
    }

    #[test]
    fn every_spelling_of_an_entry_is_replaced_whole_words_only() {
        let person = entry(
            "people",
            "Moussa Ouédraogo",
            &["Moussa Ouedraogo", "M. Ouédraogo"],
        );
        let place = entry("places", "Koupéla", &["Koupela"]);
        let text = "MOUSSA OUÉDRAOGO left Koupéla in 1998.\nM. Ouédraogo said: “Koupelanese \
                    people are not from koupela.” Moussa\n  Ouedraogo agreed.";
        let out = applied(text, &[(person, "Person 1"), (place, "Place 1")], &[]);
        assert_eq!(
            out.text(),
            "Person 1 left Place 1 in 1998.\nPerson 1 said: “Koupelanese people are not from \
             Place 1.” Person 1 agreed."
        );
        assert_eq!(out.names(), 5);
        assert_eq!(out.found.len(), 2);
        assert_eq!(
            out.found[0].written,
            ["MOUSSA OUÉDRAOGO", "M. Ouédraogo", "Moussa\n  Ouedraogo"]
        );
        assert_eq!(out.found[1].replaced, 2);
    }

    #[test]
    fn a_name_is_found_where_words_are_written_without_spaces() {
        // Chinese, Japanese, Thai: the letters beside a name are other words'.
        for (text, name, copy) in [
            (
                "昨天王小明去了北京，王小明很高兴。",
                "王小明",
                "昨天P1去了北京，P1很高兴。",
            ),
            ("田中さんは田中太郎です。", "田中", "P1さんはP1太郎です。"),
            ("เมื่อวานสมชายไปตลาด", "สมชาย", "เมื่อวานP1ไปตลาด"),
            // A name in another script with no space around it.
            ("我见到Moussa了。", "Moussa", "我见到P1了。"),
        ] {
            let out = applied(text, &[(entry("people", name, &[]), "P1")], &[]);
            assert_eq!(out.text(), copy);
        }
        // Korean and every script with spaces keep whole words.
        let out = applied(
            "Moussabah 김철수가",
            &[(entry("people", "Moussa", &["김철"]), "P1")],
            &[],
        );
        assert_eq!(out.text(), "Moussabah 김철수가");
    }

    #[test]
    fn the_longest_spelling_wins_and_a_replacement_is_not_read_again() {
        let full = entry("people", "Awa Diallo", &[]);
        let first = entry("people", "Awa", &[]);
        let out = applied(
            "Awa Diallo met Awa. Diallo",
            &[(first, "Awa Diallo"), (full, "Person 2")],
            &[],
        );
        assert_eq!(out.text(), "Person 2 met Awa Diallo. Diallo");
    }

    #[test]
    fn a_name_can_be_left_as_written_one_by_one() {
        let rose = entry("people", "Rose", &[]);
        let out = applied(
            "Rose picked a rose for Rose’s mother.",
            &[(rose, "Person 3")],
            &[1],
        );
        assert_eq!(out.text(), "Person 3 picked a rose for Person 3’s mother.");
        assert_eq!(out.found[0].replaced, 2);
        assert_eq!(out.found[0].kept, 1);
        assert!(
            matches!(&out.pieces[0], Piece::Name { occurrence: 0, kept: false, written, .. } if written == "Rose")
        );
    }

    #[test]
    fn apostrophes_accents_written_apart_and_one_letter_spellings() {
        let place = entry("places", "Côte d’Ivoire", &["C", "Cote d'Ivoire"]);
        // The accent written apart from its letter (decomposed), the apostrophe straight.
        let text = "In Co\u{0302}te d'Ivoire, C is a letter.";
        let out = applied(text, &[(place, "Country 1")], &[]);
        assert_eq!(out.text(), "In Country 1, C is a letter.");
    }

    #[test]
    fn a_spelling_two_entries_hold_goes_to_the_one_made_first() {
        let town = entry("places", "Bobo", &[]);
        let person = entry("people", "Bobo", &[]);
        let out = applied(
            "Bobo",
            &[(town.clone(), "Town 1"), (person, "Person 4")],
            &[],
        );
        assert_eq!(out.text(), "Town 1");
        assert_eq!(out.found[0].entry, town.id);
    }

    #[test]
    fn an_entry_with_no_replacement_and_a_text_with_no_name_are_left_alone() {
        let a = entry("people", "Ali", &[]);
        let rules = rules(std::slice::from_ref(&a), &[]);
        assert!(rules.is_empty());
        let text = "Nothing here — not even Ali.";
        let out = apply(text, &rules, &BTreeSet::new());
        assert_eq!(out.text(), text);
        assert_eq!(out.names(), 0);
        assert_eq!(apply("", &rules, &BTreeSet::new()).text(), "");
    }

    #[test]
    fn a_name_is_placed_by_its_byte_and_a_choice_holds_only_there() {
        let rose = entry("people", "Rose", &[]);
        let out = applied("Éa Rose, Rose.", &[(rose.clone(), "Person 3")], &[]);
        let ats: Vec<u32> = out
            .pieces
            .iter()
            .filter_map(|p| match p {
                Piece::Name { at, .. } => Some(*at),
                Piece::Text { .. } => None,
            })
            .collect();
        // "É" is two bytes: the first Rose starts at byte 4.
        assert_eq!(ats, [4, 10]);
        let left = LeftAsWritten {
            sha256: "a".into(),
            at: 10,
            entry: rose.id,
            written: "Rose".into(),
        };
        assert!(left.is("a", &out.pieces[3]));
        assert!(!left.is("b", &out.pieces[3]), "another text");
        assert!(!left.is("a", &out.pieces[1]), "another place");
    }

    #[test]
    fn the_fingerprint_follows_every_rule_and_every_choice() {
        let a = entry("people", "Awa Diallo", &["Awa"]);
        let made = |forms: &[&str], replacement: &str, kept: &[u32]| {
            let mut e = a.clone();
            e.forms = forms.iter().map(|f| f.to_string()).collect();
            fingerprint(
                &rules(&[e], &[(a.id, replacement.into())]),
                &kept.iter().copied().collect(),
            )
        };
        let shown = made(&["Awa"], "Person 1", &[]);
        assert_eq!(made(&["Awa"], "Person 1", &[]), shown);
        assert_ne!(made(&["Awa"], "Person 2", &[]), shown);
        assert_ne!(made(&["Awa", "A. Diallo"], "Person 1", &[]), shown);
        assert_ne!(made(&["Awa"], "Person 1", &[0]), shown);
        assert_ne!(fingerprint(&[], &BTreeSet::new()), shown);
    }

    #[test]
    fn spellings_compare_folded() {
        assert!(same_spelling("  Moussa   OUÉDRAOGO ", "moussa ouedraogo"));
        assert!(!same_spelling("Person 1", "Moussa"));
    }
}
