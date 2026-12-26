//! A volume fetched from a stand-in library on this computer: never a real one.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use wiremock::matchers::path;
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;
use crate::{Canvas, PageImage, Rights};

fn jpeg(tag: u8) -> Vec<u8> {
    vec![0xFF, 0xD8, 0xFF, 0xE0, tag, tag, tag]
}

fn service(base: &str, n: u32) -> ImageService {
    ImageService {
        id: format!("{base}/iiif/p{n}"),
        version: 2,
        level: Some(1),
        width: None,
        height: None,
        max_width: None,
        max_height: None,
        max_area: None,
        sizes: Vec::new(),
    }
}

fn volume(base: &str, pages: u32) -> Volume {
    Volume {
        address: format!("{base}/manifest.json"),
        version: 2,
        label: "Register".into(),
        summary: None,
        rights: Rights::default(),
        metadata: Vec::new(),
        offered: Vec::new(),
        pages: (1..=pages)
            .map(|n| Canvas {
                index: n,
                id: format!("{base}/canvas/{n}"),
                label: format!("f. {n}"),
                width: Some(6000),
                height: Some(6000),
                thumbnail: None,
                image: Some(PageImage {
                    resource: None,
                    format: None,
                    width: None,
                    height: None,
                    service: Some(service(base, n)),
                }),
                images: 1,
            })
            .collect(),
    }
}

#[test]
fn a_plan_asks_each_chosen_page_at_the_reading_size_within_the_servers_limits() {
    let v = volume("https://iiif.example.org", 4);
    let plan = FetchPlan::of(&v, &[2, 3], None);
    assert_eq!(
        plan.pages.iter().map(|p| p.index).collect::<Vec<_>>(),
        [2, 3]
    );
    assert_eq!(
        plan.pages[0].asked.url,
        "https://iiif.example.org/iiif/p2/full/3000,/0/default.jpg"
    );
    let limits = ImageService {
        max_width: Some(1500),
        ..service("https://iiif.example.org", 1)
    };
    let plan = FetchPlan::of(&v, &[], Some(&limits));
    assert_eq!(plan.pages.len(), 4);
    assert!(
        plan.pages
            .iter()
            .all(|p| p.asked.url.contains("/full/1500,/0/"))
    );
    // A service on another server keeps its own limits.
    let elsewhere = ImageService {
        id: "https://other.example.org/iiif/x".into(),
        ..limits
    };
    assert!(
        FetchPlan::of(&v, &[], Some(&elsewhere)).pages[0]
            .asked
            .url
            .contains("/full/3000,/0/")
    );
}

#[tokio::test]
async fn a_volume_is_kept_in_order_and_a_second_fetch_asks_only_what_is_missing() {
    let server = MockServer::start().await;
    let base = server.uri();
    for n in 1..=3u8 {
        Mock::given(path(format!("/iiif/p{n}/full/3000,/0/default.jpg")))
            .respond_with(ResponseTemplate::new(200).set_body_raw(jpeg(n), "image/jpeg"))
            .expect(1)
            .mount(&server)
            .await;
    }
    // The fourth page is refused once: the first fetch fails it, the second keeps it.
    Mock::given(path("/iiif/p4/full/3000,/0/default.jpg"))
        .respond_with(ResponseTemplate::new(403))
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path("/iiif/p4/full/3000,/0/default.jpg"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(jpeg(4), "image/jpeg"))
        .expect(1)
        .mount(&server)
        .await;
    let library = Library::for_tests();
    let dir = tempfile::tempdir().unwrap();
    let v = volume(&base, 4);
    let folder = folder_for(dir.path(), &v.address);
    let plan = FetchPlan::of(&v, &[], None);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let told = seen.clone();
    let first = fetch(&library, &plan, &folder, &StopSignal::default(), move |p| {
        told.lock().unwrap().push(p)
    })
    .await
    .unwrap();
    assert_eq!(
        first.pages.iter().map(|p| p.index).collect::<Vec<_>>(),
        [1, 2, 3]
    );
    assert_eq!(first.failed.len(), 1);
    assert_eq!(
        (first.failed[0].index, first.failed[0].error.as_str()),
        (4, "library.refused")
    );
    assert_eq!(
        seen.lock().unwrap().last().cloned(),
        Some(FetchProgress {
            done: 3,
            failed: 1,
            total: 4
        })
    );
    assert!(first.pages[0].path.ends_with("p0001.jpg"));
    assert_eq!(std::fs::read(&first.pages[1].path).unwrap(), jpeg(2));
    assert_eq!(
        first.pages[0].image,
        format!("{base}/iiif/p1/full/3000,/0/default.jpg")
    );

    // Started again, as after a restart: the three pages kept are not asked again.
    let second = fetch(&library, &plan, &folder, &StopSignal::default(), |_| {})
        .await
        .unwrap();
    assert_eq!(
        second.pages.iter().map(|p| p.index).collect::<Vec<_>>(),
        [1, 2, 3, 4]
    );
    assert!(second.failed.is_empty());
    assert_eq!(second.pages[0].fetched_at, first.pages[0].fetched_at);
    assert!(
        !folder.read_dir().unwrap().any(|e| e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .ends_with(".part"))
    );
}

