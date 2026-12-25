//! A photograph's preparation (#53): what is done to one page of an image before it is read,
//! kept apart from the file, which is never changed.
//!
//! # Order and coordinates
//!
//! A page is prepared in this order, each step optional:
//!
//! 1. the file as photographed: decoded, turned upright by its EXIF orientation (a TIFF's page
//!    as it is stored: see below);
//! 2. turned by [`Preparation::turns`] quarter turns clockwise;
//! 3. cropped to [`Preparation::crop`], `[left, top, right, bottom]` of the page once turned;
//! 4. split in two at [`Preparation::fold`], a share of the kept part's width.
//!
//! Positions are whole ten-thousandths ([`WHOLE`] is the whole side), so a preparation compares,
//! hashes and is written exactly. What the engines read, and the review shows, is the piece at
//! the end (a half, or the kept page); [`Preparation::onto_photograph`] takes a box on it back to
//! fractions of the photograph of step 1, which is what ALTO and PAGE XML measure.
//!
//! # A page its file says lies on a side
//!
//! A scanner may store a TIFF's page as it lay on the glass, and mark in the file how to turn it.
//! That turn is the page's preparation until the researcher gives it one of their own
//! ([`PreparedPage::by_file`]), so a job made before Kalamu looked at the mark goes on reading
//! the page as it is stored. The researcher is shown the page upright, and what they choose on it
//! is kept as a preparation of the page as stored ([`Preparation::as_stored`]).
//!
//! # Identity
//!
//! A preparation belongs to a page of a file by the file's content: its SHA-256 and which of
//! its pages it is (a multi-page TIFF's frame, 1 for a photograph), the identity a page is read
//! under ([`crate::SourceFile::cache_identity`]). A job keeps the preparations it was made with
//! ([`crate::SourceFile::prepared`]); the job database keeps the latest for the next job.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

use crate::{PageHalf, PieceRef, SourceFile};

/// The whole of a side, in the units positions are given in: ten-thousandths.
pub const WHOLE: u16 = 10_000;
/// The least a crop keeps of the page each way: a tenth. Less is a slip, not a page.
pub const MIN_KEPT: u16 = 1_000;
/// The nearest a fold may stand to the kept part's edges: 5%. Nearer, one of the halves would
/// be a sliver.
pub const FOLD_MARGIN: u16 = 500;
/// The version of how a preparation is applied, in every cache key it enters: a change to the
/// order or the arithmetic above raises it, so no answer read the old way is reused.
pub const VERSION: u32 = 1;

/// What is done to one page of a photograph before it is read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Preparation {
    /// Quarter turns clockwise, 0 to 3, after the file's own orientation.
    #[serde(default)]
    pub turns: u8,
    /// The part of the page kept, once turned: `[left, top, right, bottom]` in ten-thousandths
    /// of its width and height. `None` keeps it whole.
    #[serde(default)]
    pub crop: Option<[u16; 4]>,
    /// Where the kept part is split into two pages, in ten-thousandths of its width from its
    /// left edge. `None` reads it as one page, even in a file whose spreads are split.
    #[serde(default)]
    pub fold: Option<u16>,
    /// Explicitly kept as a single page even when the file's spreads are split (unticking
    /// *Two pages side by side* on a spread without turning or cropping), or as the file stores
    /// it although the file says it lies on a side.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub keep_whole: bool,
}

/// A page's preparation and the page it belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PreparedPage {
    /// The SHA-256 of the page's file.
    pub sha256: String,
    /// Which page of the file it is, from 1: a multi-page TIFF's frame, 1 for a photograph.
    pub frame: u32,
    pub preparation: Preparation,
    /// The file's own turn and nothing else, not the researcher's doing: a TIFF whose scanner
    /// marked the page as lying on a side or upside down. Turned upright, the page is read as
    /// one photographed so, and split in the middle where its file's spreads are.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub by_file: bool,
}

/// Why a preparation cannot be kept. Never clamped: what the researcher saw is kept or refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum PreparationError {
    #[error("A page is turned by a quarter, a half or three quarters of a turn")]
    Turns,
    #[error("The part kept must lie on the page and keep at least a tenth of it each way")]
    Crop,
    #[error("The fold must stand between 5% and 95% of the page's width")]
    Fold,
    #[error(
        "Only the pages of an image can be turned, or split elsewhere than in the middle, not a PDF's"
    )]
    NotAnImage,
}

