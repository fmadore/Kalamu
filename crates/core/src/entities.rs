//! HTML's entities as the characters they name: in a library's manifest, and in the tables a
//! model writes.

/// `text` cut at its entities, each with the character it names: the usual named ones, and any
/// given by its number. The words between them name none, nor does any other `&`.
pub fn cut(text: &str) -> Vec<(&str, Option<char>)> {
    let mut out = Vec::new();
    let mut from = 0;
    for (at, _) in text.match_indices('&') {
        let tail = &text[at..];
        let Some(end) = tail.find(';').filter(|e| *e <= 10) else {
            continue;
        };
        let Some(named) = named(&tail[1..end]) else {
            continue;
        };
        if at > from {
            out.push((&text[from..at], None));
        }
        out.push((&tail[..=end], Some(named)));
        from = at + end + 1;
    }
    if from < text.len() {
        out.push((&text[from..], None));
    }
    out
}

/// `text` with its entities as the characters they name ([`cut`]).
pub fn decoded(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for (written, named) in cut(text) {
        match named {
            Some(c) => out.push(c),
            None => out.push_str(written),
        }
    }
    out
}

/// The character an entity names, given what stands between its `&` and its `;`.
fn named(entity: &str) -> Option<char> {
    match entity {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some(' '),
        "lrm" => Some('\u{200e}'),
        "rlm" => Some('\u{200f}'),
        _ => entity
            .strip_prefix("#x")
            .or_else(|| entity.strip_prefix("#X"))
            .and_then(|h| u32::from_str_radix(h, 16).ok())
            .or_else(|| entity.strip_prefix('#').and_then(|d| d.parse().ok()))
            .and_then(char::from_u32),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entity_is_the_character_it_names() {
        assert_eq!(decoded("Dupont &amp; fils"), "Dupont & fils");
        assert_eq!(
            decoded("&lt;12&gt; &quot;a&quot; l&apos;an"),
            "<12> \"a\" l'an"
        );
        assert_eq!(
            decoded("Cote&nbsp;12, caf&#233; &#x2014;"),
            "Cote 12, café —"
        );
    }

    #[test]
    fn any_other_mark_stays_as_it_is() {
        for text in [
            "A&B",
            "Dupont & fils",
            "R&D; 12",
            "&unknown;",
            "&#xZZ;",
            "&",
            "",
        ] {
            assert_eq!(decoded(text), text);
        }
        assert_eq!(decoded("&amp;lt;"), "&lt;");
    }
}
