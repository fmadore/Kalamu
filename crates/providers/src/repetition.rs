//! An answer that repeats itself, noticed while it is received: the same short stretch (a
//! token, a word, a line) written again and again at its end, as a model does when it loops
//! until its longest answer. On the computers Ollama runs on, such a page took 14 minutes in the
//! first run by hand (#411); stopped here, it fails at once, saying why.
//!
//! The thresholds are set so that a page is never stopped for what it really holds. A register's
//! column of "do" or "idem", a ruled table's empty rows, dotted leaders, a line of dashes or
//! underscores, a refrain: each repeats, but a page holds at most a hundred or so lines, and
//! none of these runs to thousands of characters of one stretch repeated without a break. An
//! answer is stopped only when the same stretch, at most [`MAX_STRETCH`] bytes long, ends it
//! [`MIN_REPEATS`] times or more in a row, over [`MIN_BYTES`] bytes or more: both, so a long
//! line repeated a hundred times and a single letter repeated four thousand times are each
//! stopped, and a table of eighty identical rows or a line of five hundred dots never are.
//!
//! No I/O, and no knowledge of any provider: a streamed provider hands it the answer as it
//! grows.

/// The longest stretch looked for: a long line of a page.
pub(crate) const MAX_STRETCH: usize = 400;
/// The fewest repeats in a row: more lines than a page holds.
pub(crate) const MIN_REPEATS: usize = 100;
/// The least repeated text, in bytes: in a Latin script 4,000 characters, about a page and a
/// half of plain text; in Arabic about half as many.
pub(crate) const MIN_BYTES: usize = 4_000;

/// The stretch an answer repeats at its end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Loop {
    /// The stretch, as written (cut to whole characters).
    pub stretch: String,
    /// How many times in a row it ends the answer, counting whole repeats.
    pub repeats: usize,
}

/// Whether `text`, an answer as received so far, ends in a loop past the thresholds: the
/// shortest stretch that does. Cheap enough to ask after every line received: for each length
/// of stretch, the comparison stops at the first byte that breaks the pattern, which in a text
/// that does not loop comes within a few bytes.
pub(crate) fn looping(text: &str) -> Option<Loop> {
    let bytes = text.as_bytes();
    let n = bytes.len();
    if n < MIN_BYTES {
        return None;
    }
    for period in 1..=MAX_STRETCH.min(n / MIN_REPEATS) {
        // Repeated text needed for this length of stretch: both thresholds met.
        let needed = MIN_BYTES.max(period * MIN_REPEATS);
        if needed > n {
            break;
        }
        // The text ends in `needed` bytes that repeat with this period when each of them
        // equals the byte one period before it.
        let periodic = (n - needed + period..n).all(|i| bytes[i] == bytes[i - period]);
        if periodic {
            let stretch = whole_characters(&bytes[n - period..]);
            let mut run = needed;
            while run < n && bytes[n - run - 1] == bytes[n - run - 1 + period] {
                run += 1;
            }
            return Some(Loop {
                stretch,
                repeats: run / period,
            });
        }
    }
    None
}

