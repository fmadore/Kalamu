//! ALTO XML parser (versions 2, 3, and 4, as produced by Gallica, e-rara, Chronicling America,
//! Abbyy/Tesseract, eScriptorium, Transkribus, and Kalamu's own exporter).

use quick_xml::NsReader;
use quick_xml::events::Event;

use crate::{LanguageCode, TextLine, TextRegion, TextWord};

use super::{
    NoteBook, OcrXmlDocument, OcrXmlFormat, OcrXmlMatter, OcrXmlPage, OcrXmlRefused, attr_ci,
    build_line, build_region, clean_language, event_text, norm_box,
};

/// Parses an ALTO XML (`<alto>` / `<ALTO>`) document from UTF-8 XML bytes.
pub(super) fn parse(xml: &[u8], root_ns: Option<&str>) -> Result<OcrXmlDocument, OcrXmlRefused> {
    let mut reader = NsReader::from_reader(xml);
    reader.config_mut().expand_empty_elements = true;

    let schema_version = root_ns.and_then(version_from_ns);
    let mut unit: Option<String> = None;
    let mut source_image_name: Option<String> = None;
    let mut software_name: Option<String> = None;
    let mut software_version: Option<String> = None;
    let mut processing_date: Option<String> = None;
    let mut languages: Vec<LanguageCode> = Vec::new();
    let mut notes = NoteBook::default();
    let mut pages: Vec<OcrXmlPage> = Vec::new();

    let mut stack: Vec<String> = Vec::new();
    let mut desc_field: Option<DescField> = None;
    let mut desc_buf = String::new();

    let mut active_page: Option<RawPage> = None;
    let mut active_block: Option<RawBlock> = None;
    let mut active_line: Option<RawLine> = None;

    loop {
        let pos = reader.buffer_position();
        let event = reader.read_event().map_err(|e| {
            OcrXmlRefused::at(
                xml,
                reader.error_position(),
                stack.last().map(String::as_str),
                format!("malformed XML: {e}"),
            )
        })?;
        match event {
            Event::Start(e) => {
                let local = e.local_name().as_ref().to_string();
                stack.push(local.clone());

                match local.as_str() {
                    "MeasurementUnit" if in_ancestor(&stack, "Description") => {
                        desc_field = Some(DescField::MeasurementUnit);
                        desc_buf.clear();
                    }
                    "fileName" if in_ancestor(&stack, "sourceImageInformation") => {
                        desc_field = Some(DescField::SourceFileName);
                        desc_buf.clear();
                    }
                    "fileIdentifier" if in_ancestor(&stack, "sourceImageInformation") => {
                        if source_image_name.is_none() {
                            desc_field = Some(DescField::SourceFileIdentifier);
                            desc_buf.clear();
                        }
                    }
                    "softwareName" if in_ancestor(&stack, "Description") => {
                        if software_name.is_none() {
                            desc_field = Some(DescField::SoftwareName);
                            desc_buf.clear();
                        }
                    }
                    "softwareVersion" if in_ancestor(&stack, "Description") => {
                        if software_version.is_none() {
                            desc_field = Some(DescField::SoftwareVersion);
                            desc_buf.clear();
                        }
                    }
                    "processingDateTime" if in_ancestor(&stack, "Description") => {
                        if processing_date.is_none() {
                            desc_field = Some(DescField::ProcessingDate);
                            desc_buf.clear();
                        }
                    }
                    "Page" => {
                        let w_str = attr_ci(&e, "WIDTH", xml, pos, "Page")?.ok_or_else(|| {
                            OcrXmlRefused::at(
                                xml,
                                pos,
                                Some("Page"),
                                "missing required WIDTH attribute",
                            )
                        })?;
                        let h_str = attr_ci(&e, "HEIGHT", xml, pos, "Page")?.ok_or_else(|| {
                            OcrXmlRefused::at(
                                xml,
                                pos,
                                Some("Page"),
                                "missing required HEIGHT attribute",
                            )
                        })?;
                        let width = parse_positive_f64(&w_str, xml, pos, "Page", "WIDTH")?;
                        let height = parse_positive_f64(&h_str, xml, pos, "Page", "HEIGHT")?;
                        let label = attr_ci(&e, "PRINTED_IMG_NR", xml, pos, "Page")?
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty());
                        let page_num = (pages.len() + 1) as u32;
                        active_page = Some(RawPage {
                            number: page_num,
                            width,
                            height,
                            label,
                            blocks: Vec::new(),
                        });
                    }
                    "TextBlock" if active_page.is_some() => {
                        if let Some(lang) = attr_ci(&e, "language", xml, pos, "TextBlock")?
                            && let Some(code) = clean_language(&lang)
                            && !languages.contains(&code)
                        {
                            languages.push(code);
                        }
                        let coords = parse_rect_attrs(&e, xml, pos, "TextBlock")?;
                        active_block = Some(RawBlock {
                            coords,
                            lines: Vec::new(),
                        });
                    }
                    "Polygon" if active_page.is_some() => {
                        if let Some(pts) = attr_ci(&e, "POINTS", xml, pos, "Polygon")?
                            && !pts.trim().is_empty()
                        {
                            let pnum = active_page.as_ref().map_or(1, |p| p.number);
                            notes.add(OcrXmlMatter::PolygonsSimplified, pnum);
                        }
                    }
                    "TextLine" if active_block.is_some() => {
                        let coords = parse_rect_attrs(&e, xml, pos, "TextLine")?;
                        if let Some(bl) = attr_ci(&e, "BASELINE", xml, pos, "TextLine")?
                            && !bl.trim().is_empty()
                        {
                            let pnum = active_page.as_ref().map_or(1, |p| p.number);
                            notes.add(OcrXmlMatter::BaselinesOmitted, pnum);
                        }
                        active_line = Some(RawLine {
                            coords,
                            words: Vec::new(),
                        });
                    }
                    "String" if active_line.is_some() => {
                        let content =
                            attr_ci(&e, "CONTENT", xml, pos, "String")?.unwrap_or_default();
                        let coords = parse_rect_attrs(&e, xml, pos, "String")?;
                        let wc = attr_ci(&e, "WC", xml, pos, "String")?
                            .and_then(|v| v.trim().parse::<f32>().ok())
                            .filter(|c| c.is_finite())
                            .map(|c| c.clamp(0.0, 1.0));
                        if !content.is_empty()
                            && let Some(line) = active_line.as_mut()
                        {
                            line.words.push(RawWord {
                                text: content,
                                coords,
                                wc,
                            });
                        }
                    }
                    "HYP" if active_line.is_some() => {
                        let hyp =
                            attr_ci(&e, "CONTENT", xml, pos, "HYP")?.unwrap_or_else(|| "-".into());
                        if let Some(line) = active_line.as_mut()
                            && let Some(last) = line.words.last_mut()
                        {
                            last.text.push_str(&hyp);
                        }
                    }
                    _ => {}
                }
            }
            Event::End(e) => {
                let local = e.local_name().as_ref().to_string();
                match local.as_str() {
                    "MeasurementUnit" if desc_field == Some(DescField::MeasurementUnit) => {
                        let v = desc_buf.trim();
                        if !v.is_empty() {
                            unit = Some(v.to_string());
                        }
                        desc_field = None;
                    }
                    "fileName" if desc_field == Some(DescField::SourceFileName) => {
                        let v = desc_buf.trim();
                        if !v.is_empty() {
                            source_image_name = Some(v.to_string());
                        }
                        desc_field = None;
                    }
                    "fileIdentifier" if desc_field == Some(DescField::SourceFileIdentifier) => {
                        let v = desc_buf.trim();
                        if !v.is_empty() && source_image_name.is_none() {
                            source_image_name = Some(v.to_string());
                        }
                        desc_field = None;
                    }
                    "softwareName" if desc_field == Some(DescField::SoftwareName) => {
                        let v = desc_buf.trim();
                        if !v.is_empty() {
                            software_name = Some(v.to_string());
                        }
                        desc_field = None;
                    }
                    "softwareVersion" if desc_field == Some(DescField::SoftwareVersion) => {
                        let v = desc_buf.trim();
                        if !v.is_empty() {
                            software_version = Some(v.to_string());
                        }
                        desc_field = None;
                    }
                    "processingDateTime" if desc_field == Some(DescField::ProcessingDate) => {
                        let v = desc_buf.trim();
                        if !v.is_empty() {
                            processing_date = Some(v.to_string());
                        }
                        desc_field = None;
                    }
                    "TextLine" => {
                        if let Some(line) = active_line.take()
                            && let Some(block) = active_block.as_mut()
                        {
                            block.lines.push(line);
                        }
                    }
                    "TextBlock" => {
                        if let Some(block) = active_block.take()
                            && let Some(page) = active_page.as_mut()
                        {
                            page.blocks.push(block);
                        }
                    }
                    "Page" => {
                        if let Some(raw_page) = active_page.take() {
                            let built = finish_page(
                                raw_page,
                                unit.as_deref(),
                                source_image_name.as_deref(),
                                &mut notes,
                            );
                            pages.push(built);
                        }
                    }
                    _ => {}
                }
                stack.pop();
            }
            Event::Eof => break,
            other => {
                if desc_field.is_some()
                    && let Some(t) = event_text(
                        &other,
                        xml,
                        pos,
                        stack.last().map_or("Description", String::as_str),
                    )?
                {
                    desc_buf.push_str(&t);
                }
            }
        }
    }

    if pages.is_empty() {
        return Err(OcrXmlRefused::at(
            xml,
            0,
            Some("alto"),
            "no <Page> elements found in <Layout>",
        ));
    }

    let creator = match (software_name, software_version) {
        (Some(name), Some(ver)) => Some(format!("{name} {ver}")),
        (Some(name), None) => Some(name),
        _ => None,
    };

    Ok(OcrXmlDocument {
        format: OcrXmlFormat::AltoXml,
        schema_version,
        read_as: crate::text_reading::TextReading::Utf8,
        creator,
        created: processing_date,
        languages,
        explicit_reading_order: false,
        pages,
        notes: notes.finish(),
    })
}

