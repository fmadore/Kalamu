//! One document made of two files of one job, as merging their two documents leaves it: the same
//! set-up read both, so only the file tells their results apart.

use super::*;

/// What each file's page says: the same words but one.
const READ: [&str; 2] = [
    "The river rose in August and took the market's bridge.",
    "The river rose in October and took the market's bridge.",
];

/// The document kept, its two files in the order the job holds them. `turned` gives the job the
/// files in the other order of their identifiers.
fn merged(f: &Fixture, turned: bool) -> [SourceFile; 2] {
    let mut files = [
        f.document("recto.jpg", InputKind::Image),
        f.document("verso.jpg", InputKind::Image),
    ];
    files.sort_by_key(|(_, source)| source.id);
    if turned {
        files.reverse();
    }
    let [(kept, first), (gone, second)] = files;
    let sources = vec![first.clone(), second.clone()];
    let job = f.job_over(Task::TextExtraction, sources, &["Gemini"], None);
    // The second file is read first: what is read when is no order of its own.
    for (source, text) in [(&second, READ[1]), (&first, READ[0])] {
        f.read(&job, &(kept, source.clone()), &[&[page(text)]]);
    }
    f.store.delete_document(gone).unwrap();
    [first, second]
}

#[test]
fn each_file_s_matches_open_their_own_file() {
    for turned in [false, true] {
        let f = Fixture::new();
        let files = merged(&f, turned);
        let view = f.find(&request("river rose in"));
        assert_eq!((view.matches, view.documents_matched), (2, 1));
        let results = &view.documents[0].results;
        assert_eq!(results.len(), 2, "one for each file");
        for ((result, file), text) in results.iter().zip(&files).zip(READ) {
            assert_eq!(result.source_id, file.id);
            assert_eq!(result.file_name, file.file_name);
            let [hit] = result.hits.as_slice() else {
                panic!("one match a file");
            };
            // The same page and the same match of the words: only the file differs.
            assert_eq!((hit.index, hit.nth), (0, 0));
            assert_eq!(format!("{}{}{}", hit.before, hit.words, hit.after), text);
        }
    }
}

#[test]
fn each_file_s_passages_name_their_own_file() {
    let f = Fixture::new();
    let files = merged(&f, false);
    f.prepare();
    let view = f.by_meaning(&meaning::ask("the river in October"));
    let [document] = view.documents.as_slice() else {
        panic!("one document");
    };
    // The closest first, whichever file holds it.
    let read: Vec<_> = document
        .passages
        .iter()
        .map(|p| (p.source_id, p.file_name.as_str(), p.hit.words.as_str()))
        .collect();
    let of = |i: usize| (files[i].id, files[i].file_name.as_str(), READ[i]);
    assert_eq!(read, [of(1), of(0)]);
}
