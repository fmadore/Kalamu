//! Names put in the order the interface lists them, so that a request built in Rust lists them
//! as the interface did when it built that request itself. The interface sorts with
//! `localeCompare`, the webview's collation (Unicode's, as ICU and CLDR give it); this follows
//! its default rules closely enough for the names a researcher types: capitals and accents set
//! aside first (`école` before `Éducation`, `apprentissage` before `Banque`), then accents
//! (`resume` before `résumé`), then capitals (`resume` before `Resume`); spaces before
//! punctuation, punctuation before digits, digits before letters (`Land use` before `Landed`,
//! `co-op` before `coop`); `ß`, `æ` and `œ` read as `ss`, `ae` and `oe`.
//!
//! What it does not follow: the rules of one language that change the alphabet's order (Swedish
//! `ä` after `z`, Canadian French reading accents from the end, Spanish `ñ` as a letter of its
//! own), and the finer order of symbols and of the world's scripts, taken here by code point.

use std::cmp::Ordering;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// The order of ASCII punctuation and symbols in Unicode's collation, before anything else that
/// is neither a space, a digit nor a letter.
const PUNCTUATION: &str = "_-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";

/// One letter, digit or sign as the collation weighs it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Element {
    /// What it is with capitals and accents set aside: a class (space, punctuation, digit,
    /// letter) then a weight inside it.
    primary: (u8, u32),
    /// Its accents; none before any.
    secondary: Vec<char>,
    /// 0 for a small letter or anything without case, 1 for a letter read from a ligature, 2
    /// for a capital.
    tertiary: u8,
}

fn class(c: char) -> (u8, u32) {
    if c.is_whitespace() {
        (0, c as u32)
    } else if let Some(at) = PUNCTUATION.find(c) {
        (1, at as u32)
    } else if c.is_numeric() {
        (3, c.to_digit(10).unwrap_or(c as u32))
    } else if c.is_alphabetic() {
        (4, c.to_lowercase().next().unwrap_or(c) as u32)
    } else {
        (2, c as u32)
    }
}

fn elements(text: &str) -> Vec<Element> {
    let mut out: Vec<Element> = Vec::new();
    for c in text.nfd() {
        if is_combining_mark(c)
            && let Some(last) = out.last_mut()
        {
            last.secondary.push(c);
            continue;
        }
        let capital = c.is_uppercase();
        // Letters Unicode reads as two, or as a letter with a mark it does not decompose.
        let (letters, mark): (&[char], Option<char>) = match c {
            'ß' => (&['s', 's'], None),
            'æ' | 'Æ' => (&['a', 'e'], None),
            'œ' | 'Œ' => (&['o', 'e'], None),
            'ø' | 'Ø' => (&['o'], Some('\u{338}')),
            'ł' | 'Ł' => (&['l'], Some('\u{335}')),
            'đ' | 'Đ' => (&['d'], Some('\u{335}')),
            _ => {
                out.push(Element {
                    primary: class(c),
                    secondary: Vec::new(),
                    tertiary: if capital { 2 } else { 0 },
                });
                continue;
            }
        };
        for (i, l) in letters.iter().enumerate() {
            out.push(Element {
                primary: class(*l),
                secondary: if i == 0 {
                    mark.into_iter().collect()
                } else {
                    Vec::new()
                },
                tertiary: match (capital, letters.len() > 1) {
                    (true, _) => 2,
                    (false, true) => 1,
                    (false, false) => 0,
                },
            });
        }
    }
    out
}

/// `a` against `b` in the interface's order (see the module's note).
pub fn interface_order(a: &str, b: &str) -> Ordering {
    let (a, b) = (elements(a), elements(b));
    let primary = |e: &[Element]| e.iter().map(|x| x.primary).collect::<Vec<_>>();
    let secondary = |e: &[Element]| e.iter().map(|x| x.secondary.clone()).collect::<Vec<_>>();
    let tertiary = |e: &[Element]| e.iter().map(|x| x.tertiary).collect::<Vec<_>>();
    primary(&a)
        .cmp(&primary(&b))
        .then_with(|| secondary(&a).cmp(&secondary(&b)))
        .then_with(|| tertiary(&a).cmp(&tertiary(&b)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(names: &[&str]) -> Vec<String> {
        let mut names: Vec<String> = names.iter().map(|s| s.to_string()).collect();
        names.sort_by(|a, b| interface_order(a, b));
        names
    }

    /// As `localeCompare` sorts them in Node 26 and the webviews.
    #[test]
    fn names_are_sorted_as_the_interface_sorts_them() {
        assert_eq!(
            sorted(&[
                "Zèbre",
                "résumé",
                "Resume",
                "resume",
                "Éducation",
                "école",
                "Banque",
                "apprentissage",
                "coop",
                "co-op",
                "Landed",
                "Land use",
                "2e mariage",
                "(autres)",
                "Straße",
                "Strasse",
                "Œuvres",
            ]),
            [
                "(autres)",
                "2e mariage",
                "apprentissage",
                "Banque",
                "co-op",
                "coop",
                "école",
                "Éducation",
                "Land use",
                "Landed",
                "Œuvres",
                "resume",
                "Resume",
                "résumé",
                "Strasse",
                "Straße",
                "Zèbre",
            ]
        );
    }

    #[test]
    fn the_same_name_is_equal_and_a_prefix_comes_first() {
        assert_eq!(interface_order("Terre", "Terre"), Ordering::Equal);
        assert_eq!(interface_order("Terre", "Terres"), Ordering::Less);
        assert_eq!(interface_order("", "a"), Ordering::Less);
    }
}
