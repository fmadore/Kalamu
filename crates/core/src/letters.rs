//! What stands inside a word of a text without being a letter of it, so that a word or a name is
//! found whatever a PDF, a text reader or a typesetter put there.

use unicode_normalization::char::is_combining_mark;

/// Characters that show nothing and may stand inside a word: a soft hyphen, zero-width spaces
/// and joiners, marks of direction, and the Arabic stroke that only stretches a word.
pub fn unseen(c: char) -> bool {
    matches!(c,
        '\u{00AD}'
        | '\u{0640}'
        | '\u{180E}'
        | '\u{200B}'..='\u{200F}'
        | '\u{202A}'..='\u{202E}'
        | '\u{2060}'..='\u{206F}'
        | '\u{FEFF}'
    )
}

/// A mark that a PDF may store in a shape of its own (`ﱠ`), which Unicode counts among the letters.
pub fn shaped_mark(c: char) -> bool {
    matches!(c,
        '\u{037A}'
        | '\u{FC5E}'..='\u{FC63}'
        | '\u{FCF2}'..='\u{FCF4}'
        | '\u{FE70}'..='\u{FE7F}'
    )
}

/// Whether a character stands inside a word without being a letter of it: an accent or a vowel
/// mark, however it is stored, or what shows nothing.
pub fn joined(c: char) -> bool {
    // Asked of every character of a corpus, and none of plain Latin text is one.
    !c.is_ascii() && (unseen(c) || shaped_mark(c) || is_combining_mark(c))
}
