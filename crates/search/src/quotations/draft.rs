//! The quotations of a draft: what stands between quotation marks, five words or more, and the
//! paragraphs set apart as quotations, in the text and in the notes, each with what the draft
//! cites for it. A title in quotation marks, in a bibliography or in a note's reference, is not
//! a quotation.

use kalamu_core::draft::{Draft, DraftParagraph};

use crate::words::count;

/// The fewest words taken for a quotation: fewer are a term or a turn of phrase.
const FEWEST: u32 = 5;
/// How far after a quotation its citation is looked for, in characters.
const CITED_WITHIN: usize = 240;

/// A quotation as the draft holds it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Quoted {
    pub text: String,
    /// The paragraph it stands in, from 1, or its note.
    pub paragraph: u32,
    pub note: Option<(u32, bool)>,
    /// What the draft cites for it: the parenthesis after it, its note, or the reference that
    /// follows it in a note.
    pub cited: String,
}

/// Quotation marks that open, each with the one that closes it. A straight one is both.
const MARKS: [(char, char); 6] = [
    ('«', '»'),
    ('“', '”'),
    ('„', '“'),
    ('‘', '’'),
    ('‹', '›'),
    ('"', '"'),
];

/// Words that begin with ʿayn in Arabic, as they are written without marks on their letters:
/// names first, then the terms an historian of Islam uses.
const AYN: [&str; 68] = [
    "abbas", "abbasid", "abd", "abdallah", "abdou", "abduh", "abdul", "abdullah", "adil", "adnan",
    "afifi", "aicha", "ain", "aisha", "alam", "alawi", "alawite", "ali", "allal", "ammar", "amr",
    "antar", "aqida", "aqil", "aqiqa", "aql", "arab", "arabi", "arafa", "arafat", "asabiyya",
    "ashura", "asr", "ata", "attar", "ayn", "aziz", "id", "idda", "ilm", "imad", "iraq", "irfan",
    "isa", "ishq", "iyad", "izz", "oulema", "oulémas", "oumar", "omar", "osman", "othman", "ubayd",
    "ubayda", "ulama", "ulema", "umar", "umra", "umrah", "uqba", "urf", "urs", "ushr", "utba",
    "uthman", "uthmani", "uzayr",
];

/// A letter only a transliteration writes: a long vowel, or a consonant with its dot or line.
fn transliterated(c: char) -> bool {
    matches!(
        c.to_lowercase().next().unwrap_or(c),
        'ā' | 'ī'
            | 'ū'
            | 'ē'
            | 'ō'
            | 'ḥ'
            | 'ḫ'
            | 'ẖ'
            | 'ḏ'
            | 'ḍ'
            | 'ṯ'
            | 'ṭ'
            | 'ṣ'
            | 'ẓ'
            | 'ġ'
            | 'ǧ'
            | 'ḡ'
            | 'ḳ'
            | 'ʾ'
            | 'ʿ'
            | '\u{304}'
            | '\u{323}'
            | '\u{331}'
    )
}

/// Whether the `‘` at `at` begins a word that Arabic begins with ʿayn: *‘Abd*, *‘ulamā’*.
fn begins_with_ayn(text: &[char], at: usize) -> bool {
    let word: Vec<char> = text[at + 1..]
        .iter()
        .take_while(|c| c.is_alphabetic() || transliterated(**c) || matches!(**c, '‘' | '’'))
        .copied()
        .collect();
    let plain: String = word.iter().filter(|c| c.is_alphabetic()).collect();
    word.iter().any(|c| transliterated(*c)) || AYN.contains(&plain.to_lowercase().as_str())
}

/// Whether a `‘` at `at` stands inside a word or at its end (*sharī‘a*, *jāmi‘*): a letter, which
/// opens nothing.
fn within_word(text: &[char], at: usize) -> bool {
    at > 0 && (text[at - 1].is_alphanumeric() || transliterated(text[at - 1]))
}

