//! The parts of a source's description a reference fills (#55's fixed set): the creator, the
//! date, the web address, a citation, and for an archival item its archive and shelfmark.
//! Whether a part is written, or the researcher's own kept, is `kalamu-projects`' to decide.

use kalamu_core::{DescriptionField, SourceDescription};

use crate::{Name, Reference};

/// Names written `Family, Given; Family, Given`; `None` for no name.
pub fn names(names: &[Name]) -> Option<String> {
    let written: Vec<String> = names.iter().map(Name::written).collect();
    (!written.is_empty()).then(|| written.join("; "))
}

/// The description a reference offers, its parts left out when it has nothing for them.
pub fn description(reference: &Reference) -> SourceDescription {
    let mut out = SourceDescription::new();
    let mut put = |field, value: Option<String>| {
        if let Some(value) = value.filter(|v| !v.trim().is_empty()) {
            out.insert(field, value);
        }
    };
    let creators = if reference.authors.is_empty() {
        &reference.editors
    } else {
        &reference.authors
    };
    put(DescriptionField::Creator, names(creators));
    put(DescriptionField::Date, reference.date.clone());
    put(
        DescriptionField::Url,
        reference
            .doi
            .as_ref()
            .map(|doi| format!("https://doi.org/{doi}"))
            .or_else(|| reference.url.clone()),
    );
    put(DescriptionField::Citation, Some(citation(reference)));
    put(DescriptionField::Repository, reference.archive.clone());
    put(
        DescriptionField::Shelfmark,
        reference
            .archive_location
            .clone()
            .or_else(|| reference.call_number.clone()),
    );
    out
}

/// A plain citation, in no style's punctuation beyond full stops, so it reads in any language:
/// `Authors. Year. Title. Container Volume (Issue): Pages. Place: Publisher. https://doi.org/…`
pub fn citation(reference: &Reference) -> String {
    let creators = if reference.authors.is_empty() {
        &reference.editors
    } else {
        &reference.authors
    };
    let mut sentences: Vec<String> = Vec::new();
    let mut say = |text: Option<String>| {
        if let Some(text) = text.filter(|t| !t.trim().is_empty()) {
            sentences.push(text.trim().trim_end_matches('.').to_string());
        }
    };
    say(names(creators));
    say(reference.year().or_else(|| reference.date.clone()));
    say(reference.title.clone());
    let mut container = reference.container.clone().unwrap_or_default();
    if let Some(volume) = &reference.volume {
        container = format!("{container} {volume}");
    }
    if let Some(issue) = &reference.issue {
        container = format!("{container} ({issue})");
    }
    if let Some(pages) = &reference.pages {
        container = if container.trim().is_empty() {
            pages.clone()
        } else {
            format!("{}: {pages}", container.trim())
        };
    }
    say(Some(container));
    say(match (&reference.publisher_place, &reference.publisher) {
        (Some(place), Some(publisher)) => Some(format!("{place}: {publisher}")),
        (None, Some(publisher)) => Some(publisher.clone()),
        (Some(place), None) => Some(place.clone()),
        (None, None) => None,
    });
    let mut text = sentences.join(". ");
    if !text.is_empty() {
        text.push('.');
    }
    if let Some(doi) = &reference.doi {
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&format!("https://doi.org/{doi}"));
    }
    text
}
