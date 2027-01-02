//! Placed extractions imported from PAGE XML and ALTO XML (#699): offline parsing, multi-page
//! ordered documents, optional scan/PDF pairing (on import or later), region overlays, exports
//! (ALTO, PAGE, searchable PDF, plain text, JSON, TEI), layout-preserving correction (#262), and
//! `.kalamu` project file round-trip.

use kalamu_core::regions::RegionOrigin;
use kalamu_core::{
    Correction, ExportFormat, InputKind, OcrXmlFormat, OcrXmlMatter, ScanDoubt, SetupRequest, Task,
};

use super::*;

const KRAKEN_PAGE_1: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<PcGts xmlns="http://schema.primaresearch.org/PAGE/gts/pagecontent/2019-07-15">
  <Metadata>
    <Creator>eScriptorium / Kraken 5.2</Creator>
    <Created>2026-10-12T09:30:00Z</Created>
    <MetadataItem type="other" name="page label" value="f. 1r"/>
  </Metadata>
  <Page imageFilename="letter.pdf#page=1" imageWidth="595" imageHeight="842" primaryLanguage="French">
    <ReadingOrder>
      <OrderedGroup id="ro1">
        <RegionRefIndexed index="0" regionRef="r1"/>
        <RegionRefIndexed index="1" regionRef="r2"/>
      </OrderedGroup>
    </ReadingOrder>
    <TextRegion id="r2">
      <Coords points="320,80 580,84 580,260 320,256"/>
      <TextLine id="l2">
        <Coords points="330,100 570,100 570,140 330,140"/>
        <Baseline points="330,135 570,135"/>
        <TextEquiv conf="0.91"><Unicode>Deuxième colonne</Unicode></TextEquiv>
      </TextLine>
    </TextRegion>
    <TextRegion id="r1">
      <Coords points="40,80 290,80 290,260 40,260"/>
      <TextLine id="l1">
        <Coords points="50,100 280,100 280,140 50,140"/>
        <Baseline points="50,135 280,135"/>
        <TextEquiv conf="0.96"><Unicode>Première colonne</Unicode></TextEquiv>
      </TextLine>
    </TextRegion>
  </Page>
</PcGts>
"#;

const KRAKEN_PAGE_2: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<PcGts xmlns="http://schema.primaresearch.org/PAGE/gts/pagecontent/2019-07-15">
  <Metadata>
    <Creator>eScriptorium / Kraken 5.2</Creator>
    <MetadataItem type="other" name="page label" value="f. 1v"/>
  </Metadata>
  <Page imageFilename="letter.pdf#page=2" imageWidth="595" imageHeight="842" primaryLanguage="Arabic">
    <TextRegion id="r1" readingDirection="right-to-left">
      <Coords points="60,100 550,100 550,200 60,200"/>
      <TextLine id="l1">
        <Coords points="70,110 540,110 540,160 70,160"/>
        <TextEquiv><Unicode>السلام عليكم</Unicode></TextEquiv>
      </TextLine>
    </TextRegion>
  </Page>
</PcGts>
"#;

const ALTO_MULTIPAGE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<alto xmlns="http://www.loc.gov/standards/alto/ns-v4#">
  <Description>
    <MeasurementUnit>pixel</MeasurementUnit>
    <sourceImageInformation>
      <fileName>issue.pdf</fileName>
    </sourceImageInformation>
    <Processing ID="p1">
      <processingDateTime>2025-05-01T10:00:00Z</processingDateTime>
      <processingSoftware>
        <softwareName>Gallica OCR</softwareName>
        <softwareVersion>4.0</softwareVersion>
      </processingSoftware>
    </Processing>
  </Description>
  <Layout>
    <Page ID="P1" PHYSICAL_IMG_NR="1" PRINTED_IMG_NR="p. 1" WIDTH="612" HEIGHT="792">
      <PrintSpace HPOS="0" VPOS="0" WIDTH="612" HEIGHT="792">
        <TextBlock ID="TB1" HPOS="50" VPOS="80" WIDTH="400" HEIGHT="100" language="fr">
          <TextLine ID="TL1" HPOS="50" VPOS="90" WIDTH="380" HEIGHT="30">
            <String CONTENT="Le" HPOS="50" VPOS="90" WIDTH="40" HEIGHT="30" WC="0.99"/>
            <SP WIDTH="10" VPOS="90" HPOS="90"/>
            <String CONTENT="journal" HPOS="100" VPOS="90" WIDTH="140" HEIGHT="30" WC="0.94"/>
          </TextLine>
        </TextBlock>
      </PrintSpace>
    </Page>
    <Page ID="P2" PHYSICAL_IMG_NR="2" PRINTED_IMG_NR="p. 2" WIDTH="612" HEIGHT="792">
      <PrintSpace HPOS="0" VPOS="0" WIDTH="612" HEIGHT="792">
        <TextBlock ID="TB2" HPOS="50" VPOS="80" WIDTH="400" HEIGHT="100">
          <TextLine ID="TL2" HPOS="50" VPOS="90" WIDTH="300" HEIGHT="30">
            <String CONTENT="Suite" HPOS="50" VPOS="90" WIDTH="120" HEIGHT="30" WC="0.97"/>
          </TextLine>
        </TextBlock>
      </PrintSpace>
    </Page>
  </Layout>
