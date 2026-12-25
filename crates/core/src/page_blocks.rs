//! A page read in blocks, each with its place: what a model trained to answer so is asked, word
//! for word as it was trained, and its answer read as the page's text and its blocks on the page.
//!
//! The offline engine asks it of the model it runs itself (Soma-1X Lite); a server of the
//! researcher's own is asked it for a model whose trial showed it answers so, whatever the server
//! calls it. The places come only with these exact words: the same model asked in a sentence of
//! our own writes the text without them.

use crate::{TextRegion, plain_words};

/// The system prompt such a model was trained with, verbatim from `AminiTech/Soma-1X-lite-GGUF`.
pub const SYSTEM_PROMPT: &str = include_str!("page_blocks/system_prompt.txt");
/// The instruction it was trained with, sent with the page.
pub const INSTRUCTION: &str = "Parse the page into layout blocks with their text.";
/// The temperature its pages are read at, its authors' own. At a server's higher default the same
/// page comes back different from one reading to the next, and can lose a column (#84).
pub const TEMPERATURE: f32 = 0.0;

/// Block labels whose content is the model's interpretation rather than words on the page:
/// charts carry a constructed table of values, diagrams a Mermaid graph, and signatures are
/// self-closing marks with no text.
const NOT_TEXT: [&str; 3] = ["chart", "diagram", "signature"];

/// Block labels that begin with a `<desc>...</desc>` description of what is seen, followed by any
/// printed words inside the image, map or stamp.
const DESCRIBED: [&str; 3] = ["image", "map", "stamp"];

/// What such a model writes for a page that holds no text.
const EMPTY_PAGE: &str = "[EMPTY PAGE]";

/// Whether an answer is a page read so: written in blocks, or the words for an empty page.
pub fn is_reading(answer: &str) -> bool {
    answer.contains("<block label=") || after_thinking(answer).trim() == EMPTY_PAGE
}

/// An answer without the `<think>...</think>` an engine may write before it.
pub fn after_thinking(text: &str) -> &str {
    let trimmed = text.trim_start();
    if let Some(after_open) = trimmed.strip_prefix("<think>")
        && let Some((_, rest)) = after_open.split_once("</think>")
    {
        return rest;
    }
    trimmed
}

/// Parse an XML-style attribute `name="value"` from the inside of a `<block ...>` opening tag.
fn xml_attr<'a>(attrs: &'a str, name: &str) -> Option<&'a str> {
    let mut rest = attrs;
    let needle = format!("{name}=\"");
    while let Some(pos) = rest.find(&needle) {
        let boundary_ok = pos == 0 || rest.as_bytes()[pos - 1].is_ascii_whitespace();
        let after = &rest[pos + needle.len()..];
        if boundary_ok {
            let end = after.find('"')?;
            return Some(&after[..end]);
        }
        rest = after;
    }
    None
}

/// Four numbers on the page's 0–1000 grid (`box="x0 y0 x1 y1"`).
fn parse_box(raw: &str) -> Option<[f32; 4]> {
    let mut values = raw.split_whitespace().map(|n| n.parse::<f32>().ok());
    let mut corners = [0.0; 4];
    for corner in &mut corners {
        *corner = values.next()??;
    }
    values.next().is_none().then_some(corners)
}

/// Remove `<desc>...</desc>` descriptions, keeping any printed words written after `</desc>`.
/// An unclosed `<desc>` (from truncation) drops to the end.
fn without_desc(content: &str) -> String {
    let mut rest = content;
    let mut kept = String::new();
    while let Some(start) = rest.find("<desc>") {
        kept.push_str(&rest[..start]);
        let after_open = &rest[start + "<desc>".len()..];
        if let Some(end) = after_open.find("</desc>") {
            rest = &after_open[end + "</desc>".len()..];
        } else {
            rest = "";
            break;
        }
    }
    kept.push_str(rest);
    kept
}

