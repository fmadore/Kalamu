//! A text's words as two readings of a recording are matched on them.

use unicode_normalization::UnicodeNormalization;

use crate::timed::unspaced;

/// A word of a text: where it stands, with the punctuation beside it, and its letters as they
/// are compared.
pub(super) struct Word {
    pub from: usize,
    pub to: usize,
    pub letters: String,
}

/// A text's words in order: each character of a script that writes no space is one. A mark that
/// stands alone goes with the word before it, or with the one after when it opens something, so
/// that the text between a word's first character and another's last leaves nothing out.
pub(super) fn words(text: &str) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::new();
    // Where the marks before the next word begin, and whether a letter now goes on with the last.
    let mut marks: Option<usize> = None;
    let mut open = false;
    for (at, c) in text.char_indices() {
        let end = at + c.len_utf8();
        if c.is_whitespace() {
            open = false;
            if let (Some(from), Some(last)) = (marks, out.last_mut())
                && !opens_something(text, from, at)
            {
                last.to = at;
                marks = None;
            }
        } else if c.is_alphanumeric() {
            if !open || unspaced(c) {
                out.push(Word {
                    from: marks.take().unwrap_or(at),
                    to: end,
                    letters: String::new(),
                });
            }
            if let Some(last) = out.last_mut() {
                last.to = end;
                push_letter(&mut last.letters, c);
            }
            open = !unspaced(c);
        } else {
            match out.last_mut() {
                // Beside the last word's letters, or between two of them.
                Some(last) if last.to == at && marks.is_none() => last.to = end,
                _ => {
                    marks.get_or_insert(at);
                }
            }
        }
    }
    if let (Some(_), Some(last)) = (marks, out.last_mut()) {
        last.to = text.trim_end().len();
    }
    out
}

/// Whether the marks `text[from..to]`, with a space on either side, belong with what follows
/// them: an opening quote or bracket, or the dash that opens a line of a dialogue.
fn opens_something(text: &str, from: usize, to: usize) -> bool {
    let opens_line = || {
        let before = text[..from].trim_end_matches(|c: char| c.is_whitespace() && c != '\n');
        before.is_empty() || before.ends_with('\n')
    };
    text[from..to].chars().all(|c| match c {
        '«' | '“' | '„' | '‘' | '(' | '[' | '{' | '<' | '¿' | '¡' | '「' | '『' | '【' | '〈'
        | '《' => true,
        '-' | '–' | '—' | '―' => opens_line(),
        _ => false,
    })
}

/// A letter as words are compared: neither its case nor its accents, and however it is drawn.
fn push_letter(letters: &mut String, c: char) {
    if c.is_ascii() {
        letters.push(c.to_ascii_lowercase());
        return;
    }
    letters.extend(
        std::iter::once(c)
            .nfkd()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase),
    );
}

/// What a text shows between two of its words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Break {
    None,
    Sentence,
    /// Another line of the text, or its start or its end.
    Line,
}

/// What stands before the word `at`, or after the last.
pub(super) fn break_before(text: &str, words: &[Word], at: usize) -> Break {
    let (Some(last), Some(next)) = (at.checked_sub(1).and_then(|i| words.get(i)), words.get(at))
    else {
        return Break::Line;
    };
    if text[last.to..next.from].contains('\n') {
        Break::Line
    } else if ends_sentence(&text[last.from..last.to]) {
        Break::Sentence
    } else {
        Break::None
    }
}

/// Whether a word ends a sentence: a full stop or another such mark after its letters.
fn ends_sentence(word: &str) -> bool {
    word.trim_end_matches(|c: char| "\"'»”’)]」』】》".contains(c) || c.is_whitespace())
        .ends_with(['.', '?', '!', '…', '。', '？', '！', '؟', '।', '።'])
}