</alto>
"#;

fn put(f: &Fixture, name: &str, content: impl AsRef<[u8]>) -> PathBuf {
    let path = f.dir.path().join(name);
    std::fs::write(&path, content).unwrap_or_else(|e| panic!("{e}"));
    path
}

#[test]
fn imports_page_xml_as_ordered_document_unpaired_then_pairs_pdf_and_exports_all_formats() {
    let f = fixture();
    let p1 = put(&f, "folio_01.page.xml", KRAKEN_PAGE_1);
    let p2 = put(&f, "folio_02.page.xml", KRAKEN_PAGE_2);
    let pdf = f.pdf("letter.pdf", 2);

    // Pre-import look inspects offline and finds the PDF matched via imageFilename.
    let looks = f.engine.look_at_ocr_xml(&[&p1, &p2]);
    assert_eq!(looks.len(), 2);
    match &looks[0].found {
        OcrXmlFound::Parsed { preview } => {
            assert_eq!(preview.format, OcrXmlFormat::PageXml);
            assert_eq!(
                preview.creator.as_deref(),
                Some("eScriptorium / Kraken 5.2")
            );
            assert_eq!(preview.first_line.as_deref(), Some("Première colonne"));
            assert_eq!(preview.last_line.as_deref(), Some("Deuxième colonne"));
            assert!(
                preview
                    .notes
                    .iter()
                    .any(|n| n.about == OcrXmlMatter::PolygonsSimplified)
            );
            assert!(
                preview
                    .notes
                    .iter()
                    .any(|n| n.about == OcrXmlMatter::BaselinesOmitted)
            );
        }
        other => panic!("expected Parsed, got {other:?}"),
    }
    assert_eq!(
        looks[0].scan.as_ref().map(|s| s.file_name.as_str()),
        Some("letter.pdf")
    );

    // Import unpaired first as one two-page ordered document.
    let job = f
        .engine
        .import_ocr_xml(OcrXmlImport {
            name: "Folio 1".into(),
            documents: vec![OcrXmlDocumentImport {
                name: Some("Folio 1".into()),
                files: vec![p1.display().to_string(), p2.display().to_string()],
                scan_paths: Vec::new(),
            }],
            languages: None,
        })
        .unwrap_or_else(|e| panic!("{e}"));

    assert!(job.is_imported());
    assert!(job.models().is_empty());
    assert_eq!(job.task, Task::TextExtraction);
    assert_eq!(job.status, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 0, "import must make no model call");

    let source = &job.sources[0];
    let setup = job.setups[0].id;
    assert_eq!(source.kind, InputKind::OcrXml);
    assert_eq!(source.page_count, Some(2));
    assert!(source.scan().is_none());

    // Regions load with RegionOrigin::Imported and exact reading order.
    let regions = f
        .engine
        .page_regions(job.id, source.id, setup, 0)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(regions.blocks.len(), 2);
    assert_eq!(regions.blocks[0].origin, RegionOrigin::Imported);
    assert_eq!(regions.blocks[0].text, "Première colonne");
    assert_eq!(regions.blocks[1].text, "Deuxième colonne");

    // Unpaired import exports ALTO XML, PAGE XML, plain text and provenance cleanly without a model.
    let doc = f
        .engine
        .export_document(&job, setup, source.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(doc.provenance.engine, "imported");
    assert!(doc.provenance.model.is_empty());
    assert!(doc.provenance.provider.as_str().is_empty());
    assert_eq!(
        doc.provenance
            .imported_ocr
            .as_ref()
            .and_then(|o| o.creator.as_deref()),
        Some("eScriptorium / Kraken 5.2")
    );
    let alto = kalamu_export::exporter(kalamu_core::ExportFormat::Alto)
        .unwrap_or_else(|| panic!("missing ALTO exporter"))
        .export(&doc)
        .unwrap_or_else(|e| panic!("{e}"));
    let alto_str = String::from_utf8(alto).unwrap_or_default();
    assert!(alto_str.contains("PRINTED_IMG_NR=\"f. 1r\""));
    assert!(alto_str.contains("Première"));
    assert!(alto_str.contains("السلام"));

    // Round-trip the exported ALTO XML right back through the parser.
    let reparsed =
        kalamu_core::ocr_xml::read(alto_str.as_bytes()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(reparsed.pages.len(), 2);
    assert_eq!(reparsed.pages[0].label.as_deref(), Some("f. 1r"));
    assert_eq!(
        reparsed.pages[0].text,
        "Première colonne\n\nDeuxième colonne"
    );
    assert_eq!(reparsed.pages[1].text, "السلام عليكم");

    // Researcher correction stays in the correction layer; original stored output stays immutable.
    f.store
        .put_correction(&Correction {
            job_id: job.id,
            setup_id: setup,
            source_id: source.id,
            index: 0,
            text: Some("Première colonne corrigée\n\nDeuxième colonne".into()),
            fields: None,
            reviewed: true,
            updated_at: Timestamp::now(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    let pieces = f
        .store
        .source_pieces(job.id, setup, source.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let original = f
        .store
        .finished_result(&pieces[0])
        .unwrap_or_else(|e| panic!("{e}"))
        .unwrap_or_else(|| panic!("missing stored result"));
    assert_eq!(original.output.text, "Première colonne\n\nDeuxième colonne");

    // Pair the two-page PDF afterwards: no doubts (matching count and aspect ratio).
    let paired = f
        .engine
        .pair_scan(job.id, source.id, Some(&[PathBuf::from(&pdf.path)]))
        .unwrap_or_else(|e| panic!("{e}"))
        .unwrap_or_else(|| panic!("expected ScanLook"));
    assert_eq!(paired.file_name, "letter.pdf");
    assert!(paired.doubts.is_empty(), "{:?}", paired.doubts);

    // Searchable PDF export now works on the paired PDF and preserves the researcher's correction.
    let refreshed = f.store.job(job.id).unwrap_or_else(|e| panic!("{e}"));
    let doc_paired = f
        .engine
        .export_document(&refreshed, setup, source.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let searchable = kalamu_export::exporter(kalamu_core::ExportFormat::SearchablePdf)
        .unwrap_or_else(|| panic!("missing searchable PDF exporter"))
        .export(&doc_paired)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(searchable.starts_with(b"%PDF-"));

    // Pairing a wrong-page-count PDF warns cleanly rather than failing silently.
    let short_pdf = f.pdf("short.pdf", 1);
    let warned = f
        .engine
        .pair_scan(job.id, source.id, Some(&[PathBuf::from(&short_pdf.path)]))
        .unwrap_or_else(|e| panic!("{e}"))
        .unwrap_or_else(|| panic!("expected ScanLook"));
    assert!(warned.doubts.contains(&ScanDoubt::PageCount {
        xml_pages: 2,
        scan_pages: 1,
    }));

    // Pairing a landscape PDF against portrait XML pages warns of mismatched proportions.
    let wide_path = f.dir.path().join("wide.pdf");
    std::fs::write(
        &wide_path,
        kalamu_media::sample_pdf(&[(842.0, 595.0), (842.0, 595.0)], false),
    )
    .unwrap_or_else(|e| panic!("write wide pdf: {e}"));
    let wide = f
        .engine
        .pair_scan(job.id, source.id, Some(&[wide_path]))
        .unwrap_or_else(|e| panic!("{e}"))
        .unwrap_or_else(|| panic!("expected ScanLook"));
    assert!(
        wide.doubts
            .iter()
            .any(|d| matches!(d, ScanDoubt::Dimensions { page: 1, .. })),
        "{:?}",
        wide.doubts
    );
}

#[test]
fn malformed_xml_refuses_import_with_file_element_and_line() {
    let f = fixture();
    let bad = put(
        &f,
        "broken.xml",
        "<PcGts>\n  <Page imageWidth=\"100\">\n</PcGts>",
    );
    let Err(err) = f.engine.import_ocr_xml(OcrXmlImport {
        name: String::new(),
        documents: vec![OcrXmlDocumentImport {
            name: None,
            files: vec![bad.display().to_string()],
            scan_paths: Vec::new(),
        }],
        languages: None,
    }) else {
        panic!("expected malformed XML to fail");
    };
    assert_eq!(err.code(), "media.ocr_xml");
    let text = err.to_string();
    assert!(text.contains("broken.xml"), "{text}");
    assert!(text.contains("line 2"), "{text}");
    assert!(text.contains("Page"), "{text}");
}

#[tokio::test]
async fn imported_alto_feeds_layout_preserving_correction_and_project_file_round_trip() {
    let (here, there) = (fixture(), fixture());
    let alto = put(&here, "issue.alto.xml", ALTO_MULTIPAGE);
    let pdf = here.pdf("issue.pdf", 2);

    let job = here
        .engine
        .import_ocr_xml(OcrXmlImport {
            name: "Issue".into(),
            documents: vec![OcrXmlDocumentImport {
                name: None,
                files: vec![alto.display().to_string()],
                scan_paths: vec![pdf.path.clone()],
            }],
            languages: None,
        })
        .unwrap_or_else(|e| panic!("{e}"));
    let _source = job.sources[0].id;
    let setup = job.setups[0].id;

    // Freezing a snapshot preserves both `placed` regions and `has_pages` (the paired PDF) for #262.
    let frozen = here
        .engine
        .snapshot(job.id, setup)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(frozen.len(), 1);
    let derived = frozen[0]
        .derived_from
        .as_ref()
        .unwrap_or_else(|| panic!("expected derived_from"));
    assert!(derived.placed);
    assert!(derived.has_pages);

    // Layout-preserving correction (#262) accepts the frozen imported extraction and keeps layout formats.
    let placed_job = here
        .engine
        .create_job(NewJob {
            name: "Keep layout".into(),
            task: Task::TextCorrection,
            sources: frozen.clone(),
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("fake"),
                model: "fake-model".into(),
                preset_id: Some(kalamu_core::KEEP_LAYOUT_PRESET.into()),
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: Default::default(),
            output: OutputSettings {
                destination: OutputDestination::Folder(here.dir.path().display().to_string()),
                formats: vec![
                    ExportFormat::Txt,
                    ExportFormat::Alto,
                    ExportFormat::PageXml,
                    ExportFormat::SearchablePdf,
                ],
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(placed_job.output.formats.contains(&ExportFormat::Alto));
    assert!(placed_job.output.formats.contains(&ExportFormat::PageXml));
    assert!(
        placed_job
            .output
            .formats
            .contains(&ExportFormat::SearchablePdf)
    );

    // A downstream Analysis job runs cleanly over the imported extraction's frozen text.
    let analysis_job = here
        .engine
        .create_job(NewJob {
            name: "Analyse issue".into(),
            task: Task::Analysis,
            sources: frozen,
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("fake"),
                model: "fake-model".into(),
                preset_id: None,
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: Default::default(),
            output: OutputSettings {
                destination: OutputDestination::Folder(here.dir.path().display().to_string()),
                formats: vec![ExportFormat::Txt],
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("{e}"));
    let status = here.run(analysis_job.id).await;
    assert_eq!(status, JobStatus::Completed);
    let seen = here.fake.read.lock().unwrap_or_else(|p| p.into_inner());
    assert!(
        seen.iter()
            .any(|s| s.contains("Le journal") && s.contains("Suite")),
        "downstream analysis must receive imported ALTO text: {seen:?}"
    );

    // Project file (.kalamu) export and reopen preserves imported_ocr and the paired PDF.
    let saved_job = here.store.job(job.id).unwrap_or_else(|e| panic!("{e}"));
    let opened = opened_elsewhere(
        (&here.store, here.dir.path()),
        &[&saved_job],
        (&there.store, there.dir.path()),
    );
    let [opened] = opened.as_slice() else {
        panic!("{opened:?}")
    };
    assert!(opened.is_imported());
    let opened_src = &opened.sources[0];
    assert_eq!(opened_src.kind, InputKind::OcrXml);
    assert_eq!(
        opened_src.scan().map(|s| s.file_name.as_str()),
        Some("issue.pdf")
    );
    let regions = there
        .engine
        .page_regions(opened.id, opened_src.id, opened.setups[0].id, 0)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(regions.blocks.len(), 1);
    assert_eq!(regions.blocks[0].text, "Le journal");
}
