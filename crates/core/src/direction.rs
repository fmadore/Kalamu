//! Which way a text is written, and where each of its characters stands on its line, for the
//! scripts written right to left: Arabic, Hebrew, Syriac, N'Ko and the others, alone or beside
//! numbers and Latin words.
//!
//! A text is kept in the order it is read. Whoever sets its words on a page by hand (the text
//! layer of a searchable PDF, the words ALTO places, a run of a Word file) needs the order it is
//! seen in, which Unicode's bidirectional algorithm gives (`unicode-bidi`). Whoever reads them
//! off a page needs the way back ([`as_read`]).

use std::ops::Range;

use unicode_bidi::{BidiClass, BidiInfo, Level, bidi_class};

mod read;

pub use read::as_read;

/// Whether most of `text`'s letters are of a script written right to left. Numbers and signs say
/// nothing: they go the way of what is around them. A text's first letter, which a browser's
/// `dir="auto"` goes by, would turn a whole Arabic paragraph over for one name in Latin letters.
pub fn right_to_left(text: &str) -> bool {
    let (right, left) = letters(text);
    right > left
}

/// Whether `line` reads right to left within a block that does (`block`) or not: as its own
/// letters say where they all go one way, and as the block does where they are mixed or it has
/// none.
pub fn line_right_to_left(line: &str, block: bool) -> bool {
    match letters(line) {
        (0, 0) => block,
        (_, 0) => true,
        (0, _) => false,
        _ => block,
    }
}

/// How many of `text`'s letters are of scripts written right to left, and left to right.
fn letters(text: &str) -> (usize, usize) {
    text.chars()
        .fold((0, 0), |(right, left), c| match bidi_class(c) {
            BidiClass::R | BidiClass::AL => (right + 1, left),
            BidiClass::L => (right, left + 1),
            _ => (right, left),
        })
}

/// `line`, which reads right to left when `right_to_left`, in stretches of one direction, in the
/// order read: each its bytes, and whether it goes right to left. Never empty but for an empty
/// line.
pub fn stretches(line: &str, right_to_left: bool) -> Vec<(Range<usize>, bool)> {
    let mut out: Vec<(Range<usize>, bool)> = Vec::new();
    let info = BidiInfo::new(line, Some(base(right_to_left)));
    for (at, c) in line.char_indices() {
        let end = at + c.len_utf8();
        let goes = info.levels.get(at).is_some_and(Level::is_rtl);
        match out.last_mut() {
            Some((range, same)) if *same == goes => range.end = end,
            _ => out.push((at..end, goes)),
        }
    }
    out
}

/// Where each character of `line` stands as it is seen, counted from the left, in the order
/// read: a number and a Latin word keep their own order within a line read right to left.
pub fn places(line: &str, right_to_left: bool) -> Vec<usize> {
    if !right_to_left && letters(line).0 == 0 {
        return (0..line.chars().count()).collect();
    }
    // The character at each byte that starts one.
    let mut index = vec![0; line.len()];
    for (i, (at, _)) in line.char_indices().enumerate() {
        index[at] = i;
    }
    let mut out = vec![0; line.chars().count()];
    let mut place = 0;
    let info = BidiInfo::new(line, Some(base(right_to_left)));
    for paragraph in &info.paragraphs {
        let (levels, runs) = info.visual_runs(paragraph, paragraph.range.clone());
        for run in runs {
            let mut chars: Vec<usize> = line[run.clone()]
                .char_indices()
                .map(|(at, _)| index[run.start + at])
                .collect();
            if levels.get(run.start).is_some_and(Level::is_rtl) {
                chars.reverse();
            }
            for i in chars {
                out[i] = place;
                place += 1;
            }
        }
    }
    out
}

/// `line` as it is seen, its characters from the left: what a PDF's text layer holds, since a
/// reader puts a line's characters back in the order read. Brackets are turned as a page shows
/// them, and two marks on one letter keep their order, which Chrome and Edge do not put back.
pub fn as_seen(line: &str, right_to_left: bool) -> String {
    let mut places = places(line, right_to_left);
    let marks: Vec<bool> = line
        .chars()
        .map(|c| bidi_class(c) == BidiClass::NSM)
        .collect();
    let mut at = 0;
    while at < marks.len() {
        let end = at + marks[at..].iter().take_while(|mark| **mark).count();
        places[at..end].sort_unstable();
        at = end + 1;
    }
    let mut seen = vec![' '; places.len()];
    let turned = stretches(line, right_to_left);
    let mut run = 0;
    for ((at, c), place) in line.char_indices().zip(places) {
        while turned.get(run).is_some_and(|(range, _)| at >= range.end) {
            run += 1;
        }
        let goes = turned.get(run).is_some_and(|(_, goes)| *goes);
        seen[place] = if goes { mirrored(c) } else { c };
    }
    seen.into_iter().collect()
}

