//! What the keys bring together on a list like the ones Kalamu's researchers keep: Muslim West
//! African names in several transliterations, French names, places and organisations, with
//! pairs that only look alike. Each pair two rows of a cluster make is counted as true (one
//! person, place or organisation), possible, or false, by the rank of the strongest key that
//! brought it. All names are invented or public figures' names, used as spellings only.

use std::collections::{BTreeMap, BTreeSet};

use crate::alike::clusters;

/// Spellings of one person, place or organisation.
const SAME: &[&[&str]] = &[
    // People: vowels, doubled consonants, `th` written `s`, titles, initials, shortened forenames.
    &["Muhammad Bello", "Mohamed Bello", "Mouhammadou Bello"],
    &[
        "Usman dan Fodio",
        "Ousmane dan Fodio",
        "Othman dan Fodio",
        "Uthman Dan Fodio",
    ],
    &[
        "El Hadj Omar Tall",
        "Umar Tal",
        "Oumar Tall",
        "Al-Hajj Umar Taal",
    ],
    &["Amadou Hampâté Bâ", "A. Hampaté Ba", "Amadou Hampate Bah"],
    &["Cheikh Ahmadou Bamba", "Ahmadu Bamba", "Shaykh Ahmad Bamba"],
    &["Mamadou Dia", "Mamadu Dia"],
    &["Fatoumata Diallo", "Fatimata Diallo", "F. Diallo"],
    &["Boubacar Diallo", "Boubakar Diallo"],
    &["Bakary Coulibaly", "Boukary Kouloubali"],
    &["Moussa Traoré", "Moh. Traoré"],
    &["Abdoulaye Wade", "Abdullahi Wade"],
    &["Ahmed Baba", "Ahmad Baba"],
    &["Ibrahim Niasse", "Ibrahima Niass", "Cheikh Ibrahim Nyass"],
    &["Ousmane Sembène", "Usman Sembene"],
    &["Oumarou Kanazoé", "O. Kanazoé", "Umaru Kanazoe"],
    &["Mohamed Sissoko", "Muhammad Sissoko"],
    &["Abderrahmane Sissako", "Abdourahmane Sissako"],
    &["Jean-Pierre Dupont", "J.-P. Dupont"],
    &["Louis Faidherbe", "L. Faidherbe"],
    &["Maurice Delafosse", "Maurice Delafose"],
    // Places.
    &["Ouagadougou", "Wagadugu"],
    &["Tombouctou", "Timbuktu"],
    &["Djenné", "Jenne"],
    &["Kaolack", "Kaolak"],
    &["Bobo-Dioulasso", "Bobo Diulasso"],
    // Organisations.
    &[
        "Union culturelle musulmane",
        "Union Culturelle Musulmane (UCM)",
    ],
];

/// Rows that are someone or somewhere else, each alone.
const ALONE: &[&str] = &[
    "Moussa Touré",
    "Aminata Sow",
    "Aminata Sy",
    "Seydou Koné",
    "Seydou Kane",
    "Karim Diallo",
    "Karima Diallo",
    "Lamine Konaté",
    "Lamine Kanouté",
    "Marie Martin",
    "Mathieu Martin",
    "Paul Marty",
    "Saint-Louis",
    "Saint-Denis",
    "Kayes",
    "Kaya",
    "Mopti",
    "Bamako",
    "Sokoto",
    "Association des étudiants musulmans",
    "Association des élèves et étudiants musulmans",
    "Diallo",
    "Diello",
    "Ba",
    "Bah",
    "Sow",
    "Sy",
    "Koné",
    "Kane",
];

/// Pairs that may be one or not: neither true nor false.
const POSSIBLE: &[(&str, &str)] = &[
    ("Diallo", "Diello"),
    ("Ba", "Bah"),
    ("Diallo", "Fatoumata Diallo"),
    ("Diallo", "Fatimata Diallo"),
    ("Diallo", "F. Diallo"),
    ("Diallo", "Boubacar Diallo"),
    ("Diallo", "Boubakar Diallo"),
    ("Diallo", "Karim Diallo"),
    ("Diallo", "Karima Diallo"),
    ("Ba", "Amadou Hampâté Bâ"),
    ("Ba", "A. Hampaté Ba"),
    ("Bah", "Amadou Hampate Bah"),
    ("Sow", "Aminata Sow"),
    ("Sy", "Aminata Sy"),
    ("Koné", "Seydou Koné"),
    ("Kane", "Seydou Kane"),
    // An initial that may stand for either forename.
    ("F. Diallo", "Karim Diallo"),
];

/// Pairs that must never be brought together.
const NEVER: &[(&str, &str)] = &[
    ("Lamine Konaté", "Lamine Kanouté"),
    ("Marie Martin", "Mathieu Martin"),
    ("Paul Marty", "Marie Martin"),
    ("Moussa Traoré", "Moussa Touré"),
    ("Aminata Sow", "Aminata Sy"),
    ("Seydou Koné", "Seydou Kane"),
    ("Sow", "Sy"),
    ("Koné", "Kane"),
    ("Karim Diallo", "Karima Diallo"),
    ("Saint-Louis", "Saint-Denis"),
    ("Kayes", "Kaya"),
];

#[derive(Default, Debug)]
struct Counts {
    /// Pairs found, by the rank of the key that brought them: true, possible, false.
    found: BTreeMap<u8, [usize; 3]>,
    /// True pairs no key but a word alone brought together.
    missed: Vec<(String, String)>,
    /// False pairs, for the report.
    wrong: Vec<(String, String)>,
}

