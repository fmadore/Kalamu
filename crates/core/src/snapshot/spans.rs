//! Characters `start..end` of a text. Every place in a snapshot is counted in characters
//! ([`super::Anchor`]) and its text is kept in UTF-8, whose characters are not all as long, so a
//! place has to be counted to.

use super::Turn;

/// One character in so many whose place [`Spans`] keeps.
const EVERY: usize = 256;

/// A text many of whose spans are read. The place of one character in so many is kept, and each
/// span is counted from the nearest: counted from the text's start, the turns of a book took
/// seconds, the work growing as the square of its length.
pub struct Spans<'a> {
    text: &'a str,
    /// Where characters 0, 256, 512… start, in bytes, the text's end counted as a character's.
    starts: Vec<usize>,
}

impl<'a> Spans<'a> {
    pub fn of(text: &'a str) -> Self {
        let starts = text.char_indices().map(|(at, _)| at).chain([text.len()]);
        Self {
            text,
            starts: starts.step_by(EVERY).collect(),
        }
    }

    /// Characters `start..end`, or `None` past the text's end, as [`slice`] gives them.
    pub fn slice(&self, start: u32, end: u32) -> Option<&'a str> {
        self.text.get(self.byte(start)?..self.byte(end)?)
    }

    /// A turn's words, or `None` when the turn is not in the text.
    pub fn turn(&self, turn: &Turn) -> Option<&'a str> {
        self.slice(turn.start, turn.end)
    }

    fn byte(&self, character: u32) -> Option<usize> {
        let character = character as usize;
        let near = *self.starts.get(character / EVERY)?;
        let rest = after(self.text.get(near..)?, character % EVERY)?;
        Some(self.text.len() - rest.len())
    }
}

/// Characters `start..end` of `text`, or `None` past its end; a text many of whose spans are read
/// is read with [`Spans`].
pub fn slice(text: &str, start: u32, end: u32) -> Option<&str> {
    let from = after(text, start as usize)?;
    let rest = after(from, end.checked_sub(start)? as usize)?;
    from.get(..from.len() - rest.len())
}

/// What follows the first `n` characters of `text`; `None` when it has fewer.
fn after(text: &str, n: usize) -> Option<&str> {
    let mut chars = text.chars();
    if let Some(last) = n.checked_sub(1) {
        chars.nth(last)?;
    }
    Some(chars.as_str())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_span_is_the_same_counted_from_the_start_or_from_the_nearest_place_kept() {
        // Characters of one to four bytes, over several of the places kept, and a text that ends
        // where one is.
        for length in [0, 1, 255, 256, 257, 512, 900] {
            let text: String = "aé€𝔸 ".chars().cycle().take(length).collect();
            let characters: Vec<char> = text.chars().collect();
            let spans = Spans::of(&text);
            for start in 0..=length + 2 {
                for end in [start, start + 1, start + 3, start + 300, length] {
                    let expected = (start <= end && end <= length)
                        .then(|| characters[start..end].iter().collect::<String>());
                    let (start, end) = (start as u32, end as u32);
                    assert_eq!(
                        spans.slice(start, end),
                        expected.as_deref(),
                        "{start}..{end}"
                    );
                    assert_eq!(
                        slice(&text, start, end),
                        expected.as_deref(),
                        "{start}..{end}"
                    );
                }
            }
        }
    }
}
