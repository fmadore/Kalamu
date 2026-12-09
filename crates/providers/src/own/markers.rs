//! A model's marker for where a picture goes in its prompt, echoed back as text: Gemma's
//! `<start_of_image>` began each transcription in the first run by hand (#410), before the
//! page's own first line. Removed only where it stands at the very start or the very end of an
//! answer, as often as it is repeated there; never inside the text, where a page may print
//! such a string. Known by its form alone, never by the model's name.

/// Picture markers, as models' templates write them, between `<` and `>` (with or without
/// `|` on each side, or a `/` before the name) or as Pixtral's `[IMG…]`.
const NAMES: [&str; 11] = [
    "image",
    "img",
    "start_of_image",
    "end_of_image",
    "begin_of_image",
    "image_start",
    "image_end",
    "image_pad",
    "vision_start",
    "vision_end",
    "vision_pad",
];
const BRACKETED: [&str; 3] = ["[IMG]", "[IMG_BREAK]", "[IMG_END]"];

/// The answer without picture markers at its start or end; the line break that followed a
/// marker at the start goes with it.
pub(super) fn without_picture_markers(text: &str) -> &str {
    let mut text = text;
    loop {
        let trimmed = text.trim_start();
        let Some(rest) = marker_at_start(trimmed) else {
            break;
        };
        let rest = rest.trim_start_matches([' ', '\t']);
        text = rest
            .strip_prefix("\r\n")
            .or_else(|| rest.strip_prefix('\n'))
            .unwrap_or(rest);
    }
    loop {
        let trimmed = text.trim_end();
        let Some(rest) = marker_at_end(trimmed) else {
            break;
        };
        text = rest.trim_end();
    }
    text
}

/// What follows a marker that `text` begins with.
fn marker_at_start(text: &str) -> Option<&str> {
    if let Some(rest) = BRACKETED.iter().find_map(|m| text.strip_prefix(m)) {
        return Some(rest);
    }
    let end = text.find('>')?;
    is_marker(&text[..=end]).then(|| &text[end + 1..])
}

/// What precedes a marker that `text` ends with.
fn marker_at_end(text: &str) -> Option<&str> {
    if let Some(rest) = BRACKETED.iter().find_map(|m| text.strip_suffix(m)) {
        return Some(rest);
    }
    let rest = text.strip_suffix('>')?;
    let start = rest.rfind('<')?;
    is_marker(&text[start..]).then(|| &text[..start])
}

/// Whether `tag` is a whole marker: `<name>`, `<|name|>` or `</name>`, of a known name.
fn is_marker(tag: &str) -> bool {
    let Some(inner) = tag.strip_prefix('<').and_then(|t| t.strip_suffix('>')) else {
        return false;
    };
    let name = match inner.strip_prefix('|') {
        Some(piped) => match piped.strip_suffix('|') {
            Some(name) => name,
            None => return false,
        },
        None => inner.strip_prefix('/').unwrap_or(inner),
    };
    NAMES.contains(&name.to_ascii_lowercase().as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "Bamako, le 3 mai 1957\n\nMonsieur le Gouverneur,";

    #[test]
    fn a_marker_at_the_start_goes_with_its_line_break() {
        assert_eq!(
            without_picture_markers(&format!("<start_of_image>\n{PAGE}")),
            PAGE
        );
        assert_eq!(
            without_picture_markers(&format!("<start_of_image>{PAGE}")),
            PAGE
        );
        assert_eq!(
            without_picture_markers(&format!(" <start_of_image> \r\n{PAGE}")),
            PAGE
        );
        // Repeated, and of other models: each goes.
        assert_eq!(
            without_picture_markers(&format!("<start_of_image><end_of_image>\n{PAGE}")),
            PAGE
        );
        for marker in [
            "<image>",
            "<|image|>",
            "<IMG>",
            "</image>",
            "<|vision_start|>",
            "[IMG]",
        ] {
            assert_eq!(
                without_picture_markers(&format!("{marker}\n{PAGE}")),
                PAGE,
                "{marker}"
            );
        }
        // Only one line break goes: a blank line the page holds after it stays.
        assert_eq!(
            without_picture_markers(&format!("<image>\n\n{PAGE}")),
            format!("\n{PAGE}")
        );
    }

    #[test]
    fn a_marker_at_the_end_goes() {
        assert_eq!(
            without_picture_markers(&format!("{PAGE}\n<end_of_image>\n")),
            PAGE
        );
        assert_eq!(without_picture_markers(&format!("{PAGE}<|image|>")), PAGE);
        assert_eq!(
            without_picture_markers(&format!("<start_of_image>{PAGE}<end_of_image>")),
            PAGE
        );
    }

    #[test]
    fn a_marker_inside_the_text_is_the_page_s_own_and_stays() {
        let inside = "Le fichier <image> manque.\nVoir <start_of_image> plus bas.";
        assert_eq!(without_picture_markers(inside), inside);
        // Other tags at the edges are not markers.
        for text in [
            "<i>Bamako</i>",
            "<imagery> of the town",
            "<image src=\"a.png\">",
            "The end <|im_end|>",
            "<|image>Bamako",
            "[IMAGE] Bamako",
        ] {
            assert_eq!(without_picture_markers(text), text, "{text}");
        }
    }

    #[test]
    fn an_answer_of_markers_alone_is_empty() {
        assert_eq!(without_picture_markers("<start_of_image>"), "");
        assert_eq!(
            without_picture_markers(" <start_of_image>\n<end_of_image> "),
            ""
        );
        assert_eq!(without_picture_markers(""), "");
    }
}
