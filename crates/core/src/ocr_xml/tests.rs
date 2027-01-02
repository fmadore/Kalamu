use super::*;

const KRAKEN_PAGE_2019: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<PcGts xmlns="http://schema.primaresearch.org/PAGE/gts/pagecontent/2019-07-15">
  <Metadata>
    <Creator>eScriptorium / Kraken 5.2</Creator>
    <Created>2026-10-12T09:30:00Z</Created>
    <MetadataItem type="other" name="page label" value="f. 4r"/>
  </Metadata>
  <Page imageFilename="folio_004r.jpg" imageWidth="1000" imageHeight="2000" imageXResolution="300" primaryLanguage="French">
    <ReadingOrder>
      <OrderedGroup id="ro1">
        <RegionRefIndexed index="0" regionRef="r_left"/>
        <RegionRefIndexed index="1" regionRef="r_right"/>
      </OrderedGroup>
    </ReadingOrder>
    <TextRegion id="r_right" type="paragraph">
      <Coords points="520,100 950,105 950,400 520,395"/>
      <TextLine id="l_r1">
        <Coords points="530,120 940,120 940,160 530,160"/>
        <Baseline points="530,155 740,152 940,155"/>
        <TextEquiv conf="0.91"><Unicode>Colonne droite</Unicode></TextEquiv>
      </TextLine>
    </TextRegion>
    <TextRegion id="r_left" type="paragraph">
      <Coords points="50,100 480,100 480,400 50,400"/>
      <TextLine id="l_l1">
        <Coords points="60,120 470,120 470,160 60,160"/>
        <Baseline points="60,155 470,155"/>
        <TextEquiv conf="0.95"><Unicode>Colonne gauche</Unicode></TextEquiv>
      </TextLine>
    </TextRegion>
  </Page>
</PcGts>
"#;

const ARABIC_PAGE_2013: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<PcGts xmlns="http://schema.primaresearch.org/PAGE/gts/pagecontent/2013-07-15">
  <Metadata>
    <Creator>Kraken</Creator>
  </Metadata>
  <Page imageFilename="ms_01.tif" imageWidth="800" imageHeight="1200" readingDirection="right-to-left" primaryLanguage="Arabic">
    <TextRegion id="r1" custom="readingOrder {index:0;}">
      <Coords points="100,100 700,100 700,250 100,250"/>
      <TextLine id="l1" custom="readingOrder {index:0;}">
        <Coords points="120,120 680,120 680,180 120,180"/>
        <Baseline points="680,170 120,170"/>
        <TextEquiv><Unicode>بسم الله الرحمن الرحيم</Unicode></TextEquiv>
      </TextLine>
    </TextRegion>
  </Page>
</PcGts>
"#;

const GALLICA_ALTO_V3: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<alto xmlns="http://www.loc.gov/standards/alto/ns-v3#">
  <Description>
    <MeasurementUnit>mm10</MeasurementUnit>
    <sourceImageInformation>
      <fileName>bpt6k12345.pdf</fileName>
    </sourceImageInformation>
    <OCRProcessing ID="OCR_0">
      <ocrProcessingStep>
        <processingDateTime>2020-04-01</processingDateTime>
        <processingSoftware>
          <softwareName>ABBYY FineReader</softwareName>
          <softwareVersion>11.0</softwareVersion>
        </processingSoftware>
      </ocrProcessingStep>
    </OCRProcessing>
  </Description>
  <Layout>
    <Page ID="P1" PHYSICAL_IMG_NR="1" PRINTED_IMG_NR="1" WIDTH="2000" HEIGHT="3000">
      <PrintSpace HPOS="0" VPOS="0" WIDTH="2000" HEIGHT="3000">
        <ComposedBlock ID="CB1" HPOS="100" VPOS="100" WIDTH="1800" HEIGHT="600">
          <TextBlock ID="TB1" HPOS="100" VPOS="100" WIDTH="800" HEIGHT="300" language="fre">
            <TextLine ID="TL1" HPOS="100" VPOS="120" WIDTH="700" HEIGHT="40">
              <String CONTENT="L&apos;avenir" HPOS="100" VPOS="120" WIDTH="300" HEIGHT="40" WC="0.98"/>
              <SP WIDTH="20" VPOS="120" HPOS="400"/>
              <String CONTENT="impri" SUBS_TYPE="HypPart1" SUBS_CONTENT="imprimé" HPOS="420" VPOS="120" WIDTH="200" HEIGHT="40" WC="0.88"/>
              <HYP CONTENT="-"/>
            </TextLine>
            <TextLine ID="TL2" HPOS="100" VPOS="180" WIDTH="300" HEIGHT="40">
              <String CONTENT="mé" SUBS_TYPE="HypPart2" SUBS_CONTENT="imprimé" HPOS="100" VPOS="180" WIDTH="120" HEIGHT="40" WC="0.92"/>
            </TextLine>
          </TextBlock>
        </ComposedBlock>
      </PrintSpace>
    </Page>
    <Page ID="P2" PHYSICAL_IMG_NR="2" PRINTED_IMG_NR="2" WIDTH="2000" HEIGHT="3000">
      <PrintSpace HPOS="0" VPOS="0" WIDTH="2000" HEIGHT="3000">
        <TextBlock ID="TB2" HPOS="100" VPOS="100" WIDTH="800" HEIGHT="100">
          <TextLine ID="TL3" HPOS="100" VPOS="110" WIDTH="400" HEIGHT="40">
            <String CONTENT="Suite" HPOS="100" VPOS="110" WIDTH="200" HEIGHT="40" WC="0.95"/>
          </TextLine>
        </TextBlock>
      </PrintSpace>
    </Page>
  </Layout>