fn base(right_to_left: bool) -> Level {
    if right_to_left {
        Level::rtl()
    } else {
        Level::ltr()
    }
}

/// The bracket or quotation mark a page shows for `c` in a stretch read right to left.
fn mirrored(c: char) -> char {
    match c {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        '<' => '>',
        '>' => '<',
        '«' => '»',
        '»' => '«',
        '‹' => '›',
        '›' => '‹',
        c => c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The characters of `text` in the other order.
    fn reversed(text: &str) -> String {
        text.chars().rev().collect()
    }

    #[test]
    fn most_of_a_text_s_letters_say_which_way_it_reads() {
        assert!(right_to_left("كتب القاضي إلى الوالي"));
        assert!(right_to_left("ߒߞߏ"));
        assert!(!right_to_left("Dakar, le 3 mai 1957"));
        assert!(!right_to_left("1957"));
        // One name in Latin letters does not turn the paragraph over, wherever it stands.
        assert!(right_to_left("UNESCO: كتب القاضي إلى الوالي"));
        assert!(!right_to_left("Le cadi (القاضي) de Kankan"));
    }

    #[test]
    fn a_line_goes_its_own_way_or_its_block_s_where_it_is_mixed() {
        assert!(line_right_to_left("مالي", false));
        assert!(!line_right_to_left("Mali", true));
        assert!(line_right_to_left("12", true) && !line_right_to_left("12", false));
        assert!(line_right_to_left("Mali مالي", true));
        assert!(!line_right_to_left("Mali مالي", false));
    }

    #[test]
    fn a_line_left_to_right_stands_as_it_is_read() {
        let line = "Dakar, le 3 mai 1957 (soir)";
        assert_eq!(places(line, false), (0..27).collect::<Vec<_>>());
        assert_eq!(as_seen(line, false), line);
        assert_eq!(stretches(line, false), [(0..line.len(), false)]);
        assert!(stretches("", true).is_empty() && as_seen("", true).is_empty());
    }

    #[test]
    fn a_line_right_to_left_is_seen_from_its_end_its_numbers_in_their_order() {
        let line = "في 12 مايو";
        // The first word stands at the right end, the number between the two in its own order.
        assert_eq!(
            as_seen(line, true),
            format!("{} 12 {}", reversed("مايو"), reversed("في"))
        );
        assert_eq!(places(line, true), [9, 8, 7, 5, 6, 4, 3, 2, 1, 0]);
    }

    #[test]
    fn a_latin_name_keeps_its_order_and_brackets_are_turned() {
        let line = "وصل John Smith (مالي)";
        assert_eq!(
            as_seen(line, true),
            format!("({}) John Smith {}", reversed("مالي"), reversed("وصل"))
        );
        let runs: Vec<(&str, bool)> = stretches(line, true)
            .into_iter()
            .map(|(range, goes)| (&line[range], goes))
            .collect();
        assert_eq!(
            runs,
            [("وصل ", true), ("John Smith", false), (" (مالي)", true)]
        );
    }

    #[test]
    fn two_marks_on_a_letter_keep_their_order() {
        // Meem, fatha and shadda, dal: the letters are turned, and not the two marks.
        assert_eq!(
            as_seen("\u{645}\u{64E}\u{651}\u{62F}", true),
            "\u{62F}\u{64E}\u{651}\u{645}"
        );
        assert_eq!(as_seen("e\u{301}\u{323}t", false), "e\u{301}\u{323}t");
    }

    #[test]
    fn an_arabic_word_in_a_french_line_is_turned_alone() {
        let line = "Le cadi (القاضي) de Kankan";
        assert_eq!(
            as_seen(line, false),
            format!("Le cadi ({}) de Kankan", reversed("القاضي"))
        );
    }
}