/// `<block label="..." box="x0 y0 x1 y1">…</block>` answers as the page's text and its blocks
/// placed on the page. Returns empty text for `[EMPTY PAGE]`, and falls back to the
/// plain trimmed answer if no `<block` tags were emitted.
pub fn blocks(answer: &str) -> (String, Vec<TextRegion>) {
    let stripped = after_thinking(answer).trim();
    if stripped.is_empty() || stripped == EMPTY_PAGE {
        return (String::new(), Vec::new());
    }
    let mut rest = stripped;
    let mut parsed: Vec<(&str, Option<[f32; 4]>, &str)> = Vec::new();
    while let Some(open) = rest.find("<block") {
        let after_kw = &rest[open + "<block".len()..];
        // Require whitespace, `/` or `>` right after `<block` so `<blockquote` is ignored.
        if !after_kw
            .as_bytes()
            .first()
            .is_some_and(|b| b.is_ascii_whitespace() || *b == b'/' || *b == b'>')
        {
            rest = after_kw;
            continue;
        }
        let Some(tag_end) = after_kw.find('>') else {
            break;
        };
        let raw_attrs = &after_kw[..tag_end];
        let self_closing = raw_attrs.trim_end().ends_with('/');
        let attrs = raw_attrs.trim_end().trim_end_matches('/');
        let label = xml_attr(attrs, "label").unwrap_or("");
        let corners = xml_attr(attrs, "box").and_then(parse_box);
        let after_tag = &after_kw[tag_end + 1..];
        if self_closing {
            parsed.push((label, corners, ""));
            rest = after_tag;
            continue;
        }
        if let Some(close) = after_tag.find("</block>") {
            let body = &after_tag[..close];
            parsed.push((label, corners, body));
            rest = &after_tag[close + "</block>".len()..];
        } else {
            // Truncated output cut off inside the final block: keep what was read before EOF.
            parsed.push((label, corners, after_tag));
            break;
        }
    }
    if parsed.is_empty() {
        return (stripped.to_owned(), Vec::new());
    }
    let mut texts: Vec<String> = Vec::new();
    let mut regions: Vec<TextRegion> = Vec::new();
    for (label, corners, body) in parsed {
        if NOT_TEXT.contains(&label) {
            continue;
        }
        let cleaned = if DESCRIBED.contains(&label) {
            without_desc(body)
        } else {
            body.to_owned()
        };
        let text = cleaned.trim().to_owned();
        if text.is_empty() {
            continue;
        }
        if let Some([x0, y0, x1, y1]) = corners {
            let words = plain_words(&text);
            let (x0, y0) = ((x0 / 1000.0).clamp(0.0, 1.0), (y0 / 1000.0).clamp(0.0, 1.0));
            let (x1, y1) = ((x1 / 1000.0).clamp(0.0, 1.0), (y1 / 1000.0).clamp(0.0, 1.0));
            if !words.is_empty() && x1 > x0 && y1 > y0 {
                regions.push(TextRegion::block(x0, y0, x1 - x0, y1 - y0, words));
            }
        }
        texts.push(text);
    }
    (texts.join("\n\n"), regions)
}

/// Collapse a short repeated tail inside a single line (such as `. . . . .` dot-leader loops when
/// greedy decoding hits the token limit).
fn trim_inline_loop(line: &str) -> String {
    let trimmed = line.trim_end();
    let chars: Vec<char> = trimmed.chars().collect();
    let n = chars.len();
    for unit_len in 1..=24 {
        if n < unit_len * 8 {
            continue;
        }
        let unit = &chars[n - unit_len..];
        let mut count = 1;
        while n >= unit_len * (count + 1)
            && &chars[n - unit_len * (count + 1)..n - unit_len * count] == unit
        {
            count += 1;
        }
        if count >= 8 {
            let keep_end = n - unit_len * (count - 1);
            return chars[..keep_end].iter().collect();
        }
    }
    line.to_owned()
}

