//! Every letter of a page with its place, which the page's text is made from ([`super::lines`]).
//! The library that draws pages reads them: it knows each font's characters and widths, those of
//! the fourteen fonts a PDF need not carry too, and hands over each letter where it would draw it,
//! the hidden text of a scan made searchable included.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use hayro::hayro_interpret::font::{Glyph, GlyphRun};
use hayro::hayro_interpret::hayro_cmap::BfString;
use hayro::hayro_interpret::{
    BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, Image, ImageDrawProps,
    InterpreterCache, InterpreterSettings, InterpreterWarning, RenderContent, SoftMask,
    interpret_page,
};
use hayro::hayro_syntax::Pdf;
use hayro::hayro_syntax::object::{Dict, String as PdfString};
use hayro::kurbo::{Affine, BezPath, PathEl, Point, Rect, Shape, flatten};
use kalamu_core::letters::{joined, shaped_mark, unseen};
use unicode_normalization::UnicodeNormalization;

use crate::MediaError;

/// What a letter reads when the file does not say.
pub(super) const UNKNOWN: &str = "\u{fffd}";
/// The height of a flat stroke at the most, in thousandths of its font's size.
const STROKE: f64 = 200.0;

/// A letter of a page, or several the file gives one text for.
#[derive(Debug, Clone)]
pub(super) struct Letter {
    /// What it reads; empty for one that says nothing.
    pub text: String,
    /// The way its line goes, one long, and how far its line stands from the page's corner.
    pub along: (f64, f64),
    pub across: f64,
    /// Where it begins and ends on its line, in points.
    pub from: f64,
    pub to: f64,
    /// The size of its font, in points: across the line, and along it, which differ in letters
    /// made narrower or wider.
    pub size: f64,
    pub em: f64,
    /// Letters shown at one stroke have the same number.
    pub shown: u32,
    /// What its drawing tells, whatever the file says it reads.
    pub drawn: Drawn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Drawn {
    /// Nothing that matters.
    AsSaid,
    /// A bracket or a quotation mark hollow on its right, `(`. A font may show an Arabic line's
    /// `(` and say it is the `)` it was written as, or the other way round.
    Opens,
    /// One hollow on its left, `)`.
    Closes,
    /// A flat stroke the file gives no name: what stretches an Arabic word to fill its line.
    Stroke,
}

/// Whether `text` is one or more marks that stand over or under a letter.
pub(super) fn is_mark(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| joined(c) && !unseen(c))
}

/// The letters each page of `pdf` shows, or hides in what it shows, in the order the file writes
/// them, handed to `read` one page after the other. `halves` says which are one half of a spread.
/// With what is made of a page, whether it was read whole: not when the library stopped on it,
/// found nothing written there, or met a font it cannot read, whose plain ASCII it shows in
/// another font and whose other strings it leaves out.
pub(super) fn each_page<T>(
    pdf: Vec<u8>,
    halves: impl IntoIterator<Item = bool>,
    mut read: impl FnMut(Vec<Letter>) -> T,
) -> Result<Vec<(T, bool)>, MediaError> {
    let pdf = Pdf::new(pdf)
        .map_err(|e| MediaError::Pdf(format!("the page's text could not be read: {e:?}")))?;
    let cache = InterpreterCache::new();
    let unread = Arc::new(AtomicBool::new(false));
    let told = unread.clone();
    // The annotations are left out of the pages a model is sent, and of their text.
    let settings = InterpreterSettings {
        render_content: RenderContent::PAGE,
        warning_sink: Arc::new(move |warning| {
            if matches!(warning, InterpreterWarning::UnsupportedFont) {
                told.store(true, Ordering::Relaxed);
            }
        }),
        ..InterpreterSettings::default()
    };
    let pages = pdf.pages();
    Ok(pages
        .iter()
        .zip(halves)
        .map(|(page, half)| {
            // Nothing is drawn, so the size of the drawing does not matter.
            let mut context = Context::new(
                Affine::IDENTITY,
                Rect::new(0.0, 0.0, 1.0, 1.0),
                &cache,
                pdf.xref(),
                settings.clone(),
            );
            let shown = page.intersected_crop_box();
            let shown = Rect::new(shown.x0, shown.y0, shown.x1, shown.y1);
            let mut letters = Letters {
                part: Some(shown).filter(|part| part.width() > 0.0 && part.height() > 0.0),
                half,
                ..Letters::default()
            };
            unread.store(false, Ordering::Relaxed);
            let mut reads = || interpret_page(page, &mut context, &mut letters);
            let stopped = catch_unwind(AssertUnwindSafe(&mut reads)).is_err();
            if stopped {
                letters.all.clear();
            }
            let says = |letter: &Letter| !letter.text.trim().is_empty();
            let found = letters.elsewhere || letters.all.iter().any(says);
            let whole = found && !stopped && !unread.load(Ordering::Relaxed);
            (read(letters.all), whole)
        })
        .collect())
}

