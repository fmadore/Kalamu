//! PAGE XML parser (2013-07-15 and 2019-07-15 schemas, plus compatible `PcGts` files from
//! Kraken, eScriptorium, Transkribus, Aletheia, and Kalamu's own exporter).

use std::collections::HashMap;

use quick_xml::NsReader;
use quick_xml::events::Event;

use crate::direction::right_to_left;
use crate::{LanguageCode, TextLine, TextWord};

use super::{
    NoteBook, OcrXmlDocument, OcrXmlFormat, OcrXmlMatter, OcrXmlPage, OcrXmlRefused, attr,
    build_line, build_region, clean_language, event_text, norm_box,
};

/// Parses a PAGE XML (`<PcGts>`) document from UTF-8 XML bytes.
pub(super) fn parse(xml: &[u8], root_ns: Option<&str>) -> Result<OcrXmlDocument, OcrXmlRefused> {
    let mut reader = NsReader::from_reader(xml);
    reader.config_mut().expand_empty_elements = true;

    let schema_version = root_ns.and_then(schema_from_ns);
    let mut creator: Option<String> = None;
    let mut created: Option<String> = None;
    let mut page_label: Option<String> = None;
    let mut languages: Vec<LanguageCode> = Vec::new();
    let mut notes = NoteBook::default();

    let mut page_info: Option<PageHeader> = None;
    let mut reading_order: Vec<(u32, String)> = Vec::new();
    let mut has_explicit_order = false;
    let mut regions: Vec<RawRegion> = Vec::new();

    // Parser stack & active builders.
    let mut stack: Vec<String> = Vec::new();
    let mut meta_text = String::new();
    let mut in_meta_field: Option<MetaField> = None;
    let mut region_stack: Vec<RawRegion> = Vec::new();
    let mut active_line: Option<RawLine> = None;
    let mut active_word: Option<RawWord> = None;
    let mut active_equiv: Option<RawTextEquiv> = None;
    let mut in_unicode = false;
    let mut unicode_buf = String::new();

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
                    "Creator" if in_ancestor(&stack, "Metadata") => {
                        in_meta_field = Some(MetaField::Creator);
                        meta_text.clear();
                    }
                    "Created" if in_ancestor(&stack, "Metadata") => {
                        in_meta_field = Some(MetaField::Created);
                        meta_text.clear();
                    }
                    "MetadataItem" if in_ancestor(&stack, "Metadata") => {
                        let name = attr(&e, "name", xml, pos, "MetadataItem")?;
                        let value = attr(&e, "value", xml, pos, "MetadataItem")?;
                        if name.as_deref().is_some_and(|n| {
                            n.eq_ignore_ascii_case("page label")
                                || n.eq_ignore_ascii_case("page_label")
                        }) && let Some(v) = value
                            && !v.trim().is_empty()
                        {
                            page_label = Some(v.trim().to_string());
                        }
                    }
                    "Page" => {
                        let w_str = attr(&e, "imageWidth", xml, pos, "Page")?.ok_or_else(|| {
                            OcrXmlRefused::at(
                                xml,
                                pos,
                                Some("Page"),
                                "missing required imageWidth attribute",
                            )
                        })?;
                        let h_str =
                            attr(&e, "imageHeight", xml, pos, "Page")?.ok_or_else(|| {
                                OcrXmlRefused::at(
                                    xml,
                                    pos,
                                    Some("Page"),
                                    "missing required imageHeight attribute",
                                )
                            })?;
                        let width = parse_positive_f64(&w_str, xml, pos, "Page", "imageWidth")?;
                        let height = parse_positive_f64(&h_str, xml, pos, "Page", "imageHeight")?;
                        let dpi = attr(&e, "imageXResolution", xml, pos, "Page")?
                            .and_then(|v| v.trim().parse::<f32>().ok())
                            .filter(|&d| d.is_finite() && d > 0.0);
                        let image_filename = attr(&e, "imageFilename", xml, pos, "Page")?
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty());
                        let reading_direction = attr(&e, "readingDirection", xml, pos, "Page")?
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty());
                        for lang_attr in ["primaryLanguage", "secondaryLanguage"] {
                            if let Some(raw) = attr(&e, lang_attr, xml, pos, "Page")?
                                && let Some(code) = clean_language(&raw)
                                && !languages.contains(&code)
                            {
                                languages.push(code);
                            }
                        }
                        page_info = Some(PageHeader {
                            width,
                            height,
                            dpi,
                            image_filename,
                            reading_direction,
                        });
                    }
                    "RegionRefIndexed" if in_ancestor(&stack, "ReadingOrder") => {
                        if let Some(rref) = attr(&e, "regionRef", xml, pos, "RegionRefIndexed")? {
                            let idx = attr(&e, "index", xml, pos, "RegionRefIndexed")?
                                .and_then(|v| v.trim().parse::<u32>().ok())
                                .unwrap_or(reading_order.len() as u32);
                            reading_order.push((idx, rref));
                            has_explicit_order = true;
                        }
                    }
                    "TextRegion" => {
                        let id = attr(&e, "id", xml, pos, "TextRegion")?.unwrap_or_default();
                        let custom = attr(&e, "custom", xml, pos, "TextRegion")?;
                        let custom_order = custom.as_deref().and_then(parse_custom_reading_order);
                        if custom_order.is_some() {
                            has_explicit_order = true;
                        }
                        let reading_direction =
                            attr(&e, "readingDirection", xml, pos, "TextRegion")?;
                        for lang_attr in ["primaryLanguage", "secondaryLanguage"] {
                            if let Some(raw) = attr(&e, lang_attr, xml, pos, "TextRegion")?
                                && let Some(code) = clean_language(&raw)
                                && !languages.contains(&code)
                            {
                                languages.push(code);
                            }
                        }
                        region_stack.push(RawRegion {
                            id,
                            custom_order,
                            reading_direction,
                            coords: None,
                            lines: Vec::new(),
                            equivs: Vec::new(),
                        });
                    }
                    "TextLine" if !region_stack.is_empty() => {
                        let custom = attr(&e, "custom", xml, pos, "TextLine")?;
                        let custom_order = custom.as_deref().and_then(parse_custom_reading_order);
                        if custom_order.is_some() {
                            has_explicit_order = true;
                        }
                        active_line = Some(RawLine {
                            custom_order,
                            coords: None,
                            words: Vec::new(),
                            equivs: Vec::new(),
                        });
                    }
                    "Word" if active_line.is_some() => {
                        active_word = Some(RawWord {
                            coords: None,
                            equivs: Vec::new(),
                        });
                    }
                    "Coords" => {
                        let points = attr(&e, "points", xml, pos, "Coords")?;
                        if let Some(points) = points {
                            let parsed = parse_points(&points, xml, pos, "Coords")?;
                            if let Some((rect, non_rect)) = parsed {
                                if non_rect {
                                    notes.add(OcrXmlMatter::PolygonsSimplified, 1);
                                }
                                if let Some(w) = active_word.as_mut() {
                                    w.coords = Some(rect);
                                } else if let Some(l) = active_line.as_mut() {
                                    l.coords = Some(rect);
                                } else if let Some(r) = region_stack.last_mut() {
                                    r.coords = Some(rect);
                                }
                            }
                        }
                    }
                    "Baseline" if active_line.is_some() => {
                        if let Some(pts) = attr(&e, "points", xml, pos, "Baseline")?
                            && !pts.trim().is_empty()
                        {
                            notes.add(OcrXmlMatter::BaselinesOmitted, 1);
                        }
                    }
                    "TextEquiv" => {
                        let index = attr(&e, "index", xml, pos, "TextEquiv")?
                            .and_then(|v| v.trim().parse::<u32>().ok());
                        let conf = attr(&e, "conf", xml, pos, "TextEquiv")?
                            .and_then(|v| v.trim().parse::<f32>().ok())
                            .filter(|c| c.is_finite())
                            .map(|c| c.clamp(0.0, 1.0));
                        active_equiv = Some(RawTextEquiv {
                            index,
                            conf,
                            text: None,
                        });
                    }
                    "Unicode" if active_equiv.is_some() => {
                        in_unicode = true;
                        unicode_buf.clear();
                    }
                    _ => {}
                }
            }
            Event::End(e) => {
                let local = e.local_name().as_ref().to_string();
                match local.as_str() {
                    "Creator" if in_meta_field == Some(MetaField::Creator) => {
                        let v = meta_text.trim();
                        if !v.is_empty() {
                            creator = Some(v.to_string());
                        }
                        in_meta_field = None;
                    }
                    "Created" if in_meta_field == Some(MetaField::Created) => {
                        let v = meta_text.trim();
                        if !v.is_empty() {
                            created = Some(v.to_string());
                        }
                        in_meta_field = None;
                    }
                    "Unicode" if in_unicode => {
                        if let Some(eq) = active_equiv.as_mut() {
                            eq.text = Some(std::mem::take(&mut unicode_buf));
                        }
                        in_unicode = false;
                    }
                    "TextEquiv" => {
                        if let Some(eq) = active_equiv.take() {
                            if let Some(w) = active_word.as_mut() {
                                w.equivs.push(eq);
                            } else if let Some(l) = active_line.as_mut() {
                                l.equivs.push(eq);
                            } else if let Some(r) = region_stack.last_mut() {
                                r.equivs.push(eq);
                            }
                        }
                    }
                    "Word" => {
                        if let Some(w) = active_word.take()
                            && let Some(l) = active_line.as_mut()
                        {
                            l.words.push(w);
                        }
                    }
                    "TextLine" => {
                        if let Some(l) = active_line.take()
                            && let Some(r) = region_stack.last_mut()
                        {
                            r.lines.push(l);
                        }
                    }
                    "TextRegion" => {
                        if let Some(r) = region_stack.pop() {
                            regions.push(r);
                        }
                    }
                    _ => {}
                }
                stack.pop();
            }
            Event::Eof => break,
            other => {
                if in_unicode {
                    if let Some(t) = event_text(&other, xml, pos, "Unicode")? {
                        unicode_buf.push_str(&t);
                    }
                } else if in_meta_field.is_some()
                    && let Some(t) = event_text(
                        &other,
                        xml,
                        pos,
                        stack.last().map_or("Metadata", String::as_str),
                    )?
                {
                    meta_text.push_str(&t);
                }
            }
        }
    }

    let header = page_info
        .ok_or_else(|| OcrXmlRefused::at(xml, 0, Some("PcGts"), "missing <Page> element"))?;

    // Sort regions by <ReadingOrder> first, then `custom` readingOrder index, then document order.
    let order_map: HashMap<String, usize> = {
        let mut sorted = reading_order;
        sorted.sort_by_key(|(idx, _)| *idx);
        sorted
            .into_iter()
            .enumerate()
            .map(|(pos_idx, (_, id))| (id, pos_idx))
            .collect()
    };
    let mut indexed_regions: Vec<(usize, RawRegion)> = regions.into_iter().enumerate().collect();
    indexed_regions.sort_by_key(|(doc_idx, r)| {
        let by_ro = order_map.get(&r.id).copied();
        let by_custom = r.custom_order.map(|o| o as usize);
        match (by_ro, by_custom) {
            (Some(ro), _) => (0usize, ro, *doc_idx),
            (None, Some(c)) => (1usize, c, *doc_idx),
            (None, None) => (2usize, *doc_idx, *doc_idx),
        }
    });

    let pw = header.width;
    let ph = header.height;
    let page_rtl = header
        .reading_direction
        .as_deref()
        .is_some_and(|d| d.eq_ignore_ascii_case("right-to-left"));

    let mut built_regions = Vec::new();
    let mut total_lines = 0u32;
    let mut total_words = 0u32;

    for (_, mut raw_region) in indexed_regions {
        let mut indexed_lines: Vec<(usize, RawLine)> =
            raw_region.lines.drain(..).enumerate().collect();
        indexed_lines.sort_by_key(|(doc_idx, l)| match l.custom_order {
            Some(c) => (0usize, c as usize, *doc_idx),
            None => (1usize, *doc_idx, *doc_idx),
        });

        let region_text = best_equiv(&raw_region.equivs).map(|(t, _)| t.to_string());
        let region_rtl = raw_region
            .reading_direction
            .as_deref()
            .map(|d| d.eq_ignore_ascii_case("right-to-left"))
            .unwrap_or_else(|| page_rtl || region_text.as_deref().is_some_and(right_to_left));

        let mut built_lines: Vec<TextLine> = Vec::new();
        for (_, raw_line) in indexed_lines {
            let line_box = raw_line
                .coords
                .map(|(x, y, w, h)| norm_box(x, y, w, h, pw, ph));
            let line_equiv = best_equiv(&raw_line.equivs);
            let mut words: Vec<TextWord> = Vec::new();
            for raw_word in raw_line.words {
                let Some((wtext, wconf)) = best_equiv(&raw_word.equivs) else {
                    continue;
                };
                let trimmed = wtext.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let (wx, wy, ww, wh) = raw_word
                    .coords
                    .map(|(x, y, w, h)| norm_box(x, y, w, h, pw, ph))
                    .or(line_box)
                    .unwrap_or((0.0, 0.0, 0.05, 0.05));
                words.push(TextWord {
                    x: wx,
                    y: wy,
                    width: ww,
                    height: wh,
                    text: trimmed.to_string(),
                    confidence: wconf,
                });
            }
            let line_rtl = region_rtl || line_equiv.is_some_and(|(t, _)| right_to_left(t));
            if let Some(line) = build_line(
                line_box,
                words,
                line_equiv.map(|(t, _)| t),
                line_equiv.and_then(|(_, c)| c),
                line_rtl,
                &mut notes,
                1,
            ) {
                total_lines += 1;
                total_words += line.words.len() as u32;
                built_lines.push(line);
            }
        }

        let region_box = raw_region
            .coords
            .map(|(x, y, w, h)| norm_box(x, y, w, h, pw, ph));
        if let Some(region) = build_region(
            region_box,
            built_lines,
            region_text.as_deref(),
            &mut notes,
            1,
        ) {
            if region.lines.is_empty() {
                // Count whitespace-delimited words for region-only text summary.
                total_words += region.text.split_whitespace().count() as u32;
            }
            built_regions.push(region);
        }
    }

    let page_text = built_regions
        .iter()
        .map(|r| r.text.as_str())
        .filter(|t| !t.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n");

    if built_regions.is_empty() {
        notes.add(OcrXmlMatter::EmptyPages, 1);
    }

    let region_count = built_regions.len() as u32;
    let page = OcrXmlPage {
        number: 1,
        width: (pw.round().max(1.0)) as u32,
        height: (ph.round().max(1.0)) as u32,
        dpi: header.dpi,
        label: page_label,
        image_filename: header.image_filename,
        reading_direction: header.reading_direction,
        text: page_text,
        regions: built_regions,
        region_count,
        line_count: total_lines,
        word_count: total_words,
    };

    Ok(OcrXmlDocument {
        format: OcrXmlFormat::PageXml,
        schema_version,
        read_as: crate::text_reading::TextReading::Utf8,
        creator,
        created,
        languages,
        explicit_reading_order: has_explicit_order,
        pages: vec![page],
        notes: notes.finish(),
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MetaField {
    Creator,
    Created,
}

struct PageHeader {
    width: f64,
    height: f64,
    dpi: Option<f32>,
    image_filename: Option<String>,
    reading_direction: Option<String>,
}

struct RawRegion {
    id: String,
    custom_order: Option<u32>,
    reading_direction: Option<String>,
    coords: Option<(f64, f64, f64, f64)>,
    lines: Vec<RawLine>,
    equivs: Vec<RawTextEquiv>,
}

struct RawLine {
    custom_order: Option<u32>,
    coords: Option<(f64, f64, f64, f64)>,
    words: Vec<RawWord>,
    equivs: Vec<RawTextEquiv>,
}

struct RawWord {
    coords: Option<(f64, f64, f64, f64)>,
    equivs: Vec<RawTextEquiv>,
}

struct RawTextEquiv {
    index: Option<u32>,
    conf: Option<f32>,
    text: Option<String>,
}

fn in_ancestor(stack: &[String], name: &str) -> bool {
    stack.iter().rev().skip(1).any(|s| s == name)
}

fn schema_from_ns(ns: &str) -> Option<String> {
    ns.rsplit('/')
        .next()
        .filter(|s| s.starts_with("20"))
        .map(str::to_string)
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

type ParsedCoords = ((f64, f64, f64, f64), bool);

/// Parses PAGE `Coords/@points` (`"x1,y1 x2,y2 ..."`). Returns `((x, y, w, h), is_non_rectangular)`.
fn parse_points(
    raw: &str,
    xml: &[u8],
    pos: u64,
    element: &str,
) -> Result<Option<ParsedCoords>, OcrXmlRefused> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let mut pts: Vec<(f64, f64)> = Vec::new();
    for pair in trimmed.split_whitespace() {
        let Some((xs, ys)) = pair.split_once(',') else {
            return Err(OcrXmlRefused::at(
                xml,
                pos,
                Some(element),
                format!("malformed coordinate pair “{pair}” in points"),
            ));
        };
        let x: f64 = xs.parse().map_err(|_| {
            OcrXmlRefused::at(
                xml,
                pos,
                Some(element),
                format!("invalid x coordinate “{xs}” in points"),
            )
        })?;
        let y: f64 = ys.parse().map_err(|_| {
            OcrXmlRefused::at(
                xml,
                pos,
                Some(element),
                format!("invalid y coordinate “{ys}” in points"),
            )
        })?;
        if !x.is_finite() || !y.is_finite() {
            return Err(OcrXmlRefused::at(
                xml,
                pos,
                Some(element),
                "non-finite coordinate in points",
            ));
        }
        pts.push((x, y));
    }
    if pts.len() < 2 {
        return Ok(None);
    }
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for &(x, y) in &pts {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    let non_rect = !is_axis_aligned_rect(&pts, min_x, min_y, max_x, max_y);
    Ok(Some((
        (
            min_x,
            min_y,
            (max_x - min_x).max(0.0),
            (max_y - min_y).max(0.0),
        ),
        non_rect,
    )))
}

/// Checks whether a point list represents an axis-aligned rectangle (4 corners, or 5 with the
/// closing point repeated, all lying on the bounding box corners).
fn is_axis_aligned_rect(
    pts: &[(f64, f64)],
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
) -> bool {
    let unique_len = if pts.len() == 5 && pts.first() == pts.last() {
        4
    } else {
        pts.len()
    };
    if unique_len != 4 {
        return false;
    }
    pts[..4].iter().all(|&(x, y)| {
        let on_x = (x - min_x).abs() <= 0.5 || (x - max_x).abs() <= 0.5;
        let on_y = (y - min_y).abs() <= 0.5 || (y - max_y).abs() <= 0.5;
        on_x && on_y
    })
}

/// Parses Transkribus / eScriptorium `custom="readingOrder {index:3;}"`.
fn parse_custom_reading_order(custom: &str) -> Option<u32> {
    let after = custom.split("readingOrder").nth(1)?;
    let brace = after.split('{').nth(1)?;
    let inside = brace.split('}').next()?;
    for part in inside.split(';') {
        let part = part.trim();
        if let Some(val) = part.strip_prefix("index:") {
            return val.trim().parse::<u32>().ok();
        }
    }
    None
}

/// Picks the preferred `<TextEquiv>` (smallest explicit `index`, or first present with text).
fn best_equiv(equivs: &[RawTextEquiv]) -> Option<(&str, Option<f32>)> {
    equivs
        .iter()
        .enumerate()
        .filter_map(|(pos, e)| Some((e.index, pos, e.text.as_deref()?, e.conf)))
        .min_by_key(|(idx, pos, _, _)| (idx.is_none(), idx.unwrap_or(0), *pos))
        .map(|(_, _, text, conf)| (text, conf))
}