fn finish_page(
    raw: RawPage,
    unit: Option<&str>,
    source_image: Option<&str>,
    notes: &mut NoteBook,
) -> OcrXmlPage {
    let pw = raw.width;
    let ph = raw.height;
    let non_pixel = unit.is_some_and(|u| !u.eq_ignore_ascii_case("pixel"));
    if non_pixel {
        notes.add(OcrXmlMatter::NonPixelUnits, raw.number);
    }
    let dpi = unit.and_then(|u| {
        if u.eq_ignore_ascii_case("inch1200") {
            Some(1200.0)
        } else {
            None
        }
    });

    let mut regions: Vec<TextRegion> = Vec::new();
    let mut total_lines = 0u32;
    let mut total_words = 0u32;

    for raw_block in raw.blocks {
        let block_box = raw_block
            .coords
            .map(|(x, y, w, h)| norm_box(x, y, w, h, pw, ph));
        let mut lines: Vec<TextLine> = Vec::new();
        for raw_line in raw_block.lines {
            let line_box = raw_line
                .coords
                .map(|(x, y, w, h)| norm_box(x, y, w, h, pw, ph));
            let mut words: Vec<TextWord> = Vec::new();
            for raw_word in raw_line.words {
                let (wx, wy, ww, wh) = raw_word
                    .coords
                    .map(|(x, y, w, h)| norm_box(x, y, w, h, pw, ph))
                    .or(line_box)
                    .or(block_box)
                    .unwrap_or((0.0, 0.0, 0.05, 0.05));
                words.push(TextWord {
                    x: wx,
                    y: wy,
                    width: ww,
                    height: wh,
                    text: raw_word.text,
                    confidence: raw_word.wc,
                });
            }
            if let Some(line) = build_line(line_box, words, None, None, false, notes, raw.number) {
                total_lines += 1;
                total_words += line.words.len() as u32;
                lines.push(line);
            }
        }
        if let Some(region) = build_region(block_box, lines, None, notes, raw.number) {
            regions.push(region);
        }
    }

    let text = regions
        .iter()
        .map(|r| r.text.as_str())
        .filter(|t| !t.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n");

    if regions.is_empty() {
        notes.add(OcrXmlMatter::EmptyPages, raw.number);
    }

    let region_count = regions.len() as u32;
    OcrXmlPage {
        number: raw.number,
        width: (pw.round().max(1.0)) as u32,
        height: (ph.round().max(1.0)) as u32,
        dpi,
        label: raw.label,
        image_filename: source_image.map(str::to_string),
        reading_direction: None,
        text,
        regions,
        region_count,
        line_count: total_lines,
        word_count: total_words,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DescField {
    MeasurementUnit,
    SourceFileName,
    SourceFileIdentifier,
    SoftwareName,
    SoftwareVersion,
    ProcessingDate,
}

struct RawPage {
    number: u32,
    width: f64,
    height: f64,
    label: Option<String>,
    blocks: Vec<RawBlock>,
}

struct RawBlock {
    coords: Option<(f64, f64, f64, f64)>,
    lines: Vec<RawLine>,
}

struct RawLine {
    coords: Option<(f64, f64, f64, f64)>,
    words: Vec<RawWord>,
}

struct RawWord {
    text: String,
    coords: Option<(f64, f64, f64, f64)>,
    wc: Option<f32>,
}

fn in_ancestor(stack: &[String], name: &str) -> bool {
    stack
        .iter()
        .rev()
        .skip(1)
        .any(|s| s.eq_ignore_ascii_case(name))
}

fn version_from_ns(ns: &str) -> Option<String> {
    let lower = ns.to_ascii_lowercase();
    if lower.contains("ns-v4") {
        Some("v4".into())
    } else if lower.contains("ns-v3") {
        Some("v3".into())
    } else if lower.contains("ns-v2") {
        Some("v2".into())
    } else {
        None
    }
}

fn parse_positive_f64(
    raw: &str,
    xml: &[u8],
    pos: u64,
    element: &str,
    attr_name: &str,
) -> Result<f64, OcrXmlRefused> {
    let val = raw.trim().parse::<f64>().map_err(|_| {
        OcrXmlRefused::at(
            xml,
            pos,
            Some(element),
            format!("invalid {attr_name} value “{raw}”"),
        )
    })?;
    if !val.is_finite() || val <= 0.0 {
        return Err(OcrXmlRefused::at(
            xml,
            pos,
            Some(element),
            format!("{attr_name} must be a positive number (got “{raw}”)"),
        ));
    }
    Ok(val)
}

fn parse_rect_attrs(
    e: &quick_xml::events::BytesStart<'_>,
    xml: &[u8],
    pos: u64,
    element: &str,
) -> Result<Option<(f64, f64, f64, f64)>, OcrXmlRefused> {
    let hpos = attr_ci(e, "HPOS", xml, pos, element)?;
    let vpos = attr_ci(e, "VPOS", xml, pos, element)?;
    let width = attr_ci(e, "WIDTH", xml, pos, element)?;
    let height = attr_ci(e, "HEIGHT", xml, pos, element)?;
    let (Some(h), Some(v), Some(w), Some(ht)) = (hpos, vpos, width, height) else {
        return Ok(None);
    };
    let parse = |raw: &str, name: &str| -> Result<f64, OcrXmlRefused> {
        let val = raw.trim().parse::<f64>().map_err(|_| {
            OcrXmlRefused::at(
                xml,
                pos,
                Some(element),
                format!("invalid {name} value “{raw}”"),
            )
        })?;
        if !val.is_finite() {
            return Err(OcrXmlRefused::at(
                xml,
                pos,
                Some(element),
                format!("non-finite {name} value “{raw}”"),
            ));
        }
        Ok(val)
    };
    Ok(Some((
        parse(&h, "HPOS")?,
        parse(&v, "VPOS")?,
        parse(&w, "WIDTH")?.max(0.0),
        parse(&ht, "HEIGHT")?.max(0.0),
    )))
}
