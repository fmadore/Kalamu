//! The trial's page: whether a model reads a page in blocks and says where each one stands, asked
//! with the prompt such a model was trained with ([`kalamu_core::page_blocks`]). Only a model
//! that filled no form is shown it.
//!
//! What counts is where its blocks fall, never that it wrote them: any model copies the form the
//! prompt describes, with places it made up. On 25 December 2026, Soma-1X Lite's blocks covered
//! 0.83 to 0.97 of the heading's and paragraphs' places (their share in common), those of the
//! model it was trained from 0.41 at the best, and mostly nothing.

use kalamu_core::page_blocks::{INSTRUCTION, SYSTEM_PROMPT, TEMPERATURE};
use kalamu_core::{
    PieceRef, PreparedInput, ProcessOutput, ProviderError, SetupOptions, Task, TextRegion,
};

use super::trial::{ANSWER_TOKENS, Asked, Trial};

/// A page of a letter's file, 640 × 905: a heading, a paragraph on the left, another lower on the
/// right, and the page's number. Nothing on it stands where a page usually begins, so a place
/// made up is a wrong one.
const PAGE: &[u8] = include_bytes!("trial-page.png");

/// The least of a block's place its answer must share, as the part the two have in common of all
/// they cover: half, far from what either model above wrote.
const SHARED: f32 = 0.5;

/// A block of the page: its words, and where it stands, in thousandths of the page.
struct Block {
    words: &'static str,
    /// `None` for one too small to judge a place by.
    place: Option<[f32; 4]>,
}

const BLOCKS: [Block; 4] = [
    Block {
        words: "KALAMU 4729",
        place: Some([300.0, 101.0, 773.0, 131.0]),
    },
    Block {
        words: "The letter was written in Bamako on 3 May 1957. It reached Dakar a week later and \
                was read aloud there.",
        place: Some([80.0, 300.0, 477.0, 409.0]),
    },
    Block {
        words: "The reply left Dakar on 14 June. Nobody kept a copy of it, and the file of the \
                case ends with this page.",
        place: Some([537.0, 498.0, 945.0, 612.0]),
    },
    Block {
        words: "Page 12",
        place: None,
    },
];

impl Trial<'_> {
    /// The page, asked as every page of such a model is: its prompt, and the temperature its
    /// authors read at.
    pub(super) async fn reads_blocks(&self) -> Result<ProcessOutput, ProviderError> {
        let options = SetupOptions {
            page_blocks: true,
            temperature: Some(TEMPERATURE),
            ..SetupOptions::default()
        };
        self.ask(Asked {
            task: Task::TextExtraction,
            prompt: SYSTEM_PROMPT,
            user_prompt: INSTRUCTION,
            input: PreparedInput {
                piece: PieceRef::page(1),
                mime: "image/png".into(),
                bytes: PAGE.to_vec().into(),
                file_name: "trial-page.png".into(),
            },
            analysis: None,
            options,
            // Its blocks are a few lines: a model that goes on is not reading the page.
            tokens: ANSWER_TOKENS,
        })
        .await
    }
}

/// Whether the blocks read hold the page's words where they stand: the heading and both
/// paragraphs, each found and covering its place.
pub(super) fn blocks_placed(regions: &[TextRegion]) -> bool {
    BLOCKS.iter().enumerate().all(|(i, block)| {
        let Some(place) = block.place else {
            return true;
        };
        let its: Vec<&TextRegion> = regions
            .iter()
            .filter(|r| belongs_to(&r.text) == Some(i))
            .collect();
        let read: Vec<String> = its.iter().flat_map(|r| words_of(&r.text)).collect();
        let words = words_of(block.words);
        // Half its words at least: a box in the right place around other words read nothing.
        common(&words, &read) * 2 >= words.len()
            && place_of(&its).is_some_and(|p| shared(p, place) >= SHARED)
    })
}

