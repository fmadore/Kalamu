//! Words written with letters of another alphabet than the document's.
//!
//! A model that reads a page now and then writes a letter of another alphabet for the one that is
//! there, as in `dáлары`, whose last four are Cyrillic, or a lone Arabic digit. The eye passes over
//! them, and no search then finds the word. [`other_letters`] names those words for the researcher
//! to check; nothing is changed.
//!
//! What a page may well hold is not named: a passage in another alphabet, which is seen at once and
//! is most often a quotation, nor a letter of the same alphabet that the language does not use (an
//! `ö` in Yoruba), as names and borrowed words are full of them. Two Romanian letters are named all
//! the same ([`Alphabet::Romanian`]).

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use unicode_normalization::char::is_combining_mark;
use unicode_script::{Script, UnicodeScript};

use crate::LanguageCode;
use crate::table_tags::{JOINER, blanked};

/// How many words are named for one alphabet: enough to see what happened.
const NAMED: usize = 5;

/// The most characters named of one word: Thai has no space to end it.
const LONGEST: usize = 24;

/// An alphabet with one letter in this many on a page is the page's own, whatever languages were
/// chosen: a letter in Hausa in Arabic script, a word list in two languages.
const OWN: usize = 5;

/// This many words running in another alphabet are a passage someone wrote in it.
const PASSAGE: usize = 3;

/// The Greek letters that measures (`kΩ`, `μm`, `ΔT`) and phonetic writing (`θæŋk`) have among Latin
/// ones, the ohm written both ways. The last is most often a misread `ß` in German.
const SIGNS: [char; 7] = ['Ω', '\u{2126}', 'μ', 'Δ', 'θ', 'χ', 'β'];

/// An alphabet, as the researcher is told of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Alphabet {
    Latin,
    /// The Latin letters that only Romanian has, `ș` and `ț`. Anywhere else, they are most often the
    /// `ṣ` and `ṭ` of Yoruba or of a transliteration, which look the same.
    Romanian,
    Greek,
    Cyrillic,
    Arabic,
    Hebrew,
    Ethiopic,
    Devanagari,
    Armenian,
    Georgian,
    /// Chinese characters, which Japanese and Korean use beside their own.
    Chinese,
    Japanese,
    Korean,
    /// Any other.
    Other,
}

/// The words of a text that hold letters of one alphabet it should not have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OtherLetters {
    pub alphabet: Alphabet,
    /// The first of them, as the text writes them, each once.
    pub words: Vec<String>,
    /// How many others there are.
    pub more: u32,
}

/// The words of `text` that hold letters or digits of an alphabet that none of its `languages`
/// uses, by alphabet, in the order they come. Latin letters are at home on any page (a name, an
/// abbreviation), and so are an alphabet that a good part of the page is written in ([`OWN`]) and a
/// passage in another ([`PASSAGE`]).
///
/// Whatever the languages, and when none is known, a word that mixes letters of alphabets that look
/// alike is one too: no language writes `Кaзань` with a Latin `a`. A table's tags are no letters.
pub fn other_letters(text: &str, languages: &[LanguageCode]) -> Vec<OtherLetters> {
    let text = &*blanked(text);
    // Nearly every page holds Latin letters alone.
    let mut all = text.chars().filter_map(alphabet_of);
    if all.all(|alphabet| alphabet == Alphabet::Latin) {
        return Vec::new();
    }
    let words: Vec<(&str, Letters)> = words(text)
        .map(|word| (word, Letters::of(word)))
        .filter(|(_, letters)| letters.total() > 0)
        .collect();
    let mut page = Letters::default();
    for (alphabet, n) in words.iter().flat_map(|(_, letters)| &letters.0) {
        page.add(*alphabet, *n);
    }
    let known: Option<Vec<&[Alphabet]>> = languages.iter().map(written_in).collect();
    let known = known.filter(|known| !known.is_empty());
    let expected = |alphabet: Alphabet| {
        let of_a_language = |known: &Vec<&[Alphabet]>| known.iter().any(|w| w.contains(&alphabet));
        alphabet == Alphabet::Latin || known.as_ref().is_none_or(of_a_language)
    };
    let own = |alphabet: Alphabet| page.count(alphabet) * OWN >= page.total();
    let german = languages.iter().any(|language| language.as_str() == "de");
    let signs = &SIGNS[..SIGNS.len() - usize::from(german)];

    let mut found: Vec<(Alphabet, Vec<String>)> = Vec::new();
    // Words that follow one another in the same alphabet, and in it alone.
    let runs = words.chunk_by(|(_, a), (_, b)| a.alone().is_some() && a.alone() == b.alone());
    let short =
        |run: &&[(&str, Letters)]| run.iter().map(|(_, l)| l.words()).sum::<usize>() < PASSAGE;
    for (word, letters) in runs.filter(short).flatten() {
        if letters.is_sign(word, signs) {
            continue;
        }
        let mut others = letters.alike(word);
        if others.is_empty() {
            others.extend(letters.alphabets().filter(|a| !expected(*a) && !own(*a)));
        } else {
            // The one no language uses, else that of a lone letter, else the rarer on the page.
            others.sort_by_key(|a| (expected(*a), letters.count(*a) > 1, page.count(*a)));
            others.truncate(1);
        }
        for alphabet in others {
            let at = found
                .iter()
                .position(|(known, _)| *known == alphabet)
                .unwrap_or_else(|| {
                    found.push((alphabet, Vec::new()));
                    found.len() - 1
                });
            let named = shortened(word);
            if !found[at].1.contains(&named) {
                found[at].1.push(named);
            }
        }
    }
    found
        .into_iter()
        .map(|(alphabet, mut words)| {
            let more = words.len().saturating_sub(NAMED) as u32;
            words.truncate(NAMED);
            OtherLetters {
                alphabet,
                words,
                more,
            }
        })
        .collect()
}

