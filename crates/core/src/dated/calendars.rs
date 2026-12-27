//! Years of the Hijri calendar. One on its own is not read. Beside the same year of ours,
//! `1344/1926`, it is told by converting it, and ours is kept.

use super::words::{HIJRI, HIJRI_MONTHS};
use super::{Dated, Reader};

impl Reader {
    /// Whether the year that ends just before `end` is of the Hijri calendar: said after it, or
    /// by the month before it.
    pub(super) fn hijri(&self, at: usize, end: usize) -> bool {
        // *Rabi al-awwal 1344*: the words just before the year, a day or a bracket ending them.
        let month = (0..at)
            .rev()
            .take_while(|i| {
                self.word(*i).is_some() || matches!(self.mark(*i), Some('-' | '\'' | '’'))
            })
            .take(4)
            .any(|i| self.is(i, HIJRI_MONTHS));
        let after = if self.is(end, &["de", "of"]) { 4 } else { 1 };
        month || (end..end + after).any(|i| self.is(i, HIJRI))
    }
}

/// Whether the Hijri year `hijri` falls in `year`, give or take one. It counts from 622, and
/// thirty-four of its years are thirty-three of ours.
fn same_year(hijri: i32, year: i32) -> bool {
    hijri < 1500 && (hijri - hijri / 33 + 622 - year).abs() <= 1
}

/// Of two dates written together, the Gregorian one, when the other is the same year by the Hijri
/// calendar: `1344/1926`, `1926 (1344)`.
pub(super) fn gregorian(a: Dated, b: Dated) -> Option<Dated> {
    if a.centuries() || b.centuries() {
        None
    } else if same_year(a.from.year, b.from.year) {
        Some(b)
    } else {
        same_year(b.from.year, a.from.year).then_some(a)
    }
}
