//! Descriptions filled from a bibliography (#217): planned before anything is written, a part
//! the researcher wrote kept, a renamed title kept, and taken back only where still as written.

use kalamu_core::{DescriptionField as F, SourceDescription};

use super::*;

fn description(parts: &[(F, &str)]) -> SourceDescription {
    parts.iter().map(|(f, v)| (*f, (*v).to_string())).collect()
}

fn reference_fill(document: kalamu_core::DocumentId) -> Fill {
    Fill {
        document,
        description: description(&[
            (F::Creator, "Traoré, Aminata"),
            (F::Date, "2019"),
            (F::Repository, "Archives régionales de Ségou"),
            (
                F::Citation,
                "  Traoré, Aminata. 2019. Islam and the State.  ",
            ),
        ]),
        title: Some("Islam and the  State".into()),
    }
}

#[test]
fn a_fill_is_planned_then_written_keeping_what_the_researcher_wrote() {
    let f = fixture();
    let p = f.projects.create("Readings", "").unwrap();
    let docs = f
        .projects
        .add_documents(
            p.id,
            vec![f.file("traore.pdf", "a"), f.file("renamed.pdf", "b")],
            None,
        )
        .unwrap();
    f.projects
        .set_source_defaults(p.id, description(&[(F::Repository, "University library")]))
        .unwrap();
    // The first document has a date of the researcher's; the second was renamed by them.
    f.projects
        .describe_document(p.id, docs[0], description(&[(F::Date, "March 2019")]))
        .unwrap();
    f.projects
        .rename_document(p.id, docs[1], "My own name")
        .unwrap();
    let fills = [reference_fill(docs[0]), reference_fill(docs[1])];

    let plan = f.projects.fill_plan(p.id, &fills).unwrap();
    let first = &plan[0];
    let parts: Vec<_> = first
        .parts
        .iter()
        .map(|p| {
            (
                p.field,
                p.value.as_str(),
                p.held.as_deref(),
                p.shared.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        parts,
        [
            (
                F::Repository,
                "Archives régionales de Ségou",
                None,
                Some("University library")
            ),
            (F::Creator, "Traoré, Aminata", None, None),
            (F::Date, "2019", Some("March 2019"), None),
            (
                F::Citation,
                "Traoré, Aminata. 2019. Islam and the State.",
                None,
                None
            ),
        ]
    );
    assert_eq!(
        first.title,
        Some(TitleChange {
            before: "traore".into(),
            after: "Islam and the State".into()
        })
    );
    assert_eq!(first.changes, 4);
    // A title the researcher gave is kept.
    assert_eq!(plan[1].title, None);
    // Its four parts are all written, none being its own.
    assert_eq!(plan[1].changes, 4);
    // Planning wrote nothing.
    let untouched = f.projects.document(p.id, docs[0]).unwrap();
    assert_eq!(untouched.document.title, "traore");

    let filled = f.projects.fill_descriptions(p.id, &fills).unwrap();
    assert_eq!(filled.len(), 2);
    let doc = f.projects.document(p.id, docs[0]).unwrap().document;
    assert_eq!(doc.title, "Islam and the State");
    assert_eq!(doc.source_description[&F::Date], "March 2019");
    assert_eq!(doc.source_description[&F::Creator], "Traoré, Aminata");
    assert_eq!(
        doc.source_description[&F::Repository],
        "Archives régionales de Ségou"
    );
    assert!(!filled[0].parts.contains_key(&F::Date));
    assert_eq!(
        f.projects.document(p.id, docs[1]).unwrap().document.title,
        "My own name"
    );

    // Filled again, nothing is left to change.
    assert!(
        f.projects
            .fill_descriptions(p.id, &fills)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn undo_takes_back_only_what_is_still_as_written() {
    let f = fixture();
    let p = f.projects.create("Readings", "").unwrap();
    let docs = f
        .projects
        .add_documents(p.id, vec![f.file("traore.pdf", "a")], None)
        .unwrap();
    let filled = f
        .projects
        .fill_descriptions(p.id, &[reference_fill(docs[0])])
        .unwrap();
    // The researcher changes the creator meanwhile.
    let mut own = f.projects.document(p.id, docs[0]).unwrap().document;
    own.source_description
        .insert(F::Creator, "Traoré, A.".into());
    f.projects
        .describe_document(p.id, docs[0], own.source_description)
        .unwrap();

    assert_eq!(f.projects.unfill_descriptions(p.id, &filled).unwrap(), 1);
    let doc = f.projects.document(p.id, docs[0]).unwrap().document;
    assert_eq!(doc.title, "traore");
    assert_eq!(
        doc.source_description,
        description(&[(F::Creator, "Traoré, A.")])
    );
    // Undone twice, nothing more changes; a document removed since is passed over.
    assert_eq!(f.projects.unfill_descriptions(p.id, &filled).unwrap(), 0);
    f.projects.delete_documents(p.id, &docs).unwrap();
    assert_eq!(f.projects.unfill_descriptions(p.id, &filled).unwrap(), 0);
}

#[test]
fn a_fill_for_another_project_s_document_is_refused() {
    let f = fixture();
    let a = f.projects.create("A", "").unwrap();
    let b = f.projects.create("B", "").unwrap();
    let docs = f
        .projects
        .add_documents(a.id, vec![f.file("a.pdf", "a")], None)
        .unwrap();
    assert!(matches!(
        f.projects.fill_plan(b.id, &[reference_fill(docs[0])]),
        Err(ProjectError::Elsewhere(_))
    ));
    assert!(matches!(
        f.projects
            .fill_descriptions(b.id, &[reference_fill(docs[0])]),
        Err(ProjectError::Elsewhere(_))
    ));
    assert_eq!(f.projects.project_documents(a.id).unwrap().len(), 1);
}
