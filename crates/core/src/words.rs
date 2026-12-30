//! A text's words put on one line, and the items of a list each once: two small rules that most
//! crates apply, written once.

/// A text's words with one space between them and none at the ends, whatever spaces, tabs and
/// line breaks stood there.
pub fn one_line(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for word in text.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

/// Those of `items` that say something, without the spaces around them and each once whatever
/// its capitals, in their order: the first is kept as it is written.
pub fn each_once(items: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in items {
        let item = item.trim();
        if !item.is_empty() && !out.iter().any(|o| o.to_lowercase() == item.to_lowercase()) {
            out.push(item.to_string());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_put_on_one_line() {
        assert_eq!(
            one_line("  Le\u{a0}marché \n\tde  Bobo "),
            "Le marché de Bobo"
        );
        assert_eq!(one_line(" \n "), "");
    }

    #[test]
    fn an_item_is_kept_once_as_first_written() {
        let items = ["Bamako ", "", "bamako", "Ségou", " BAMAKO"].map(str::to_string);
        assert_eq!(each_once(items), ["Bamako", "Ségou"]);
    }
}
