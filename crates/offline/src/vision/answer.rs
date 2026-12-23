//! Reading the OCR models' answers: LightOnOCR's grounded blocks and Soma-1X Lite's XML layout
//! blocks placed on the page, and runaway repetition at the token limit trimmed.

use kalamu_core::{TextRegion, plain_words};

/// Block kinds that hold no text from the page: LightOnOCR describes pictures and turns charts
/// into tables of their values, which are its reading of the page, not words on it.
const NOT_TEXT: [&str; 4] = ["image", "header_image", "footer_image", "chart"];

/// Soma-1X Lite block labels whose content is model-authored interpretation rather than verbatim
/// text on the page: charts carry a constructed table of values, diagrams a Mermaid graph, and
/// signatures are self-closing marks with no text.
const SOMA_SKIP: [&str; 3] = ["chart", "diagram", "signature"];

/// Soma-1X Lite block labels that begin with a `<desc>...</desc>` visual description followed by
/// any printed words visible inside the stamp, seal, map or image.
const SOMA_DESCRIBED: [&str; 3] = ["image", "map", "stamp"];

/// A placeholder at the start of a line, `![kind](x0,y0,x1,y1)`, as its kind, its box in
/// thousandths of the page, and what follows it on the same line: through llama.cpp the block's
/// first line of text comes right after it (`![title](110,51,880,133) # BULLETIN…`), where the
/// model's own examples break the line.
fn placeholder(line: &str) -> Option<(&str, [f32; 4], &str)> {
    let rest = line.trim_start().strip_prefix("![")?;
    let (kind, rest) = rest.split_once("](")?;
    let (numbers, after) = rest.split_once(')')?;
    if kind.is_empty()
        || !kind
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '_' || c == '+')
    {
        return None;
    }
    let mut values = numbers.split(',').map(|n| n.trim().parse::<f32>().ok());
    let mut corners = [0.0; 4];
    for corner in &mut corners {
        *corner = values.next()??;
    }
    values
        .next()
        .is_none()
        .then_some((kind, corners, after.trim()))
}

/// LightOnOCR's grounded answer as the page's Markdown and its blocks of text on the page.
/// Without a single placeholder the whole answer is the page's text, placed nowhere.
pub(super) fn grounded(answer: &str) -> (String, Vec<TextRegion>) {
    let mut blocks: Vec<(String, [f32; 4], Vec<&str>)> = Vec::new();
    let mut before: Vec<&str> = Vec::new();
    for line in answer.lines() {
        if let Some((kind, corners, first)) = placeholder(line) {
            let lines = if first.is_empty() {
                Vec::new()
            } else {
                vec![first]
            };
            blocks.push((kind.trim_end_matches('+').to_owned(), corners, lines));
        } else if let Some(block) = blocks.last_mut() {
            block.2.push(line);
        } else {
            before.push(line);
        }
    }
    if blocks.is_empty() {
        return (answer.trim().to_owned(), Vec::new());
    }
    let mut texts: Vec<String> = Vec::new();
    let lead = before.join("\n").trim().to_owned();
    if !lead.is_empty() {
        texts.push(lead);
    }
    let mut regions = Vec::new();
    for (kind, [x0, y0, x1, y1], lines) in blocks {
        if NOT_TEXT.contains(&kind.as_str()) {
            continue;
        }
        let text = lines.join("\n").trim().to_owned();
        if text.is_empty() {
            continue;
        }
        let words = plain_words(&text);
        let (x0, y0) = ((x0 / 1000.0).clamp(0.0, 1.0), (y0 / 1000.0).clamp(0.0, 1.0));
        let (x1, y1) = ((x1 / 1000.0).clamp(0.0, 1.0), (y1 / 1000.0).clamp(0.0, 1.0));
        if !words.is_empty() && x1 > x0 && y1 > y0 {
            regions.push(TextRegion::block(x0, y0, x1 - x0, y1 - y0, words));
        }
        texts.push(text);
    }
    (texts.join("\n\n"), regions)
}

/// Strip a leading `<think>...</think>` wrapper if an engine ever emits one before the blocks.
fn strip_leading_think(text: &str) -> &str {
    let trimmed = text.trim_start();
    if let Some(after_open) = trimmed.strip_prefix("<think>")
        && let Some((_, rest)) = after_open.split_once("</think>")
    {
        return rest;
    }
    trimmed
}

/// A page's text as the model wrote it, without an empty `<think>` before it.
pub(super) fn plain(answer: &str) -> String {
    strip_leading_think(answer).trim().to_owned()
}

