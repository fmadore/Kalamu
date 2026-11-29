//! Recorded manifests, written by hand to the standards' shapes and modelled on what libraries
//! serve (`fixtures/`): no descriptive text of a real manifest, no request to a library.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use kalamu_core::DescriptionField;

use super::*;
use crate::image::READING_EDGE;

fn fixture(name: &str) -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn langs(l: &[&str]) -> Vec<String> {
    l.iter().map(|s| s.to_string()).collect()
}

fn volume(name: &str, address: &str, l: &[&str]) -> Volume {
    match read(&fixture(name), address, &langs(l)).unwrap() {
        LibraryRead::Volume(v) => v,
        LibraryRead::Collection(c) => panic!("a collection: {c:?}"),
    }
}

fn collection(name: &str, l: &[&str]) -> LibraryCollection {
    match read(&fixture(name), "https://x.example.org/c", &langs(l)).unwrap() {
        LibraryRead::Collection(c) => c,
        LibraryRead::Volume(v) => panic!("a volume: {v:?}"),
    }
}

fn offered(v: &Volume, field: DescriptionField) -> Option<(&str, &str)> {
    v.offered
        .iter()
        .find(|o| o.field == field)
        .map(|o| (o.value.as_str(), o.from.as_str()))
}

/// Presentation 2.1, as a national library serves a manuscript: Image API 1.1 services named in
/// `http`, metadata in English labels with HTML in the values, a canvas with a detail painted
/// over part of it, a choice of images.
#[test]
fn a_presentation_2_manuscript_is_read_page_by_page() {
    let address = "https://iiif.library.example.org/iiif/ark:/99999/btv1b0000001/manifest.json";
    let v = volume("p2-manuscript.json", address, &["fr"]);
    assert_eq!(v.version, 2);
    assert_eq!(v.address, address);
    assert_eq!(v.label, "Correspondance d'un poste de traite, 1891-1893");
    assert_eq!(
        v.summary.as_deref(),
        Some("Recueil factice de lettres, copie de travail.")
    );
    assert_eq!(
        v.rights.licence.as_deref(),
        Some("https://creativecommons.org/publicdomain/mark/1.0/")
    );
    assert_eq!(
        v.rights.statement.as_ref().map(|s| s.value.as_str()),
        Some("Bibliothèque exemple")
    );
    let labels: Vec<&str> = v.pages.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(labels, ["NP", "f. 1r", "f. 1v"]);
    assert_eq!(
        v.pages.iter().map(|p| p.index).collect::<Vec<_>>(),
        [1, 2, 3]
    );
    let language = v.metadata.iter().find(|p| p.label == "Language").unwrap();
    assert_eq!(language.value, "français");

    // The first page: the Image API 1.1 service, asked at the reading size in `native` quality.
    let first = &v.pages[0];
    assert_eq!(first.images, 1);
    assert_eq!(
        first.thumbnail.as_deref(),
        Some("https://iiif.library.example.org/ark:/99999/btv1b0000001/f1.thumbnail")
    );
    let service = first.image.as_ref().unwrap().service.as_ref().unwrap();
    assert_eq!(service.version, 1);
    assert_eq!(
        service.reading(Some((4800, 6400)), READING_EDGE).url,
        "http://iiif.library.example.org/iiif/ark:/99999/btv1b0000001/f1/full/2250,/0/native.jpg"
    );

    // Two images, a detail over part of the canvas and the page: the page is read.
    let second = &v.pages[1];
    assert_eq!(second.images, 2);
    assert!(
        second
            .image
            .as_ref()
            .unwrap()
            .resource
            .as_deref()
            .unwrap()
            .ends_with("/f2/full/full/0/native.jpg")
    );

    // A choice: its default, with the largest width the service allows.
    let third = &v.pages[2];
    let service = third.image.as_ref().unwrap().service.as_ref().unwrap();
    assert_eq!(
        (service.version, service.level, service.max_width),
        (2, Some(1), Some(2000))
    );
    assert!(
        service
            .reading(Some((4800, 6400)), READING_EDGE)
            .url
            .contains("/full/2000,/0/default.jpg")
    );

    assert_eq!(
        offered(&v, DescriptionField::Shelfmark),
        Some(("Nouv. acq. fr. 0000", "Shelfmark"))
    );
    assert_eq!(
        offered(&v, DescriptionField::Repository),
        Some((
            "Bibliothèque exemple, Département des manuscrits",
            "Repository"
        ))
    );
    assert_eq!(
        offered(&v, DescriptionField::Date),
        Some(("1891-1893", "Date"))
    );
    assert_eq!(
        offered(&v, DescriptionField::Creator),
        Some(("Anonyme", "Creator"))
    );
    assert_eq!(
        offered(&v, DescriptionField::Rights),
        Some((
            "Bibliothèque exemple https://creativecommons.org/publicdomain/mark/1.0/",
            "rights"
        ))
    );
    assert_eq!(
        offered(&v, DescriptionField::Url),
        Some((address, "address"))
    );
    // In the description's order.
    let order: Vec<DescriptionField> = v.offered.iter().map(|o| o.field).collect();
    let mut sorted = order.clone();
    sorted.sort_by_key(|f| DescriptionField::ALL.iter().position(|a| a == f));
    assert_eq!(order, sorted);
}

