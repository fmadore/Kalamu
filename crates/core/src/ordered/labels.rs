//! A page's own name (#52): `f. 12v`, `p. iii`, `plate 4`, typed by the researcher in New job
//! and written beside, or in place of, the page's number where a person reads it.
//!
//! A label is presentation only: it never enters a cache key, an identifier a program reads
//! (an XML id, a file name, a `#page=` fragment) or the page's identity, so typing one reads
//! nothing again.

use crate::{PageFile, PieceRef, SourceFile};

/// The longest label kept, in characters: a folio, a plate or a page's own name, not a note.
pub const LABEL_MAX: usize = 80;

/// A label as kept: its whitespace and control characters (a tab, a line break pasted in) made
/// single spaces, trimmed, at most [`LABEL_MAX`] characters; `None` when nothing is left.
/// Nothing else is changed: a label's characters are the researcher's, and each format escapes
/// them as it must.
pub fn settled_label(label: &str) -> Option<String> {
    let spaced: String = label
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let words: Vec<&str> = spaced.split_whitespace().collect();
    let joined: String = words.join(" ").chars().take(LABEL_MAX).collect();
    let trimmed = joined.trim_end();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

impl PageFile {
    /// The label the page is named by in the review and the files written: the researcher's.
    /// A page fetched from a library keeps the canvas's label in its origin, offered in New job
    /// but used only when the researcher takes it; a library page written before labels could
    /// be typed carries the canvas's label here with none in its origin, and is still named by
    /// its number, as it was.
    pub fn own_label(&self) -> Option<&str> {
        if self.origin.as_ref().is_some_and(|o| o.label.is_none()) {
            return None;
        }
        self.label
            .as_deref()
            .map(str::trim)
            .filter(|l| !l.is_empty())
    }
}

impl SourceFile {
    /// The researcher's label of a page of a document of images, for a person to read: the
    /// file's label, with the page of the file after it for a file of several pages
    /// (`Letter (2)`) and the half read (`f. 12v (left)`), as [`PieceRef::label`] names halves.
    /// `None` for a page without one, and for every other piece or source.
    pub fn page_label(&self, piece: &PieceRef) -> Option<String> {
        let PieceRef::Page { number, half } = piece else {
            return None;
        };
        let (page, frame) = self.page_file(*number)?;
        let label = page.own_label()?;
        let mut out = if page.frames > 1 {
            format!("{label} ({frame})")
        } else {
            label.to_string()
        };
        match half {
            Some(crate::PageHalf::Left) => out.push_str(" (left)"),
            Some(crate::PageHalf::Right) => out.push_str(" (right)"),
            None => {}
        }
        Some(out)
    }

    /// Whether any page of the source has a label of the researcher's.
    pub fn has_page_labels(&self) -> bool {
        self.pages.iter().any(|p| p.own_label().is_some())
    }
}

/// The `count` labels that follow `start`, counting on from it: a folio's sides (`f. 12v`,
/// `f. 13r`, `f. 13v`…), a number at its end (`p. 9`, `p. 10`; `[3]`, `[4]`; `007`, `008`), or a
/// page numbered in Roman figures (`p. iii`, `p. iv`). `None` when it holds none of these, so
/// nothing is guessed.
pub fn labels_after(start: &str, count: usize) -> Option<Vec<String>> {
    let start = start.trim();
    let step: fn(&str) -> Option<String> = if folio(start).is_some() {
        next_folio
    } else if number_at_end(start).is_some() {
        next_number
    } else if roman_at_end(start).is_some() {
        next_roman
    } else {
        return None;
    };
    let mut out = Vec::with_capacity(count);
    let mut last = start.to_string();
    for _ in 0..count {
        last = step(&last)?;
        out.push(last.clone());
    }
    Some(out)
}

/// A folio's side: digits, then `r` or `v` (in either case, a space allowed before it) at the
/// end. The text before the digits, the digits, the space and the side.
fn folio(label: &str) -> Option<(&str, &str, &str, char)> {
    let side = label.chars().last()?;
    if !matches!(side, 'r' | 'v' | 'R' | 'V') {
        return None;
    }
    let body = &label[..label.len() - 1];
    let digits_end = body.trim_end_matches(' ');
    let space = &body[digits_end.len()..];
    if space.len() > 1 {
        return None;
    }
    let digits_start = digits_end
        .trim_end_matches(|c: char| c.is_ascii_digit())
        .len();
    let digits = &digits_end[digits_start..];
    if digits.is_empty() {
        return None;
    }
    Some((&digits_end[..digits_start], digits, space, side))
}

fn next_folio(label: &str) -> Option<String> {
    let (before, digits, space, side) = folio(label)?;
    let upper = side.is_ascii_uppercase();
    match side.to_ascii_lowercase() {
        'r' => Some(format!(
            "{before}{digits}{space}{}",
            if upper { 'V' } else { 'v' }
        )),
        _ => Some(format!(
            "{before}{}{space}{}",
            plus_one(digits)?,
            if upper { 'R' } else { 'r' }
        )),
    }
}

/// The last run of digits, followed only by closing marks (`]`, `)`, `.`): the text before,
/// the digits and the text after.
fn number_at_end(label: &str) -> Option<(&str, &str, &str)> {
    let body = label.trim_end_matches([']', ')', '.']);
    let after = &label[body.len()..];
    let start = body.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    let digits = &body[start..];
    (!digits.is_empty()).then_some((&body[..start], digits, after))
}

fn next_number(label: &str) -> Option<String> {
    let (before, digits, after) = number_at_end(label)?;
    Some(format!("{before}{}{after}", plus_one(digits)?))
}

/// The number one more than `digits`, as many digits at least (`007` → `008`, `99` → `100`).
fn plus_one(digits: &str) -> Option<String> {
    let next = digits.parse::<u64>().ok()?.checked_add(1)?;
    Some(format!("{next:0width$}", width = digits.len()))
}

/// A Roman figure ending the label as a word of its own, all small or all capital letters,
/// written as Roman figures are (`iv`, not `iiii`), followed only by closing marks: the text
/// before, its value, whether in capitals, and the text after.
fn roman_at_end(label: &str) -> Option<(&str, u32, bool, &str)> {
    let body = label.trim_end_matches([']', ')', '.']);
    let after = &label[body.len()..];
    let start = body
        .trim_end_matches(|c: char| "ivxlcdmIVXLCDM".contains(c))
        .len();
    let word = &body[start..];
    let before = &body[..start];
    if word.is_empty() || before.chars().last().is_some_and(char::is_alphanumeric) {
        return None;
    }
    let upper = word.chars().all(|c| c.is_ascii_uppercase());
    if !upper && !word.chars().all(|c| c.is_ascii_lowercase()) {
        return None;
    }
    let value = roman_value(&word.to_ascii_lowercase())?;
    (roman(value, upper) == word).then_some((before, value, upper, after))
}

fn next_roman(label: &str) -> Option<String> {
    let (before, value, upper, after) = roman_at_end(label)?;
    let next = value + 1;
    (next < 4000).then(|| format!("{before}{}{after}", roman(next, upper)))
}

fn roman_value(word: &str) -> Option<u32> {
    let digit = |c: char| match c {
        'i' => Some(1),
        'v' => Some(5),
        'x' => Some(10),
        'l' => Some(50),
        'c' => Some(100),
        'd' => Some(500),
        'm' => Some(1000),
        _ => None,
    };
    let values: Vec<u32> = word.chars().map(digit).collect::<Option<_>>()?;
    let mut total: i64 = 0;
    for (i, v) in values.iter().enumerate() {
        if values.get(i + 1).is_some_and(|next| next > v) {
            total -= i64::from(*v);
        } else {
            total += i64::from(*v);
        }
    }
    u32::try_from(total).ok().filter(|t| *t > 0)
}

fn roman(mut value: u32, upper: bool) -> String {
    const TABLE: [(u32, &str); 13] = [
        (1000, "m"),
        (900, "cm"),
        (500, "d"),
        (400, "cd"),
        (100, "c"),
        (90, "xc"),
        (50, "l"),
        (40, "xl"),
        (10, "x"),
        (9, "ix"),
        (5, "v"),
        (4, "iv"),
        (1, "i"),
    ];
    let mut out = String::new();
    for (n, s) in TABLE {
        while value >= n {
            out.push_str(s);
            value -= n;
        }
    }
    if upper { out.to_ascii_uppercase() } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(start: &str, n: usize) -> Vec<String> {
        labels_after(start, n).unwrap_or_default()
    }

    #[test]
    fn folios_count_recto_then_verso() {
        assert_eq!(after("f. 12v", 3), ["f. 13r", "f. 13v", "f. 14r"]);
        assert_eq!(after("1r", 2), ["1v", "2r"]);
        assert_eq!(after("fol. 9 V", 2), ["fol. 10 R", "fol. 10 V"]);
    }

    #[test]
    fn numbers_count_on_with_their_zeros_and_marks() {
        assert_eq!(after("p. 9", 2), ["p. 10", "p. 11"]);
        assert_eq!(after("[3]", 2), ["[4]", "[5]"]);
        assert_eq!(after("007", 3), ["008", "009", "010"]);
        assert_eq!(after("plate 4", 1), ["plate 5"]);
    }

    #[test]
    fn roman_figures_count_on_in_their_case() {
        assert_eq!(after("p. iii", 3), ["p. iv", "p. v", "p. vi"]);
        assert_eq!(after("XIX", 1), ["XX"]);
        assert_eq!(after("(viii)", 1), ["(ix)"]);
    }

    #[test]
    fn a_label_with_nothing_to_count_gives_nothing() {
        for start in ["", "Title page", "plate", "iiii", "civ.", "Xi", "lettre"] {
            if start == "civ." {
                // `civ` is a Roman figure (104) as a word of its own.
                assert_eq!(after(start, 1), ["cv."]);
                continue;
            }
            assert_eq!(labels_after(start, 2), None, "{start}");
        }
    }

    fn page(name: &str, frames: u32, label: Option<&str>) -> PageFile {
        PageFile {
            id: String::new(),
            path: format!("/archive/{name}"),
            file_name: name.into(),
            sha256: name.repeat(4),
            size_bytes: 1,
            modified_ms: None,
            frames,
            label: label.map(str::to_string),
            origin: None,
        }
    }

    fn origin(label: Option<&str>) -> crate::PageOrigin {
        crate::PageOrigin {
            manifest: "https://library.example.org/manifest".into(),
            canvas: "https://library.example.org/canvas/1".into(),
            index: 1,
            image: "https://library.example.org/image/1".into(),
            fetched_at: crate::Timestamp(1),
            label: label.map(str::to_string),
        }
    }

    #[test]
    fn a_page_is_named_by_its_label_with_its_frame_and_half() {
        let doc = SourceFile::image_document(
            "Register",
            vec![
                page("a.jpg", 1, Some("  f. 12v ")),
                page("b.tif", 2, Some("Letter")),
                page("c.jpg", 1, None),
            ],
        );
        let at = |number, half| doc.page_label(&PieceRef::Page { number, half });
        assert_eq!(at(1, None).as_deref(), Some("f. 12v"));
        assert_eq!(
            at(1, Some(crate::PageHalf::Right)).as_deref(),
            Some("f. 12v (right)")
        );
        assert_eq!(at(3, None).as_deref(), Some("Letter (2)"));
        assert_eq!(at(4, None), None);
        assert_eq!(at(9, None), None);
        assert_eq!(doc.page_label(&PieceRef::Whole), None);
        assert!(doc.has_page_labels());
    }

    #[test]
    fn a_library_s_label_names_a_page_only_once_taken() {
        // Fetched now: the canvas's label kept in the origin, the page's own empty.
        let mut fetched = page("p1.jpg", 1, None);
        fetched.origin = Some(origin(Some("NP")));
        assert_eq!(fetched.own_label(), None);
        // Taken, or typed, by the researcher.
        fetched.label = Some("NP".into());
        assert_eq!(fetched.own_label(), Some("NP"));
        // Fetched before labels could be typed: the canvas's label in the page, none in the
        // origin. Named by its number, as it was.
        let mut older = page("p2.jpg", 1, Some("f. 1r"));
        older.origin = Some(origin(None));
        assert_eq!(older.own_label(), None);
    }

    #[test]
    fn a_label_is_kept_as_typed_but_for_its_spaces() {
        assert_eq!(settled_label("  f. 12v\n"), Some("f. 12v".into()));
        assert_eq!(settled_label("a\tb  c\u{1}d"), Some("a b c d".into()));
        assert_eq!(settled_label(" \n "), None);
        assert_eq!(
            settled_label(&"x".repeat(200)).map(|l| l.chars().count()),
            Some(LABEL_MAX)
        );
        assert_eq!(
            settled_label("<f. 1r & \"2\">"),
            Some("<f. 1r & \"2\">".into())
        );
    }
}