/// A stretch of bytes as text, a character cut at its start left out.
fn whole_characters(bytes: &[u8]) -> String {
    let start = (0..bytes.len())
        .find(|&i| std::str::from_utf8(&bytes[i..]).is_ok())
        .unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[start..]).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page's opening lines, as a model writes them before it loops.
    const OPENING: &str = "Dodington, the 4th of May 1755\n\nReceived of Mr George Bubb the sum \
                           of twenty pounds for the use of the poor of this parish ";

    #[test]
    fn the_loop_of_the_first_run_is_stopped() {
        // As gemma3:4b wrote it on a page at 300 dpi (#411).
        let mut text = OPENING.to_string();
        let mut stopped = None;
        for _ in 0..1_000 {
            text.push_str("\"assais. ");
            if let Some(found) = looping(&text) {
                stopped = Some((found, text.len()));
                break;
            }
        }
        let (found, at) = stopped.unwrap_or_else(|| panic!("never stopped"));
        // The stretch is found whatever its phase: the shortest period that ends the text.
        assert_eq!(found.stretch.len(), "\"assais. ".len());
        assert!(found.stretch.contains("assais"), "{found:?}");
        assert!(found.repeats >= MIN_BYTES / 9);
        // Stopped soon after the thresholds, not at the longest answer.
        assert!(at < OPENING.len() + MIN_BYTES + 20, "{at}");
    }

    #[test]
    fn a_letter_a_word_or_a_line_repeated_without_end_is_stopped() {
        assert!(looping(&format!("{OPENING}{}", " ".repeat(MIN_BYTES))).is_some());
        assert!(looping(&format!("{OPENING}{}", "ha".repeat(MIN_BYTES))).is_some());
        let line = "The rest of the page is illegible.\n";
        let found = looping(&format!("{OPENING}{}", line.repeat(MIN_REPEATS + 20)));
        assert_eq!(found.map(|l| l.stretch), Some(line.to_string()));
        // A long line, past the bytes, is stopped at a hundred repeats.
        let long = format!("{}\n", "word ".repeat(70));
        assert!(looping(&long.repeat(MIN_REPEATS - 1)).is_none());
        assert!(looping(&long.repeat(MIN_REPEATS)).is_some());
        // In Arabic, as in Latin script.
        assert!(looping(&format!("{OPENING}{}", "قال ".repeat(MIN_BYTES / 7 - 1))).is_none());
        let arabic = looping(&format!("{OPENING}{}", "قال ".repeat(MIN_BYTES / 7 + 1)));
        assert_eq!(arabic.map(|l| l.stretch), Some("قال ".to_string()));
    }

    /// A page of plain text, long enough that the thresholds, not its length, decide.
    fn prose() -> String {
        (1..=120)
            .map(|n| format!("Line {n} of the letter, with words of its own.\n"))
            .collect()
    }

    #[test]
    fn what_a_page_really_repeats_is_never_stopped() {
        let prose = prose();
        assert!(prose.len() > MIN_BYTES);
        assert_eq!(looping(&prose), None);
        // A register's column of dittos, row after row, a whole page of them.
        let register: String = (1..=120)
            .map(|n| format!("{n}. Jean Baptiste Koné   do   do   do   1 franc\n"))
            .collect();
        assert_eq!(looping(&register), None);
        let dittos = format!("{prose}{}", "do\n".repeat(150));
        assert_eq!(looping(&dittos), None, "a column of ditto marks alone");
        let idem = format!("{prose}{}", "idem\n".repeat(150));
        assert_eq!(looping(&idem), None);
        // A ruled table's empty rows, as Markdown, eighty of them, wide.
        let table = format!(
            "{prose}| Name | Village | Paid |\n|---|---|---|\n{}",
            format!("|{}\n", "          |".repeat(6)).repeat(80)
        );
        assert_eq!(looping(&table), None);
        // Dotted leaders down a table of contents, and long ones across a whole line.
        let contents: String = (1..=60)
            .map(|n| format!("Chapter {n} {} {}\n", ".".repeat(60), n * 7))
            .collect();
        assert_eq!(looping(&format!("{prose}{contents}")), None);
        assert_eq!(looping(&format!("{prose}{}", ".".repeat(500))), None);
        // Lines of dashes or underscores ruling a blank form.
        let form = format!("{prose}{}", format!("{}\n", "_".repeat(90)).repeat(40));
        assert_eq!(looping(&form), None);
        let rules = format!("{prose}{}", format!("{}\n", "-".repeat(70)).repeat(60));
        assert_eq!(looping(&rules), None);
        // A song's refrain, sung between its verses and many times at its end.
        let refrain = "Allah ya Allah, Allah ya Allah\n";
        let song = format!(
            "{prose}{}{}",
            (1..=10)
                .map(|n| format!("Verse {n}: a line of its own\n{refrain}"))
                .collect::<String>(),
            refrain.repeat(30)
        );
        assert_eq!(looping(&song), None);
        // An answer shorter than the bytes, whatever it holds.
        assert_eq!(looping(&"ab".repeat(MIN_BYTES / 2 - 1)), None);
    }

    #[test]
    fn a_loop_in_the_middle_is_not_the_end_of_the_answer() {
        let text = format!(
            "{}{}\nThe end of the letter.",
            OPENING,
            "ha".repeat(MIN_BYTES)
        );
        assert_eq!(looping(&text), None);
    }
}
