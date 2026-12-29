//! Whether a translation uses the translation a glossary asks for, inflected as its sentence needs:
//! `madrasas` for `madrasa`, `المدارس` for `مدرسة`, `makarantun` for `makaranta`.

use std::collections::BTreeSet;

use crate::EntryId;
use crate::list_items::folded;
use crate::pseudonym::{self, Rule};

/// Whether `text` holds `wanted`, or words of the same stems. Asked of a whole page, and lenient:
/// what is told is a term that no word of the page comes near.
pub(super) fn used(wanted: &str, text: &str) -> bool {
    let rule = Rule {
        entry: EntryId::new(),
        namespace: String::new(),
        spellings: vec![wanted.to_string()],
        replacement: String::new(),
    };
    if !pseudonym::apply(text, &[rule], &BTreeSet::new())
        .found
        .is_empty()
    {
        return true;
    }
    let page = skeleton(&folded(text));
    let words: Vec<String> = folded(&outside_brackets(wanted))
        .split(' ')
        .filter(|w| !w.is_empty())
        .map(|w| stem(&skeleton(w)))
        .collect();
    // Little words (an article, `of`) are not what tells a term from another.
    let most = words.iter().map(|w| w.chars().count()).max().unwrap_or(0);
    let telling = |w: &&String| w.chars().count() >= most.min(3);
    !words.is_empty()
        && words
            .iter()
            .filter(telling)
            .all(|w| page.contains(w.as_str()))
}

/// What stands outside its brackets, when anything does: the prompt asks for a term's original in
/// brackets at its first use alone (`religious endowment (waqf)`).
fn outside_brackets(wanted: &str) -> String {
    let mut deep = 0u32;
    let outside: String = wanted
        .chars()
        .filter(|c| {
            match c {
                '(' | '[' => deep += 1,
                ')' | ']' => deep = deep.saturating_sub(1),
                _ => return deep == 0,
            }
            false
        })
        .collect();
    if outside.trim().is_empty() {
        wanted.to_string()
    } else {
        outside
    }
}

/// The letters an Arabic word keeps in the plural and with its article: its long vowels and its
/// endings left out. Any other word as it is.
fn skeleton(words: &str) -> String {
    let long = |c: &char| {
        matches!(
            c,
            'ا' | 'آ' | 'أ' | 'إ' | 'ٱ' | 'و' | 'ي' | 'ى' | 'ة' | 'ء' | 'ئ' | 'ؤ'
        )
    };
    let kept: String = words.chars().filter(|c| !long(c)).collect();
    // A word of long vowels alone is kept.
    if kept.trim().is_empty() {
        words.to_string()
    } else {
        kept
    }
}

/// The part of a word its endings leave alone: three letters in five, three at least.
fn stem(word: &str) -> String {
    let letters = word.chars().count();
    word.chars()
        .take((letters * 3).div_ceil(5).max(3))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_term_is_used_whatever_its_ending() {
        for (wanted, text) in [
            ("madrasa", "The madrasas of Bobo were closed."),
            (
                "religious endowment (waqf)",
                "He gave it as an endowment to religious men.",
            ),
            ("مدرسة", "أغلقت المدارس في المدينة"),
            ("makaranta", "Makarantun Bobo sun rufe."),
            ("Koranschule", "In den Koranschulen lernten sie."),
            ("chef de canton", "les chefs de canton"),
            ("Tijāniyya", "the Tijaniyya order"),
            ("古兰经学校", "他在古兰经学校学习"),
        ] {
            assert!(used(wanted, text), "{wanted}");
        }
        for (wanted, text) in [
            ("madrasa", "The schools of Bobo were closed."),
            ("religious endowment", "He gave it to religious men."),
            ("مدرسة", "أغلق المسجد في المدينة"),
            ("chef de canton", "les notables du village"),
        ] {
            assert!(!used(wanted, text), "{wanted}");
        }
    }
}
