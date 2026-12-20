//! Input checks: cheap tests on page sizes and metadata that predict a poor result.

use kalamu_core::WarningKind;

use crate::PdfSource;
use crate::image_source::Shape;

/// Wider than tall by this much looks like two pages side by side. A4 landscape is 1.41; a
/// double spread of A4 portrait pages is 1.41 too, so this flags both and lets the user decide.
pub(crate) const SPREAD_RATIO: f32 = 1.25;

/// Below this, small print, diacritics and handwriting become guesswork.
const MIN_DPI: u32 = 200;

/// Images whose resolution would be lower than this are figures, not page scans.
const MIN_SCAN_DPI: u32 = 50;

/// Pages checked for slow tests (text layer, image resolution) on long PDFs.
pub(crate) const SAMPLE: u32 = 10;

pub(crate) fn pdf_warnings(pdf: &PdfSource) -> Vec<WarningKind> {
    let mut out = Vec::new();
    let pages = pdf.page_count();

    let spreads: Vec<u32> = (1..=pages).filter(|&n| pdf.is_spread(n)).collect();
    if !spreads.is_empty() {
        out.push(WarningKind::DoublePageSpread { pages: spreads });
    }

    let sampled: Vec<u32> = (1..=pages.min(SAMPLE)).collect();
    let mut readable_text_pages: Vec<u32> = Vec::new();
    let mut unreadable_pages: Vec<u32> = Vec::new();
    for &n in &sampled {
        let text = pdf.page_text(n).unwrap_or_default();
        let has_alnum = text.chars().filter(|c| c.is_alphanumeric()).count() > 40;
        let non_ws = text.chars().filter(|c| !c.is_whitespace()).count();
        let unreadable = if non_ws >= crate::text_quality::MIN_NON_WS_CHARS {
            crate::text_quality::is_unreadable_text(&text)
        } else {
            !has_alnum && pdf.image_dpi(n).is_none() && pdf.has_drawn_text_shapes(n)
        };
        if unreadable {
            unreadable_pages.push(n);
        } else if has_alnum {
            readable_text_pages.push(n);
        }
    }
    // Only scanned pages: a born-digital page's images are logos and figures. An image narrower
    // than a 50 dpi page is a figure, not a scan.
    let low: Vec<(u32, u32)> = sampled
        .iter()
        .copied()
        .filter(|n| !readable_text_pages.contains(n))
        .filter_map(|n| pdf.image_dpi(n).map(|dpi| (n, dpi)))
        .filter(|&(_, dpi)| (MIN_SCAN_DPI..MIN_DPI).contains(&dpi))
        .collect();
    if let Some(lowest) = low.iter().map(|&(_, dpi)| dpi).min() {
        out.push(WarningKind::LowResolution {
            pages: low.iter().map(|&(n, _)| n).collect(),
            dpi: lowest,
        });
    }

    if !readable_text_pages.is_empty() {
        out.push(WarningKind::HasTextLayer {
            pages_with_text: readable_text_pages.len() as u32,
        });
    }
    if !unreadable_pages.is_empty() {
        out.push(WarningKind::UnreadableTextLayer {
            pages: unreadable_pages,
        });
    }
    out
}

pub(crate) fn image_warnings(img: &Shape) -> Vec<WarningKind> {
    let mut out = Vec::new();
    if !img.is_decodable() {
        out.push(WarningKind::UnsupportedImage {
            detail: "HEIC/HEIF photos are sent as they are; only Gemini reads them.".into(),
        });
        return out;
    }
    let pages = img.page_count();
    // Each page as it will be read (#53): turned, cropped and split as its preparation says,
    // from its size alone. A page without one is the photograph as it is.
    let read: Vec<(u32, Vec<(u32, u32)>)> = (1..=pages)
        .filter_map(|n| img.read_sizes(n).map(|sizes| (n, sizes)))
        .collect();
    let spreads: Vec<u32> = read
        .iter()
        .filter(|(n, sizes)| match img.preparation(*n) {
            // Prepared: a spread only when it is still read as one wide page, neither split
            // at a fold nor kept whole on purpose.
            Some(prep) => {
                prep.fold.is_none()
                    && !prep.keep_whole
                    && sizes.iter().any(|&(w, h)| looks_like_a_spread(w, h))
            }
            None => img.is_spread(*n),
        })
        .map(|(n, _)| *n)
        .collect();
    if !spreads.is_empty() {
        out.push(WarningKind::DoublePageSpread { pages: spreads });
    }
    // Without a reliable DPI tag, assume the long side of what is read is an A4 page (11.7 in):
    // the photograph, or what its preparation keeps of it, each half of a fold a page. A crop
    // that keeps too few pixels is warned as the low resolution it leaves.
    let low: Vec<(u32, u32)> = read
        .iter()
        .filter_map(|(n, sizes)| {
            let dpi = sizes.iter().map(|&(w, h)| assumed_dpi(w, h)).min()?;
            (dpi < MIN_DPI).then_some((*n, dpi))
        })
        .collect();
    if let Some(lowest) = low.iter().map(|&(_, dpi)| dpi).min() {
        out.push(WarningKind::LowResolution {
            pages: low.iter().map(|&(n, _)| n).collect(),
            dpi: lowest,
        });
    }
    out
}

/// Whether a page `w` by `h` pixels is wider than a page by [`SPREAD_RATIO`].
pub(crate) fn looks_like_a_spread(w: u32, h: u32) -> bool {
    h > 0 && w as f32 / h as f32 > SPREAD_RATIO
}

/// The resolution of a page `w` by `h` pixels whose long side is taken for an A4 page's.
fn assumed_dpi(w: u32, h: u32) -> u32 {
    (w.max(h) as f32 / 11.7) as u32
}
