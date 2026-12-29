#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use kalamu_core::{Preparation, PreparedPage};

use super::*;
use crate::{OpenSource, sample_odt, sample_pdf};

const A4: (f32, f32) = (595.0, 842.0);
const SPREAD: (f32, f32) = (1190.0, 842.0);

fn photo(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    image::DynamicImage::new_luma8(width, height)
        .write_to(&mut bytes, image::ImageFormat::Jpeg)
        .unwrap();
    bytes.into_inner()
}

/// A folder with a file of each kind, some that cannot be read, and one of no kind Kalamu reads.
fn folder() -> (tempfile::TempDir, Vec<PathBuf>) {
    let dir = tempfile::tempdir().unwrap();
    let files: [(&str, Vec<u8>); 9] = [
        ("issue.pdf", sample_pdf(&[A4, SPREAD], true)),
        ("not-a.pdf", b"no PDF at all".to_vec()),
        ("photo.jpg", photo(1600, 900)),
        ("not-a.jpg", b"no photograph".to_vec()),
        ("letter.txt", b"M\xe9dina, le 3 mars".to_vec()),
        ("essay.odt", sample_odt("Un texte.", "Une note.")),
        ("damaged.docx", b"no document".to_vec()),
        ("talk.mp3", b"no recording".to_vec()),
        ("program.exe", b"MZ".to_vec()),
    ];
    let paths = files.map(|(name, bytes)| {
        let path = dir.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    });
    (dir, paths.to_vec())
}

fn kinds(warnings: Vec<InputWarning>) -> Vec<WarningKind> {
    warnings.into_iter().map(|w| w.kind).collect()
}

#[test]
fn files_looked_at_together_are_what_each_is_alone_in_their_order() {
    let (_dir, mut paths) = folder();
    paths.push(_dir.path().join("gone.pdf"));
    let together = inspect_all(&paths, None, |_| {});
    assert_eq!(together.len(), paths.len());
    for (path, together) in paths.iter().zip(together) {
        let name = path.display();
        let alone = match inspect(path, None) {
            Ok(alone) => alone,
            Err(refused) => {
                assert_eq!(together.unwrap_err().to_string(), refused.to_string());
                continue;
            }
        };
        let (mut source, warnings) = together.unwrap();
        assert!(warnings.iter().all(|w| w.source_id == source.id), "{name}");
        source.id = alone.id;
        assert_eq!(source, alone, "{name}");
        assert_eq!(source.sha256, hash_file(path).unwrap(), "{name}");
        assert_eq!(
            source.read_as,
            crate::text_reading(source.kind, path),
            "{name}"
        );
        // What the file opened again says; of a recording, only what its adding hears.
        if source.kind != InputKind::Audio {
            let opened = OpenSource::open(&source, None).map(|open| open.warnings(source.id));
            assert_eq!(kinds(warnings), kinds(opened.unwrap_or_default()), "{name}");
        }
    }
}

#[test]
fn what_a_file_says_of_itself_is_told_as_it_is_added() {
    let (_dir, paths) = folder();
    let told: Vec<_> = inspect_all(&paths, None, |_| {})
        .into_iter()
        .map(|added| added.map(|(source, warnings)| (source, kinds(warnings))))
        .collect();
    let (issue, warnings) = told[0].as_ref().unwrap();
    assert_eq!((issue.page_count, issue.dense_pages), (Some(2), Some(0)));
    let spread = WarningKind::DoublePageSpread { pages: vec![2] };
    let text = WarningKind::HasTextLayer { pages_with_text: 2 };
    assert_eq!(*warnings, [spread, text]);
    assert!(matches!(told[1], Err(MediaError::Pdf(_))));
    let (unread, warnings) = told[3].as_ref().unwrap();
    assert_eq!((unread.page_count, warnings.as_slice()), (None, &[][..]));
    assert_eq!(told[4].as_ref().unwrap().1, [WarningKind::NotUtf8]);
    assert_eq!(
        told[6].as_ref().unwrap().0.read_as,
        Some(TextReading::WordInFull),
        "a damaged file is read in full once it is replaced"
    );
    assert!(matches!(told[8], Err(MediaError::UnsupportedKind)));
}

#[test]
fn a_photograph_is_checked_as_its_preparation_has_it_read() {
    let (_dir, paths) = folder();
    let spread = |added: Vec<Result<(SourceFile, Vec<InputWarning>), MediaError>>| {
        let (source, warnings) = added.into_iter().next().unwrap().unwrap();
        let spread = |kind: &WarningKind| matches!(kind, WarningKind::DoublePageSpread { .. });
        (source.prepared.len(), kinds(warnings).iter().any(spread))
    };
    let photo = &paths[2..3];
    assert_eq!(spread(inspect_all(photo, None, |_| {})), (0, true));
    let turned = |source: &mut SourceFile| {
        source.prepared = vec![PreparedPage {
            sha256: source.sha256.clone(),
            frame: 1,
            preparation: Preparation {
                turns: 1,
                ..Preparation::default()
            },
            by_file: false,
        }];
    };
    assert_eq!(spread(inspect_all(photo, None, turned)), (1, false));
}

#[test]
fn a_file_a_library_stops_on_is_refused_alone() {
    let (_dir, paths) = folder();
    let stops = |source: &mut SourceFile| assert_ne!(source.file_name, "photo.jpg", "stopped");
    let added = inspect_all(&paths[..5], None, stops);
    assert!(added[0].is_ok() && added[3].is_ok() && added[4].is_ok());
    assert!(matches!(&added[2], Err(MediaError::Read { path, .. }) if path.ends_with("photo.jpg")));
}
