//! The reference a document is in the researcher's library (#217), kept whole beside its
//! description: the item in CSL JSON, the exchange format Zotero and every citation tool read,
//! and its citation key, by which a table Kalamu writes joins back to the library. Supplied by a
//! bibliography file the researcher chose; no model reads or writes it.
//!
//! Who made a work and when, read from such an item, is here too: what the bibliography file is
//! read with (`kalamu-references`) and what a table that names its documents asks of the
//! reference kept.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

/// A document's reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocumentReference {
    /// Its citation key, as Zotero or Better BibTeX gives it; none when the file gave none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub key: Option<String>,
    /// The item in CSL JSON: as the file gave it when it was CSL JSON, made from the fields
    /// Kalamu reads when it was BibTeX or RIS. Never a path of the researcher's computer.
    pub csl: serde_json::Value,
}

impl DocumentReference {
    /// Its authors, or its editors when it names no author; nobody when neither can be read.
    pub fn creators(&self) -> Vec<Name> {
        let names = |field| {
            let item = self.csl.as_object()?;
            names_of(item, field).filter(|names| !names.is_empty())
        };
        names("author")
            .or_else(|| names("editor"))
            .unwrap_or_default()
    }

    /// The year it is dated, when its date has one.
    pub fn year(&self) -> Option<String> {
        year_in(&date_of(self.csl.get("issued"))??)
    }
}

/// A person's name, or one written whole (a corporate author, an institution).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Name {
    /// The family name, particles included, or the whole name when it has no given name.
    pub family: String,
    pub given: Option<String>,
}

impl Name {
    pub fn person(family: &str, given: &str) -> Self {
        let given = given.trim();
        Self {
            family: family.trim().to_string(),
            given: (!given.is_empty()).then(|| given.to_string()),
        }
    }

    pub fn whole(name: &str) -> Self {
        Self {
            family: name.trim().to_string(),
            given: None,
        }
    }

    /// The names a list ends without giving, BibTeX's `and others`. It is kept as a name of that
    /// word, as a CSL JSON item made from BibTeX has it, and written *et al.*.
    pub fn is_others(&self) -> bool {
        self.given.is_none() && self.family == "others"
    }

    /// `Family, Given`, or the name written whole.
    pub fn written(&self) -> String {
        match &self.given {
            Some(given) => format!("{}, {given}", self.family),
            None => self.short(),
        }
    }

    /// The family name alone, as a text cites it, or the name written whole.
    pub fn short(&self) -> String {
        if self.is_others() {
            "et al.".to_string()
        } else {
            self.family.clone()
        }
    }
}

/// The names a CSL JSON item lists under `field`, none when it lists none; `None` when what is
/// there is not a list of names.
pub fn names_of(item: &Map<String, Value>, field: &str) -> Option<Vec<Name>> {
    let list = match item.get(field) {
        None | Some(Value::Null) => return Some(Vec::new()),
        Some(Value::Array(list)) => list,
        Some(_) => return None,
    };
    let mut out = Vec::new();
    for name in list {
        let name = name.as_object()?;
        let part = |key: &str| -> Option<String> {
            match name.get(key) {
                None | Some(Value::Null) => Some(String::new()),
                Some(Value::String(s)) => Some(kept(s).unwrap_or_default()),
                Some(_) => None,
            }
        };
        let literal = part("literal")?;
        let family = [part("non-dropping-particle")?, part("family")?]
            .into_iter()
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        let given = [part("given")?, part("dropping-particle")?]
            .into_iter()
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        let suffix = part("suffix")?;
        let given = if suffix.is_empty() {
            given
        } else {
            format!("{given}, {suffix}")
        };
        if !literal.is_empty() {
            out.push(Name::whole(&literal));
        } else if !family.is_empty() {
            out.push(Name::person(&family, &given));
        } else if !given.is_empty() {
            out.push(Name::whole(&given));
        }
    }
    Some(out)
}