/// Where a quotation stands in a paragraph: its text's `[start, end)` and its marks' end.
#[derive(Debug, PartialEq)]
struct Span {
    start: usize,
    end: usize,
    after: usize,
}

/// The outermost stretches between quotation marks.
fn spans(text: &[char]) -> Vec<Span> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let Some((open, close)) = MARKS.iter().find(|(open, _)| *open == text[i]).copied() else {
            i += 1;
            continue;
        };
        if open == '‘' && within_word(text, i) {
            i += 1;
            continue;
        }
        // German closes with the mark English opens with: `“` opens only when no `„` is open,
        // and a `’` followed by a letter is an apostrophe. A `‘` that is a letter opens nothing.
        let mut depth = 1;
        let end = (i + 1..text.len()).find(|&j| {
            let c = text[j];
            let letter_after = text.get(j + 1).is_some_and(|c| c.is_alphanumeric());
            if c == close && !(close == '’' && letter_after) {
                depth -= 1;
            } else if c == open
                && open != close
                && !(open == '‘' && (within_word(text, j) || begins_with_ayn(text, j)))
            {
                depth += 1;
            }
            depth == 0
        });
        // A `‘` before a word that begins with ʿayn is that letter when what would close it is a
        // hamza (*‘Abd al-Qādir … fuqahā’*), or when a quotation would be lost between the two.
        if open == '‘'
            && begins_with_ayn(text, i)
            && end.is_some_and(|end| {
                transliterated(text[end - 1])
                    || spans(&text[i + 1..end])
                        .iter()
                        .any(|s| count(&text_of(&text[i + 1 + s.start..i + 1 + s.end])) >= FEWEST)
            })
        {
            i += 1;
            continue;
        }
        match end {
            Some(end) => {
                out.push(Span {
                    start: i + 1,
                    end,
                    after: end + 1,
                });
                i = end + 1;
            }
            None => i += 1,
        }
    }
    out
}

/// Any quotation mark.
pub(crate) fn mark(c: char) -> bool {
    MARKS.iter().any(|(open, close)| c == *open || c == *close)
}

/// Whether what stands at `at` is between quotation marks.
pub(crate) fn within_marks(text: &[char], at: usize) -> bool {
    spans(text).iter().any(|s| s.start <= at && at < s.end)
}

fn text_of(chars: &[char]) -> String {
    chars.iter().collect::<String>().trim().to_string()
}

/// The last character of `text` that is not a space.
fn last(text: &[char]) -> Option<char> {
    text.iter().rev().find(|c| !c.is_whitespace()).copied()
}

fn first(text: &[char]) -> Option<char> {
    text.iter().find(|c| !c.is_whitespace()).copied()
}

/// Whether a stretch between marks in a note is a title: after an author's name and a comma, or
/// at the start of a reference, and before a comma, *in* or *dans*.
fn title(text: &[char], span: &Span) -> bool {
    let before = last(&text[..span.start - 1]);
    let starts = matches!(before, None | Some(',' | ';' | '.'));
    let after = &text[span.after..];
    let words: String = after.iter().take(12).collect::<String>().to_lowercase();
    let word = words.trim_start_matches(|c: char| !c.is_alphanumeric());
    starts
        && (matches!(last(&text[span.start..span.end]), Some(','))
            || matches!(first(after), Some(','))
            || ["in ", "in:", "dans ", "in\u{a0}"]
                .iter()
                .any(|w| word.starts_with(w)))
}

/// The headings a bibliography stands under.
fn bibliography(heading: &str) -> bool {
    let heading = heading.trim().to_lowercase();
    let heading = heading.trim_start_matches(|c: char| !c.is_alphabetic());
    [
        "bibliograph",
        "références",
        "references",
        "works cited",
        "sources",
        "literatur",
        "المراجع",
        "المصادر",
    ]
    .iter()
    .any(|w| heading.starts_with(w))
}

