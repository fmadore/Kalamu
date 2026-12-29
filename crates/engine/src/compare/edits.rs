//! How many insertions, deletions and substitutions turn one text into another, over its
//! characters or its words. The distance table is worked out sixty-four rows at a time (Myers
//! 1999, in blocks as Hyyrö 2003 gives it), and first of all near its diagonal alone (Ukkonen
//! 1985): two readings of a page differ by a few letters in a hundred, and the shortest way from
//! one to the other then never strays far. A whole transcript runs to a hundred thousand
//! characters, a job to thousands of pages, and each is scored again after a correction.

use std::collections::HashMap;
use std::hash::Hash;

/// How far from the diagonal the first try goes, in rows.
const NEAR: usize = 32;

/// The edits between two texts given item by item.
pub(super) fn edits<T: Eq + Hash>(hypothesis: &[T], reference: &[T]) -> usize {
    let (h, r) = differing(hypothesis, reference);
    let (down, across) = if h.len() <= r.len() { (h, r) } else { (r, h) };
    if down.is_empty() {
        return across.len();
    }
    let table = Table::new(down, across);
    let mut beside = NEAR;
    loop {
        // Half of the table or more: as well all of it.
        if table.longer + 2 * beside >= table.rows / 2 {
            beside = table.rows;
        }
        let found = table.distance(beside);
        // A way that strays further costs more than this: none is shorter than the one found.
        if found <= table.longer + 2 * beside + 1 || beside >= table.rows {
            return found;
        }
        // The way found bounds how far a shorter one can stray.
        beside = ((found - table.longer) / 2).min(beside * 4);
    }
}

/// Two texts without what they begin and end alike with.
fn differing<'a, T: PartialEq>(a: &'a [T], b: &'a [T]) -> (&'a [T], &'a [T]) {
    let alike = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[alike..], &b[alike..]);
    let alike = a.iter().rev().zip(b.iter().rev());
    let alike = alike.take_while(|(x, y)| x == y).count();
    (&a[..a.len() - alike], &b[..b.len() - alike])
}

/// Sixty-four rows of the table's current column: whether each is one more, or one less, than the
/// row above it.
#[derive(Clone, Copy)]
struct Block {
    more: u64,
    less: u64,
}

impl Block {
    /// Each row one more than the row above it: the way straight down.
    const DOWN: Self = Self {
        more: u64::MAX,
        less: 0,
    };

    /// Moves to the next column, whose item is found in the rows of `same`. `above` says whether
    /// the row above the first is one more, or one less, than in the column before; what is
    /// returned says so of each of its own.
    fn next(&mut self, same: u64, (more_above, less_above): (u64, u64)) -> (u64, u64) {
        let across_same = same | less_above;
        let level = same | self.less;
        let kept = ((across_same & self.more).wrapping_add(self.more) ^ self.more) | across_same;
        let more_across = self.less | !(kept | self.more);
        let less_across = self.more & kept;
        let shifted_more = more_across << 1 | more_above;
        let shifted_less = less_across << 1 | less_above;
        self.more = shifted_less | !(level | shifted_more);
        self.less = shifted_more & level;
        (more_across, less_across)
    }
}

/// The distance table of two texts: the shorter one's items down, the longer one's across.
struct Table {
    rows: usize,
    /// How many more items the longer text has.
    longer: usize,
    /// For each different item of the shorter text, where it stands: a bit for each place, kept
    /// for the blocks of sixty-four places that hold it.
    places: Vec<Vec<(usize, u64)>>,
    /// The item of each column, among those; none when the shorter text lacks it.
    across: Vec<Option<usize>>,
}

impl Table {
    fn new<T: Eq + Hash>(down: &[T], across: &[T]) -> Self {
        let mut items: HashMap<&T, usize> = HashMap::new();
        let mut places: Vec<Vec<(usize, u64)>> = Vec::new();
        for (at, item) in down.iter().enumerate() {
            let (block, bit) = (at / 64, 1u64 << (at % 64));
            let item = *items.entry(item).or_insert(places.len());
            if item == places.len() {
                places.push(Vec::new());
            }
            match places[item].last_mut() {
                Some((of, bits)) if *of == block => *bits |= bit,
                _ => places[item].push((block, bit)),
            }
        }
        Self {
            rows: down.len(),
            longer: across.len() - down.len(),
            places,
            across: across.iter().map(|i| items.get(i).copied()).collect(),
        }
    }