/// A CSL JSON date as given: its parts written `2019-03-05`, else its `raw` or `literal` text.
/// `None` (the outer) when its shape cannot be read.
pub fn date_of(value: Option<&Value>) -> Option<Option<String>> {
    let value = match value {
        None | Some(Value::Null) => return Some(None),
        Some(Value::String(s)) => return Some(kept(s)),
        Some(Value::Object(date)) => date,
        Some(_) => return None,
    };
    let number = |v: &Value| -> Option<i64> {
        match v {
            Value::Number(n) => n.as_i64(),
            Value::String(s) => s.trim().parse().ok(),
            _ => None,
        }
    };
    if let Some(parts) = value.get("date-parts") {
        let Value::Array(ranges) = parts else {
            return None;
        };
        if let Some(Value::Array(first)) = ranges.first() {
            let mut numbers = Vec::new();
            for part in first.iter().take(3) {
                numbers.push(number(part)?);
            }
            match numbers.as_slice() {
                [year] => return Some(Some(format!("{year}"))),
                [year, month] => return Some(Some(format!("{year}-{month:02}"))),
                [year, month, day] => return Some(Some(format!("{year}-{month:02}-{day:02}"))),
                _ => {}
            }
        } else if !ranges.is_empty() {
            return None;
        }
    }
    for text in ["raw", "literal"] {
        match value.get(text) {
            Some(Value::String(s)) if kept(s).is_some() => return Some(kept(s)),
            Some(Value::Number(n)) => return Some(Some(n.to_string())),
            _ => {}
        }
    }
    Some(None)
}

/// The year a date holds: its first four digits written together, so that the day of
/// "3 mai 1957" is not read as the start of one.
pub fn year_in(date: &str) -> Option<String> {
    date.split(|c: char| !c.is_ascii_digit())
        .find_map(|digits| digits.get(..4))
        .map(str::to_string)
}

/// A DOI without the address or prefix it may be written with.
pub fn bare_doi(doi: &str) -> Option<String> {
    let doi = doi.trim();
    let lower = doi.to_ascii_lowercase();
    let mut rest = doi;
    for prefix in [
        "https://doi.org/",
        "http://doi.org/",
        "https://dx.doi.org/",
        "http://dx.doi.org/",
        "doi:",
    ] {
        if lower.starts_with(prefix) {
            rest = &doi[prefix.len()..];
            break;
        }
    }
    kept(rest)
}

/// A value with its spaces made one, `None` when nothing is left.
pub fn kept(value: &str) -> Option<String> {
    let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
    (!value.is_empty()).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn of(csl: Value) -> DocumentReference {
        DocumentReference { key: None, csl }
    }

    #[test]
    fn who_made_a_work_and_when_are_read_from_its_item() {
        let article = of(json!({
            "author": [
                { "family": "Diallo", "given": "Aminata" },
                { "literal": "Institut des peuples noirs" },
                { "family": "Haan", "given": "Leo", "non-dropping-particle": "de" }
            ],
            "editor": [{ "family": "Koné" }],
            "issued": { "date-parts": [["2019", 3]] }
        }));
        let written: Vec<String> = article.creators().iter().map(Name::written).collect();
        assert_eq!(
            written,
            [
                "Diallo, Aminata",
                "Institut des peuples noirs",
                "de Haan, Leo"
            ]
        );
        let short: Vec<String> = article.creators().iter().map(Name::short).collect();
        assert_eq!(short, ["Diallo", "Institut des peuples noirs", "de Haan"]);
        assert_eq!(article.year().as_deref(), Some("2019"));
    }

    #[test]
    fn an_edited_book_is_its_editors_and_what_cannot_be_read_says_nothing() {
        let book = of(json!({
            "author": [],
            "editor": [{ "family": "Koné", "given": "Moussa" }, { "literal": "others" }],
            "issued": { "literal": "3 mai 1957" }
        }));
        let short: Vec<String> = book.creators().iter().map(Name::short).collect();
        assert_eq!(short, ["Koné", "et al."]);
        assert_eq!(book.year().as_deref(), Some("1957"));
        for nothing in [
            json!({}),
            json!([]),
            json!({ "author": "Koné", "issued": 3 }),
        ] {
            assert_eq!(of(nothing.clone()).creators(), []);
            assert_eq!(of(nothing).year(), None);
        }
        // No year in the date given.
        assert_eq!(of(json!({ "issued": { "literal": "n.d." } })).year(), None);
    }
}