/// Presentation 3.0, as a university library serves a manuscript: labels in English and
/// French, a version 2 image service (`@id`, `@type`) inside the version 3 manifest, a required
/// statement and a provider, a canvas without a label, a choice, a detail with a selector, a
/// comment that paints nothing, and a range among the items.
#[test]
fn a_presentation_3_manuscript_is_read_in_the_researchers_language() {
    let address = "https://iiif.college.example.ac.uk/iiif/manifest/0a1b2c3d-0000-4000-8000-000000000001.json";
    let v = volume("p3-register.json", address, &["fr"]);
    assert_eq!(v.version, 3);
    assert_eq!(v.label, "Registre d'un poste administratif, 1904");
    let labels: Vec<&str> = v.pages.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(
        labels,
        ["Plat supérieur", "2", "fol. 1v"],
        "a range is not a page"
    );
    let english = volume("p3-register.json", address, &["en"]);
    assert_eq!(english.pages[0].label, "Front cover");
    assert_eq!(english.label, "Register of a district office, 1904");

    let cover = &v.pages[0];
    let service = cover.image.as_ref().unwrap().service.as_ref().unwrap();
    assert_eq!((service.version, service.level), (2, Some(1)));
    assert_eq!(
        cover.thumbnail.as_deref(),
        Some("https://iiif.college.example.ac.uk/iiif/image/i-0001/full/,240/0/default.jpg")
    );
    assert_eq!(
        service.reading(Some((5000, 7000)), READING_EDGE).url,
        "https://iiif.college.example.ac.uk/iiif/image/i-0001/full/2142,/0/default.jpg"
    );

    let choice = v.pages[1].image.as_ref().unwrap();
    assert_eq!(
        choice.service.as_ref().unwrap().id,
        "https://iiif.college.example.ac.uk/iiif/3/i-0002"
    );

    let detailed = &v.pages[2];
    assert_eq!(detailed.images, 2, "the comment paints nothing");
    assert_eq!(
        detailed
            .image
            .as_ref()
            .unwrap()
            .service
            .as_ref()
            .unwrap()
            .id,
        "https://iiif.college.example.ac.uk/iiif/3/i-0003"
    );

    assert_eq!(
        v.rights.licence.as_deref(),
        Some("http://creativecommons.org/licenses/by-nc/4.0/")
    );
    let statement = v.rights.statement.as_ref().unwrap();
    assert_eq!(statement.label, "Terms of Use");
    assert!(
        statement
            .value
            .starts_with("Photo: © Example College Library.")
    );

    assert_eq!(
        offered(&v, DescriptionField::Shelfmark),
        Some(("MS. Example. c. 1", "Shelfmark"))
    );
    assert_eq!(
        offered(&v, DescriptionField::Repository),
        Some(("Example College Library", "Holding Institution"))
    );
    // Recognised by its French label, shown in French.
    assert_eq!(offered(&v, DescriptionField::Date), Some(("1904", "Date")));
    assert_eq!(offered(&v, DescriptionField::Creator), None);
    let physical = v
        .metadata
        .iter()
        .find(|p| p.label == "Physical Description")
        .unwrap();
    assert_eq!(physical.value, "Paper, 3 folios.");
}

