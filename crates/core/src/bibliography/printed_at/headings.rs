//! What a bibliography is headed, and a line of a page read as such a heading.

use std::sync::LazyLock;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// The headings, as [`folded`] writes them, in the languages a list of references is most often
/// printed under.
const HEADINGS: &[&str] = &[
    // English
    "references",
    "references cited",
    "list of references",
    "reference list",
    "notes and references",
    "references and notes",
    "references and further reading",
    "references and sources",
    "cited references",
    "works cited",
    "works consulted",
    "cited works",
    "literature cited",
    "literature",
    "cited literature",
    "bibliography",
    "select bibliography",
    "selected bibliography",
    "general bibliography",
    "bibliographic references",
    "bibliographical references",
    "sources",
    "sources cited",
    "sources consulted",
    "sources and references",
    "sources and bibliography",
    "primary sources",
    "secondary sources",
    "published sources",
    "further reading",
    // French
    "bibliographie",
    "bibliographie generale",
    "bibliographie selective",
    "bibliographie indicative",
    "elements de bibliographie",
    "elements bibliographiques",
    "indications bibliographiques",
    "orientation bibliographique",
    "orientations bibliographiques",
    "reperes bibliographiques",
    "references bibliographiques",
    "references citees",
    "liste des references",
    "ouvrages cites",
    "ouvrages consultes",
    "travaux cites",
    "oeuvres citees",
    "litterature citee",
    "sources et bibliographie",
    "sources et references",
    "bibliographie et sources",
    "sources primaires",
    "sources secondaires",
    "sources imprimees",
    // German
    "literatur",
    "literaturangaben",
    "literaturhinweise",
    "literaturnachweise",
    "literaturverzeichnis",
    "quellen",
    "quellenverzeichnis",
    "quellen und literaturverzeichnis",
    "quellen und literatur",
    "verwendete literatur",
    "weiterfuhrende literatur",
    "zitierte literatur",
    "referenzen",
    // Spanish, Portuguese, Italian
    "bibliografia",
    "referencias",
    "referencias bibliograficas",
    "referencias citadas",
    "lista de referencias",
    "literatura citada",
    "obras citadas",
    "obras consultadas",
    "trabajos citados",
    "fuentes",
    "fuentes consultadas",
    "fuentes y bibliografia",
    "fontes",
    "fontes e bibliografia",
    "fonti e bibliografia",
    "riferimenti bibliografici",
    "opere citate",
    // Dutch, Swedish, Danish, Norwegian, Finnish
    "literatuur",
    "literatuurlijst",
    "literatuuropgave",
    "bibliografie",
    "bronnen",
    "bronnen en literatuur",
    "geraadpleegde literatuur",
    "referenties",
    "referenser",
    "referenslista",
    "litteratur",
    "litteraturforteckning",
    "litteraturlista",
    "kall och litteraturforteckning",
    "kallforteckning",
    "litteraturliste",
    "referanser",
    "kilder",
    "kilder og litteratur",
    "lahteet",
    "lahdeluettelo",
    // Turkish, Polish, Czech, Hungarian, Indonesian, Malay, Vietnamese, Swahili, Hausa
    "kaynakca",
    "kaynaklar",
    "pismiennictwo",
    "literatura",
    "seznam literatury",
    "pouzita literatura",
    "irodalom",
    "irodalomjegyzek",
    "felhasznalt irodalom",
    "daftar pustaka",
    "daftar referensi",
    "referensi",
    "rujukan",
    "tai lieu tham khao",
    "marejeo",
    "marejeleo",
    "manazarta",
    // Russian, Ukrainian, and Uzbek, Kazakh and Kyrgyz
    "литература",
    "список литературы",
    "библиография",
    "література",
    "список літератури",
    "adabiyotlar",
    "foydalanilgan adabiyotlar",
    "адабиетлар",
    "фоидаланилган адабиетлар",
    "әдебиеттер",
    "паидаланылған әдебиеттер",
    "адабияттар",
    "колдонулган адабияттар",
    // Greek, Hebrew, Chinese and Japanese
    "βιβλιογραφια",
    "ביבליוגרפיה",
    "רשימת מקורות",
    "参考文献",
    "參考文獻",
    "引用文献",
];