/// The German handwriting model's page: a line for each line written, with its author's marks for
/// what is struck out or added left as they are. Its own sign for a line break is one, or a space
/// inside a table's cell, whose cells are parted by tabs.
pub(super) fn lines(answer: &str) -> String {
    let line = |line: &str| {
        let broken = if line.contains('\t') { " " } else { "\n" };
        line.replace('\u{21b5}', broken)
    };
    let text: Vec<String> = plain(answer).lines().map(line).collect();
    text.join("\n")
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

/// Four space-separated numbers on Soma's 0–1000 grid (`box="x0 y0 x1 y1"`).
fn parse_box(raw: &str) -> Option<[f32; 4]> {
    let mut values = raw.split_whitespace().map(|n| n.parse::<f32>().ok());
    let mut corners = [0.0; 4];
    for corner in &mut corners {
        *corner = values.next()??;
    }
    values.next().is_none().then_some(corners)
}

/// Remove `<desc>...</desc>` descriptions from Soma figure/stamp/map blocks, keeping any printed
/// words written after `</desc>`. An unclosed `<desc>` (from truncation) drops to the end.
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

/// Soma-1X Lite's `<block label="..." box="x0 y0 x1 y1">…</block>` output as the page's text and
/// its blocks placed on the page. Returns empty text for `[EMPTY PAGE]`, and falls back to the
/// plain trimmed answer if no `<block` tags were emitted.
pub(super) fn blocks(answer: &str) -> (String, Vec<TextRegion>) {
    let stripped = strip_leading_think(answer).trim();
    if stripped.is_empty() || stripped == "[EMPTY PAGE]" {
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
        if SOMA_SKIP.contains(&label) {
            continue;
        }
        let cleaned = if SOMA_DESCRIBED.contains(&label) {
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
pub(super) fn without_runaway(text: &str) -> String {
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

    /// The marks of the German handwriting model stay as it writes them; its own sign for a line
    /// break becomes one, but not inside a table's row.
    #[test]
    fn a_handwritten_page_keeps_its_lines_and_marks() {
        assert_eq!(
            lines(
                "Insalubrität der Luft\n\nfache ⟦Körper⟧ ⟨Substanzen⟩\nZürich↵Bern\nBrot↵weiß\t3 Fr.\n"
            ),
            "Insalubrität der Luft\n\nfache ⟦Körper⟧ ⟨Substanzen⟩\nZürich\nBern\nBrot weiß\t3 Fr."
        );
        assert_eq!(plain("<think>\n\n</think>\n\nبِسْمِ\n"), "بِسْمِ");
    }

    #[test]
    fn grounded_blocks_are_placed_and_pictures_left_out() {
        let answer = "![title](80,70,920,140)\n# Le Réveil du Dahomey\n\n\
![text](80,175,920,225)\nLa **réunion** s'est tenue à Porto-Novo.\n\n\
![image](80,285,460,545)\nUn homme devant une mosquée.\n\n\
![text+](80,560,920,600)\nElle reprendra demain.\n";
        let (text, regions) = grounded(answer);
        assert_eq!(
            text,
            "# Le Réveil du Dahomey\n\nLa **réunion** s'est tenue à Porto-Novo.\n\nElle reprendra demain."
        );
        assert_eq!(regions.len(), 3);
        assert_eq!(regions[0].text, "Le Réveil du Dahomey");
        assert_eq!(regions[1].text, "La réunion s'est tenue à Porto-Novo.");
        let r = &regions[1];
        assert!((r.x - 0.08).abs() < 1e-6 && (r.y - 0.175).abs() < 1e-6);
        assert!((r.width - 0.84).abs() < 1e-6 && (r.height - 0.05).abs() < 1e-6);
        assert!(!text.contains("mosquée"));
    }

    #[test]
    fn an_answer_without_placeholders_is_text_placed_nowhere() {
        let (text, regions) = grounded("  Une page sans blocs.\n");
        assert_eq!(text, "Une page sans blocs.");
        assert!(regions.is_empty());
        // Square brackets in the text are not placeholders.
        assert_eq!(placeholder("![voir](page 3)"), None);
        assert_eq!(placeholder("![text](1,2,3)"), None);
        assert_eq!(
            placeholder("![aside_text](10, 20, 30, 40)"),
            Some(("aside_text", [10.0, 20.0, 30.0, 40.0], ""))
        );
    }

    /// LightOnOCR's answer through llama.cpp, from the workflow's run on the sample page: each
    /// block's text starts on its placeholder's line.
    #[test]
    fn a_block_whose_text_starts_on_its_placeholder_line_is_placed() {
        let answer = "\n![title](110,51,880,133) # BULLETIN DE L'AFRIQUE OCCIDENTALE FRANÇAISE\n\n\
![text](841,155,922,171) DAKAR 3 MAI 1957 PAGE 1\n\n\
![text](82,268,499,392) Le Gouverneur général a reçu ce matin les délégués.\n\
Ils ont remis un mémoire.\n";
        let (text, regions) = grounded(answer);
        assert_eq!(
            text,
            "# BULLETIN DE L'AFRIQUE OCCIDENTALE FRANÇAISE\n\nDAKAR 3 MAI 1957 PAGE 1\n\n\
Le Gouverneur général a reçu ce matin les délégués.\nIls ont remis un mémoire."
        );
        assert_eq!(regions.len(), 3);
        assert_eq!(
            regions[0].text,
            "BULLETIN DE L'AFRIQUE OCCIDENTALE FRANÇAISE"
        );
        assert!((regions[1].x - 0.841).abs() < 1e-6 && (regions[1].y - 0.155).abs() < 1e-6);
        assert!(!text.contains("]("));
    }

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
    fn soma_blocks_place_text_strip_desc_and_skip_charts_diagrams_and_signatures() {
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
    fn soma_handles_empty_page_truncation_and_plain_fallback() {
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
