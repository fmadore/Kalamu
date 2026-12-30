//! Rows likely the same though far apart in the alphabet (#48). When a field is too long for
//! one request its rows go in alphabetical groups, so `Moussa Ouédraogo` never meets
//! `Ouédraogo, Moussa`, nor `Cheikh Ibrahima Sanou` `Shaykh Ibrahima Sanou`. Here each row gets
//! cheap keys from its forms, and the rows sharing a key that few rows hold are sent again
//! together, in extra groups the model reads like the others. A key is only a reason to look:
//! nothing here says two rows are one. The keys of a whole name also tell the researcher which
//! rows are possibly the same ([`spoken`]), with nothing sent.
//!
//! The keys: the name's words in any order ([`keys::sound`] keys, so transliterations meet); the
//! name written as one word or several (`Abdoulaziz`, `Abdoul Aziz`); each word with the
//! initials of the others (`Kanazoé, O.` and `Oumarou Kanazoé`, `Moh. Traoré` and `Mohamed
//! Traoré`, `O.` and `Umaru` alike); and each word alone, which a key held by many rows makes
//! worthless, so such a key is dropped. The first three also with one vowel of one word left
//! open ([`keys::loose`]), so `Muhammad Bello` meets `Mohamed Bello`. Particles and titles are not
//! words of the name.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

mod keys;

pub(crate) use keys::{keys, spoken};
#[cfg(test)]
pub(crate) use keys::{loose, sound, words};

/// A key more rows than this hold is no evidence (`Moussa`, `Traoré` in a large field): it
/// makes no cluster.
pub(crate) const CLUSTER_ROWS: usize = 10;
/// Rows in one extra group at most, so the model compares clusters it can hold in view.
pub(crate) const GROUP_ROWS: usize = 400;

/// The extra groups of a field too long for one request, as indices into its rows (sorted as
/// sent): clusters of rows sharing a key no more than [`CLUSTER_ROWS`] rows hold, leaving out
/// any one alphabetical group (`windows`) already holds whole, never with two rows the
/// researcher kept apart (`apart`, pairs of indices, lower first). The clusters of the
/// strongest keys go first (the whole name, then initials, then one word), the smallest first
/// among them, until the extra rows would outnumber the field's own, so a request costs at most
/// twice the alphabetical groups; they are packed into groups of at most [`GROUP_ROWS`] rows and
/// `budget` tokens. Nothing when the field fits in one request. The same for the same rows,
/// whatever order they came in.
pub(crate) fn groups(
    forms: &[Vec<&str>],
    apart: &BTreeSet<(usize, usize)>,
    windows: &[Range<usize>],
    costs: &[usize],
    budget: usize,
) -> Vec<Vec<usize>> {
    if windows.len() < 2 {
        return Vec::new();
    }
    let kept_apart = |a: usize, b: usize| apart.contains(&(a.min(b), a.max(b)));
    let covered = |rows: &[usize]| {
        let (first, last) = (rows[0], rows[rows.len() - 1]);
        windows.iter().any(|w| w.start <= first && last < w.end)
    };
    let clusters = clusters(forms, apart, covered);

    // A cluster another holds whole, by a key as strong, adds nothing.
    let all: Vec<(Vec<usize>, u8)> = clusters.into_iter().collect();
    let mut holding: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, (cluster, _)) in all.iter().enumerate() {
        for &row in cluster {
            holding.entry(row).or_default().push(i);
        }
    }
    let mut kept: Vec<&(Vec<usize>, u8)> = all
        .iter()
        .filter(|(c, rank)| {
            !holding[&c[0]].iter().any(|&o| {
                let (other, strength) = &all[o];
                strength <= rank
                    && other.len() > c.len()
                    && c.iter().all(|r| other.binary_search(r).is_ok())
            })
        })
        .collect();
    kept.sort_by(|(a, x), (b, y)| {
        x.cmp(y)
            .then_with(|| a.len().cmp(&b.len()))
            .then_with(|| a.cmp(b))
    });

    let limit = forms.len();
    let mut packs: Vec<(Vec<usize>, usize)> = Vec::new();
    let mut sent = 0;
    for (cluster, _) in kept {
        let fits = |(rows, tokens): &(Vec<usize>, usize)| {
            let new: Vec<usize> = cluster
                .iter()
                .copied()
                .filter(|r| !rows.contains(r))
                .collect();
            let cost: usize = new.iter().map(|&r| costs[r]).sum();
            rows.len() + new.len() <= GROUP_ROWS
                && tokens + cost <= budget
                && new
                    .iter()
                    .all(|&r| rows.iter().all(|&other| !kept_apart(r, other)))
        };
        let index = match packs.iter().position(fits) {
            Some(index) => index,
            None => {
                packs.push((Vec::new(), 0));
                packs.len() - 1
            }
        };
        let (rows, tokens) = &mut packs[index];
        let new: Vec<usize> = cluster
            .iter()
            .copied()
            .filter(|r| !rows.contains(r))
            .collect();
        if sent + new.len() > limit {
            if rows.is_empty() {
                packs.pop();
            }
            continue;
        }
        sent += new.len();
        *tokens += new.iter().map(|&r| costs[r]).sum::<usize>();
        rows.extend(new);
    }
    packs.into_iter().map(|(rows, _)| rows).collect()
}

/// Rows sharing a key no more than [`CLUSTER_ROWS`] rows hold, as sorted indices, each with the
/// rank of its strongest key (0 the whole name, 1 initials, 2 a word alone); never two rows the
/// researcher kept apart, and none `covered` says is already compared.
pub(crate) fn clusters(
    forms: &[Vec<&str>],
    apart: &BTreeSet<(usize, usize)>,
    covered: impl Fn(&[usize]) -> bool,
) -> BTreeMap<Vec<usize>, u8> {
    let mut holders: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for (row, forms) in forms.iter().enumerate() {
        for key in forms.iter().flat_map(|f| keys(f)) {
            holders.entry(key).or_default().insert(row);
        }
    }
    let kept_apart = |a: usize, b: usize| apart.contains(&(a.min(b), a.max(b)));

    // Each cluster with the rank of its strongest key: the whole name, then initials, then a
    // word alone.
    let mut clusters: BTreeMap<Vec<usize>, u8> = BTreeMap::new();
    for (key, rows) in &holders {
        let rank = match key.as_bytes()[0] {
            b'b' => 0,
            b'i' => 1,
            _ => 2,
        };
        // Full names alike only by their initials are no reason to look; a full name and one
        // written with those initials are.
        let rows: BTreeSet<usize> = match key.strip_prefix("i:") {
            _ if key.starts_with("f:") => continue,
            Some(rest) => rows
                .iter()
                .chain(holders.get(&format!("f:{rest}")).into_iter().flatten())
                .copied()
                .collect(),
            None => rows.clone(),
        };
        if rows.len() < 2 || rows.len() > CLUSTER_ROWS {
            continue;
        }
        // Rows kept apart go into separate clusters, each row into the first it may join.
        let mut parts: Vec<Vec<usize>> = Vec::new();
        for row in rows {
            match parts
                .iter_mut()
                .find(|p| p.iter().all(|&other| !kept_apart(row, other)))
            {
                Some(part) => part.push(row),
                None => parts.push(vec![row]),
            }
        }
        for part in parts {
            if part.len() > 1 && !covered(&part) {
                let best = clusters.entry(part).or_insert(rank);
                *best = (*best).min(rank);
            }
        }
    }
    clusters
}
