//! What a manifest offers for a source's description (#55): the repository, shelfmark,
//! creator, date and rights its metadata gives, and its own address. Offered only: the
//! researcher chooses what goes into the description, and each value says which of the
//! manifest's labels it came from. A manifest's metadata has no fixed vocabulary, so its labels
//! are recognised by the words libraries use for them, in English, French, German, Spanish,
//! Italian and Latin forms; a label not recognised stays in the list shown, offered for nothing.

use kalamu_core::DescriptionField;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::Volume;

/// A value offered for a part of the description.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Offered {
    pub field: DescriptionField,
    pub value: String,
    /// Where in the manifest it came from: the metadata's label as the manifest writes it, or
    /// `provider`, `rights`, `address`.
    pub from: String,
}

/// The words a metadata label is recognised by, for each part; matched in lower case, as a word
/// or the start of one, in any of the label's languages.
const WORDS: [(DescriptionField, &[&str]); 4] = [
    (
        DescriptionField::Shelfmark,
        &[
            "shelfmark",
            "shelf mark",
            "call number",
            "classmark",
            "cote",
            "signatur",
            "segnatura",
            "signatura",
        ],
    ),
    (
        DescriptionField::Repository,
        &[
            "repository",
            "holding institution",
            "holding library",
            "owning institution",
            "bibliothèque",
            "institution",
            "dépositaire",
            "conservé",
        ],
    ),
    (
        DescriptionField::Creator,
        &[
            "creator",
            "author",
            "auteur",
            "autor",
            "autore",
            "artist",
            "créateur",
        ],
    ),
    (
        DescriptionField::Date,
        &[
            "date", "datum", "fecha", "data", "année", "jahr", "created", "issued",
        ],
    ),
];

fn recognised(labels: &[String], words: &[&str]) -> bool {
    labels.iter().any(|label| {
        let label = label.to_lowercase();
        words.iter().any(|w| {
            label == *w
                || label.starts_with(&format!("{w} "))
                || label.contains(&format!(" {w}"))
                || label.starts_with(&format!("{w}("))
        })
    })
}

/// What the volume offers: each part's first value found, in the description's order.
pub fn offered(volume: &Volume, providers: &[String]) -> Vec<Offered> {
    let mut out: Vec<Offered> = Vec::new();
    for (field, words) in WORDS {
        if let Some(pair) = volume
            .metadata
            .iter()
            .find(|p| recognised(std::slice::from_ref(&p.label), words))
        {
            out.push(Offered {
                field,
                value: pair.value.clone(),
                from: pair.label.clone(),
            });
        }
    }
    if !out.iter().any(|o| o.field == DescriptionField::Repository)
        && let Some(provider) = providers.first()
    {
        out.push(Offered {
            field: DescriptionField::Repository,
            value: provider.clone(),
            from: "provider".into(),
        });
    }
    let rights: Vec<&str> = [
        volume.rights.statement.as_ref().map(|s| s.value.as_str()),
        volume.rights.licence.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect();
    if !rights.is_empty() {
        out.push(Offered {
            field: DescriptionField::Rights,
            value: rights.join(" "),
            from: "rights".into(),
        });
    }
    out.push(Offered {
        field: DescriptionField::Url,
        value: volume.address.clone(),
        from: "address".into(),
    });
    out.sort_by_key(|o| DescriptionField::ALL.iter().position(|f| *f == o.field));
    out
}
