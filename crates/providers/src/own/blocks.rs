//! A page asked for in blocks, each with its place ([`kalamu_core::page_blocks`]), out of a
//! server's answer: where in it the reading stands, then the reading as the page's text and its
//! blocks on the page, as the offline engine reads the same model's.

use kalamu_core::ProcessOutput;
use kalamu_core::page_blocks::{blocks, is_reading, without_runaway};

/// The page's reading in an answer, as written: the first of its texts that holds one, given its
/// content, then what the server took for the model's thinking. A server that starts every
/// answer as thinking (vLLM and llama.cpp, unless told otherwise) puts all such a model writes
/// there and leaves the content empty; the page is read the same either way (#84). `None` where
/// none holds a reading, and the answer is then read as any other.
pub(super) fn reading<'a>(texts: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    texts.into_iter().find(|t| is_reading(t))
}

/// The output with its answer read: the page's text, and where each block stands. An answer
/// written in no block is the page's text, placed nowhere.
pub(super) fn placed(mut output: ProcessOutput) -> ProcessOutput {
    let answer = if output.truncated {
        without_runaway(&output.text)
    } else {
        std::mem::take(&mut output.text)
    };
    (output.text, output.regions) = blocks(&answer);
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "<block label=\"text\" box=\"100 200 500 300\">Bamako, le 3 mai</block>";

    #[test]
    fn the_reading_is_found_in_the_answer_or_in_what_was_taken_for_thinking() {
        assert_eq!(reading([PAGE, ""]), Some(PAGE));
        assert_eq!(reading(["", PAGE]), Some(PAGE));
        assert_eq!(reading(["\n", "[EMPTY PAGE]"]), Some("[EMPTY PAGE]"));
        // The answer comes before the thinking, which may have quoted a block.
        assert_eq!(reading(["[EMPTY PAGE]", PAGE]), Some("[EMPTY PAGE]"));
        assert_eq!(reading(["Bamako, le 3 mai", "The page is a letter."]), None);
        assert_eq!(reading(["", ""]), None);
    }

    #[test]
    fn an_answer_is_read_as_its_text_and_its_blocks() {
        let output = |text: &str, truncated| ProcessOutput {
            text: text.into(),
            truncated,
            ..ProcessOutput::default()
        };
        let read = placed(output(PAGE, false));
        assert_eq!(read.text, "Bamako, le 3 mai");
        assert_eq!(read.regions.len(), 1);
        assert!((read.regions[0].y - 0.2).abs() < 1e-6);
        let empty = placed(output("[EMPTY PAGE]", false));
        assert!(empty.text.is_empty() && empty.regions.is_empty());
        let plain = placed(output("Bamako, le 3 mai", false));
        assert_eq!(plain.text, "Bamako, le 3 mai");
        assert!(plain.regions.is_empty());
        // Cut off in a line written over and over: kept once, in the block it began in.
        let looped = format!("{}\n{}", PAGE.replace("</block>", ""), "Idem.\n".repeat(9));
        let read = placed(output(&looped, true));
        assert_eq!(read.text, "Bamako, le 3 mai\nIdem.");
        assert_eq!(read.regions.len(), 1);
    }
}
