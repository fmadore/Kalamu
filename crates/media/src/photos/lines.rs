//! Which way a page's lines run: across it, or down it when the page lies on its side, as a
//! page photographed or scanned a quarter turn off does. A model still reads such a page, and
//! writes words that look right and are not the page's (#607).
//!
//! The page is judged square by square. The ink of a square is averaged along rows, at a few
//! slants since a page is seldom quite straight, and along columns. Lines of writing make the
//! average along them rise and fall from line to line, evenly, and leave the other nearly flat.
//! So two things are compared between the two directions: how much the average varies, and how
//! regularly it comes back. The second is what keeps a table of figures from being taken for a
//! page on its side: its columns vary as much as its rows, but its rows come back evenly.
//! Ruled lines are taken away first: they say how a page was ruled, not how it was written.
//!
//! It cannot say to which side the page was turned, nor see a page upside down. See
//! [the decision](../../../../docs/decisions/2026-12-28-a-page-on-its-side.md).

use super::grey::Grey;

/// The side of the squares, in pixels of the working copy, and how far apart they start.
const SQUARE: usize = 256;
const STEP: usize = SQUARE / 2;
/// The fewest squares holding ink a page is judged from.
const FEWEST: usize = 6;
/// The share of a square that must be inked for it to be heard.
const LEAST_INK: f32 = 0.008;
/// Ink is what is darker than the paper around it (its average over `2 × AROUND + 1` pixels)
/// by more than `GRAIN` grey levels, and as dark as can be from `GRAIN + FULL`.
const AROUND: usize = 15;
const GRAIN: f32 = 8.0;
const FULL: f32 = 60.0;
/// A ruled line: along `2 × RULE + 1` pixels, at least `RULE_SHARE` of them inked by `RULE_INK`.
const RULE: usize = 48;
const RULE_SHARE: f32 = 0.8;
const RULE_INK: f32 = 0.25;
/// The averages are taken over pieces of this many pixels, shifted from one to the next to
/// follow a slant: `SLANTS` slants each way, `SLANT` apart, up to seven degrees.
const PIECE: usize = 16;
const PIECES: usize = SQUARE / PIECE;
const SLANTS: i32 = 6;
const SLANT: f32 = 0.02;
/// What varies more slowly than this many pixels to each side is shading, not lines.
const SLOW: usize = 40;
/// The farthest apart two lines are looked for, and the nearest.
const FARTHEST: usize = 96;
const NEAREST: usize = 6;
/// A variation so small, beside the ink's own, that a direction is as good as flat.
const FLAT: f32 = 1e-3;
/// How far one square's variations may count, and how much their regularity counts beside them.
const MOST: f32 = 1.5;
const REGULARITY: f32 = 2.0;

/// How plain a direction must be to be said. Settled on 980 pictures from public collections
/// (newspapers, books, typescripts, letters, registers, tables of figures, manuscripts in Latin
/// and Arabic script, plants, maps, press photographs). No page of writing standing upright goes
/// below -0.86, a dense table of figures; a wooden stick and a photograph of skaters do. Turned
/// on their side, all the typescripts and 98 to 100% of the print are found, about 80% of the
/// tables and three quarters of the older letters and manuscripts. A page written from top to
/// bottom, as Chinese or Japanese may be, can be said to lie on its side though it stands: 9 of
/// 36 pages of Chinese woodblock print were.
const PLAIN: f32 = 1.0;

/// Which way a page's lines run, as its file shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lines {
    /// Across the page, as on a page standing upright (or upside down, which is not told).
    Across,
    /// Down the page: it lies on its side.
    Down,
    /// Too little is written to say, or the lines are not plain either way.
    Unsure,
}

impl Lines {
    /// The same lines once the page is turned by so many quarter turns.
    pub fn turned(self, turns: u8) -> Self {
        match self {
            Self::Across if turns % 2 == 1 => Self::Down,
            Self::Down if turns % 2 == 1 => Self::Across,
            as_it_was => as_it_was,
        }
    }
}

/// Which way the lines of a page already reduced to [`super::measure::WORK_SIDE`] run.
pub(crate) fn lines(work: &Grey) -> Lines {
    match direction(work) {
        plain if plain > PLAIN => Lines::Across,
        plain if plain < -PLAIN => Lines::Down,
        _ => Lines::Unsure,
    }
}

