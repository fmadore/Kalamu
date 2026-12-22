//! A manifest's words: labels and values in several languages, as Presentation 2 writes them (a
//! string, `{"@value", "@language"}`, or a list of either) and as Presentation 3 does (a
//! language map, `{"en": ["…"], "none": ["…"]}`), with the little HTML both allow taken out.

use serde_json::Value;

/// The text of a label or value in the first of `languages` it has, then in no language
/// (`none`, `@none`, a plain string), then in English, then in whatever it has. Several values
/// in the chosen language are joined with `; `. Empty when there is none.
pub fn pick(value: &Value, languages: &[String]) -> String {
    let mut offered: Vec<(Option<String>, String)> = Vec::new();
    gather(value, None, &mut offered);
    let offered: Vec<(Option<String>, String)> = offered
        .into_iter()
        .map(|(lang, text)| (lang, plain(&text)))
        .filter(|(_, text)| !text.is_empty())
        .collect();
    if offered.is_empty() {
        return String::new();
    }
    let in_lang = |want: &dyn Fn(Option<&str>) -> bool| -> Vec<&str> {
        offered
            .iter()
            .filter(|(lang, _)| want(lang.as_deref()))
            .map(|(_, text)| text.as_str())
            .collect()
    };
    for language in languages {
        let base = |l: &str| l.split(['-', '_']).next().unwrap_or(l).to_ascii_lowercase();
        let wanted = base(language);
        let found = in_lang(&|l| l.is_some_and(|l| base(l) == wanted));
        if !found.is_empty() {
            return join(found);
        }
    }
    let unmarked = in_lang(&|l| l.is_none_or(|l| l == "none" || l == "@none"));
    if !unmarked.is_empty() {
        return join(unmarked);
    }
    let english = in_lang(&|l| l.is_some_and(|l| l.to_ascii_lowercase().starts_with("en")));
    if !english.is_empty() {
        return join(english);
    }
    let first = offered[0].0.clone();
    join(in_lang(&|l| l.map(str::to_string) == first))
}

/// Every text of a label or value, in every language it has: what a label is recognised by.
pub fn all(value: &Value) -> Vec<String> {
    let mut offered = Vec::new();
    gather(value, None, &mut offered);
    offered
        .into_iter()
        .map(|(_, text)| plain(&text))
        .filter(|t| !t.is_empty())
        .collect()
}

fn join(texts: Vec<&str>) -> String {
    let mut seen: Vec<&str> = Vec::new();
    for t in texts {
        if !seen.contains(&t) {
            seen.push(t);
        }
    }
    seen.join("; ")
}

fn gather(value: &Value, language: Option<&str>, out: &mut Vec<(Option<String>, String)>) {
    match value {
        Value::String(s) => out.push((language.map(str::to_string), s.clone())),
        Value::Number(n) => out.push((language.map(str::to_string), n.to_string())),
        Value::Array(items) => {
            for item in items {
                gather(item, language, out);
            }
        }
        Value::Object(map) => {
            if let Some(text) = map.get("@value") {
                let lang = map.get("@language").and_then(Value::as_str).or(language);
                gather(text, lang, out);
            } else {
                // A language map: each key a language, each value a list of strings.
                for (lang, texts) in map {
                    gather(texts, Some(lang), out);
                }
            }
        }
        _ => {}
    }
}

/// Text without the HTML a manifest's values may carry (`<a href>`, `<b>`, `<br/>`), its usual
/// entities decoded, its spaces collapsed.
pub fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut tag: Option<String> = None;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (&mut tag, c) {
            // Only what opens a tag: "1450 < 1500" says what it says.
            (None, '<')
                if chars
                    .peek()
                    .is_some_and(|n| n.is_ascii_alphabetic() || matches!(n, '/' | '!')) =>
            {
                tag = Some(String::new());
            }
            (Some(name), '>') => {
                // A line or a block ends a word; an inline tag (`<a>`, `<i>`) does not.
                let name = name.trim_start_matches('/').to_ascii_lowercase();
                if ["br", "p", "div", "li"].iter().any(|b| {
                    name == *b
                        || name.starts_with(&format!("{b} "))
                        || name.starts_with(&format!("{b}/"))
                }) {
                    out.push(' ');
                }
                tag = None;
            }
            (Some(name), c) => name.push(c),
            (None, c) => out.push(c),
        }
    }
    // A tag never closed was none: what follows it is kept.
    if let Some(rest) = tag {
        out.push('<');
        out.push_str(&rest);
    }
    let decoded = decode_entities(&out);
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        let Some(end) = tail.find(';').filter(|e| *e <= 10) else {
            out.push('&');
            rest = &tail[1..];
            continue;
        };
        let entity = &tail[1..end];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            _ => entity
                .strip_prefix("#x")
                .or_else(|| entity.strip_prefix("#X"))
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| entity.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match decoded {
            Some(c) => {
                out.push(c);
                rest = &tail[end + 1..];
            }
            None => {
                out.push('&');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn langs(l: &[&str]) -> Vec<String> {
        l.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_language_map_gives_the_interfaces_language_first() {
        let label = json!({"en": ["Register of letters"], "fr": ["Registre de lettres"]});
        assert_eq!(pick(&label, &langs(&["fr"])), "Registre de lettres");
        assert_eq!(pick(&label, &langs(&["de"])), "Register of letters");
        assert_eq!(pick(&label, &langs(&["fr-CA"])), "Registre de lettres");
        let none = json!({"none": ["f. 1r"]});
        assert_eq!(pick(&none, &langs(&["fr"])), "f. 1r");
        let other = json!({"de": ["Band 2"]});
        assert_eq!(pick(&other, &langs(&["fr"])), "Band 2");
    }

    #[test]
    fn presentation_2_strings_and_language_values_are_read() {
        assert_eq!(pick(&json!("Folio 3"), &langs(&["en"])), "Folio 3");
        let values = json!([
            {"@value": "Paris, about 1400", "@language": "en"},
            {"@value": "Paris, vers 1400", "@language": "fr"}
        ]);
        assert_eq!(pick(&values, &langs(&["fr"])), "Paris, vers 1400");
        assert_eq!(pick(&values, &langs(&["ar"])), "Paris, about 1400");
        assert_eq!(
            pick(&json!(["One", "Two", "One"]), &langs(&["en"])),
            "One; Two"
        );
        assert_eq!(pick(&json!(1854), &langs(&["en"])), "1854");
        assert_eq!(pick(&json!(null), &langs(&["en"])), "");
    }

    #[test]
    fn html_in_a_value_is_taken_out() {
        assert_eq!(
            plain("<a href=\"https://example.org/x\">Fonds  ancien</a><br/>Cote&nbsp;12 &amp; 13"),
            "Fonds ancien Cote 12 & 13"
        );
        assert_eq!(plain("caf&#233; &#x2014; A&B"), "café — A&B");
        assert_eq!(plain("1450 < 1500, <i>circa</i>"), "1450 < 1500, circa");
        assert_eq!(
            plain("Fonds <ancien, 12 pièces"),
            "Fonds <ancien, 12 pièces"
        );
    }
}