/// The same in Arabic script, as it is spelt: Arabic, then Persian and Urdu.
const ARABIC: &[&str] = &[
    "المراجع",
    "مراجع",
    "قائمة المراجع",
    "لائحة المراجع",
    "المراجع العربية",
    "المراجع الأجنبية",
    "المصادر",
    "المصادر والمراجع",
    "المراجع والمصادر",
    "مصادر ومراجع",
    "قائمة المصادر والمراجع",
    "لائحة المصادر والمراجع",
    "ثبت المصادر والمراجع",
    "فهرس المصادر والمراجع",
    "ببليوغرافيا",
    "البيبليوغرافيا",
    "منابع",
    "منابع و مآخذ",
    "فهرست منابع",
    "کتابنامه",
    "کتابیات",
];

/// Those, each with its letters in one order.
static SORTED: LazyLock<Vec<(Vec<char>, &str)>> = LazyLock::new(|| {
    let sort = |known: &&'static str| (sorted(&folded(known)), *known);
    ARABIC.iter().map(sort).collect()
});

/// Words that head one with a few more after them: *Bibliographie des ouvrages consultés*.
const BEGINNINGS: &[&str] = &["bibliograph", "bibliograf", "literaturverzeichnis"];

/// The longest a heading is, folded, and the longest two lines are that could be one.
const LONGEST: usize = 80;
const LONGEST_IN_TWO: usize = 4 * LONGEST;

/// The heading a line is, when it says nothing else but its number before it (`7. References`,
/// `VII — Bibliographie`) or the page's beside it, as a running head has it.
pub(super) fn read(line: &str) -> Option<String> {
    let line = line.trim();
    let words = folded(line);
    if words.len() > LONGEST || is_broken(line, line) {
        return None;
    }
    let few = words.split(' ').count() <= 6 && !line.ends_with('.');
    let begins = |words: &str| few && BEGINNINGS.iter().any(|b| words.starts_with(b));
    known(line, &words).or_else(|| {
        [words.as_str(), without_number(&words)]
            .into_iter()
            .any(begins)
            .then(|| spaced(line))
    })
}

/// The heading two lines are, one after the other, when large type broke it: *Sources et* over
/// *bibliographie*. Only one known whole is taken.
pub(super) fn in_two(first: &str, second: &str) -> Option<String> {
    let (first, second) = (first.trim(), second.trim());
    let long = first.len() + second.len() > LONGEST_IN_TWO;
    if first.is_empty() || second.is_empty() || long || is_broken(first, second) {
        return None;
    }
    let line = match first.strip_suffix(['-', '\u{ad}']) {
        Some(cut) => format!("{cut}{second}"),
        None => format!("{first} {second}"),
    };
    let words = folded(&line);
    (words.len() <= LONGEST)
        .then(|| known(&line, &words))
        .flatten()
}

/// Whether these are the words of a sentence cut before or after one that would be a heading: a
/// line of prose begins with a small letter, or ends in the middle of its sentence.
fn is_broken(first: &str, last: &str) -> bool {
    let begins = first.chars().find(|c| c.is_alphabetic());
    begins.is_none_or(char::is_lowercase) || last.ends_with([',', ';', ')', ']', '-'])
}

/// The heading a line is, as printed, when it is one of those known, `words` being the line
/// folded.
fn known(line: &str, words: &str) -> Option<String> {
    if words.chars().any(is_arabic) {
        // A file may hold a line of Arabic as it is seen, its last letter first, and two joined
        // letters in either order: the same letters are the same words.
        let same = sorted(words);
        let known = SORTED.iter().find(|(letters, _)| *letters == same);
        return known.map(|(_, known)| known.to_string());
    }
    [words, without_number(words)]
        .into_iter()
        .any(|words| HEADINGS.contains(&words))
        .then(|| spaced(line))
}

