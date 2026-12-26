//! Documents over time (#482): each kind of date drawn as described, groups counted as a query
//! would count them.

use kalamu_core::dated::TimeStep;
use kalamu_core::{DescriptionField, DocumentId, ProjectId};

use super::*;
use crate::{Timeline, TimelineGroup};

/// A project whose documents hold these dates, in order.
fn dated(f: &Fixture, dates: &[&str]) -> (ProjectId, Vec<DocumentId>) {
    let p = f.projects.create("Presse", "").unwrap().id;
    let files = (0..dates.len())
        .map(|i| f.file(&format!("{i}.pdf"), &i.to_string()))
        .collect();
    let docs = f.projects.add_documents(p, files, None).unwrap();
    for (doc, date) in docs.iter().zip(dates) {
        let description = [(DescriptionField::Date, (*date).to_string())].into();
        f.projects.describe_document(p, *doc, description).unwrap();
    }
    (p, docs)
}

/// The bars of a group, as `(start, certain, uncertain)`.
fn bars(t: &Timeline, series: usize) -> Vec<(i32, u32, u32)> {
    t.series[series]
        .bars
        .iter()
        .map(|b| (b.start, b.certain, b.uncertain))
        .collect()
}

#[test]
fn exact_inferred_ranged_and_missing_dates_are_kept_apart() {
    let f = fixture();
    let (p, _) = dated(
        &f,
        &[
            "12 mars 1957",
            "1957",
            "vers 1957",
            "March 1961",
            "1958-1963",
            "s.d.",
            "",
            "avant 1960",
        ],
    );
    let t = f.projects.timeline(p, &[], TimeStep::Year).unwrap();
    assert_eq!(bars(&t, 0), [(1957, 2, 1), (1961, 1, 0)]);
    let s = &t.series[0];
    assert_eq!(
        (s.documents, s.ranges.len(), s.undated.len(), s.unread.len()),
        (8, 1, 2, 1)
    );
    assert_eq!(t.span, Some((1957, 1963)));
    assert!((s.bars[0].share - 0.6).abs() < 1e-9);
    // A decade holds the years; the range runs over two of them.
    let t = f.projects.timeline(p, &[], TimeStep::Decade).unwrap();
    assert_eq!(bars(&t, 0), [(1950, 2, 1), (1960, 1, 0)]);
    assert_eq!(t.span, Some((1950, 1960)));
    let table = t.table();
    assert_eq!(table.rows[0], ["whole project", "1950-1959", "2", "1", "3"]);
    assert_eq!(table.rows.len(), 5);
}

/// A document in two collections counts in each; an empty collection draws nothing.
#[test]
fn a_collection_s_line_holds_its_documents() {
    let f = fixture();
    let (p, docs) = dated(&f, &["1957", "1957", "1960"]);
    let [letters, sermons, empty] = ["Letters", "Sermons", "Photographs"]
        .map(|name| f.projects.create_collection(p, name).unwrap().id);
    for (collection, held) in [(letters, &docs[..2]), (sermons, &docs[1..])] {
        f.projects.add_to_collection(p, collection, held).unwrap();
    }
    let groups = [letters, sermons, empty].map(|id| TimelineGroup::Collection { id });
    let t = f.projects.timeline(p, &groups, TimeStep::Year).unwrap();
    assert_eq!(bars(&t, 0), [(1957, 2, 0)]);
    assert_eq!(bars(&t, 1), [(1957, 1, 0), (1960, 1, 0)]);
    assert_eq!((t.series[2].documents, bars(&t, 2).len()), (0, 0));
}

#[test]
fn groups_give_the_counts_a_query_gives() {
    let f = fixture();
    let (p, docs) = dated(&f, &["1957", "1957", "1960", "?"]);
    f.projects.tag_documents(p, &docs[..3], "presse").unwrap();
    f.projects.tag_documents(p, &docs[1..2], "islam").unwrap();
    let tag = |name: &str| TimelineGroup::Tag { name: name.into() };
    let found = TimelineGroup::Documents {
        name: "hajj".into(),
        ids: vec![docs[2]],
    };
    let t = f
        .projects
        .timeline(p, &[tag("presse"), tag("islam"), found], TimeStep::Year)
        .unwrap();
    assert_eq!(bars(&t, 0), [(1957, 2, 0), (1960, 1, 0)]);
    assert_eq!(bars(&t, 1), [(1957, 1, 0)]);
    assert_eq!(bars(&t, 2), [(1960, 1, 0)]);
    assert_eq!(t.series[2].name.as_deref(), Some("hajj"));
    let nothing = f
        .projects
        .timeline(p, &[tag("autre")], TimeStep::Year)
        .unwrap();
    assert_eq!((nothing.span, nothing.series[0].documents), (None, 0));
}