/// The block a region's words are from, most of them; `None` for a region of other words, or
/// that runs over several blocks.
fn belongs_to(text: &str) -> Option<usize> {
    let read = words_of(text);
    let found = BLOCKS.map(|block| common(&read, &words_of(block.words)));
    let most = *found.iter().max()?;
    let mut its = (0..found.len()).filter(|i| found[*i] == most);
    let block = its.next()?;
    (most * 2 >= read.len() && !read.is_empty() && its.next().is_none()).then_some(block)
}

/// A text's words, without their marks and capitals.
fn words_of(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// How many of `these` words are among `those`, each counted as often as it is there.
fn common(these: &[String], those: &[String]) -> usize {
    let mut left: Vec<&String> = those.iter().collect();
    these
        .iter()
        .filter(|w| match left.iter().position(|l| l == w) {
            Some(at) => {
                left.swap_remove(at);
                true
            }
            None => false,
        })
        .count()
}

/// The place all these regions cover together, in thousandths of the page.
fn place_of(regions: &[&TextRegion]) -> Option<[f32; 4]> {
    regions
        .iter()
        .map(|r| [r.x, r.y, r.x + r.width, r.y + r.height].map(|v| v * 1000.0))
        .reduce(|a, b| {
            [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].max(b[2]),
                a[3].max(b[3]),
            ]
        })
}

/// What two places have in common, as a part of all they cover together.
fn shared(a: [f32; 4], b: [f32; 4]) -> f32 {
    let area = |p: [f32; 4]| (p[2] - p[0]).max(0.0) * (p[3] - p[1]).max(0.0);
    let both = area([
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ]);
    let all = area(a) + area(b) - both;
    if all > 0.0 { both / all } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use kalamu_core::page_blocks::blocks;

    use super::*;

    /// What Soma-1X Lite answered (Q8_0, llama.cpp's server, 25 December 2026).
    const SOMA: &str = include_str!("trial-page-soma.txt");
    /// What Qwen3.5-2B answered, the model Soma was trained from, asked the same.
    const PARENT: &str = include_str!("trial-page-parent.txt");

    fn placed(answer: &str) -> bool {
        blocks_placed(&blocks(answer).1)
    }

    #[test]
    fn a_model_trained_to_place_its_blocks_is_told_from_one_that_makes_places_up() {
        assert!(placed(SOMA));
        assert!(!placed(PARENT));
        // The right words in blocks without a place, and no block at all.
        assert!(!placed(
            "KALAMU 4729\n\nThe letter was written in Bamako on 3 May 1957."
        ));
        assert!(!placed(""));
    }

    /// A model that writes each line as a block of its own places the paragraph all the same;
    /// one that runs both paragraphs into a block, or loses one, does not.
    #[test]
    fn a_paragraph_is_placed_by_all_the_blocks_that_hold_its_words() {
        let heading = "<block label=\"heading\" box=\"300 101 773 131\">KALAMU 4729</block>";
        let right = "<block label=\"text\" box=\"537 498 945 612\">The reply left Dakar on 14 June. \
                     Nobody kept a copy of it, and the file of the case ends with this page.</block>";
        let lines = "<block label=\"text\" box=\"80 300 477 330\">The letter was written in Bamako</block>\
                     <block label=\"text\" box=\"80 335 470 365\">on 3 May 1957. It reached Dakar a week</block>\
                     <block label=\"text\" box=\"80 375 300 409\">later and was read aloud there.</block>";
        assert!(placed(&format!("{heading}{lines}{right}")));
        assert!(!placed(&format!("{heading}{right}")), "a paragraph lost");
        let run_on = "<block label=\"text\" box=\"80 300 945 612\">The letter was written in Bamako on \
                      3 May 1957. It reached Dakar a week later and was read aloud there. The reply \
                      left Dakar on 14 June. Nobody kept a copy of it, and the file of the case ends \
                      with this page.</block>";
        assert!(!placed(&format!("{heading}{run_on}")), "two run together");
        // The right place around other words.
        let other = right
            .replace("The reply left Dakar on 14 June.", "")
            .replace(
                "Nobody kept a copy of it, and the file of the case ends with this page.",
                "An unreadable paragraph in the right place.",
            );
        assert!(!placed(&format!("{heading}{lines}{other}")), "other words");
    }
}