/// A line without the number a chapter's title begins with, a Roman one or a letter.
fn without_number(words: &str) -> &str {
    let roman = |word: &str| word.chars().all(|c| "ivxlc".contains(c));
    words
        .split_once(' ')
        .filter(|(first, _)| roman(first) || first.len() == 1)
        .map_or(words, |(_, rest)| rest)
}

fn spaced(line: &str) -> String {
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_arabic(c: char) -> bool {
    matches!(c, '\u{0600}'..='\u{06FF}')
}

/// Its letters in one order, whatever theirs is.
fn sorted(words: &str) -> Vec<char> {
    let mut letters: Vec<char> = words.chars().filter(|c| *c != ' ').collect();
    letters.sort_unstable();
    letters
}

/// A line as headings are compared: without accents, figures or marks, in lower case, letters
/// set apart (`R E F E R E N C E S`) put together.
pub(super) fn folded(line: &str) -> String {
    let plain: String = line
        .to_lowercase()
        .replace('œ', "oe")
        // Letters as a file draws them (`ﻉ`, `ﬁ`) as they are typed.
        .nfkd()
        .filter(|c| !is_combining_mark(*c))
        .map(|c| if c.is_alphabetic() { c } else { ' ' })
        .collect();
    let words: Vec<&str> = plain.split_whitespace().collect();
    let apart = words.len() > 4 && words.iter().all(|w| w.chars().count() == 1);
    words.join(if apart { "" } else { " " })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_are_known_in_other_languages_and_scripts() {
        for heading in [
            "Literaturverzeichnis",
            "Literaturhinweise:",
            "VII. Quellen- und Literaturverzeichnis",
            "Œuvres citées",
            "Éléments de bibliographie",
            "BIBLIOGRAFÍA",
            "Referências",
            "Källförteckning",
            "Kaynakça",
            "Daftar Pustaka",
            "Список литературы",
            "Фойдаланилган адабиётлар",
            "Пайдаланылған әдебиеттер",
            "قائمة المراجع",
            "المصادر والمراجع",
            "منابع و مآخذ",
            "Βιβλιογραφία",
            "参考文献",
            "214 References",
            "VII. Bibliographie des ouvrages consultés",
            "\u{FEE3}\u{FEAE}\u{FE8D}\u{FE9F}\u{FECA}",
        ] {
            assert!(read(heading).is_some(), "{heading}");
        }
        // As a PDF holds it, its last letter first and joined letters in their own order, and as
        // it is read.
        assert_eq!(read("عجارلما ةمئاق").as_deref(), Some("قائمة المراجع"));
        for heading in HEADINGS {
            assert_eq!(&folded(heading), heading, "never met as it is written");
        }
        for line in [
            "References to the petition are few.",
            "Bibliographical note on the sources of the first chapter",
            "Preferences",
            // Lines of prose broken before the word.
            "6.358 referencias.",
            "Literatur)",
            "",
            "12",
        ] {
            assert_eq!(read(line), None, "{line}");
        }
    }

    #[test]
    fn a_heading_broken_over_two_lines_is_one() {
        for (first, second) in [
            ("Sources et", "bibliographie"),
            ("7. RÉFÉRENCES", "BIBLIOGRAPHIQUES"),
            ("Quellen- und", "Literaturverzeichnis"),
            ("Literatur-", "verzeichnis"),
            ("Works", "Cited"),
            ("قائمة", "المراجع"),
        ] {
            assert!(in_two(first, second).is_some(), "{first} | {second}");
        }
        assert_eq!(
            in_two("Fuentes  y ", "bibliografía").as_deref(),
            Some("Fuentes y bibliografía")
        );
        for (first, second) in [
            // The end of a sentence, and the beginning of another.
            ("the missionaries' works", "cited"),
            ("The sources and", "references are few."),
            ("Chapter five", "References"),
            ("", "Bibliography"),
        ] {
            assert_eq!(in_two(first, second), None, "{first} | {second}");
        }
    }
}
