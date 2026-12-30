//! The keys of a form ([`keys`]): its words in a sound tolerant of transliteration, each long
//! word also with a vowel left open, initials taken alike where transliterations exchange them;
//! and those of a name of several words taken whole ([`spoken`]).

use std::collections::BTreeSet;

use crate::folded;

/// Whole-name keys of one form at most, its long words' vowels left open in every combination;
/// past it, one word's at a time.
const BAGS: usize = 64;

/// Words that say little about who someone is, so no key of their own: the articles and
/// particles of the languages whose names a field holds in Latin script (Arabic, French,
/// German, Dutch, Portuguese, Italian) and patronymic links (`ibn`, `ould`, `ag`); with
/// [`TITLES`], titles of religion, rank and address in the spellings they are usually found
/// in. Single letters are initials, in neither list. Both are kept short: a word left out
/// only makes a key less precise, a word put in makes every name lose that word.
const PARTICLES: &[&str] = &[
    // Arabic article, also assimilated, and patronymic links.
    "al", "el", "ul", "ad", "ar", "as", "at", "az", "an", "ash", "ibn", "bin", "ben", "ould", "ag",
    // European particles.
    "de", "des", "du", "la", "le", "les", "di", "da", "do", "dos", "das", "van", "von", "vom",
    "der", "den", "zu", "zum",
];

/// Titles: left out of every key, even the name written as one word.
#[rustfmt::skip]
const TITLES: &[&str] = &[
    // Religious titles, in the spellings found in French, English and German.
    "hadj", "hadji", "hajj", "haji", "alhaji", "alhadji", "elhadj", "elhadji",
    "cheikh", "cheick", "cheik", "sheikh", "sheik", "shaykh", "shaikh",
    "imam", "mallam", "malam", "oustaz", "ustaz", "ustadh", "serigne",
    "pere", "abbe", "rev", "mgr", "monseigneur", "soeur", "frere",
    "saint", "sainte", "st", "ste",
    // Address and rank.
    "dr", "pr", "prof", "mr", "mrs", "ms", "mme", "mlle", "me", "sir", "herr", "frau",
];

/// Apostrophes and the marks transliterations use for ʿayn and hamza.
const APOSTROPHES: &[char] = &['\'', '’', 'ʼ', 'ʻ', '`', '´', 'ʿ', 'ʾ'];

