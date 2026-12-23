//! Tesseract's tests: what its table of words is read as, and a real page.

use super::*;
use kalamu_core::LanguageCode;

/// Results are cached under [`MODEL`], which holds neither the engine's version nor the
/// language data's revision: a pinned `kreuzberg-tesseract` bumped by Dependabot, or a new
/// `tessdata_best` commit, would otherwise reuse pages read by the old one. When this fails,
/// decide whether the new one reads differently; if it may, give the model a new id (here
/// and in the catalogue) so earlier results stay theirs, then update the values below.
#[test]
fn a_new_engine_or_language_data_is_a_decision_about_the_model_id() {
    assert_eq!(
        (MODEL, DATA_REVISION, Tesseract::version().as_str()),
        ("tesseract-5", "tessdata_best@e12c65a", "5.5.2")
    );
}

/// Two paragraphs, the first of two lines, as Tesseract writes them; a non-word row with
/// confidence -1 and an empty word are left out.
const TSV: &str = "1\t1\t0\t0\t0\t0\t0\t0\t1000\t2000\t-1\t\n\
2\t1\t1\t0\t0\t0\t100\t100\t800\t300\t-1\t\n\
3\t1\t1\t1\t0\t0\t100\t100\t800\t120\t-1\t\n\
4\t1\t1\t1\t1\t0\t100\t100\t600\t50\t-1\t\n\
5\t1\t1\t1\t1\t1\t100\t100\t250\t50\t96.5\tDakar,\n\
5\t1\t1\t1\t1\t2\t380\t100\t60\t50\t91\tle\n\
4\t1\t1\t1\t2\t0\t100\t170\t500\t50\t-1\t\n\
5\t1\t1\t1\t2\t1\t100\t170\t200\t50\t88\t3\n\
5\t1\t1\t1\t2\t2\t320\t170\t180\t50\t80\t\n\
3\t1\t1\t2\t0\t0\t100\t300\t800\t60\t-1\t\n\
4\t1\t1\t2\t1\t0\t100\t300\t800\t60\t-1\t\n\
5\t1\t1\t2\t1\t1\t100\t300\t400\t60\t95\tRéception\n";

#[test]
fn the_tsv_becomes_paragraphs_lines_and_words_in_page_fractions() {
    let (text, regions) = layout(TSV, 1000, 2000);
    assert_eq!(text, "Dakar, le\n3\n\nRéception");
    assert_eq!(regions.len(), 2);
    let first = &regions[0];
    assert_eq!((first.x, first.y, first.width), (0.1, 0.05, 0.8));
    assert_eq!(first.lines.len(), 2);
    let word = &first.lines[0].words[0];
    assert_eq!(word.text, "Dakar,");
    assert_eq!(
        (word.x, word.y, word.width, word.height),
        (0.1, 0.05, 0.25, 0.025)
    );
    assert_eq!(word.confidence, Some(0.965));
    assert_eq!(regions[1].text, "Réception");
}

/// Deleting language data in Settings releases the idle engines that loaded it, and is not
/// refused as in use: idle engines hold no lease.
#[test]
fn deleting_language_data_releases_its_idle_engines_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let tesseract = Tesseract::new(ModelManager::new(
        dir.path().to_owned(),
        &tessdata::TESSDATA,
    ));
    let idle = |key: &str, files: Vec<&'static str>| {
        lock(&tesseract.inner.idle).put(key.into(), files, TesseractAPI::new().unwrap())
    };
    assert!(idle("fra", vec!["tesseract-fra"]).is_empty());
    assert!(idle("eng", vec!["tesseract-eng"]).is_empty());
    assert!(tesseract.data().list().iter().all(|status| !status.in_use));
    // Through a clone, as the app's Settings hold one.
    tesseract.data().clone().remove("tesseract-fra").unwrap();
    let mut pool = lock(&tesseract.inner.idle);
    assert!(pool.take("fra").is_none());
    assert!(pool.take("eng").is_some());
}

/// A PDF page as `kalamu-media` draws it for Tesseract.
fn drawn(size: (f32, f32)) -> kalamu_core::PreparedInput {
    let pdf = kalamu_media::sample_pdf(&[size], true);
    let source =
        kalamu_media::OpenSource::Pdf(Box::new(kalamu_media::PdfSource::from_bytes(&pdf).unwrap()));
    source
        .prepare(&kalamu_core::PieceRef::page(1), &["image/png"], "p")
        .unwrap()
}

/// The PNG without its ancillary chunks (`pHYs`, `tEXt`): the page as drawn before the
/// resolution was written into it.
fn without_ancillary_chunks(png: &[u8]) -> Vec<u8> {
    let mut out = png[..8].to_vec();
    let mut at = 8;
    while at + 12 <= png.len() {
        let length = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
        let critical = png[at + 4].is_ascii_uppercase();
        if critical {
            out.extend_from_slice(&png[at..at + 12 + length]);
        }
        at += 12 + length;
    }
    out
}

fn sent(input: &kalamu_core::PreparedInput) -> Vec<RequestSetting> {
    let tesseract = Tesseract::new(ModelManager::new(".".into(), &tessdata::TESSDATA));
    let languages = LanguageChoice::Explicit(vec![LanguageCode::new("fr")]);
    let options = kalamu_core::SetupOptions::default();
    let stop = kalamu_core::StopSignal::default();
    tesseract.sent_settings(
        &ProcessRequest {
            questions: None,
            task: Task::TextExtraction,
            model: MODEL,
            prompt: "",
            user_prompt: "",
            input,
            languages: &languages,
            options: &options,
            tuning: &Tuning::default(),
            analysis: None,
            stop: &stop,
        },
        false,
    )
}