impl PreparationError {
    /// A stable id the interface translates.
    pub fn code(&self) -> &'static str {
        "media.preparation_invalid"
    }
}

/// A position in ten-thousandths as a fraction from 0 to 1.
fn fraction(units: u16) -> f32 {
    f32::from(units) / f32::from(WHOLE)
}

impl Preparation {
    /// Whether it does nothing: the page is read as photographed (split, or not, as its file's
    /// choice says).
    pub fn is_as_photographed(&self) -> bool {
        self.turns.is_multiple_of(4)
            && self.crop.is_none()
            && self.fold.is_none()
            && !self.keep_whole
    }

    /// The preparation, refused when a value lies outside what [`Preparation`] allows.
    pub fn checked(mut self) -> Result<Self, PreparationError> {
        if self.turns > 3 {
            return Err(PreparationError::Turns);
        }
        if let Some([left, top, right, bottom]) = self.crop {
            let lies = right <= WHOLE && bottom <= WHOLE;
            let keeps =
                right >= left.saturating_add(MIN_KEPT) && bottom >= top.saturating_add(MIN_KEPT);
            if !lies || !keeps {
                return Err(PreparationError::Crop);
            }
        }
        if let Some(fold) = self.fold {
            if !(FOLD_MARGIN..=WHOLE - FOLD_MARGIN).contains(&fold) {
                return Err(PreparationError::Fold);
            }
            self.keep_whole = false;
        }
        Ok(self)
    }

    /// What was chosen on a page shown upright, `turns` quarter turns clockwise from how its
    /// file stores it, as a preparation of the page as stored. Nothing chosen stays nothing:
    /// the page keeps its file's own turn.
    pub fn as_stored(self, turns: u8) -> Self {
        if turns.is_multiple_of(4) || self.is_as_photographed() {
            return self;
        }
        self.turned_on(turns)
    }

    /// [`Preparation::as_stored`] the other way: a preparation of the page as stored, as the
    /// researcher sees it on the page shown upright.
    pub fn as_shown(self, turns: u8) -> Self {
        if turns.is_multiple_of(4) || self.is_as_photographed() {
            return self;
        }
        self.turned_on(4 - turns % 4)
    }

    /// The preparation with the page brought to stand `turns` quarter turns clockwise from how it
    /// is shown, as *Turn right* brings it there: its crop keeps the same part of the photograph.
    /// Its fold, or a double page kept whole, holds upside down too; a page turned on its side
    /// has its two pages one above the other, and neither.
    pub fn turned_to(mut self, turns: u8) -> Self {
        let turns = turns % 4;
        let by = (turns + 4 - self.turns % 4) % 4;
        let across = |at: u16| WHOLE.saturating_sub(at);
        self.turns = turns;
        self.crop = self.crop.map(|[left, top, right, bottom]| match by {
            // A quarter clockwise takes the page's (x, y) to (1 - y, x).
            1 => [across(bottom), left, across(top), right],
            2 => [across(right), across(bottom), across(left), across(top)],
            3 => [top, across(right), bottom, across(left)],
            _ => [left, top, right, bottom],
        });
        match by {
            0 => {}
            2 => self.fold = self.fold.map(across),
            _ => (self.fold, self.keep_whole) = (None, false),
        }
        self
    }

    /// The preparation with `by` quarter turns more, its crop and its fold being of the page
    /// once turned. One left with nothing to do is still the researcher's choice, and kept.
    fn turned_on(mut self, by: u8) -> Self {
        self.turns = (self.turns % 4 + by % 4) % 4;
        self.keep_whole |= self.turns == 0 && self.crop.is_none() && self.fold.is_none();
        self
    }

    /// What a piece read after this preparation adds to its cache key: the version of how it is
    /// applied, then every value, so the same preparation always gives the same words and any
    /// change gives others.
    pub fn fix(&self) -> String {
        let crop = self.crop.map_or_else(
            || "-".to_string(),
            |[l, t, r, b]| format!("{l},{t},{r},{b}"),
        );
        let fold = self.fold.map_or_else(|| "-".to_string(), |f| f.to_string());
        format!("prepared:{VERSION}:t{}:c{crop}:f{fold}", self.turns % 4)
    }

    /// Width and height of the page once turned, from its size as photographed.
    pub fn turned_size(&self, (width, height): (u32, u32)) -> (u32, u32) {
        if self.turns % 2 == 1 {
            (height, width)
        } else {
            (width, height)
        }
    }