#[tokio::test]
async fn a_page_changed_on_disk_is_fetched_again_and_a_stop_asks_nothing_more() {
    let server = MockServer::start().await;
    let base = server.uri();
    Mock::given(path("/iiif/p1/full/3000,/0/default.jpg"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(jpeg(1), "image/jpeg"))
        .expect(2)
        .mount(&server)
        .await;
    let library = Library::for_tests();
    let dir = tempfile::tempdir().unwrap();
    let v = volume(&base, 1);
    let folder = folder_for(dir.path(), &v.address);
    let plan = FetchPlan::of(&v, &[], None);
    let first = fetch(&library, &plan, &folder, &StopSignal::default(), |_| {})
        .await
        .unwrap();
    std::fs::write(&first.pages[0].path, b"damaged").unwrap();
    let again = fetch(&library, &plan, &folder, &StopSignal::default(), |_| {})
        .await
        .unwrap();
    assert_eq!(std::fs::read(&again.pages[0].path).unwrap(), jpeg(1));

    let stop = StopSignal::default();
    stop.stop();
    let v2 = volume(&base, 3);
    let plan2 = FetchPlan::of(&v2, &[2, 3], None);
    let stopped = fetch(
        &library,
        &plan2,
        &folder_for(dir.path(), "other"),
        &stop,
        |_| {},
    )
    .await
    .unwrap();
    assert!(stopped.stopped && stopped.pages.is_empty() && stopped.failed.is_empty());
}

#[tokio::test]
async fn a_stop_during_the_fetch_asks_no_page_waiting_its_turn_and_a_second_fetch_goes_on() {
    // Every page waits for its turn among the few at a time from the start: a stop raised once
    // the first page is in must keep the others from being asked, not only those not yet
    // started.
    const PAGES: u32 = 12;
    let server = MockServer::start().await;
    let base = server.uri();
    for n in 1..=PAGES {
        Mock::given(path(format!("/iiif/p{n}/full/3000,/0/default.jpg")))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_raw(jpeg(n as u8), "image/jpeg")
                    .set_delay(std::time::Duration::from_millis(150)),
            )
            .expect(1)
            .mount(&server)
            .await;
    }
    let library = Library::for_tests();
    let dir = tempfile::tempdir().unwrap();
    let v = volume(&base, PAGES);
    let folder = folder_for(dir.path(), &v.address);
    let plan = FetchPlan::of(&v, &[], None);
    let stop = StopSignal::default();
    let raise = stop.clone();
    let first = fetch(&library, &plan, &folder, &stop, move |p| {
        if p.done >= 1 {
            raise.stop();
        }
    })
    .await
    .unwrap();
    assert!(first.stopped);
    assert!(first.failed.is_empty());
    // The first page, and at most the others already sent with it.
    assert!(!first.pages.is_empty());
    assert!(
        first.pages.len() <= crate::fetch::AT_ONCE,
        "{}",
        first.pages.len()
    );

    // Fetched again: what was kept is not asked again (each page is asked once in all).
    let second = fetch(&library, &plan, &folder, &StopSignal::default(), |_| {})
        .await
        .unwrap();
    assert!(!second.stopped);
    assert_eq!(second.pages.len(), PAGES as usize);
}