/// Collects a page's letters as they would be drawn.
#[derive(Default)]
struct Letters {
    all: Vec<Letter>,
    shown: u32,
    /// The part of the page that shows. What the file writes elsewhere is another page's of the
    /// same sheet; what it begins there and writes past the edge is this page's, unless the page
    /// is one `half` of a spread.
    part: Option<Rect>,
    half: bool,
    /// Whether the file writes something there that is not this page's.
    elsewhere: bool,
    /// The marked parts of the page being read, each with the text the file gives for it.
    said: Vec<Option<Said>>,
}

/// The text a file gives for a part of its page (`ActualText`), and the letter that stands for
/// that part once one is drawn.
struct Said {
    text: String,
    letter: Option<usize>,
    /// The width of the widest letter of the part, whose line is the part's.
    widest: f64,
}

impl<'a> Device<'a> for Letters {
    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, 'a>, props: DrawProps<'a>, _: &DrawMode) {
        self.shown += 1;
        let glyphs: Vec<(&Glyph<'_>, Affine)> = run
            .glyphs()
            .iter()
            .map(|glyph| (&**glyph, props.transform * glyph.transform()))
            .collect();
        let spaced = spaced(&glyphs);
        let mut letters: Vec<Letter> = glyphs
            .into_iter()
            .filter_map(|(glyph, placed)| letter(glyph, placed, spaced, self.shown))
            .collect();
        if let Some(part) = self.part {
            let shows = |letter: &Letter| part.contains(middle(letter));
            if self.half || !letters.iter().any(shows) {
                let written = letters.len();
                letters.retain(shows);
                self.elsewhere |= letters.len() < written;
            }
        }
        for letter in letters {
            self.add(letter);
        }
    }

    fn begin_marked_content(&mut self, _: &[u8], properties: Option<&Dict<'_>>) {
        let text = properties
            .and_then(|p| p.get::<PdfString<'_>>(b"ActualText"))
            .and_then(|text| {
                let text = lopdf::Object::string_literal(text.as_bytes().to_vec());
                lopdf::decode_text_string(&text).ok()
            });
        self.said.push(text.map(|text| Said {
            text,
            letter: None,
            widest: 0.0,
        }));
    }

    fn end_marked_content(&mut self) {
        self.said.pop();
    }

    fn draw_path(&mut self, _: &BezPath, _: DrawProps<'a>, _: &DrawMode) {}
    fn push_clip_path(&mut self, _: &ClipPath) {}
    fn push_transparency_group(
        &mut self,
        _: f32,
        _: Option<SoftMask<'a>>,
        _: BlendMode,
        _: bool,
        _: bool,
    ) {
    }
    fn draw_image(&mut self, _: Image<'a, '_>, _: ImageDrawProps<'a>) {}
    fn pop_clip(&mut self) {}
    fn pop_transparency_group(&mut self) {}
}

impl Letters {
    /// Adds a letter, or makes the part it belongs to as wide as they both are.
    fn add(&mut self, mut letter: Letter) {
        let Some(said) = self.said.iter_mut().flatten().next() else {
            letter.text = plain(&letter.text);
            self.all.push(letter);
            return;
        };
        let wide = letter.to - letter.from;
        let Some(part) = said.letter.and_then(|at| self.all.get_mut(at)) else {
            said.letter = Some(self.all.len());
            said.widest = wide;
            letter.text = plain(&said.text);
            if said.text.chars().count() != 1 {
                letter.drawn = Drawn::AsSaid;
            }
            self.all.push(letter);
            return;
        };
        if part.along != letter.along {
            return;
        }
        part.from = part.from.min(letter.from);
        part.to = part.to.max(letter.to);
        if wide > said.widest {
            said.widest = wide;
            part.across = letter.across;
            (part.size, part.em) = (letter.size, letter.em);
        }
    }
}

fn middle(letter: &Letter) -> Point {
    let (along, at) = (letter.along, (letter.from + letter.to) / 2.0);
    Point::new(
        along.0 * at - along.1 * letter.across,
        along.1 * at + along.0 * letter.across,
    )
}

/// How wide a letter is for each unit of its width, in letters shown at one stroke that are not
/// all drawn on one scale: their font is not in the file, and each letter of the one in its place
/// was stretched to the width the file gives, which their places alone still tell.
fn spaced(glyphs: &[(&Glyph<'_>, Affine)]) -> Option<f64> {
    let long = |placed: &Affine| {
        let [a, b, ..] = placed.as_coeffs();
        a.hypot(b)
    };
    let scales = || glyphs.iter().map(|(_, placed)| long(placed));
    let (least, most) = (
        scales().fold(f64::MAX, f64::min),
        scales().fold(0.0, f64::max),
    );
    if most <= least * 1.002 {
        return None;
    }
    let place = |placed: &Affine| Point::ORIGIN + placed.translation();
    let mut each: Vec<f64> = glyphs
        .windows(2)
        .filter_map(|pair| {
            let wide = f64::from(width(pair[0].0));
            let far = place(&pair[0].1).distance(place(&pair[1].1));
            (wide > 0.0 && far > 0.0).then_some(far / wide)
        })
        .collect();
    each.sort_by(f64::total_cmp);
    each.get(each.len() / 2).copied()
}

/// The room a glyph takes on its line, in thousandths of its size.
fn width(glyph: &Glyph<'_>) -> f32 {
    match glyph {
        Glyph::Outline(glyph) => glyph.advance_width(),
        Glyph::Type3(glyph) => glyph.advance_width(),
    }
    .unwrap_or(0.0)
}

/// A glyph as it stands once `placed` on the page, as wide as `spaced` says when it does. `None`
/// for one that no page can show.
fn letter(glyph: &Glyph<'_>, placed: Affine, spaced: Option<f64>, shown: u32) -> Option<Letter> {
    let [a, b, c, d, x, y] = placed.as_coeffs();
    let (long, high) = (a.hypot(b), c.hypot(d));
    if !(long > 0.0 && high > 0.0 && [x, y, long, high].iter().all(|n| n.is_finite())) {
        return None;
    }
    // Text drawn the wrong way round, by a program that turned the page over, is read as it is
    // seen: from its left.
    let turned = a * d - b * c < 0.0;
    let way = if turned { -1.0 } else { 1.0 };
    let along = (way * a / long, way * b / long);
    let (at, across) = (x * along.0 + y * along.1, y * along.0 - x * along.1);
    let unit = spaced.unwrap_or(long);
    let end = at + way * f64::from(width(glyph)) * unit;
    let mut letter = Letter {
        text: written(glyph),
        along,
        across,
        from: at.min(end),
        to: at.max(end),
        size: high * 1000.0,
        em: unit * 1000.0,
        shown,
        drawn: Drawn::AsSaid,
    };
    if let Glyph::Outline(glyph) = glyph {
        if is_mark(&letter.text) {
            // A mark takes no room on its line, and is drawn away from where it is said to be.
            let ink = glyph.outline().bounding_box();
            if ink.width() > 0.0 {
                let ends = [ink.x0, ink.x1].map(|x| at + way * x * long);
                letter.from = ends[0].min(ends[1]);
                letter.to = ends[0].max(ends[1]);
            }
        } else if letter.text.chars().all(is_bracket) {
            letter.drawn = match hollow_on_its_right(&glyph.outline()) {
                Some(right) if right != turned => Drawn::Opens,
                Some(_) => Drawn::Closes,
                None => Drawn::AsSaid,
            };
        } else if letter.text == UNKNOWN {
            let ink = glyph.outline().bounding_box();
            if ink.width() <= 0.0 {
                letter.text = " ".into();
            } else if ink.height() < STROKE && ink.width() >= ink.height() {
                letter.drawn = Drawn::Stroke;
            }
        }
    }
    Some(letter)
}

/// What the file says a glyph reads.
fn written(glyph: &Glyph<'_>) -> String {
    let text = match glyph.as_unicode() {
        Some(BfString::Char(c)) => c.to_string(),
        Some(BfString::String(text)) => text,
        None => return UNKNOWN.into(),
    };
    // A program that did not know a letter may have written a zero for it.
    if text.chars().any(|c| c.is_control() && !c.is_whitespace()) {
        return UNKNOWN.into();
    }
    text
}

fn is_bracket(c: char) -> bool {
    matches!(
        c,
        '(' | ')' | '[' | ']' | '{' | '}' | '<' | '>' | '«' | '»' | '‹' | '›'
    )
}

/// Whether the bracket or quotation mark that `outline` draws is hollow on its right: its middle
/// then stands further left than its two ends.
fn hollow_on_its_right(outline: &BezPath) -> Option<bool> {
    let ink = outline.bounding_box();
    if ink.width() <= 0.0 || ink.height() <= 0.0 {
        return None;
    }
    let (mut middle, mut ends) = ((0.0, 0.0), (0.0, 0.0));
    let mut weigh = |from: Point, to: Point| {
        let steps = 8;
        let long = from.distance(to) / f64::from(steps);
        for step in 0..steps {
            let at = from.lerp(to, (f64::from(step) + 0.5) / f64::from(steps));
            let high = (at.y - ink.y0) / ink.height();
            let part = match high {
                h if (0.4..0.6).contains(&h) => &mut middle,
                h if !(0.2..0.8).contains(&h) => &mut ends,
                _ => continue,
            };
            part.0 += at.x * long;
            part.1 += long;
        }
    };
    let mut last = Point::ORIGIN;
    flatten(
        outline.iter(),
        ink.height() / 50.0,
        |element| match element {
            PathEl::MoveTo(to) => last = to,
            PathEl::LineTo(to) => {
                weigh(last, to);
                last = to;
            }
            _ => {}
        },
    );
    let mean = |(sum, long): (f64, f64)| (long > 0.0).then_some(sum / long);
    let (middle, ends) = (mean(middle)?, mean(ends)?);
    ((middle - ends).abs() > ink.width() / 50.0).then_some(middle < ends)
}

/// `text` with each letter as it is typed, not in the shape it is drawn in: a font may name the
/// shape an Arabic letter takes in its word, or two letters joined (`ﬁ`). A hyphen the page shows
/// is one, though the file may call it one that shows only at a line's end; what only tells the
/// way a text is read is left out, its letters being put in that order from their places.
fn plain(text: &str) -> String {
    let told = |c: char| matches!(c, '\u{feff}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    let shaped = |c: char| matches!(c, '\u{fb00}'..='\u{fdf9}' | '\u{fe70}'..='\u{fefc}');
    if text.chars().all(|c| c < '\u{200e}' && c != '\u{ad}') {
        return text.to_owned();
    }
    let mut out = String::new();
    for c in text.chars().filter(|c| !told(*c)) {
        if c == '\u{ad}' {
            out.push('-');
        } else if shaped_mark(c) {
            // A mark's own shape is told from its letter by a space or a stroke before it.
            let letters = std::iter::once(c).nfkc();
            out.extend(letters.filter(|c| !matches!(c, ' ' | '\u{640}')));
        } else if shaped(c) {
            out.extend(std::iter::once(c).nfkc());
        } else {
            out.push(c);
        }
    }
    out
}