/// An answer that ran to the limit often ends in a line written over and over, or a short token
/// repeated to the end of the last line: keep once.
pub fn without_runaway(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let Some(last) = lines.iter().rposition(|l| !l.trim().is_empty()) else {
        return text.to_owned();
    };
    let repeated = lines[last].trim();
    let mut first = last;
    let mut times = 1;
    for (i, line) in lines[..last].iter().enumerate().rev() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line != repeated {
            break;
        }
        first = i;
        times += 1;
    }
    if times >= 4 {
        return lines[..=first].join("\n");
    }
    let collapsed = trim_inline_loop(lines[last]);
    if collapsed.len() < lines[last].len() {
        let mut out: Vec<String> = lines[..last].iter().map(|s| (*s).to_owned()).collect();
        out.push(collapsed);
        return out.join("\n");
    }
    text.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_written_over_and_over_at_the_limit_is_kept_once() {
        let looped = "Titre\nLigne\nLigne\nLigne\nLigne\nLigne";
        assert_eq!(without_runaway(looped), "Titre\nLigne");
        let fine = "Titre\nLigne\nLigne";
        assert_eq!(without_runaway(fine), fine);
        let dots = format!("Cast:\nChristopher Junior,{}", " .".repeat(40));
        assert_eq!(without_runaway(&dots), "Cast:\nChristopher Junior, .");
    }

    #[test]
    fn blocks_place_text_strip_desc_and_skip_charts_diagrams_and_signatures() {
        let answer = concat!(
            "<block label=\"heading\" box=\"118 57 878 134\">BULLETIN DE L'AOF</block>\n",
            "<block label=\"text\" box=\"77 273 484 395\">Àwọn ọmọ ilé-ìwé ní Ìbàdàn.</block>\n",
            "<block label=\"stamp\" box=\"688 192 787 258\"><desc>Round black ink seal.</desc>\n",
            "MONDE\nDES COSTES</block>\n",
            "<block label=\"image\" box=\"100 400 300 600\"><desc>A photograph of a market.</desc></block>\n",
            "<block label=\"chart\" box=\"100 610 500 800\"><desc>Bar chart.</desc>\n",
            "<table><tr><th>Year</th><td>1957</td></tr></table></block>\n",
            "<block label=\"diagram\" box=\"510 610 900 800\"><desc>Flow.</desc>\n",
            "<pre>graph TD; A-->B;</pre></block>\n",
            "<block label=\"signature\" box=\"700 850 900 920\"/>\n",
            "<block label=\"table\" box=\"80 820 650 950\"><table><tr><th>Col</th></tr><tr><td>Val</td></tr></table></block>\n",
            "<block label=\"equation\" box=\"80 955 650 990\">\\[\nx = 1\n\\]</block>\n",
        );
        let (text, regions) = blocks(answer);
        assert_eq!(
            text,
            "BULLETIN DE L'AOF\n\nÀwọn ọmọ ilé-ìwé ní Ìbàdàn.\n\nMONDE\nDES COSTES\n\n<table><tr><th>Col</th></tr><tr><td>Val</td></tr></table>\n\n\\[\nx = 1\n\\]"
        );
        assert_eq!(regions.len(), 5);
        assert_eq!(regions[0].text, "BULLETIN DE L'AOF");
        assert!((regions[0].x - 0.118).abs() < 1e-6 && (regions[0].y - 0.057).abs() < 1e-6);
        assert_eq!(regions[2].text, "MONDE\nDES COSTES");
        assert!(!text.contains("Round black ink seal"));
        assert!(!text.contains("photograph"));
        assert!(!text.contains("Bar chart"));
        assert!(!text.contains("graph TD"));
    }

    #[test]
    fn an_empty_page_a_cut_answer_and_a_plain_one_are_read() {
        assert!(is_reading(" [EMPTY PAGE]\n") && is_reading("<think>\n\n</think>\n[EMPTY PAGE]"));
        assert!(!is_reading("") && !is_reading("The page is an [EMPTY PAGE]."));
        assert_eq!(blocks("[EMPTY PAGE]"), (String::new(), Vec::new()));
        assert_eq!(
            blocks("<think>\n\n</think>\n\n[EMPTY PAGE]"),
            (String::new(), Vec::new())
        );
        let truncated = "<block label=\"text\" box=\"50 50 500 100\">First line.</block>\n\
<block label=\"text\" box=\"50 110 500 200\">Cut off before closing";
        let (text, regions) = blocks(truncated);
        assert_eq!(text, "First line.\n\nCut off before closing");
        assert_eq!(regions.len(), 2);
        let (plain, no_regions) = blocks("Unwrapped plain answer.");
        assert_eq!(plain, "Unwrapped plain answer.");
        assert!(no_regions.is_empty());
    }
}