</alto>
"#;

#[test]
fn kraken_page_xml_respects_reading_order_and_notes_polygons_and_baselines() {
    let doc = read(KRAKEN_PAGE_2019.as_bytes()).unwrap();
    assert_eq!(doc.format, OcrXmlFormat::PageXml);
    assert_eq!(doc.schema_version.as_deref(), Some("2019-07-15"));
    assert_eq!(doc.creator.as_deref(), Some("eScriptorium / Kraken 5.2"));
    assert_eq!(doc.created.as_deref(), Some("2026-10-12T09:30:00Z"));
    assert!(doc.explicit_reading_order);
    assert_eq!(doc.languages, vec![LanguageCode::new("fr")]);
    assert_eq!(doc.pages.len(), 1);

    let p = &doc.pages[0];
    assert_eq!(p.width, 1000);
    assert_eq!(p.height, 2000);
    assert_eq!(p.dpi, Some(300.0));
    assert_eq!(p.label.as_deref(), Some("f. 4r"));
    assert_eq!(p.image_filename.as_deref(), Some("folio_004r.jpg"));
    // ReadingOrder puts r_left before r_right even though r_right appeared first in XML.
    assert_eq!(p.text, "Colonne gauche\n\nColonne droite");
    assert_eq!(p.regions.len(), 2);
    assert!((p.regions[0].x - 0.05).abs() < 1e-4);
    assert!((p.regions[0].y - 0.05).abs() < 1e-4);
    assert!((p.regions[1].x - 0.52).abs() < 1e-4);
    assert_eq!(p.regions[0].lines.len(), 1);
    assert_eq!(p.regions[0].lines[0].words.len(), 2);
    assert_eq!(p.regions[0].lines[0].words[0].confidence, Some(0.95));

    // Format losses are transparently noted.
    let preview = doc.preview();
    assert_eq!(preview.first_line.as_deref(), Some("Colonne gauche"));
    assert_eq!(preview.last_line.as_deref(), Some("Colonne droite"));
    assert_eq!(preview.reading_order, "explicit");
    assert_eq!(preview.script, Some(Alphabet::Latin));
    assert!(!preview.right_to_left);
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
    assert!(
        preview
            .notes
            .iter()
            .any(|n| n.about == OcrXmlMatter::WordsEstimated)
    );
}

#[test]
fn arabic_page_2013_detects_rtl_script_and_places_words_right_to_left() {
    let doc = read(ARABIC_PAGE_2013.as_bytes()).unwrap();
    assert_eq!(doc.schema_version.as_deref(), Some("2013-07-15"));
    let preview = doc.preview();
    assert!(preview.right_to_left);
    assert_eq!(preview.script, Some(Alphabet::Arabic));
    assert_eq!(preview.languages, vec![LanguageCode::new("ar")]);
    let words = &doc.pages[0].regions[0].lines[0].words;
    assert_eq!(words.len(), 4);
    // First word in Arabic reading order sits further right than the last word.
    assert!(words[0].x > words[3].x);
}