/// A form's folded words. An apostrophe after a lone `d` or `l` is a French elision and
/// separates two words (`d'Almeida`); any other joins them (`N'Diaye` is `Ndiaye`).
pub(crate) fn words(form: &str) -> Vec<String> {
    let chars: Vec<char> = form.chars().collect();
    let mut plain = String::with_capacity(form.len());
    for (i, c) in chars.iter().enumerate() {
        if !APOSTROPHES.contains(c) {
            plain.push(*c);
            continue;
        }
        let elision = i >= 1
            && matches!(chars[i - 1], 'd' | 'D' | 'l' | 'L')
            && (i < 2 || !chars[i - 2].is_alphanumeric());
        if elision {
            plain.push(' ');
        }
    }
    folded(&plain)
        .split(' ')
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// A folded word as it sounds, tolerant of transliteration: `ou`, `u`, `w` and `o` alike;
/// `e`, `i`, `y` and `ai`, `ei` alike; `sh`, `ch`, `sch` and `tch` alike; `dj` and `j`;
/// `kh` and `h`, the `h` itself left out; doubled letters as one; a final `e` silent and a `d`
/// that ends the word as `t`. Letters of other scripts are kept as they are, and so are figures
/// (`2001`, `2011`).
pub(crate) fn sound(word: &str) -> String {
    let mut chars: Vec<char> = word.chars().collect();
    let silent = chars.len() > 2 && chars.last() == Some(&'e');
    if silent {
        chars.pop();
    }
    // An `h` on its own is not heard (`Ahmed`, `Abdullahi`); in `sh`, `kh`, `th` it is part
    // of the letter.
    let chars: Vec<char> = chars
        .iter()
        .enumerate()
        .filter(|&(i, &c)| {
            c != 'h' || (i > 0 && matches!(chars[i - 1], 's' | 'c' | 'k' | 'g' | 'd' | 't' | 'p'))
        })
        .map(|(_, &c)| c)
        .collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let (symbol, used): (&str, usize) = match &chars[i..] {
            ['t' | 's', 'c', 'h', ..] => ("S", 3),
            ['e', 'a', 'u', ..] => ("U", 3),
            ['s' | 'c', 'h', ..] => ("S", 2),
            ['k', 'h', ..] => ("", 2),
            ['g', 'h', ..] => ("G", 2),
            ['d', 'j', ..] => ("J", 2),
            ['d', 'h', ..] => ("D", 2),
            ['t', 'h', ..] | ['d', 't', ..] => ("T", 2),
            ['p', 'h', ..] => ("F", 2),
            ['c', 'k', ..] | ['q', 'u', ..] => ("K", 2),
            ['g', 'u', 'e' | 'i' | 'y', ..] => ("G", 2),
            ['a' | 'o', 'u', ..] | ['o', 'o' | 'e', ..] | ['u', 'e', ..] => ("U", 2),
            ['a' | 'e', 'i' | 'y', ..] => ("I", 2),
            ['a', 'e', ..] => ("A", 2),
            ['c', 'e' | 'i' | 'y', ..] => ("S", 1),
            [c, ..] => {
                let symbol = match c {
                    'a' => "A",
                    'e' | 'i' | 'y' => "I",
                    'o' | 'u' | 'w' => "U",
                    'c' | 'k' | 'q' => "K",
                    'x' => "KS",
                    _ => {
                        out.extend(c.to_uppercase());
                        i += 1;
                        continue;
                    }
                };
                (symbol, 1)
            }
            [] => break,
        };
        out.push_str(symbol);
        i += used;
    }
    let mut key = String::with_capacity(out.len());
    for c in out.chars() {
        if !key.ends_with(c) || c.is_numeric() {
            key.push(c);
        }
    }
    // Before an `e` it is heard: `Condé` is not `Conté`.
    if key.ends_with('D') && !silent {
        key.pop();
        key.push('T');
    }
    key
}

/// The keys of one form: none when it holds no word of a name.
pub(crate) fn keys(form: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for words in spellings(form) {
        let name = Name::of(&words);
        name.whole(&mut out);
        name.by_word(&mut out);
    }
    out
}

/// What a name of several words sounds like, to be told possibly the same as another.
pub(crate) struct Spoken {
    /// The keys of the whole name ([`keys`]), without its numbers.
    pub keys: BTreeSet<String>,
    /// Its numbers as written: no transliteration changes a date.
    pub numbers: String,
    /// Whether a dash alone follows the last of them, as after the birth of someone living
    /// (`1853-`).
    pub open: bool,
}

/// The number a word is: figures of any script (`1957`, `١٩٥٧`), or a Roman numeral of two
/// capitals or more, without the end of its ordinal (`XVII` of `XVIIe`).
fn number(word: &str) -> Option<&str> {
    let until = |end: fn(char) -> bool| word.find(end).unwrap_or(word.len());
    if until(|c| !c.is_numeric()) == word.len() {
        return Some(word).filter(|w| !w.is_empty());
    }
    let (roman, ordinal) = word.split_at(until(|c| !matches!(c, 'I' | 'V' | 'X')));
    let ends = ordinal.chars().count() <= 3 && ordinal.chars().all(char::is_lowercase);
    (roman.len() > 1 && ends).then_some(roman)
}

/// `form` as it sounds when it holds two words at least, titles, particles, initials and numbers
/// left out of the count. None for any other: two towns, or two people of one surname, sound
/// alike too often.
pub(crate) fn spoken(form: &str) -> Option<Spoken> {
    let (mut rest, mut numbers) = (String::with_capacity(form.len()), Vec::new());
    for part in form.split_inclusive(|c: char| !c.is_alphanumeric()) {
        let word = part.trim_end_matches(|c: char| !c.is_alphanumeric());
        match number(word) {
            Some(number) => {
                numbers.push(number);
                rest.push_str(&part[word.len()..]);
            }
            None => rest.push_str(part),
        }
    }
    let mut keys = BTreeSet::new();
    for words in spellings(&rest) {
        let name = Name::of(&words);
        if name.full.len() < 2 {
            return None;
        }
        name.whole(&mut keys);
    }
    let after = form.rsplit(char::is_numeric).next().unwrap_or_default();
    Some(Spoken {
        keys,
        numbers: numbers.join(" "),
        open: after.contains(['-', '–']) && !after.contains(char::is_alphanumeric),
    })
}