/// Which way the lines run, and how plainly: above zero across the page, below zero down it.
/// The page turned by a quarter gives about the same number with its sign changed.
pub(crate) fn direction(work: &Grey) -> f32 {
    let (w, h) = (work.w, work.h);
    if w < SQUARE || h < SQUARE {
        return 0.0;
    }
    let ink = ink(work);
    // Four squares at most share a place: with less ink than this, too few hold enough. A blank
    // page is left at once.
    let inked: f64 = ink.iter().map(|&v| f64::from(v)).sum();
    if 4.0 * inked < f64::from(LEAST_INK) * (FEWEST * SQUARE * SQUARE) as f64 {
        return 0.0;
    }
    let ink = without_rules(ink, w, h);
    let rows = Averages::along_rows(&ink, w, h);
    let columns = Averages::along_columns(&ink, w, h);
    let mut heard = Vec::new();
    for y in (0..=h - SQUARE).step_by(STEP) {
        for x in (0..=w - SQUARE).step_by(STEP) {
            let Some(spread) = spread(&ink, w, x, y) else {
                continue;
            };
            let across = rows.waves(y, x / PIECE);
            let down = columns.waves(x, y / PIECE);
            let ratio = (across.height / spread + FLAT) / (down.height / spread + FLAT);
            heard
                .push(ratio.ln().clamp(-MOST, MOST) + REGULARITY * (across.regular - down.regular));
        }
    }
    if heard.len() < FEWEST {
        return 0.0;
    }
    heard.iter().sum::<f32>() / heard.len() as f32
}

/// How much ink each pixel holds, 0 to 1, the paper's shade and grain left out.
fn ink(work: &Grey) -> Vec<f32> {
    work.detail(AROUND)
        .px
        .iter()
        .map(|v| (-v - GRAIN).clamp(0.0, FULL) / FULL)
        .collect()
}

/// The ink without the ruled lines, across or down. A line a pixel or so off straight is still
/// one: its neighbours to each side are looked at with it.
fn without_rules(mut ink: Vec<f32>, w: usize, h: usize) -> Vec<f32> {
    let on: Vec<bool> = ink.iter().map(|&v| v > RULE_INK).collect();
    let mut ruled = vec![false; ink.len()];
    // How many are inked in each column down to each row, then in each row up to each column.
    let mut above = vec![0u32; w * (h + 1)];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let here = on[i] || (x > 0 && on[i - 1]) || (x + 1 < w && on[i + 1]);
            above[i + w] = above[i] + u32::from(here);
        }
    }
    for y in 0..h {
        let (from, to) = (y.saturating_sub(RULE), (y + RULE + 1).min(h));
        let least = RULE_SHARE * (to - from) as f32;
        for x in 0..w {
            ruled[y * w + x] = (above[to * w + x] - above[from * w + x]) as f32 >= least;
        }
    }
    let mut before = vec![0u32; w + 1];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let here = on[i] || (y > 0 && on[i - w]) || (y + 1 < h && on[i + w]);
            before[x + 1] = before[x] + u32::from(here);
        }
        for x in 0..w {
            let (from, to) = (x.saturating_sub(RULE), (x + RULE + 1).min(w));
            let least = RULE_SHARE * (to - from) as f32;
            ruled[y * w + x] |= (before[to] - before[from]) as f32 >= least;
        }
    }
    for (v, _) in ink.iter_mut().zip(ruled).filter(|(_, ruled)| *ruled) {
        *v = 0.0;
    }
    ink
}

/// How much the ink of the square at (`x`, `y`) varies; `None` when it holds too little.
fn spread(ink: &[f32], w: usize, x: usize, y: usize) -> Option<f32> {
    let (mut sum, mut squares) = (0.0f64, 0.0f64);
    for row in ink.chunks_exact(w).skip(y).take(SQUARE) {
        for &v in &row[x..x + SQUARE] {
            sum += f64::from(v);
            squares += f64::from(v) * f64::from(v);
        }
    }
    let n = (SQUARE * SQUARE) as f64;
    let mean = sum / n;
    (mean >= f64::from(LEAST_INK)).then_some((squares / n - mean * mean + 1e-9) as f32)
}