/// The alphabets `language` is written in beside Latin, which any page may hold; `None` for a
/// language that is not known here. Those of the catalogue all are.
pub fn written_in(language: &LanguageCode) -> Option<&'static [Alphabet]> {
    use Alphabet::*;
    Some(match language.as_str() {
        "ar" | "fa" | "ps" | "ug" | "ur" => &[Arabic],
        "he" | "he-x-oldprint" => &[Hebrew],
        "ba" | "be" | "bg" | "bs" | "kk" | "ky" | "mk" | "mn" | "ru" | "sr" | "tg" | "tt"
        | "uk" | "uz-cyrl" => &[Cyrillic],
        "el" => &[Greek],
        "am" | "ti" => &[Ethiopic],
        "hi" | "mr" | "ne" => &[Devanagari],
        "hy" => &[Armenian],
        "ka" => &[Georgian],
        "zh" | "yue" => &[Chinese],
        "ja" => &[Japanese, Chinese],
        "ko" => &[Korean, Chinese],
        "as" | "bn" | "gu" | "km" | "kn" | "ml" | "my" | "or" | "te" | "th" => &[Other],
        // Punjabi and Sindhi, on both sides of a border.
        "pa" => &[Other, Arabic],
        "sd" => &[Arabic, Devanagari],
        "ro" | "rup" => &[Romanian],
        "af" | "ajg" | "az" | "bba" | "bci" | "bem" | "bm" | "ca" | "ceb" | "cs" | "da" | "dag"
        | "ddn" | "de" | "dje" | "dyu" | "ee" | "en" | "es" | "et" | "ff" | "fi" | "fil"
        | "fon" | "fr" | "gej" | "gl" | "gux" | "ha" | "hr" | "hu" | "id" | "ig" | "is" | "it"
        | "jv" | "kab" | "kbp" | "kdh" | "kea" | "ki" | "kr" | "kri" | "la" | "lg" | "ln"
        | "lt" | "luo" | "lv" | "mg" | "mnk" | "mos" | "ms" | "mt" | "nb" | "nl" | "ny" | "om"
        | "pcm" | "pl" | "pt" | "rn" | "rw" | "ses" | "sg" | "sk" | "sl" | "sn" | "snk" | "so"
        | "srr" | "st" | "sus" | "sv" | "sw" | "tk" | "tn" | "tr" | "tw" | "uz" | "vi" | "wo"
        | "xh" | "yo" | "zu" => &[],
        _ => return None,
    })
}