    /// The part kept, as `[left, top, right, bottom]` fractions of the page once turned.
    pub fn kept(&self) -> [f32; 4] {
        self.crop.map_or([0.0, 0.0, 1.0, 1.0], |c| c.map(fraction))
    }

    /// Where the kept part is split, as a fraction of its width; `None` when it is not.
    pub fn fold_fraction(&self) -> Option<f32> {
        self.fold.map(fraction)
    }

    /// A box on the piece read (`[x, y, width, height]` in fractions of it, from its top-left
    /// corner) as fractions of the photograph turned upright by its own orientation: back
    /// through the fold, the crop and the turn. A half of a page split without a fold of its own
    /// is put back from the middle, as a spread is split.
    pub fn onto_photograph(&self, half: Option<PageHalf>, b: [f32; 4]) -> [f32; 4] {
        onto_photograph(Some(self), half, b)
    }
}

/// [`Preparation::onto_photograph`] for a page that may have no preparation: a half then comes
/// from the middle of the page, and a whole page is as it was.
pub fn onto_photograph(
    prep: Option<&Preparation>,
    half: Option<PageHalf>,
    b: [f32; 4],
) -> [f32; 4] {
    let [x, y, w, h] = b;
    // From the half to the kept part.
    let fold = prep.and_then(Preparation::fold_fraction).unwrap_or(0.5);
    let (x, w) = match half {
        None => (x, w),
        Some(PageHalf::Left) => (x * fold, w * fold),
        Some(PageHalf::Right) => (fold + x * (1.0 - fold), w * (1.0 - fold)),
    };
    let Some(prep) = prep else {
        return [x, y, w, h];
    };
    // From the kept part to the page once turned.
    let [left, top, right, bottom] = prep.kept();
    let (x, w) = (left + x * (right - left), w * (right - left));
    let (y, h) = (top + y * (bottom - top), h * (bottom - top));
    // From the page turned back to the photograph: both corners carried, then ordered.
    let back = |px: f32, py: f32| -> (f32, f32) {
        match prep.turns % 4 {
            // A quarter clockwise took the photograph's (x, y) to (1 - y, x).
            1 => (py, 1.0 - px),
            2 => (1.0 - px, 1.0 - py),
            3 => (1.0 - py, px),
            _ => (px, py),
        }
    };
    let (ax, ay) = back(x, y);
    let (bx, by) = back(x + w, y + h);
    [ax.min(bx), ay.min(by), (ax - bx).abs(), (ay - by).abs()]
}

impl SourceFile {
    /// The preparation of page `number` of the source, as the job keeps it: found by the page's
    /// own file and frame, so a page moved in a document keeps its own. `None` for a page read
    /// as photographed.
    pub fn preparation(&self, number: u32) -> Option<&Preparation> {
        self.prepared_page(number).map(|p| &p.preparation)
    }

    /// [`SourceFile::preparation`], with whether it is the file's own turn.
    pub fn prepared_page(&self, number: u32) -> Option<&PreparedPage> {
        if self.prepared.is_empty() {
            return None;
        }
        let (sha256, at) = self.cache_identity(&PieceRef::page(number));
        let PieceRef::Page { number: frame, .. } = at else {
            return None;
        };
        self.prepared
            .iter()
            .find(|p| p.sha256 == sha256 && p.frame == frame)
            .filter(|p| !p.preparation.is_as_photographed())
    }

    /// What `piece` is read after, which its cache key says ([`Preparation::fix`]): its page's
    /// preparation, if it has one. A whole image read at once is its first page.
    pub fn prepared_piece(&self, piece: &PieceRef) -> Option<&PreparedPage> {
        let number = match piece {
            PieceRef::Page { number, .. } => *number,
            PieceRef::Whole if self.kind == crate::InputKind::Image => 1,
            _ => return None,
        };
        self.prepared_page(number)
    }

    /// The pages of the source and the file and frame each is read under, for the
    /// preparations to look up: every page of a document of images or of an image file; none
    /// for another source.
    pub fn page_identities(&self) -> Vec<(u32, String, u32)> {
        if self.kind != crate::InputKind::Image {
            return Vec::new();
        }
        let pages = self.page_count.unwrap_or(1).max(1);
        (1..=pages)
            .filter_map(|number| {
                let (sha256, at) = self.cache_identity(&PieceRef::page(number));
                match at {
                    PieceRef::Page { number: frame, .. } => {
                        Some((number, sha256.to_string(), frame))
                    }
                    _ => None,
                }
            })
            .collect()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
