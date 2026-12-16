//! What a researcher names on the command line read as the dictionary's parts: a field (a
//! list field of the project's analyses, by its key or its label), a row of it (an entry by its
//! label, one of its forms or the first characters of its id; a form no entry holds as it is
//! written), and the dictionary's refusals as the command line says them. Several rows that
//! answer are refused with what tells them apart, never one chosen for the researcher.

use kalamu_core::{DictionaryError, EntryId, StoreError};
use kalamu_dictionary::{DictionaryRow, DictionaryView, Item, Namespace};

use crate::exit::CliError;

/// The dictionary's refusal as the command line says it.
pub fn refused(e: DictionaryError) -> CliError {
    match e {
        DictionaryError::NotFound
        | DictionaryError::NoEntry
        | DictionaryError::Store(StoreError::NotFound) => CliError::NotFound(e.to_string()),
        DictionaryError::Store(_) | DictionaryError::Export(_) => CliError::Other(e.to_string()),
        _ => CliError::Usage(e.to_string()),
    }
}

/// The field `asked` names, by its key (`people`) or its label (any case); the only one when
/// none is asked and the project's analyses list one alone.
pub fn field<'a>(
    view: &'a DictionaryView,
    asked: Option<&str>,
    listed_by: &str,
) -> Result<&'a Namespace, CliError> {
    let Some(asked) = asked.map(str::trim) else {
        return match view.namespaces.as_slice() {
            [one] => Ok(one),
            [] => Err(CliError::NotFound(
                "no names to sort yet: an analysis whose prompt has a list field, tied to the \
                 project's documents, fills the dictionary"
                    .into(),
            )),
            several => Err(CliError::Usage(format!(
                "name the field with --field: {}",
                several
                    .iter()
                    .map(|n| n.key.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ))),
        };
    };
    let wanted = asked.to_lowercase();
    view.namespaces
        .iter()
        .find(|n| n.key == asked)
        .or_else(|| {
            view.namespaces
                .iter()
                .find(|n| n.key.to_lowercase() == wanted || n.label.to_lowercase() == wanted)
        })
        .ok_or_else(|| CliError::NotFound(format!("no field “{asked}”: `{listed_by}` lists them")))
}

/// The row of `namespace` that `asked` names: its label as written, then in any case, then one
/// of its forms in any case, then the first characters of its entry's id.
pub fn row<'a>(
    view: &'a DictionaryView,
    namespace: &str,
    asked: &str,
    listed_by: &str,
) -> Result<&'a DictionaryRow, CliError> {
    let asked = asked.trim();
    if asked.is_empty() {
        return Err(CliError::Usage(format!(
            "name a row: `{listed_by}` lists them"
        )));
    }
    let rows: Vec<&DictionaryRow> = view
        .rows
        .iter()
        .filter(|r| r.namespace == namespace)
        .collect();
    let wanted = asked.to_lowercase();
    let tiers: [&dyn Fn(&DictionaryRow) -> bool; 4] = [
        &|r| r.label == asked || r.key == asked,
        &|r| r.label.to_lowercase() == wanted,
        &|r| r.forms.iter().any(|f| f.form.to_lowercase() == wanted),
        &|r| {
            wanted.len() >= 4
                && r.entry
                    .is_some_and(|id| id.to_string().starts_with(&wanted))
        },
    ];
    for tier in tiers {
        let found: Vec<&DictionaryRow> = rows.iter().copied().filter(|r| tier(r)).collect();
        match found.as_slice() {
            [] => continue,
            [one] => return Ok(one),
            several => {
                return Err(CliError::Usage(format!(
                    "several rows answer to “{asked}” ({}): give an entry's id",
                    several
                        .iter()
                        .map(|r| match r.entry {
                            Some(id) => format!("{} {}", r.label, short(id)),
                            None => r.label.clone(),
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                )));
            }
        }
    }
    Err(CliError::NotFound(format!(
        "no row “{asked}”: `{listed_by}` lists them"
    )))
}

/// A row as the dictionary takes it: its entry, or the form no entry holds.
pub fn item(row: &DictionaryRow) -> Item {
    match row.entry {
        Some(id) => Item::Entry { id },
        None => Item::Form {
            form: row.label.clone(),
        },
    }
}

/// The entry a row is: a form no entry holds is refused, there being nothing to split, rename
/// or keep apart yet.
pub fn entry(row: &DictionaryRow) -> Result<EntryId, CliError> {
    row.entry.ok_or_else(|| {
        CliError::Usage(format!(
            "“{}” is a form no entry holds yet: merge it, mark it reviewed or keep it apart first",
            row.label
        ))
    })
}

fn short(id: EntryId) -> String {
    crate::output::short(id)
}