    /// The edits of the shortest way from corner to corner that keeps to the rows `beside` the
    /// diagonals the two corners stand on.
    fn distance(&self, beside: usize) -> usize {
        let last = (self.rows - 1) / 64;
        let block_of = |row: usize| (row / 64).min(last);
        let rows_to = |block: usize| self.rows.min((block + 1) * 64);
        let mut column = vec![Block::DOWN; last + 1];
        // How many of each item's places the first block has passed.
        let mut passed = vec![0; self.places.len()];
        let mut lowest = block_of(beside);
        // The distance at the last row of the lowest block.
        let mut distance = rows_to(lowest);
        for (at, item) in self.across.iter().enumerate() {
            let first = block_of(at.saturating_sub(self.longer + beside));
            // A block met for the first time is entered straight down from the one above it.
            let lower = block_of(at + beside);
            distance += rows_to(lower) - rows_to(lowest);
            lowest = lower;
            let found = item.map_or(&[][..], |item| {
                let places = &self.places[item];
                let gone = &mut passed[item];
                while places.get(*gone).is_some_and(|(block, _)| *block < first) {
                    *gone += 1;
                }
                &places[*gone..]
            });
            let mut found = found.iter().peekable();
            // The row above the first is one more at each column.
            let mut above = (1, 0);
            let mut across = (0, 0);
            for (block, rows) in column.iter_mut().enumerate().take(lowest + 1).skip(first) {
                let same = found.next_if(|(of, _)| *of == block);
                across = rows.next(same.map_or(0, |(_, bits)| *bits), above);
                above = (across.0 >> 63, across.1 >> 63);
            }
            let foot = 1u64 << ((rows_to(lowest) - 1) % 64);
            distance += usize::from(across.0 & foot != 0);
            distance -= usize::from(across.1 & foot != 0);
        }
        distance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The distance counted cell by cell, as it is defined.
    fn cell_by_cell<T: PartialEq>(hypothesis: &[T], reference: &[T]) -> usize {
        let mut above: Vec<usize> = (0..=hypothesis.len()).collect();
        for (i, r) in reference.iter().enumerate() {
            let mut row = vec![i + 1];
            for (j, h) in hypothesis.iter().enumerate() {
                let turned = above[j] + usize::from(r != h);
                row.push(turned.min(above[j + 1] + 1).min(row[j] + 1));
            }
            above = row;
        }
        above[hypothesis.len()]
    }

    /// The same numbers at every run (xorshift).
    struct Drawn(u64);

    impl Drawn {
        fn below(&mut self, most: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 % most as u64) as usize
        }

        fn letters(&mut self, length: usize, of: usize) -> Vec<usize> {
            (0..length).map(|_| self.below(of)).collect()
        }

        /// A reading with one letter in `every` lost, one added after another, one wrong.
        fn reading(&mut self, text: &[usize], letters: usize, every: usize) -> Vec<usize> {
            let mut read = Vec::new();
            for &letter in text {
                match self.below(every) {
                    0 => {}
                    1 => read.extend([letter, self.below(letters)]),
                    2 => read.push(self.below(letters)),
                    _ => read.push(letter),
                }
            }
            read
        }
    }

    fn agree(a: &[usize], b: &[usize]) {
        assert_eq!(edits(a, b), cell_by_cell(a, b), "{a:?} {b:?}");
        assert_eq!(edits(b, a), cell_by_cell(a, b), "{b:?} {a:?}");
    }

    #[test]
    fn edits_counted_many_rows_at_a_time_are_those_counted_cell_by_cell() {
        let mut drawn = Drawn(0x2545_f491_4f6c_dd1d);
        // Lengths on both sides of the blocks of sixty-four, and of the first try's rows.
        for length in [0, 1, 2, 31, 63, 64, 65, 127, 128, 129, 200, 420] {
            for letters in [2, 5, 40] {
                let text = drawn.letters(length, letters);
                for every in [8, 40, 200] {
                    let read = drawn.reading(&text, letters, every);
                    agree(&read, &text);
                }
                let length = drawn.below(150);
                agree(&drawn.letters(length, letters), &text);
            }
        }
    }

    /// A paragraph lost, or read in another place, takes the way far from the diagonal: the
    /// first try finds a longer one, and the next must reach it.
    #[test]
    fn a_paragraph_lost_or_moved_is_counted_whole() {
        let mut drawn = Drawn(0x9e37_79b9_7f4a_7c15);
        for paragraph in [20, 40, 70, 150, 300] {
            let text = drawn.letters(700, 30);
            let mut lost = drawn.reading(&text, 30, 60);
            let from = drawn.below(lost.len() - paragraph);
            let cut: Vec<usize> = lost.drain(from..from + paragraph).collect();
            agree(&lost, &text);
            let mut moved = lost;
            let to = drawn.below(moved.len());
            moved.splice(to..to, cut);
            agree(&moved, &text);
        }
    }
}