fn resolution(settings: &[RequestSetting]) -> Option<&str> {
    settings
        .iter()
        .find(|s| s.name == PAGE_RESOLUTION)
        .map(|s| s.value.as_str())
}

/// Each PDF page's record says the resolution it was drawn at: 300 dpi for a page of normal
/// size, less for a poster drawn 7,000 pixels on its longest side. An image that was not
/// drawn from a PDF, a scan with its own resolution tag included, records none.
#[test]
fn the_record_of_a_pdf_page_says_the_resolution_it_was_drawn_at() {
    let a4 = drawn((595.0, 842.0));
    assert_eq!(resolution(&sent(&a4)), Some("300 dpi"));
    let poster = drawn((2000.0, 1000.0));
    assert_eq!(resolution(&sent(&poster)), Some("252 dpi"));
    let scan = kalamu_core::PreparedInput {
        bytes: without_ancillary_chunks(&a4.bytes).into(),
        ..a4.clone()
    };
    assert_eq!(resolution(&sent(&scan)), None);
    let mut tagged = image::DynamicImage::new_luma8(8, 8);
    tagged.invert();
    let mut png = Vec::new();
    tagged
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    assert_eq!(drawn_resolution(&png), None);
    assert_eq!(drawn_resolution(b"\xFF\xD8\xFF\xE0 a JPEG"), None);
}

/// What Tesseract is given is the same as before the drawn page stated its resolution:
/// the same grey levels, width and height, and no resolution of its own (the engine is
/// never told one, so it estimates as it always did).
#[test]
fn tesseract_is_given_the_same_page_as_before() {
    for size in [(595.0, 842.0), (2000.0, 1000.0)] {
        let page = drawn(size);
        let now = decode(&page.bytes).unwrap();
        let before = decode(&without_ancillary_chunks(&page.bytes)).unwrap();
        assert_eq!((now.width, now.height), (before.width, before.height));
        assert!(now.pixels == before.pixels, "{size:?}");
    }
}

#[test]
fn pages_are_read_side_by_side_leaving_a_core_free() {
    assert_eq!(max_engines(1), 1);
    assert_eq!(max_engines(2), 1);
    assert_eq!(max_engines(4), 3);
    assert_eq!(max_engines(16), 4);
}

#[test]
fn the_catalogue_matches_what_tesseract_can_do() {
    let catalog = kalamu_catalog::Catalog::bundled();
    let model = catalog
        .model(&ProviderId::new(TESSERACT_ID), MODEL)
        .unwrap();
    let kalamu_catalog::LanguageSupport::List(listed) = &model.languages else {
        panic!("Tesseract lists its languages");
    };
    let mut listed: Vec<&str> = listed.iter().map(LanguageCode::as_str).collect();
    let mut readable: Vec<&str> = tessdata::languages().collect();
    listed.sort_unstable();
    readable.sort_unstable();
    assert_eq!(listed, readable);
    assert!(!model.detects_language && model.layout && !model.accepts_prompt);
    let tesseract = Tesseract::new(ModelManager::new(".".into(), &tessdata::TESSDATA));
    for input in &model.inputs {
        assert!(
            tesseract
                .accepted_inputs(Task::TextExtraction)
                .contains(&input.as_str())
        );
    }
}

#[test]
fn the_language_must_be_named_and_its_data_installed() {
    let dir = tempfile::tempdir().unwrap();
    let tesseract = Tesseract::new(ModelManager::new(
        dir.path().to_owned(),
        &tessdata::TESSDATA,
    ));
    assert!(matches!(
        tesseract.check_ready(MODEL, &LanguageChoice::Auto),
        Err(ProviderError::InvalidRequest(_))
    ));
    let french = LanguageChoice::Explicit(vec![LanguageCode::new("fr")]);
    assert_eq!(
        tesseract.check_ready(MODEL, &french),
        Err(ProviderError::NotInstalled("tesseract-fra".into()))
    );
    let mixed = LanguageChoice::Explicit(vec![
        LanguageCode::new("fr"),
        LanguageCode::new("mos"),
        LanguageCode::new("ha"),
    ]);
    assert_eq!(names(&data_for(&mixed).unwrap()), "fra+Latin");
}

/// A real page through the real engine, when the language data is at hand:
/// `TESSERACT_SMOKE_DATA` names a folder holding `fra.traineddata` and `eng.traineddata`
/// from the pinned revision.
#[tokio::test]
async fn smoke_reads_a_printed_page() {
    let Ok(dir) = std::env::var("TESSERACT_SMOKE_DATA") else {
        return;
    };
    let tesseract = Tesseract::new(ModelManager::new(dir.into(), &tessdata::TESSDATA));
    let languages =
        LanguageChoice::Explicit(vec![LanguageCode::new("fr"), LanguageCode::new("en")]);
    tesseract.check_ready(MODEL, &languages).unwrap();
    let page = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../samples/bulletin-page.jpg"
    ))
    .unwrap();
    let input = kalamu_core::PreparedInput {
        piece: kalamu_core::PieceRef::page(1),
        mime: "image/jpeg".into(),
        bytes: page.into(),
        file_name: "bulletin-p1.jpg".into(),
    };
    let options = kalamu_core::SetupOptions::default();
    let stop = kalamu_core::StopSignal::default();
    let output = tesseract
        .process(
            &ApiKey::new(""),
            ProcessRequest {
                questions: None,
                task: Task::TextExtraction,
                model: MODEL,
                prompt: "",
                user_prompt: "",
                input: &input,
                languages: &languages,
                options: &options,
                tuning: &Tuning::default(),
                analysis: None,
                stop: &stop,
            },
        )
        .await
        .unwrap();
    assert!(output.text.contains("BULLETIN"), "{}", output.text);
    assert!(output.regions.iter().all(|r| !r.lines.is_empty()));
}