#[tokio::test]
async fn a_size_refused_falls_back_to_the_whole_image_and_what_is_no_image_is_refused() {
    let server = MockServer::start().await;
    let base = server.uri();
    Mock::given(path("/iiif/p1/full/3000,/0/default.jpg"))
        .respond_with(ResponseTemplate::new(400))
        .mount(&server)
        .await;
    Mock::given(path("/iiif/p1/full/full/0/default.jpg"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(jpeg(9), "image/jpeg"))
        .mount(&server)
        .await;
    Mock::given(path("/iiif/p2/full/3000,/0/default.jpg"))
        .respond_with(ResponseTemplate::new(200).set_body_raw("<html>login</html>", "text/html"))
        .mount(&server)
        .await;
    Mock::given(path("/iiif/p2/full/full/0/default.jpg"))
        .respond_with(ResponseTemplate::new(200).set_body_raw("<html>login</html>", "text/html"))
        .mount(&server)
        .await;
    let library = Library::for_tests();
    let dir = tempfile::tempdir().unwrap();
    let v = volume(&base, 2);
    let plan = FetchPlan::of(&v, &[], None);
    let report = fetch(
        &library,
        &plan,
        &folder_for(dir.path(), &v.address),
        &StopSignal::default(),
        |_| {},
    )
    .await
    .unwrap();
    assert_eq!(report.pages.len(), 1);
    assert_eq!(
        report.pages[0].image,
        format!("{base}/iiif/p1/full/full/0/default.jpg")
    );
    assert_eq!(report.failed[0].error, "library.not_an_image");
    assert_eq!(
        report.failed[0].detail.as_deref(),
        Some("text/html"),
        "only the technical part, the sentence being the interface's"
    );
}

#[test]
fn an_errors_detail_is_its_technical_part_only() {
    assert_eq!(
        IiifError::Refused(403).detail().as_deref(),
        Some("HTTP 403")
    );
    assert_eq!(
        IiifError::NotFound(410).detail().as_deref(),
        Some("HTTP 410")
    );
    assert_eq!(IiifError::TooLarge(40).detail().as_deref(), Some("40 MB"));
    assert_eq!(IiifError::AddressLocal.detail(), None);
    assert_eq!(IiifError::Busy.detail(), None);
    assert_eq!(IiifError::NotAnImage(String::new()).detail(), None);
}

#[test]
fn each_manifest_has_a_folder_of_its_own() {
    let root = Path::new("data").join("libraries");
    let a = folder_for(&root, "https://iiif.example.org/a/manifest.json");
    let b = folder_for(&root, "https://iiif.example.org/b/manifest.json");
    assert_ne!(a, b);
    assert_eq!(
        a,
        folder_for(&root, "https://iiif.example.org/a/manifest.json")
    );
    assert_eq!(a.file_name().unwrap().len(), 16);
}

/// The library puts a cover before the pages already fetched, and a page there before is given
/// another image under the same canvas: every page an earlier job reads keeps its file, those
/// only moved are not asked again, and none is asked again the next time.
#[tokio::test]
async fn a_page_fetched_keeps_its_file_when_the_library_changes_the_volume() {
    let server = MockServer::start().await;
    let base = server.uri();
    // Each image is asked once in all, whatever the manifest does with it.
    for n in 1..=5u8 {
        Mock::given(path(format!("/iiif/p{n}/full/3000,/0/default.jpg")))
            .respond_with(ResponseTemplate::new(200).set_body_raw(jpeg(n), "image/jpeg"))
            .expect(1)
            .mount(&server)
            .await;
    }
    let library = Library::for_tests();
    let dir = tempfile::tempdir().unwrap();
    let before = volume(&base, 3);
    let folder = folder_for(dir.path(), &before.address);
    let fetched = async |volume: &Volume| {
        let plan = FetchPlan::of(volume, &[], None);
        let report = fetch(&library, &plan, &folder, &StopSignal::default(), |_| {}).await;
        let report = report.unwrap();
        assert!(report.failed.is_empty());
        report
            .pages
            .into_iter()
            .map(|page| {
                let bytes = std::fs::read(&page.path).unwrap();
                let file = Path::new(&page.path).file_name().unwrap();
                (page.canvas, file.to_string_lossy().into_owned(), bytes[4])
            })
            .collect::<Vec<_>>()
    };
    let canvas = |n: u32| format!("{base}/canvas/{n}");
    let first = fetched(&before).await;
    assert_eq!(first[0], (canvas(1), "p0001.jpg".into(), 1));

    // Canvas 5 is the new cover; canvas 3 now has the image 4.
    let mut after = volume(&base, 5);
    after.pages.remove(3);
    after.pages[2].image.as_mut().unwrap().service = Some(service(&base, 4));
    after.pages.rotate_right(1);
    for (page, index) in after.pages.iter_mut().zip(1..) {
        page.index = index;
    }
    let second = fetched(&after).await;
    let named = |n: u8, place: u32| {
        let sha256 = sha256_of(&jpeg(n));
        format!("p{place:04}-{}.jpg", &sha256[..12])
    };
    assert_eq!(
        second,
        [
            (canvas(5), named(5, 1), 5),
            (canvas(1), "p0001.jpg".into(), 1),
            (canvas(2), "p0002.jpg".into(), 2),
            (canvas(3), "p0004.jpg".into(), 4),
        ]
    );
    assert_eq!(fetched(&after).await, second);
    // What the first job was made on, still there as it was.
    for (_, file, image) in &first {
        assert_eq!(std::fs::read(folder.join(file)).unwrap(), jpeg(*image));
    }
}

/// A canvas named twice by a manifest is two pages, each with its file, however often it is
/// fetched.
#[tokio::test]
async fn a_canvas_named_twice_keeps_two_files() {
    let server = MockServer::start().await;
    let base = server.uri();
    Mock::given(path("/iiif/p1/full/3000,/0/default.jpg"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(jpeg(1), "image/jpeg"))
        .expect(2)
        .mount(&server)
        .await;
    let library = Library::for_tests();
    let dir = tempfile::tempdir().unwrap();
    let mut twice = volume(&base, 1);
    let mut again = twice.pages[0].clone();
    again.index = 2;
    twice.pages.push(again);
    let folder = folder_for(dir.path(), &twice.address);
    let plan = FetchPlan::of(&twice, &[], None);
    for _ in 0..2 {
        let report = fetch(&library, &plan, &folder, &StopSignal::default(), |_| {}).await;
        let pages = report.unwrap().pages;
        assert_eq!(pages.len(), 2);
        assert!(pages[0].path.ends_with("p0001.jpg"));
        assert!(pages[1].path.ends_with("p0002.jpg"));
    }
}

#[test]
fn one_image_is_known_at_any_size() {
    let of = |size: &str| format!("https://iiif.example.org/iiif/p1/full/{size}/0/default.jpg");
    assert!(same_image(&of("3000,"), &of("max")));
    assert!(!same_image(&of("max"), &of("max").replace("p1", "p2")));
    // Files a manifest names, with no service: each address its own.
    let (a, b) = ("https://example.org/a/1.jpg", "https://example.org/a/2.jpg");
    assert!(!same_image(a, b));
}