#[test]
fn alto_v3_handles_multipage_composed_block_hyphens_entities_and_units() {
    let doc = read(GALLICA_ALTO_V3.as_bytes()).unwrap();
    assert_eq!(doc.format, OcrXmlFormat::AltoXml);
    assert_eq!(doc.schema_version.as_deref(), Some("v3"));
    assert_eq!(doc.creator.as_deref(), Some("ABBYY FineReader 11.0"));
    assert_eq!(doc.created.as_deref(), Some("2020-04-01"));
    assert_eq!(doc.languages, vec![LanguageCode::new("fr")]);
    assert_eq!(doc.pages.len(), 2);

    assert_eq!(doc.pages[0].label.as_deref(), Some("1"));
    assert_eq!(doc.pages[0].text, "L'avenir impri-\nmé");
    assert_eq!(
        doc.pages[0].image_filename.as_deref(),
        Some("bpt6k12345.pdf")
    );
    assert!((doc.pages[0].regions[0].lines[0].words[0].x - 0.05).abs() < 1e-4);
    assert_eq!(
        doc.pages[0].regions[0].lines[0].words[0].confidence,
        Some(0.98)
    );
    assert_eq!(doc.pages[1].label.as_deref(), Some("2"));
    assert_eq!(doc.pages[1].text, "Suite");

    let preview = doc.preview();
    assert_eq!(preview.pages, 2);
    assert_eq!(preview.first_line.as_deref(), Some("L'avenir impri-"));
    assert_eq!(preview.last_line.as_deref(), Some("Suite"));
    assert!(
        preview
            .notes
            .iter()
            .any(|n| n.about == OcrXmlMatter::NonPixelUnits)
    );
}

#[test]
fn malformed_and_unsupported_xml_report_element_and_line() {
    let wrong_root = b"<TEI><text/></TEI>";
    let err = read(wrong_root).unwrap_err();
    assert_eq!(err.element.as_deref(), Some("TEI"));
    assert_eq!(err.line, 1);

    let missing_dim = b"<PcGts>\n  <Page imageWidth=\"100\"/>\n</PcGts>";
    let err = read(missing_dim).unwrap_err();
    assert_eq!(err.element.as_deref(), Some("Page"));
    assert_eq!(err.line, 2);
    assert!(err.message.contains("imageHeight"));

    let bad_xml =
        b"<alto>\n  <Layout>\n    <Page WIDTH=\"100\" HEIGHT=\"200\">\n  </Layout>\n</alto>";
    let err = read(bad_xml).unwrap_err();
    assert!(err.line >= 3, "got line {}: {err}", err.line);
    assert!(err.message.contains("malformed XML"));

    let bad_points = b"<PcGts>\n<Page imageWidth=\"100\" imageHeight=\"100\">\n<TextRegion id=\"r1\">\n<Coords points=\"10,abc 20,30\"/>\n</TextRegion>\n</Page>\n</PcGts>";
    let err = read(bad_points).unwrap_err();
    assert_eq!(err.element.as_deref(), Some("Coords"));
    assert_eq!(err.line, 4);
}

#[test]
fn scan_doubt_flags_page_count_and_aspect_ratio_mismatches() {
    assert!(
        ScanDoubt::check(
            &[(1000, 1500), (1000, 1500)],
            Some(&[(2000, 3000), (500, 750)])
        )
        .is_empty()
    );
    assert_eq!(
        ScanDoubt::check(&[(1000, 1500)], Some(&[(1000, 1500), (1000, 1500)])),
        vec![ScanDoubt::PageCount {
            xml_pages: 1,
            scan_pages: 2,
        }]
    );
    assert_eq!(
        ScanDoubt::check(&[(1000, 1500)], Some(&[(1500, 1000)])),
        vec![ScanDoubt::Dimensions {
            page: 1,
            xml_width: 1000,
            xml_height: 1500,
            scan_width: 1500,
            scan_height: 1000,
        }]
    );
    assert_eq!(
        ScanDoubt::check(&[(1000, 1500)], None),
        vec![ScanDoubt::Unmeasured]
    );
}