/// The alphabet a letter or a digit is of; `None` for one that any page may hold (`5`, the `ʿ` of a
/// transliteration, the micro sign, the `ﷺ` that follows the Prophet's name) and for what is
/// neither.
pub fn alphabet_of(c: char) -> Option<Alphabet> {
    if c.is_ascii() {
        return c.is_ascii_alphabetic().then_some(Alphabet::Latin);
    }
    if !c.is_alphanumeric() || ('\u{fdf0}'..='\u{fdfd}').contains(&c) {
        return None;
    }
    Some(match c.script() {
        // Unicode gives these to no alphabet, as two others write them too.
        _ if ('\u{660}'..='\u{669}').contains(&c) => Alphabet::Arabic,
        _ if ('\u{218}'..='\u{21b}').contains(&c) => Alphabet::Romanian,
        Script::Common | Script::Inherited | Script::Unknown => return None,
        Script::Latin => Alphabet::Latin,
        Script::Greek => Alphabet::Greek,
        Script::Cyrillic => Alphabet::Cyrillic,
        Script::Arabic => Alphabet::Arabic,
        Script::Hebrew => Alphabet::Hebrew,
        Script::Ethiopic => Alphabet::Ethiopic,
        Script::Devanagari => Alphabet::Devanagari,
        Script::Armenian => Alphabet::Armenian,
        Script::Georgian => Alphabet::Georgian,
        Script::Han | Script::Bopomofo => Alphabet::Chinese,
        Script::Hiragana | Script::Katakana => Alphabet::Japanese,
        Script::Hangul => Alphabet::Korean,
        _ => Alphabet::Other,
    })
}

/// The alphabet that most of the letters of `text` are of; none for one without letters.
pub fn main_alphabet(text: &str) -> Option<Alphabet> {
    let letters = Letters::of(text);
    let most = letters.0.iter().max_by_key(|(_, n)| *n);
    most.map(|(alphabet, _)| *alphabet)
}

/// How many letters of each alphabet a word or a page holds, in the order they come.
#[derive(Debug, Default)]
struct Letters(Vec<(Alphabet, usize)>);

impl Letters {
    fn of(word: &str) -> Self {
        let mut letters = Self::default();
        for alphabet in word.chars().filter_map(alphabet_of) {
            letters.add(alphabet, 1);
        }
        // Japanese and Korean write Chinese characters among their own.
        for of_its_own in [Alphabet::Japanese, Alphabet::Korean] {
            let chinese = letters.count(Alphabet::Chinese);
            if chinese > 0 && letters.count(of_its_own) > 0 {
                letters
                    .0
                    .retain(|(alphabet, _)| *alphabet != Alphabet::Chinese);
                letters.add(of_its_own, chinese);
            }
        }
        letters
    }

    fn add(&mut self, alphabet: Alphabet, n: usize) {
        match self.0.iter_mut().find(|(known, _)| *known == alphabet) {
            Some((_, count)) => *count += n,
            None => self.0.push((alphabet, n)),
        }
    }

    fn alphabets(&self) -> impl Iterator<Item = Alphabet> {
        self.0.iter().map(|(alphabet, _)| *alphabet)
    }

    fn count(&self, alphabet: Alphabet) -> usize {
        let known = self.0.iter().find(|(known, _)| *known == alphabet);
        known.map_or(0, |(_, count)| *count)
    }

    fn total(&self) -> usize {
        self.0.iter().map(|(_, count)| count).sum()
    }

    /// The one alphabet they are all of.
    fn alone(&self) -> Option<Alphabet> {
        match self.0.as_slice() {
            [(alphabet, _)] => Some(*alphabet),
            _ => None,
        }
    }

    /// How many words they are: Chinese and Japanese put no space between theirs, most of which are
    /// two characters long.
    fn words(&self) -> usize {
        match self.alone() {
            Some(Alphabet::Chinese | Alphabet::Japanese) => self.total().div_ceil(2),
            _ => 1,
        }
    }

    /// Whether the Greek letters of `word`, whose letters these are, stand as signs: one alone (`α`),
    /// or some of `signs` among Latin letters.
    fn is_sign(&self, word: &str, signs: &[char]) -> bool {
        let greek = self.count(Alphabet::Greek);
        let latin = self.count(Alphabet::Latin);
        let signs = word.chars().filter(|c| signs.contains(c)).count();
        greek > 0 && greek + latin == self.total() && (greek == signs || self.total() == 1)
    }

    /// The alphabets that `word`, whose letters these are, mixes though they look alike; none for a
    /// Russian ending on a Roman numeral (`XIXв`).
    fn alike(&self, word: &str) -> Vec<Alphabet> {
        let mut held = vec![Alphabet::Cyrillic, Alphabet::Greek, Alphabet::Latin];
        held.retain(|alphabet| self.count(*alphabet) > 0);
        let numeral = word.chars().take_while(|c| "IVXLCDM".contains(*c)).count();
        if held.len() < 2 || (numeral > 0 && numeral == self.count(Alphabet::Latin)) {
            held.clear();
        }
        held
    }
}