/// What the averages of a square along one direction say.
struct Waves {
    /// How much they rise and fall.
    height: f32,
    /// How evenly they come back, from 0 to 1.
    regular: f32,
}

/// The ink averaged over [`PIECE`] pixels along one direction, as one list for each piece of
/// the page's width (or height), from one end of the page to the other.
struct Averages {
    long: usize,
    px: Vec<f32>,
}

impl Averages {
    fn along_rows(ink: &[f32], w: usize, h: usize) -> Self {
        let pieces = w / PIECE;
        let mut px = vec![0.0; pieces * h];
        for (y, row) in ink.chunks_exact(w).enumerate() {
            for (n, piece) in row.as_chunks::<PIECE>().0.iter().enumerate() {
                px[n * h + y] = piece.iter().sum::<f32>() / PIECE as f32;
            }
        }
        Self { long: h, px }
    }

    fn along_columns(ink: &[f32], w: usize, h: usize) -> Self {
        let pieces = h / PIECE;
        let mut px = vec![0.0; pieces * w];
        for (y, row) in ink.chunks_exact(w).take(pieces * PIECE).enumerate() {
            let piece = y / PIECE * w;
            for (to, v) in px[piece..piece + w].iter_mut().zip(row) {
                *to += v / PIECE as f32;
            }
        }
        Self { long: w, px }
    }

    /// The lines of a square starting at `start` and at piece `first`, along the slant that
    /// shows them best.
    fn waves(&self, start: usize, first: usize) -> Waves {
        let (height, profile) = (-SLANTS..=SLANTS)
            .map(|slant| {
                let profile = quick(&self.profile(start, first, slant as f32 * SLANT));
                let height = profile.iter().map(|v| v * v).sum::<f32>() / SQUARE as f32;
                (height, profile)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap_or((0.0, [0.0; SQUARE]));
        Waves {
            height,
            regular: regularity(profile),
        }
    }

    /// The square's pieces averaged, each shifted to follow the slant.
    fn profile(&self, start: usize, first: usize, slant: f32) -> [f32; SQUARE] {
        let mut out = [0.0; SQUARE];
        for n in 0..PIECES {
            let along = (n as f32 - (PIECES - 1) as f32 / 2.0) * PIECE as f32;
            let shift = (slant * along).round() as isize;
            let piece = &self.px[(first + n) * self.long..(first + n + 1) * self.long];
            for (i, to) in out.iter_mut().enumerate() {
                let at = (start + i).saturating_add_signed(shift).min(self.long - 1);
                *to += piece[at] / PIECES as f32;
            }
        }
        out
    }
}

/// A profile without what varies slowly along it (shading) nor from one pixel to the next.
fn quick(profile: &[f32; SQUARE]) -> [f32; SQUARE] {
    let mut before = [0.0f32; SQUARE + 1];
    for (i, v) in profile.iter().enumerate() {
        before[i + 1] = before[i] + v;
    }
    let average = |i: usize, r: usize| {
        let (from, to) = (i.saturating_sub(r), (i + r + 1).min(SQUARE));
        (before[to] - before[from]) / (to - from) as f32
    };
    std::array::from_fn(|i| average(i, 1) - average(i, SLOW))
}

/// How alike a profile is to itself a line farther on: 1 when it comes back the same.
fn regularity(mut profile: [f32; SQUARE]) -> f32 {
    let mean = profile.iter().sum::<f32>() / SQUARE as f32;
    let mut energy = [0.0f32; SQUARE + 1];
    for (i, v) in profile.iter_mut().enumerate() {
        *v -= mean;
        energy[i + 1] = energy[i] + *v * *v;
    }
    let likeness = |apart: usize| {
        let both: f32 = profile
            .iter()
            .zip(&profile[apart..])
            .map(|(a, b)| a * b)
            .sum();
        let whole = energy[SQUARE - apart] * (energy[SQUARE] - energy[apart]);
        both / (whole.sqrt() + 1e-12)
    };
    // A profile is like itself close by: the next line is looked for once it no longer is.
    let Some(apart) = (0..=FARTHEST).find(|&apart| likeness(apart) < 0.1) else {
        return 0.0;
    };
    (apart.max(NEAREST)..=FARTHEST)
        .map(likeness)
        .fold(f32::MIN, f32::max)
}