fn measure(
    names: &[&str],
    apart: &BTreeSet<(usize, usize)>,
) -> (Counts, BTreeMap<(usize, usize), u8>) {
    let forms: Vec<Vec<&str>> = names.iter().map(|n| vec![*n]).collect();
    let mut best: BTreeMap<(usize, usize), u8> = BTreeMap::new();
    for (rows, rank) in clusters(&forms, apart, |_| false) {
        for (i, &a) in rows.iter().enumerate() {
            for &b in &rows[i + 1..] {
                let r = best.entry((a, b)).or_insert(rank);
                *r = (*r).min(rank);
            }
        }
    }
    let group: BTreeMap<&str, usize> = SAME
        .iter()
        .enumerate()
        .flat_map(|(g, names)| names.iter().map(move |n| (*n, g)))
        .collect();
    let same =
        |a: &str, b: &str| matches!((group.get(a), group.get(b)), (Some(x), Some(y)) if x == y);
    let possible = |a: &str, b: &str| POSSIBLE.contains(&(a, b)) || POSSIBLE.contains(&(b, a));
    let mut counts = Counts::default();
    for (&(a, b), &rank) in &best {
        let (x, y) = (names[a], names[b]);
        let kind = if same(x, y) {
            0
        } else if possible(x, y) {
            1
        } else {
            counts.wrong.push((x.into(), y.into()));
            2
        };
        counts.found.entry(rank).or_default()[kind] += 1;
    }
    for (a, x) in names.iter().enumerate() {
        for (b, y) in names.iter().enumerate().skip(a + 1) {
            if same(x, y) && best.get(&(a, b)).is_none_or(|&r| r == 2) {
                counts.missed.push((x.to_string(), y.to_string()));
            }
        }
    }
    (counts, best)
}

fn names() -> Vec<&'static str> {
    let mut names: Vec<&str> = SAME.iter().flat_map(|g| g.iter().copied()).collect();
    names.extend(ALONE);
    names
}

/// What the name keys (the whole name, a word with initials) still leave to a word alone: a
/// final vowel added (`Mouhammadou`, `Ibrahima`, `Ahmadou`), a short word's vowel (`Ahmed`,
/// `Ahmad`), an abbreviation added (`UCM`).
const LEFT: &[(&str, &str)] = &[
    ("Muhammad Bello", "Mouhammadou Bello"),
    ("Mohamed Bello", "Mouhammadou Bello"),
    ("Cheikh Ahmadou Bamba", "Shaykh Ahmad Bamba"),
    ("Ahmadu Bamba", "Shaykh Ahmad Bamba"),
    ("Ahmed Baba", "Ahmad Baba"),
    ("Ibrahim Niasse", "Ibrahima Niass"),
    ("Ibrahima Niass", "Cheikh Ibrahim Nyass"),
    (
        "Union culturelle musulmane",
        "Union Culturelle Musulmane (UCM)",
    ),
];

#[test]
fn the_keys_bring_together_variants_and_no_names_that_only_look_alike() {
    let names = names();
    assert!(names.len() >= 40, "{} names", names.len());
    let unique: BTreeSet<&str> = names.iter().copied().collect();
    assert_eq!(unique.len(), names.len());
    let (counts, pairs) = measure(&names, &BTreeSet::new());
    let truths: usize = SAME.iter().map(|g| g.len() * (g.len() - 1) / 2).sum();
    let by = |ranks: &[u8], kind: usize| -> usize {
        ranks
            .iter()
            .filter_map(|r| counts.found.get(r))
            .map(|c| c[kind])
            .sum()
    };
    println!(
        "{} names, {truths} true pairs. By the name keys: true {}, possible {}, false {}. \
         With a word alone too: true {}, possible {}, false {}.",
        names.len(),
        by(&[0, 1], 0),
        by(&[0, 1], 1),
        by(&[0, 1], 2),
        by(&[0, 1, 2], 0),
        by(&[0, 1, 2], 1),
        by(&[0, 1, 2], 2),
    );
    println!("left to a word alone or missed: {:?}", counts.missed);
    println!("false: {:?}", counts.wrong);

    // Measured on 12 December 2026: before vowels were left open, shortened forenames read as
    // initials and `th` as `s`, the name keys found 29 true pairs of 48 and no false one; a
    // word alone, where few rows hold it, brought 46 true pairs and 37 false.
    assert_eq!(by(&[0, 1], 0), truths - LEFT.len());
    assert_eq!(by(&[0, 1], 2), 0, "{:?}", counts.wrong);
    assert_eq!(by(&[0, 1, 2], 0), truths);
    let missed: BTreeSet<(&str, &str)> = counts
        .missed
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    assert_eq!(missed, LEFT.iter().copied().collect());

    let at = |n: &str| names.iter().position(|x| *x == n).unwrap();
    for (x, y) in NEVER {
        let (a, b) = (at(x), at(y));
        // At most a word alone, which a common name in a large field makes worthless.
        let rank = pairs.get(&(a.min(b), a.max(b)));
        assert!(rank.is_none_or(|&r| r == 2), "{x} and {y}");
    }
}

#[test]
fn rows_kept_apart_are_not_brought_together_by_their_vowels() {
    let names = names();
    let at = |n: &str| names.iter().position(|x| *x == n).unwrap();
    let pair = |x: &str, y: &str| {
        let (a, b) = (at(x), at(y));
        (a.min(b), a.max(b))
    };
    let apart: BTreeSet<(usize, usize)> = [
        pair("Muhammad Bello", "Mohamed Bello"),
        pair("Tombouctou", "Timbuktu"),
    ]
    .into();
    let (_, pairs) = measure(&names, &apart);
    for kept in &apart {
        assert!(!pairs.contains_key(kept));
    }
    assert!(pairs.contains_key(&pair("Mohamed Sissoko", "Muhammad Sissoko")));
}