/// The words of `text`: what stands between two signs that no word holds, an accent written apart
/// from its letter staying with it.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && !is_combining_mark(c))
        .filter(|word| !word.is_empty())
}

/// `word` as it is named: its first letters when it runs on.
fn shortened(word: &str) -> String {
    let mut letters = word.chars().filter(|c| *c != JOINER);
    let mut named: String = letters.by_ref().take(LONGEST).collect();
    if letters.next().is_some() {
        named.push('…');
    }
    named
}

#[cfg(test)]
mod tests {
    use super::*;

    fn languages(codes: &[&str]) -> Vec<LanguageCode> {
        codes.iter().map(|code| LanguageCode::new(*code)).collect()
    }

    #[test]
    fn a_text_is_in_the_alphabet_of_most_of_its_letters() {
        for (text, alphabet) in [
            (
                "Le mot \u{64a}\u{648}\u{645} veut dire jour.",
                Some(Alphabet::Latin),
            ),
            (
                "قال Bobo-Dioulasso في المدينة القديمة",
                Some(Alphabet::Arabic),
            ),
            ("学校は1957年に開かれた。", Some(Alphabet::Japanese)),
            ("学校于1957年开办。", Some(Alphabet::Chinese)),
            ("1957 — 12", None),
        ] {
            assert_eq!(main_alphabet(text), alphabet, "{text}");
        }
    }

    /// What is told of `text`, a line for each alphabet.
    fn told(text: &str, codes: &[&str]) -> Vec<String> {
        other_letters(text, &languages(codes))
            .into_iter()
            .map(|o| format!("{:?}: {}", o.alphabet, o.words.join(" ")))
            .collect()
    }

    /// The words of issue #607: a dictionary of Yoruba read by a model that slips.
    #[test]
    fn letters_of_an_alphabet_no_language_of_the_page_uses_are_told_with_their_words() {
        let page = "Adulterate, v.t. dáлары; bàjẹ́ ۲ ẹ̀ẁẹ (ت) 原生母 ŝ ẽ ö. Ọ̀rọ̀ yìí wà ní èdè \
                    Yorùbá, tí a túmọ̀ sí èdè Gẹ̀ẹ́sì fún àwọn akẹ́kọ̀ọ́.";
        assert_eq!(
            told(page, &["yo", "en"]),
            ["Cyrillic: dáлары", "Arabic: ۲ ت", "Chinese: 原生母"]
        );
        // The digits that Arabic shares with others, a word met twice, and letters no list names.
        let page = "La mosquée fut ouverte en ١٩٦٠, et le minaret ajouté dix ans plus tard par les \
                    fidèles du quartier. ภาษาไทย. La fête eut lieu en ١٩٦٠.";
        assert_eq!(told(page, &["fr"]), ["Arabic: ١٩٦٠", "Other: ภาษาไทย"]);
        // The letters that only Romanian has, for those of Yoruba and of Arabic in Latin letters.
        let page = "Ẹ̀șẹ̀ ni ó ṣe, àti Al-Țabarī, ní èdè Yorùbá; ó șe é";
        assert_eq!(told(page, &["yo"]), ["Romanian: Ẹ̀șẹ̀ Țabarī șe"]);
        // In a table, whose entities are the letters they name.
        let page = "<table><tr><td>Adulterate, v.t.</td><td>d&#225;лары</td></tr></table>";
        assert_eq!(told(page, &["yo", "en"]), ["Cyrillic: dáлары"]);
    }