/// The words of a form, and again with the letters transliterations of Arabic write in two ways.
fn spellings(form: &str) -> Vec<Vec<String>> {
    let words = words(&shortened(form));
    let mut out = Vec::new();
    // `kh` is written `k` as often as `h` (`Mokhtar`, `Moctar`): both are tried.
    if words.iter().any(|w| w.contains("kh")) {
        out.push(words.iter().map(|w| w.replace("kh", "k")).collect());
    }
    // Arabic `th` is written `s` in French and West African spellings (`Othman`, `Ousmane`),
    // never at the start of a word, where `Thierno` keeps it.
    let inside = |w: &String| w.get(1..).is_some_and(|r| r.contains("th"));
    if words.iter().any(inside) {
        let s = words.iter().map(|w| match w.char_indices().nth(1) {
            Some((at, _)) => format!("{}{}", &w[..at], w[at..].replace("th", "s")),
            None => w.clone(),
        });
        out.push(s.collect());
    }
    out.push(words);
    out
}

/// A forename shortened with a full stop (`Moh. Traoré`, `Traoré, Abd.`) written as its
/// initial: a word of two or three letters before a full stop, followed by another word or
/// after a comma, so a name ending in a full stop by mistake (`Amadou Ba.`) keeps its last
/// word. Titles keep their full stop (`Dr.`, `St.`).
fn shortened(form: &str) -> String {
    let chars: Vec<char> = form.chars().collect();
    let mut out = String::with_capacity(form.len());
    let mut i = 0;
    while i < chars.len() {
        let start = i;
        while i < chars.len() && chars[i].is_alphabetic() {
            i += 1;
        }
        if i == start {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let word: String = chars[start..i].iter().collect();
        let short = (2..=3).contains(&(i - start))
            && chars.get(i) == Some(&'.')
            && (start == 0 || !chars[start - 1].is_alphanumeric())
            && (chars[i + 1..].iter().any(|c| c.is_alphabetic()) || chars[..start].contains(&','))
            && !TITLES.contains(&folded(&word).as_str())
            && !PARTICLES.contains(&folded(&word).as_str());
        if short {
            out.push(chars[start]);
        } else {
            out.push_str(&word);
        }
    }
    out
}

/// A word's first letter as an initial, the letters transliterations exchange taken alike
/// (`O.` for `Oumarou` or `Umaru`, `I.` for `Idrissa` or `Edrissa`, `K.` for `Kader` or
/// `Cader`). `y`, the initial of `Yacouba` and `Youssouf`, stays itself.
fn initial(c: char) -> char {
    match c {
        'u' | 'w' => 'o',
        'i' => 'e',
        'k' | 'q' => 'c',
        _ => c,
    }
}

/// The [`sound`] key with one of its vowels left open (`*`), once for each: `Muhammad` and
/// `Mohamed` share `MUAM*T`, `Fatoumata` and `Fatimata` `FAT*MATA`. Only for words of three
/// consonants or more, since short names differ by little else (`Koné` and `Kane`, `Sow` and
/// `Sy`, `Traoré` and `Touré`), and never two vowels at once (`Konaté` and `Kanouté`).
pub(crate) fn loose(sound: &str) -> Vec<String> {
    let vowel = |c: char| matches!(c, 'A' | 'I' | 'U');
    if sound.chars().filter(|&c| !vowel(c)).count() < 3 {
        return Vec::new();
    }
    let chars: Vec<char> = sound.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !vowel(chars[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && vowel(chars[i]) {
            i += 1;
        }
        let mut open: String = chars[..start].iter().collect();
        open.push('*');
        open.extend(&chars[i..]);
        out.push(open);
    }
    out
}

/// The words of a name, by what they say of it.
struct Name<'a> {
    /// The words of two letters or more that are neither titles nor particles: each one's
    /// [`initial`] and [`sound`].
    full: Vec<(char, String)>,
    /// Its initials, sorted.
    initials: Vec<char>,
    /// The words read one after the other: all but the titles and the initials.
    read: Vec<&'a str>,
}

impl<'a> Name<'a> {
    fn of(words: &'a [String]) -> Self {
        let mut name = Self {
            full: Vec::new(),
            initials: Vec::new(),
            read: Vec::new(),
        };
        for word in words {
            let mut letters = word.chars();
            let (Some(first), rest) = (letters.next(), letters.next()) else {
                continue;
            };
            if rest.is_none() {
                if first.is_alphabetic() {
                    name.initials.push(initial(first));
                }
            } else if !TITLES.contains(&word.as_str()) {
                name.read.push(word);
                if !PARTICLES.contains(&word.as_str()) {
                    name.full.push((initial(first), sound(word)));
                }
            }
        }
        name.initials.sort_unstable();
        name
    }

    /// The whole name in any order, initials included; and again with a vowel of each long word
    /// left open, at most one a word (`Bakary Coulibaly`, `Boukary Kouloubali`).
    fn whole(&self, out: &mut BTreeSet<String>) {
        if self.full.is_empty() {
            return;
        }
        let initials: Vec<String> = self.initials.iter().map(char::to_string).collect();
        let choices: Vec<Vec<String>> = self
            .full
            .iter()
            .map(|(_, s)| std::iter::once(s.clone()).chain(loose(s)).collect())
            .collect();
        let combinations = choices
            .iter()
            .try_fold(1usize, |n, c| n.checked_mul(c.len()))
            .filter(|&n| n <= BAGS);
        // Past `BAGS` bags, one word at a time.
        let picks: Vec<Vec<usize>> = match combinations {
            Some(n) => (0..n)
                .map(|mut k| {
                    choices
                        .iter()
                        .map(|c| {
                            let pick = k % c.len();
                            k /= c.len();
                            pick
                        })
                        .collect()
                })
                .collect(),
            None => {
                let mut picks = vec![vec![0; choices.len()]];
                for (i, c) in choices.iter().enumerate() {
                    for pick in 1..c.len() {
                        let mut one = vec![0; choices.len()];
                        one[i] = pick;
                        picks.push(one);
                    }
                }
                picks
            }
        };
        for picks in picks {
            let mut bag: Vec<&str> = picks
                .iter()
                .zip(&choices)
                .map(|(&p, c)| c[p].as_str())
                .chain(initials.iter().map(String::as_str))
                .collect();
            bag.sort_unstable();
            bag.dedup();
            out.insert(format!("b:{}", bag.join(" ")));
        }
        // Written as one word or several, particles included (`Abd el Kader`, `Abdelkader`); no
        // vowel left open, which could be a short word's (`Aminata Sow`, `Aminata Sy`).
        if self.read.len() > 1 && self.initials.is_empty() {
            out.insert(format!("b:{}", sound(&self.read.concat())));
        }
    }

    /// Each word with the initials of the others, and alone.
    fn by_word(&self, out: &mut BTreeSet<String>) {
        for (i, (_, word)) in self.full.iter().enumerate() {
            let mut others: Vec<char> = self
                .full
                .iter()
                .enumerate()
                .filter(|&(j, _)| j != i)
                .map(|(_, (first, _))| *first)
                .collect();
            // A word and the initials of the other words: `f:` from a name written in full, `i:`
            // from one written with initials, which is what meets it; the word also with a vowel
            // left open.
            let kind = if self.initials.is_empty() { "f" } else { "i" };
            others.extend(&self.initials);
            if !others.is_empty() {
                others.sort_unstable();
                let others: String = others.into_iter().collect();
                out.insert(format!("{kind}:{word}|{others}"));
                for open in loose(word) {
                    out.insert(format!("{kind}:{open}|{others}"));
                }
            }
            if !word.chars().all(char::is_numeric) {
                out.insert(format!("w:{word}"));
            }
        }
    }
}
