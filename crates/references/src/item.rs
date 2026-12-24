//! A reference as one CSL JSON item, to keep whole: the file's own item when it was CSL JSON,
//! less what names the researcher's folders; made from the fields read when it was BibTeX or
//! RIS, whose types are named in CSL's words.

use serde_json::{Map, Value, json};

use crate::{Name, Reference};

/// The fields of a CSL JSON item that say where its attachments are on the computer that
/// exported it.
const PLACES: [&str; 5] = ["attachments", "file", "files", "attachment", "path"];

/// A CSL JSON item without its attachments' places.
pub(crate) fn without_places(item: &Map<String, Value>) -> Map<String, Value> {
    item.iter()
        .filter(|(key, value)| {
            !PLACES.contains(&key.to_lowercase().as_str()) && !value.as_str().is_some_and(is_place)
        })
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

/// Whether a value is an address on the computer itself.
fn is_place(value: &str) -> bool {
    value.trim_start().to_ascii_lowercase().starts_with("file:")
}

/// A BibTeX, BibLaTeX or RIS type in CSL's words; `document` for one CSL has no word for.
fn csl_type(kind: &str) -> &'static str {
    match kind.trim().to_lowercase().as_str() {
        "article" | "jour" | "ejour" | "suppperiodical" => "article-journal",
        "mgzn" => "article-magazine",
        "news" => "article-newspaper",
        "book" | "mvbook" | "collection" | "proceedings" | "ebook" | "edbook" | "conf"
        | "booklet" => "book",
        "incollection" | "inbook" | "suppbook" | "chap" | "echap" => "chapter",
        "inproceedings" | "conference" | "cpaper" => "paper-conference",
        "phdthesis" | "mastersthesis" | "thesis" | "thes" => "thesis",
        "techreport" | "report" | "rprt" | "govdoc" => "report",
        "online" | "electronic" | "www" | "elec" => "webpage",
        "unpublished" | "manscpt" | "unpb" | "unpd" => "manuscript",
        "letter" | "pcomm" => "personal_communication",
        "map" => "map",
        "video" | "movie" => "motion_picture",
        "audio" | "sound" => "song",
        "image" | "figure" | "art" => "graphic",
        _ => "document",
    }
}

fn name(name: &Name) -> Value {
    match &name.given {
        Some(given) => json!({ "family": name.family, "given": given }),
        None => json!({ "literal": name.family }),
    }
}

/// A date as CSL writes it: its parts when it is written `2019-03-05`, `2019-03` or `2019`, and
/// the text given otherwise.
fn date(text: &str) -> Value {
    let parts: Option<Vec<u32>> = text
        .split('-')
        .map(|p| {
            (!p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
                .then(|| p.parse().ok())
                .flatten()
        })
        .collect();
    match parts {
        Some(parts)
            if (1..=3).contains(&parts.len())
                && text.find('-').unwrap_or(text.len()) == 4
                && parts.get(1).is_none_or(|month| (1..=12).contains(month)) =>
        {
            json!({ "date-parts": [parts] })
        }
        _ => json!({ "literal": text }),
    }
}

impl Reference {
    /// The reference as one CSL JSON item.
    pub fn csl_item(&self) -> Value {
        if let Some(item) = &self.item {
            return Value::Object(item.clone());
        }
        let mut item = Map::new();
        if let Some(key) = &self.key {
            item.insert("id".into(), json!(key));
            item.insert("citation-key".into(), json!(key));
        }
        item.insert("type".into(), json!(csl_type(&self.kind)));
        for (field, names) in [("author", &self.authors), ("editor", &self.editors)] {
            if !names.is_empty() {
                item.insert(field.into(), names.iter().map(name).collect());
            }
        }
        if let Some(text) = &self.date {
            item.insert("issued".into(), date(text));
        }
        for (field, value) in [
            ("title", &self.title),
            ("title-short", &self.short_title),
            ("container-title", &self.container),
            ("volume", &self.volume),
            ("issue", &self.issue),
            ("page", &self.pages),
            ("publisher", &self.publisher),
            ("publisher-place", &self.publisher_place),
            ("DOI", &self.doi),
            ("URL", &self.url),
            ("archive", &self.archive),
            ("archive_location", &self.archive_location),
            ("call-number", &self.call_number),
        ] {
            if let Some(value) = value.as_ref().filter(|v| !is_place(v)) {
                item.insert(field.into(), json!(value));
            }
        }
        Value::Object(item)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(text: &str) -> Reference {
        crate::read(text.as_bytes())
            .unwrap_or_else(|e| panic!("{e}"))
            .references
            .remove(0)
    }

    #[test]
    fn a_csl_item_is_kept_as_it_was_less_where_its_files_are() {
        let r = first(
            r#"[{"id":"http://zotero.org/users/1/items/AB","citation-key":"traore2019",
                "type":"article-journal","title":"Islam and the State","abstract":"All of it.",
                "language":"fr","issued":{"date-parts":[["2019",3]]},
                "attachments":[{"path":"C:\\Users\\someone\\a.pdf"}],"custom":{"a":1}}]"#,
        );
        let item = r.csl_item();
        assert_eq!(item["abstract"], "All of it.");
        assert_eq!(item["custom"], json!({ "a": 1 }));
        assert_eq!(item["issued"], json!({ "date-parts": [["2019", 3]] }));
        assert!(!item.to_string().contains("someone"));
    }

    #[test]
    fn a_bibtex_entry_becomes_an_item_a_citation_tool_reads() {
        let item = first(
            "@inbook{kone2015, author = {Koné, Fatou and {Archives nationales}}, \
             title = {Une \\'etude}, booktitle = {Villes}, date = {2015-04-02}, pages = {1--9}, \
             file = {a.pdf:/home/someone/a.pdf:application/pdf}}",
        )
        .csl_item();
        assert_eq!(item["type"], "chapter");
        assert_eq!(item["citation-key"], "kone2015");
        assert_eq!(item["title"], "Une étude");
        assert_eq!(
            item["author"][0],
            json!({ "family": "Koné", "given": "Fatou" })
        );
        assert_eq!(
            item["author"][1],
            json!({ "literal": "Archives nationales" })
        );
        assert_eq!(item["issued"], json!({ "date-parts": [[2015, 4, 2]] }));
        assert!(!item.to_string().contains("someone"));
        // What Kalamu writes, it reads again.
        let again = first(&json!([item]).to_string());
        assert_eq!(again.key.as_deref(), Some("kone2015"));
        assert_eq!(again.date.as_deref(), Some("2015-04-02"));
    }

    #[test]
    fn a_date_that_is_not_parts_is_kept_in_words() {
        assert_eq!(date("2019"), json!({ "date-parts": [[2019]] }));
        assert_eq!(date("3 mai 1957"), json!({ "literal": "3 mai 1957" }));
        assert_eq!(date("1932-1934"), json!({ "literal": "1932-1934" }));
        assert_eq!(date("05-1932"), json!({ "literal": "05-1932" }));
    }
}