    #[test]
    fn what_a_page_may_hold_is_not_told() {
        for (page, codes) in [
            (
                "L’imam ʿAbd al-Qādir, né en 1905 à 5 km d’Oxford, 12 µm",
                vec!["fr"],
            ),
            ("Hausawa sun ɓoye ƙwai a ɗaki; ɛ ɔ ŋ ɲ", vec!["ha"]),
            (
                "La résistance vaut 5 kΩ, soit 3 μm, et l’angle α",
                vec!["fr"],
            ),
            ("Αντίσταση 5 kΩ, μήκος 3 μm, γωνία α", vec!["el"]),
            ("يا أهل باماكو، العدد ٣ من جريدة La Voix", vec!["ar"]),
            ("В XIXв. газета La Voix писала о 5-й школе", vec!["ru"]),
            ("東京のTシャツとカラオケ", vec!["ja"]),
            ("大韓民國 서울", vec!["ko"]),
            ("Președintele a vizitat orașul Constanța", vec!["ro"]),
            // Letters of Latin that a language does not use, as names have them.
            ("Ọ̀gbẹ́ni Müller àti Şeyh Åke wá láti Kraków", vec!["yo"]),
            // Phonetic writing, whose Greek letters are its own.
            (
                "thank [θæŋk], loch [lɒχ], et le « aβantu » des langues bantoues",
                vec!["en", "fr"],
            ),
            // A quotation, and the sign that follows a name.
            (
                "Le tract s’ouvre par la formule « بسم الله الرحمن الرحيم », puis cite le \
                 Prophète ﷺ et ses compagnons, sans autre mention de sa source ni de sa date",
                vec!["fr"],
            ),
            // A quotation in a writing that parts its words by no space.
            (
                "L’ouvrage, publié à Shanghai (上海大学出版社, 1998), cite le proverbe 猿も木から落ちる en \
                 épigraphe de son premier chapitre, puis le commente dans une longue note",
                vec!["fr"],
            ),
            // Each language chosen brings its own.
            (
                "Le mot السلام dans une page de français assez longue",
                vec!["fr", "ar"],
            ),
            // The page's own alphabet, whatever was chosen: a letter in Hausa in Arabic script, or a
            // table of two words, whose tags hold more letters than they do.
            (
                "<table border=\"1\"><tr><td colspan=\"2\">السنة</td></tr></table>",
                vec!["ha"],
            ),
            (
                "بسم الله الرحمن الرحيم وصلى الله على من لا نبي بعده",
                vec!["ha"],
            ),
            // A language that is not known here says nothing of the others.
            (
                "Le mot السلام dans une page de français assez longue",
                vec!["xx"],
            ),
            // Nor does a page whose languages are not known: it may quote another.
            (
                "Le mot السلام dans une page de français assez longue",
                vec![],
            ),
            ("", vec!["fr"]),
        ] {
            assert_eq!(told(page, &codes), Vec::<String>::new(), "{page}");
        }
    }

    /// Letters that look the same on the screen: no search finds the word. The alphabet named is
    /// the one that slipped into it, as far as the languages, the word and the page say.
    #[test]
    fn a_word_that_mixes_alphabets_that_look_alike_is_told_whatever_the_languages() {
        let page = "Казань, город на Волге; Кaзань, le cаpitaine et la gare de Νiger. \
                    Город стоит на Волге с давних времён, et la gare aussi";
        for codes in [vec![], vec!["ru"], vec!["fr", "ru"]] {
            assert_eq!(
                told(page, &codes),
                ["Latin: Кaзань", "Cyrillic: cаpitaine", "Greek: Νiger"],
                "{codes:?}"
            );
        }
        assert_eq!(
            told(page, &["fr"]),
            ["Cyrillic: Кaзань cаpitaine", "Greek: Νiger"]
        );
        // Letters that stand for one that looks like them, in Bambara and in German.
        let page = "Kεnε la, an bε taa so kɔnɔ sisan; die Straβe nach Bamako und [θæŋk]";
        assert_eq!(told(page, &["bm", "de"]), ["Greek: Kεnε bε Straβe"]);
        assert_eq!(told(page, &[]), ["Greek: Kεnε bε"]);
        // On a page of a few words too, where four letters are a good part of it.
        assert_eq!(told("Adulterate, dáлары", &["yo"]), ["Cyrillic: dáлары"]);
        // Most of the word's letters are Cyrillic, but not the page's.
        let page = "Adulterate, v.t. dáлары, and the other words of a dictionary";
        assert_eq!(told(page, &[]), ["Cyrillic: dáлары"]);
    }

    #[test]
    fn the_first_words_are_named_and_the_others_counted() {
        let page = "un одни deux два trois три quatre четыре cinq пять six шесть sept семь deux два"
            .to_string()
            + &" huit neuf dix onze douze treize quatorze quinze seize".repeat(4);
        let told = other_letters(&page, &languages(&["fr"]));
        assert_eq!(told.len(), 1);
        assert_eq!(told[0].words, ["одни", "два", "три", "четыре", "пять"]);
        assert_eq!(told[0].more, 2);
        let run = other_letters(
            &format!("{}{}", "mot ".repeat(200), "ก".repeat(40)),
            &languages(&["fr"]),
        );
        assert_eq!(run[0].words, [format!("{}…", "ก".repeat(LONGEST))]);
    }
}
