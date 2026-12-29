//! CSL JSON: each reference an item of its schema, a name written whole as one `literal`, a date
//! in figures as its parts and any other in words.

use kalamu_core::ExportError;
use kalamu_core::ReferencePart::{
    Container, Edition, Isbn, Issn, Issue, Language, Pages, Place, Publisher, Series, Title, Url,
    Volume,
};
use kalamu_core::bibliography::{WorkKind, names};
use kalamu_core::reference::Name;
use serde_json::{Map, Value, json};

use super::when::When;
use super::work::Work;

pub(super) fn write(works: &[Work]) -> Result<Vec<u8>, ExportError> {
    let items: Vec<Value> = works.iter().map(item).collect();
    serde_json::to_vec_pretty(&items).map_err(|e| ExportError::Write {
        format: "CSL JSON",
        message: e.to_string(),
    })
}

/// A reference as one CSL JSON item.
pub(super) fn item(work: &Work) -> Value {
    let mut item = Map::new();
    let mut add = |name: &str, value: Option<Value>| {
        if let Some(value) = value {
            item.insert(name.to_string(), value);
        }
    };
    add("id", Some(json!(work.key)));
    add("citation-key", Some(json!(work.key)));
    add("type", Some(json!(kind(work.kind))));
    for (field, names) in [
        ("author", &work.authors),
        ("editor", &work.editors),
        ("translator", &work.translators),
    ] {
        let names: Vec<Value> = names.iter().map(name).collect();
        add(field, (!names.is_empty()).then(|| json!(names)));
    }
    add("issued", work.date.as_ref().map(date));
    add("year-suffix", work.letter.map(|l| json!(l.to_string())));
    add("accessed", work.accessed.as_ref().map(date));
    for (field, part) in [
        ("title", Title),
        ("container-title", Container),
        ("collection-title", Series),
        ("volume", Volume),
        ("issue", Issue),
        ("page", Pages),
        ("edition", Edition),
        ("publisher", Publisher),
        ("publisher-place", Place),
        ("ISBN", Isbn),
        ("ISSN", Issn),
        ("URL", Url),
        ("language", Language),
    ] {
        add(field, work.text(part).map(Value::String));
    }
    add("DOI", work.doi.as_ref().map(|doi| json!(doi)));
    add("note", work.note.as_ref().map(|note| json!(note)));
    Value::Object(item)
}

fn kind(kind: WorkKind) -> &'static str {
    match kind {
        WorkKind::JournalArticle => "article-journal",
        WorkKind::NewspaperArticle => "article-newspaper",
        WorkKind::MagazineArticle => "article-magazine",
        WorkKind::Book => "book",
        WorkKind::Chapter => "chapter",
        WorkKind::Thesis => "thesis",
        WorkKind::Report => "report",
        WorkKind::ConferencePaper => "paper-conference",
        WorkKind::WebPage => "webpage",
        WorkKind::Manuscript => "manuscript",
        WorkKind::Other => "document",
    }
}

fn name(name: &Name) -> Value {
    let Some(given) = &name.given else {
        // *et al.* is the name `others`, as Zotero's tools and Pandoc have it.
        return json!({ "literal": name.family });
    };
    match names::suffix(given) {
        (given, Some(suffix)) => {
            json!({ "family": name.family, "given": given, "suffix": suffix })
        }
        (given, None) => json!({ "family": name.family, "given": given }),
    }
}

fn date(when: &When) -> Value {
    match when {
        When::On { year, month, day } => {
            let parts: Vec<i32> = std::iter::once(*year)
                .chain([*month, *day].into_iter().flatten().map(i32::from))
                .collect();
            json!({ "date-parts": [parts] })
        }
        When::Years(from, to) => json!({ "date-parts": [[from], [to]] }),
        When::Words(words) => json!({ "literal": words }),
    }
}