/// Presentation 3.0 as a digital archive serves a printed item: lower-case metadata labels,
/// image services whose address carries encoded slashes, a page given only as a file, and a
/// static (level 0) service listing its sizes.
#[test]
fn an_archives_item_keeps_its_service_addresses_and_static_pages() {
    let address = "https://iiif.archive.example.org/iiif/3/missionreport1912/manifest.json";
    let v = volume("p3-archive-item.json", address, &["en"]);
    assert_eq!(v.label, "Annual report of a mission station, 1912");
    assert_eq!(v.pages.len(), 3);
    let first = v.pages[0].image.as_ref().unwrap().service.as_ref().unwrap();
    let asked = first.reading(Some((2400, 3600)), READING_EDGE).url;
    assert_eq!(
        asked,
        "https://iiif.archive.example.org/image/iiif/3/missionreport1912%2fmissionreport1912_jp2.zip%2fmissionreport1912_jp2%2fmissionreport1912_0000.jp2/full/2000,/0/default.jpg"
    );
    assert_eq!(
        crate::address::library_address(&asked).map(|u| u.to_string()),
        Ok(asked.clone())
    );

    let file = v.pages[1].image.as_ref().unwrap();
    assert!(file.service.is_none());
    assert_eq!(
        file.resource.as_deref(),
        Some("https://iiif.archive.example.org/static/missionreport1912_0001.png")
    );
    assert_eq!(v.pages[1].thumbnail, None);

    let fixed = v.pages[2].image.as_ref().unwrap().service.as_ref().unwrap();
    assert_eq!(fixed.level, Some(0));
    assert_eq!(
        fixed.reading(None, READING_EDGE).url,
        "https://iiif.archive.example.org/static/p2/full/1200,1800/0/default.jpg"
    );

    assert_eq!(
        offered(&v, DescriptionField::Shelfmark),
        Some(("BV-0000", "call number"))
    );
    assert_eq!(
        offered(&v, DescriptionField::Creator),
        Some(("A mission society", "creator"))
    );
    assert_eq!(offered(&v, DescriptionField::Date), Some(("1912", "date")));
    assert_eq!(
        offered(&v, DescriptionField::Rights),
        Some(("http://rightsstatements.org/vocab/NoC-US/1.0/", "rights"))
    );
}

/// A work in several volumes, as a collection of manifests, in both versions: each volume
/// once, in order, a collection within it marked as one, anything else left out.
#[test]
fn a_work_in_several_volumes_is_a_collection_to_choose_from() {
    let c3 = collection("p3-collection.json", &["fr"]);
    assert_eq!(c3.version, 3);
    assert_eq!(
        c3.label,
        "Rapports annuels d'une station missionnaire, 1910-1912"
    );
    let parts: Vec<(&str, bool)> = c3
        .parts
        .iter()
        .map(|p| (p.label.as_str(), p.collection))
        .collect();
    assert_eq!(
        parts,
        [
            ("1910", false),
            ("1911", false),
            ("1912 (fr)", false),
            ("Maps", true),
            (
                "https://iiif.archive.example.org/iiif/3/missionreport1913/manifest.json",
                false
            )
        ]
    );
    assert_eq!(
        c3.rights.statement.as_ref().map(|s| s.value.as_str()),
        Some("A university library")
    );

    let c2 = collection("p2-collection.json", &["en"]);
    assert_eq!(c2.version, 2);
    let parts: Vec<(&str, bool)> = c2
        .parts
        .iter()
        .map(|p| (p.label.as_str(), p.collection))
        .collect();
    assert_eq!(
        parts,
        [
            ("Volume 1", false),
            ("Volume 2", false),
            ("Volume 3", false),
            ("Planches", true)
        ]
    );
}

#[test]
fn what_is_not_a_manifest_is_refused_plainly() {
    let l = langs(&["en"]);
    assert_eq!(
        read(b"<html>Not found</html>", "https://x.example.org", &l),
        Err(IiifError::NotAManifest)
    );
    assert_eq!(
        read(br#"{"@type": "sc:Canvas"}"#, "https://x.example.org", &l),
        Err(IiifError::NotAManifest)
    );
    assert_eq!(
        read(
            br#"{"@context": "http://iiif.io/api/presentation/3/context.json", "type": "Manifest", "items": []}"#,
            "https://x.example.org",
            &l
        ),
        Err(IiifError::NoPages)
    );
    let many: Vec<serde_json::Value> = (0..=MAX_CANVASES)
        .map(|i| serde_json::json!({"id": format!("https://x.example.org/c{i}"), "type": "Canvas"}))
        .collect();
    let huge = serde_json::json!({"type": "Manifest", "items": many});
    assert_eq!(
        read(huge.to_string().as_bytes(), "https://x.example.org", &l),
        Err(IiifError::TooManyPages(MAX_CANVASES + 1))
    );
}
