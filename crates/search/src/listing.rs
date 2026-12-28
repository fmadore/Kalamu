//! The matches a search lists: the first of them in the order of the list, out of passages read
//! in the index's own. Those further down are counted and nothing of them is kept, so that a word
//! on every page of a large project takes no more memory than a rare one.

use std::collections::BTreeMap;

/// The first `most` matches of a search, sorted out as its passages are read.
pub(crate) struct Listing<T> {
    most: usize,
    /// The matches kept, by the place in the list of the result that holds them.
    kept: BTreeMap<usize, Vec<T>>,
    /// How many they are, `most` at most.
    held: usize,
}

impl<T> Listing<T> {
    pub fn new(most: usize) -> Self {
        Self {
            most,
            kept: BTreeMap::new(),
            held: 0,
        }
    }

    /// Whether more matches of the result at `place` would still be listed, as far as those read
    /// until now tell.
    pub fn takes(&self, place: usize) -> bool {
        self.held < self.most
            || self
                .kept
                .last_key_value()
                .is_some_and(|(last, _)| place < *last)
    }

    /// Adds matches of the result at `place`, which follow those it has. Those pushed past the
    /// most listed go, the last first.
    pub fn add(&mut self, place: usize, matches: impl IntoIterator<Item = T>) {
        let of_result = self.kept.entry(place).or_default();
        let before = of_result.len();
        of_result.extend(matches);
        self.held += of_result.len() - before;
        while self.held > self.most
            && let Some(mut last) = self.kept.last_entry()
        {
            let over = self.held - self.most;
            let matches = last.get_mut();
            if matches.len() > over {
                matches.truncate(matches.len() - over);
                self.held -= over;
            } else {
                self.held -= matches.len();
                last.remove();
            }
        }
    }

    pub fn len(&self) -> usize {
        self.held
    }

    /// The matches kept, result by result in the order of the list.
    pub fn into_results(self) -> impl Iterator<Item = (usize, Vec<T>)> {
        self.kept
            .into_iter()
            .filter(|(_, matches)| !matches.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The matches listed, `result:match`, when results are read in the order given, each with
    /// so many matches a passage.
    fn listed(most: usize, read: &[(usize, usize)]) -> Vec<String> {
        let mut listing = Listing::new(most);
        let mut seen: BTreeMap<usize, usize> = BTreeMap::new();
        for &(place, count) in read {
            let from = seen.entry(place).or_default();
            if listing.takes(place) {
                listing.add(place, *from..*from + count);
            }
            *from += count;
            assert!(listing.len() <= most);
        }
        let kept: usize = listing.kept.values().map(Vec::len).sum();
        assert_eq!(kept, listing.len());
        listing
            .into_results()
            .flat_map(|(place, matches)| matches.into_iter().map(move |m| format!("{place}:{m}")))
            .collect()
    }

    #[test]
    fn the_first_of_the_list_are_kept_in_whatever_order_they_are_read() {
        let first = ["0:0", "0:1", "0:2", "1:0", "1:1"];
        for read in [
            [(0, 3), (1, 1), (1, 3), (2, 4)],
            [(2, 4), (1, 1), (1, 3), (0, 3)],
            [(1, 1), (1, 3), (2, 4), (0, 3)],
            [(2, 4), (0, 3), (1, 1), (1, 3)],
        ] {
            assert_eq!(listed(5, &read), first, "{read:?}");
        }
    }

    #[test]
    fn a_result_with_more_than_are_listed_keeps_its_first_ones() {
        assert_eq!(listed(3, &[(4, 2), (4, 2), (4, 2)]), ["4:0", "4:1", "4:2"]);
        assert_eq!(listed(3, &[(4, 9), (1, 1)]), ["1:0", "4:0", "4:1"]);
        assert_eq!(listed(3, &[(4, 9), (1, 3)]), ["1:0", "1:1", "1:2"]);
    }

    #[test]
    fn fewer_than_are_listed_are_all_kept() {
        assert_eq!(listed(9, &[(1, 2), (0, 1)]), ["0:0", "1:0", "1:1"]);
        assert!(listed(9, &[]).is_empty());
    }
}
