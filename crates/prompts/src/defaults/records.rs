//! The ready-made records analyses (#171): one repeating group each, read page by page, one row
//! per entry. Every column is read as written, repetition marks kept and nothing carried down
//! from a heading, so a row says what its entry says; whether a ditto mark or a street printed
//! above should fill the cells it stands for is left open. A publication's bibliography (#664)
//! is one whose columns say which part of a reference they hold.

use kalamu_core::{AnalysisSchema, Field, FieldKind, ReferencePart};

use super::{choice, field};

/// Sent with each page of a records analysis.
pub(super) const RECORDS_REQUEST: &str = "List every entry on this page, in reading order, and \
fill in its fields, following the instructions given.";

/// Sent with each page of a bibliography: most pages of a publication hold none.
pub(super) const REFERENCES_REQUEST: &str = "List every work cited in the reference list on this \
page, in printed order, and fill in its fields, following the instructions given. When this page \
has no reference list, give no entry.";

fn rows(instructions: &str, columns: Vec<Field>) -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![field(
            "Entries",
            instructions,
            FieldKind::Entries { fields: columns },
            false,
        )],
    }
}

/// A city or trade directory, a membership list, a printed table of names.
pub(super) fn directory() -> AnalysisSchema {
    rows(
        "Every entry on this page, one row each, in reading order, column by column.",
        vec![
            field(
                "Name",
                "The name as printed, surname and forenames in the order given.",
                FieldKind::Text,
                false,
            ),
            field(
                "Occupation",
                "The occupation, trade or title as printed; empty when none.",
                FieldKind::Text,
                false,
            ),
            field(
                "Address",
                "The street and number, or the place, as printed; empty when none.",
                FieldKind::Text,
                false,
            ),
            field(
                "Remarks",
                "Anything else the entry gives (a telephone number, a date, an abbreviation), \
                 as printed; empty when nothing.",
                FieldKind::Text,
                false,
            ),
        ],
    )
}

/// A parish or civil register, a register of admissions or of letters, a ledger.
pub(super) fn register() -> AnalysisSchema {
    rows(
        "Every entry on this page, one row each, in the order written.",
        vec![
            field(
                "Number",
                "The entry's number as written; empty when none.",
                FieldKind::Text,
                false,
            ),
            field(
                "Date",
                "The entry's date as written.",
                FieldKind::Text,
                false,
            ),
            field(
                "Kind of entry",
                "What the entry records.",
                choice(&["Birth or baptism", "Marriage", "Death or burial", "Other"]),
                false,
            ),
            field(
                "Name",
                "The person the entry is about, as written.",
                FieldKind::Text,
                false,
            ),
            field(
                "Place",
                "The place the entry names for them, as written; empty when none.",
                FieldKind::Text,
                false,
            ),
            field(
                "People named",
                "The other people the entry names (parents, spouse, witnesses, the clerk), \
                 each as written.",
                FieldKind::List { max: None },
                false,
            ),
            field(
                "Remarks",
                "Marginal notes and anything else the entry records, as written; empty when \
                 nothing.",
                FieldKind::Text,
                false,
            ),
        ],
    )
}

/// The reference list of an article, a book or a thesis: one row per work cited, each column
/// a part of its reference ([`kalamu_core::bibliography`]). The names it holds are the works'
/// authors, not a project's people, so none is proposed for its dictionary.
pub(super) fn references() -> AnalysisSchema {
    let part = |label: &str, instructions: &str, kind: FieldKind, part: ReferencePart| Field {
        no_dictionary: matches!(kind, FieldKind::List { .. }),
        part: Some(part),
        ..field(label, instructions, kind, false)
    };
    let text = |label: &str, instructions: &str, of: ReferencePart| {
        part(label, instructions, FieldKind::Text, of)
    };
    let names = |label: &str, instructions: &str, of: ReferencePart| {
        part(label, instructions, FieldKind::List { max: None }, of)
    };
    let mut schema = rows(
        "Every work cited in the reference list on this page, one row each, in printed order.",
        vec![
            text(
                "Reference as printed",
                "The whole entry, word for word, with its number, accents and punctuation.",
                ReferencePart::Printed,
            ),
            part(
                "Kind of work",
                "What the entry describes; Other when it is none of these or cannot be told.",
                choice(&[
                    "Journal article",
                    "Book",
                    "Book chapter",
                    "Thesis",
                    "Report",
                    "Conference paper",
                    "Newspaper article",
                    "Magazine article",
                    "Web page",
                    "Manuscript or archive",
                    "Other",
                ]),
                ReferencePart::Kind,
            ),
            names(
                "Authors",
                "Each author in printed order, family name, comma, given names or initials as \
                 printed; an organisation as it is named; a dash as printed when one stands for \
                 the authors.",
                ReferencePart::Authors,
            ),
            text(
                "Date",
                "The date as printed; empty when none.",
                ReferencePart::Date,
            ),
            text(
                "Title",
                "The work's own title, with its subtitle.",
                ReferencePart::Title,
            ),
            text(
                "Published in",
                "The journal, newspaper, book or website that contains it; empty for a book.",
                ReferencePart::Container,
            ),
            names(
                "Editors",
                "Each editor, written as the authors are; none when the entry names none.",
                ReferencePart::Editors,
            ),
            names(
                "Translators",
                "Each translator, written as the authors are; none when the entry names none.",
                ReferencePart::Translators,
            ),
            text(
                "Volume",
                "The volume's number alone; empty when none.",
                ReferencePart::Volume,
            ),
            text(
                "Issue",
                "The issue's number alone; empty when none.",
                ReferencePart::Issue,
            ),
            text(
                "Pages",
                "The pages of the article or chapter; empty when none.",
                ReferencePart::Pages,
            ),
            text(
                "Edition",
                "The edition as printed; empty when none.",
                ReferencePart::Edition,
            ),
            text(
                "Series",
                "The series the work belongs to; empty when none.",
                ReferencePart::Series,
            ),
            text(
                "Place",
                "The place of publication as printed; empty when none.",
                ReferencePart::Place,
            ),
            text(
                "Publisher or institution",
                "The publisher, or a thesis's university or a report's institution; empty when \
                 none.",
                ReferencePart::Publisher,
            ),
            text(
                "DOI",
                "The DOI printed in the entry; empty when none is.",
                ReferencePart::Doi,
            ),
            text(
                "ISBN",
                "The ISBN printed in the entry; empty when none is.",
                ReferencePart::Isbn,
            ),
            text(
                "ISSN",
                "The ISSN printed in the entry; empty when none is.",
                ReferencePart::Issn,
            ),
            text(
                "Web address",
                "The address printed in the entry; empty when none is.",
                ReferencePart::Url,
            ),
            text(
                "Consulted on",
                "The date its address was consulted, as printed; empty when none.",
                ReferencePart::Accessed,
            ),
            text(
                "Language",
                "The language of the work, only when the entry itself says it (\"in Arabic\"), \
                 as printed; empty otherwise.",
                ReferencePart::Language,
            ),
            text(
                "To check",
                "What you are unsure of, in a few words; empty when nothing.",
                ReferencePart::Doubt,
            ),
        ],
    );
    schema.fields[0].label = "References".to_string();
    schema
}