/// The citation that follows a quotation in its paragraph: the note called at its end, else the
/// first parenthesis before another quotation begins.
fn cited(
    draft: &Draft,
    paragraph: &DraftParagraph,
    text: &[char],
    after: usize,
    until: usize,
) -> String {
    let sentence = (after..until)
        .find(|&i| {
            matches!(text[i], '.' | '!' | '?')
                && text.get(i + 1).is_none_or(|c| c.is_whitespace())
                && i > after
        })
        .map_or(until, |i| i + 2);
    // A note called just before the closing mark, or before the sentence ends.
    let note = paragraph
        .calls
        .iter()
        .find(|(at, _)| (after.saturating_sub(2)..=sentence).contains(at));
    if let Some((_, note)) = note {
        return draft.notes.get(*note).map_or_else(String::new, |n| {
            let text = n
                .paragraphs
                .iter()
                .map(|p| p.text.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            // The note's first source.
            text.split(';')
                .next()
                .unwrap_or_default()
                .trim()
                .to_string()
        });
    }
    let window = &text[after..until.min(after + CITED_WITHIN)];
    let Some(open) = window.iter().position(|c| *c == '(') else {
        return String::new();
    };
    let close = window[open..].iter().position(|c| *c == ')');
    close.map_or_else(String::new, |n| text_of(&window[open + 1..open + n]))
}

/// The quotations of one paragraph.
fn of_paragraph(
    draft: &Draft,
    paragraph: &DraftParagraph,
    number: u32,
    note: Option<(u32, bool)>,
    out: &mut Vec<Quoted>,
) {
    let text: Vec<char> = paragraph.text.chars().collect();
    let long = |t: &str| count(t) >= FEWEST;
    let in_note = note.is_some();
    let quoted = |text: String, cited: String| Quoted {
        text,
        paragraph: number,
        note,
        cited,
    };
    let spans = spans(&text);
    let block = paragraph.quotation || (paragraph.indented && !paragraph.list && !in_note);
    if block {
        // Without the parenthesis that ends it, which cites it.
        let mut body = paragraph.text.trim_end();
        let mut own = String::new();
        let closed = body.trim_end_matches('.');
        if let Some(open) = closed.rfind('(').filter(|_| closed.ends_with(')')) {
            let inside = &closed[open + 1..closed.len() - 1];
            if inside.chars().any(|c| c.is_ascii_digit()) {
                own = inside.to_string();
                body = closed[..open].trim_end();
            }
        }
        if own.is_empty() {
            own = cited(draft, paragraph, &text, text.len(), text.len());
        }
        // Marks around the whole are not part of it.
        let body = body.trim_matches(|c: char| c.is_whitespace() || mark(c));
        if long(body) {
            out.push(quoted(body.to_string(), own));
        }
        return;
    }
    for (i, span) in spans.iter().enumerate() {
        let words = text_of(&text[span.start..span.end]);
        if !long(&words) || (in_note && title(&text, span)) {
            continue;
        }
        let until = spans.get(i + 1).map_or(text.len(), |next| next.start - 1);
        let cites = if in_note {
            let rest = text_of(&text[span.after..until]);
            rest.split(';')
                .next()
                .unwrap_or_default()
                .trim()
                .to_string()
        } else {
            cited(draft, paragraph, &text, span.after, until)
        };
        out.push(quoted(words, cites));
    }
}

/// Every quotation of a draft, in the order it is read: the text's, then the notes'.
pub(crate) fn quotations(draft: &Draft) -> Vec<Quoted> {
    let mut out = Vec::new();
    let mut in_bibliography = false;
    for (i, paragraph) in draft.paragraphs.iter().enumerate() {
        if paragraph.heading || (count(&paragraph.text) <= 3 && bibliography(&paragraph.text)) {
            in_bibliography = bibliography(&paragraph.text);
            continue;
        }
        if in_bibliography || paragraph.bibliography {
            continue;
        }
        of_paragraph(draft, paragraph, i as u32 + 1, None, &mut out);
    }
    for note in &draft.notes {
        for (i, paragraph) in note.paragraphs.iter().enumerate() {
            let at = Some((note.number, note.endnote));
            of_paragraph(draft, paragraph, i as u32 + 1, at, &mut out);
        }
    }
    out
}

/// The pages a citation gives: `p. 23`, `pp. 23-25`, `(Triaud 1987, 23)`, `(1987: 23–5)`.
pub(crate) fn pages(cited: &str) -> Option<(u32, u32)> {
    let chars: Vec<char> = cited.chars().collect();
    // Every number, with the one a dash joins it to, the character before and the word before.
    let mut found: Vec<(u32, u32, Option<char>, String)> = Vec::new();
    let mut i = 0;
    let number = |mut i: usize| {
        let from = i;
        while chars.get(i).is_some_and(char::is_ascii_digit) {
            i += 1;
        }
        let n: String = chars[from..i].iter().collect();
        (n, i)
    };
    while i < chars.len() {
        if !chars[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let from = i;
        let (first, mut next) = number(i);
        let mut second = first.clone();
        if matches!(chars.get(next), Some('-' | '–' | '—'))
            && chars.get(next + 1).is_some_and(char::is_ascii_digit)
        {
            let (n, end) = number(next + 1);
            // `123–5` is 123 to 125.
            second = if n.len() < first.len() {
                format!("{}{n}", &first[..first.len() - n.len()])
            } else {
                n
            };
            next = end;
        }
        let before: Vec<char> = chars[..from]
            .iter()
            .rev()
            .skip_while(|c| c.is_whitespace())
            .copied()
            .collect();
        let word: String = before
            .iter()
            .skip_while(|c| **c == '.')
            .take_while(|c| c.is_alphabetic())
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        if let (Ok(a), Ok(b)) = (first.parse(), second.parse()) {
            found.push((a, b, before.first().copied(), word.to_lowercase()));
        }
        i = next;
    }
    const PAGE: [&str; 9] = ["p", "pp", "page", "pages", "s", "f", "ص", "seite", "seiten"];
    if let Some((a, b, ..)) = found
        .iter()
        .find(|(.., word)| PAGE.contains(&word.as_str()))
    {
        return Some((*a, *b));
    }
    // After a comma or a colon, last; never the year alone.
    let (a, b, mark, _) = found.last()?;
    let year = |n: u32| (1500..2100).contains(&n);
    let after_a_year = found.len() > 1;
    (matches!(mark, Some(',' | ':')) && (after_a_year || !year(*a))).then_some((*a, *b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use kalamu_core::draft::DraftNote;

    fn paragraph(text: &str) -> DraftParagraph {
        DraftParagraph {
            text: text.into(),
            ..DraftParagraph::default()
        }
    }

    fn found(draft: &Draft) -> Vec<(String, String)> {
        quotations(draft)
            .into_iter()
            .map(|q| (q.text, q.cited))
            .collect()
    }

    fn pair(a: &str, b: &str) -> (String, String) {
        (a.into(), b.into())
    }

    #[test]
    fn quotations_of_five_words_or_more_are_found_with_what_they_cite() {
        let mut noted = paragraph("Elle dit « la mosquée était pleine ce jour-là » encore. Fin.");
        noted.calls.push((48, 0));
        let draft = Draft {
            paragraphs: vec![
                paragraph(
                    "He wrote “the mosque was full that day” (Triaud 1987, 23), and “a term” too.",
                ),
                noted,
                paragraph("Er sagte „die Moschee war an diesem Tag voll“ (S. 5)."),
                paragraph("He said ‘it wasn’t the imam’s own mosque’ then."),
            ],
            notes: vec![DraftNote {
                number: 1,
                endnote: false,
                paragraphs: vec![paragraph(
                    "Triaud, « L'islam au sud du Sahara », dans Cahiers, 1987, p. 12; voir « nul ne sait ce qui advint » p. 3.",
                )],
            }],
        };
        assert_eq!(
            found(&draft),
            [
                pair("the mosque was full that day", "Triaud 1987, 23"),
                pair(
                    "la mosquée était pleine ce jour-là",
                    "Triaud, « L'islam au sud du Sahara », dans Cahiers, 1987, p. 12",
                ),
                pair("die Moschee war an diesem Tag voll", "S. 5"),
                pair("it wasn’t the imam’s own mosque", ""),
                pair("nul ne sait ce qui advint", "p. 3."),
            ]
        );
    }

    /// The `‘` many write for ʿayn, and the `’` for hamza, are letters (#581): one swallowed the
    /// quotation after it, which was then never checked.
    #[test]
    fn an_ayn_is_not_a_quotation_mark() {
        let texts = |text: &str| -> Vec<String> {
            let draft = Draft {
                paragraphs: vec![paragraph(text)],
                notes: Vec::new(),
            };
            found(&draft).into_iter().map(|(text, _)| text).collect()
        };
        let school = "la zāwiya était fermée depuis trois ans";
        for written in [
            format!("Selon ‘Abd al-Qādir, « {school} » : les fuqahā’ le savaient."),
            format!("Les ‘ulamā’ de la jāmi‘ écrivent que « {school} » et que la sharī‘a l’exige."),
            format!("D’après ‘Umar, “{school}”, dit-on chez les fuqahā’."),
            format!("Le qāḍī ‘Alī dit « {school} » (les élèves’ archives)."),
        ] {
            assert_eq!(texts(&written), [school], "{written}");
        }
        // Between single marks, a name in ʿayn neither ends nor hides the quotation.
        assert_eq!(
            texts("He wrote ‘the followers of ‘Abd al-Qādir were few in this town’ in 1912."),
            ["the followers of ‘Abd al-Qādir were few in this town"]
        );
        // A quotation in English, one between other marks inside it, is one as before.
        assert_eq!(
            texts("He said ‘the imam told us “the mosque was full that day” and left’ then."),
            ["the imam told us “the mosque was full that day” and left"]
        );
        assert_eq!(
            texts("One wrote ‘Ali went to the market with his brother’ in a letter."),
            ["Ali went to the market with his brother"]
        );
    }

    #[test]
    fn paragraphs_set_apart_are_quotations_and_a_bibliography_is_not() {
        let block = DraftParagraph {
            indented: true,
            ..paragraph("La mosquée était pleine ce jour-là (Kaba 1974: 45-6).")
        };
        let list = DraftParagraph {
            list: true,
            ..block.clone()
        };
        let heading = DraftParagraph {
            heading: true,
            ..paragraph("Bibliographie")
        };
        let draft = Draft {
            paragraphs: vec![
                block.clone(),
                list,
                heading,
                paragraph("Triaud, J.-L. “Islam and society south of the Sahara.” 1987."),
                block,
            ],
            notes: Vec::new(),
        };
        assert_eq!(
            found(&draft),
            [pair(
                "La mosquée était pleine ce jour-là",
                "Kaba 1974: 45-6"
            )]
        );
    }

    #[test]
    fn the_pages_cited_are_read_and_a_year_is_not_one() {
        for (cited, expected) in [
            ("Triaud 1987, 23", Some((23, 23))),
            ("Kaba 1974: 145–6", Some((145, 146))),
            ("p. 23", Some((23, 23))),
            ("Triaud, L'islam, 1987, pp. 12-14, n. 3", Some((12, 14))),
            ("Triaud 1987", None),
            ("Triaud, 1987", None),
            ("entretien, Bobo", None),
        ] {
            assert_eq!(pages(cited), expected, "{cited}");
        }
    }
}
