//! Where a document prints its bibliography, looked for in the text of its pages: a heading
//! (*References*, *Bibliographie*, *المراجع*), then the pages that follow it for as long as they
//! are dense in years, as a list of references is and prose is not. No model reads anything: this
//! proposes the pages to read, and the researcher chooses them.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::{PageRange, page_ranges};

/// The pages a document's bibliography seems to be on.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PrintedAt {
    /// None when nothing was found.
    pub pages: Vec<PageRange>,
    /// The headings found, as printed, each once; none when the pages were found by their look
    /// alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub headings: Vec<String>,
    /// No page has a text to look in: a scan not read yet.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub without_text: bool,
}

/// What a bibliography is headed, as [`folded`] writes it, in the languages a list of references
/// is most often printed under.
const HEADINGS: &[&str] = &[
    // English
    "references",
    "references cited",
    "list of references",
    "reference list",
    "notes and references",
    "references and notes",
    "references and further reading",
    "works cited",
    "literature cited",
    "literature",
    "cited literature",
    "bibliography",
    "select bibliography",
    "selected bibliography",
    "general bibliography",
    "bibliographic references",
    "bibliographical references",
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
    "references bibliographiques",
    "references citees",
    "liste des references",
    "ouvrages cites",
    "travaux cites",
    "oeuvres citees",
    "sources et bibliographie",
    "bibliographie et sources",
    "sources imprimees",
    // German
    "literatur",
    "literaturverzeichnis",
    "quellen und literaturverzeichnis",
    "quellen und literatur",
    "zitierte literatur",
    // Spanish, Portuguese, Italian
    "bibliografia",
    "referencias",
    "referencias bibliograficas",
    "obras citadas",
    "fuentes y bibliografia",
    "fontes e bibliografia",
    "riferimenti bibliografici",
    "opere citate",
    // Dutch, Swedish, Danish, Norwegian
    "literatuur",
    "literatuurlijst",
    "bibliografie",
    "geraadpleegde literatuur",
    "referenties",
    "referenser",
    "litteratur",
    "litteraturforteckning",
    "kall och litteraturforteckning",
    "litteraturliste",
    "referanser",
    // Turkish, Polish, Indonesian, Swahili, Hausa
    "kaynakca",
    "kaynaklar",
    "pismiennictwo",
    "literatura",
    "daftar pustaka",
    "marejeo",
    "marejeleo",
    "manazarta",
    // Russian
    "литература",
    "список литературы",
    "библиография",
];
/// The same in Arabic, as it is spelt.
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
];
/// Words that head one with a few more after them: *Bibliographie des ouvrages consultés*.
const BEGINNINGS: &[&str] = &["bibliograph", "bibliograf", "literaturverzeichnis"];

/// Years to a thousand letters and figures past which a page is dense in them, as a list of
/// references is: in the articles this was tried on, half the pages of a list had over ten, and
/// half the others under one.
const YEARS: f64 = 2.8;
/// The same for pages no heading announces.
const YEARS_ALONE: f64 = 6.0;
/// Numbers of any sort to a thousand, for a list of undated works, its volumes and pages:
/// twenty-four on half the pages of a list, five on half the others.
const NUMBERS: f64 = 20.0;
/// How much of a page's beginning says whether a list goes on over it.
const BEGINNING: usize = 700;
/// Fewer letters than this say nothing of a page.
const TOO_SHORT: usize = 80;

/// The pages a bibliography is printed on, from each page's number and text, in order.
pub fn printed_at(pages: &[(u32, String)]) -> PrintedAt {
    let without_text = pages.iter().all(|(_, text)| letters(text) == 0);
    if without_text {
        return PrintedAt {
            without_text,
            ..PrintedAt::default()
        };
    }
    let read: Vec<Page> = pages.iter().map(|(_, text)| Page::of(text)).collect();
    let mut on: Vec<u32> = Vec::new();
    let mut headings: Vec<String> = Vec::new();
    let mut at = 0;
    while at < read.len() {
        let begun = read[at].heading.as_ref().zip(begins(&read, at));
        let Some((heading, by)) = begun else {
            at += 1;
            continue;
        };
        let known = |h: &String| folded(h) == folded(&heading.words);
        if !headings.iter().any(known) {
            headings.push(heading.words.clone());
        }
        let last = last_of(&read, at, by);
        on.extend(pages[at..=last].iter().map(|(number, _)| *number));
        at = last + 1;
    }
    if on.is_empty() {
        on = at_the_end(&read).map(|at| pages[at].0).collect();
    }
    PrintedAt {
        pages: page_ranges::of(on),
        headings,
        without_text,
    }
}

/// What a list of references is known by.
#[derive(Debug, Clone, Copy)]
enum By {
    Years,
    Numbers,
}

/// Whether a heading begins a list: what follows it looks like one, on its page, or on the next
/// when it stands near its foot. The same words in a table of contents, or in the middle of a
/// chapter, begin nothing.
fn begins(pages: &[Page], at: usize) -> Option<By> {
    let look = |look: &Look| {
        [By::Years, By::Numbers]
            .into_iter()
            .find(|by| look.is_list(*by))
    };
    match &pages[at].heading.as_ref()?.after {
        Some(after) => look(after),
        None => pages.get(at + 1)?.look.as_ref().and_then(look),
    }
}

/// The last page of the list that begins on `first`. A page that does not look like it between
/// two that do is one of the list still when it holds few words.
fn last_of(pages: &[Page], first: usize, by: By) -> usize {
    let list = |at: usize| pages.get(at).is_some_and(|page| page.goes_on(by));
    let mut last = first;
    loop {
        if list(last + 1) {
            last += 1;
        } else if pages.get(last + 1).is_some_and(|page| page.look.is_none()) && list(last + 2) {
            last += 2;
        } else {
            return last;
        }
    }
}

/// The run of pages at the end of a document that look like a list of references, when no
/// heading was found: a list headed by a word this does not know, or by a picture.
fn at_the_end(pages: &[Page]) -> impl Iterator<Item = usize> + use<> {
    let dense = |page: &Page| {
        let look = page.look.as_ref();
        look.is_some_and(|l| l.years >= YEARS_ALONE && !l.contents)
    };
    // What comes after it: an index, a note on the author, a back cover.
    let end = pages.len() - pages.len().min(3);
    let last = (end..pages.len()).rev().find(|at| dense(&pages[*at]));
    let first = last.map(|last| {
        let before = (0..=last).rev().take_while(|at| dense(&pages[*at]));
        before.last().unwrap_or(last)
    });
    first
        .zip(last)
        // One dense page alone is as likely a chronology.
        .filter(|(first, last)| last > first)
        .map_or(0..0, |(first, last)| first..last + 1)
}

struct Page {
    heading: Option<Heading>,
    /// None for a page of too few words to say.
    look: Option<Look>,
    /// The same of its beginning.
    beginning: Option<Look>,
}

struct Heading {
    words: String,
    /// What follows it on its page; none when too little does to say.
    after: Option<Look>,
}

/// What a text looks like: how many years and numbers it holds to a thousand letters and
/// figures, and whether it is a table of contents, whose lines end with pages that go up.
struct Look {
    years: f64,
    numbers: f64,
    contents: bool,
}

impl Look {
    fn of(text: &str) -> Option<Self> {
        let letters = letters(text);
        if letters < TOO_SHORT {
            return None;
        }
        let (years, numbers) = figures(text);
        let share = |n: usize| n as f64 * 1000.0 / letters as f64;
        Some(Self {
            years: share(years),
            numbers: share(numbers),
            contents: is_contents(text),
        })
    }

    fn is_list(&self, by: By) -> bool {
        !self.contents
            && match by {
                By::Years => self.years >= YEARS,
                By::Numbers => self.numbers >= NUMBERS,
            }
    }
}

impl Page {
    fn of(text: &str) -> Self {
        let beginning: String = text.chars().take(BEGINNING).collect();
        let mut from = 0;
        let heading = text.split_inclusive('\n').find_map(|line| {
            from += line.len();
            heading(line).map(|words| Heading {
                words,
                after: Look::of(&text[from..]),
            })
        });
        Self {
            heading,
            look: Look::of(text),
            beginning: Look::of(&beginning),
        }
    }

    /// Whether a list begun before goes on over it.
    fn goes_on(&self, by: By) -> bool {
        let looks = [&self.look, &self.beginning].into_iter().flatten();
        looks.into_iter().any(|look| look.is_list(by))
    }
}

/// What a bibliography is headed, when a line says nothing else but its number before it
/// (`7. References`, `VII — Bibliographie`) or the page's beside it, as a running head has it. A
/// line of prose broken before the same word begins with a small letter, or ends in the middle
/// of a sentence.
fn heading(line: &str) -> Option<String> {
    let line = line.trim();
    let words = folded(line);
    let first = line.chars().find(|c| c.is_alphabetic());
    let broken = line.ends_with([',', ';', ')', ']', '-']) || first.is_some_and(char::is_lowercase);
    if words.is_empty() || words.len() > 80 || broken {
        return None;
    }
    if words.chars().any(is_arabic) {
        // A file may hold a line of Arabic as it is seen, its last letter first, and two joined
        // letters in either order: the same letters are the same words.
        let same = sorted(&words);
        let known = ARABIC.iter().find(|known| sorted(&folded(known)) == same);
        return known.map(|known| known.to_string());
    }
    let words = words.as_str();
    let roman = |word: &str| word.chars().all(|c| "ivxlc".contains(c));
    let without_number = words
        .split_once(' ')
        .filter(|(first, _)| roman(first) || first.len() == 1)
        .map_or(words, |(_, rest)| rest);
    let is_one = [words, without_number].into_iter().any(|words| {
        let few = words.split(' ').count() <= 6 && !line.ends_with('.');
        HEADINGS.contains(&words) || few && BEGINNINGS.iter().any(|b| words.starts_with(b))
    });
    is_one.then(|| line.split_whitespace().collect::<Vec<_>>().join(" "))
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
fn folded(line: &str) -> String {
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

fn letters(text: &str) -> usize {
    text.chars().filter(|c| c.is_alphanumeric()).count()
}

/// The numbers a text holds, in Western or Arabic figures.
fn numbers(text: &str) -> Vec<Vec<u32>> {
    let mut numbers = Vec::new();
    let mut run: Vec<u32> = Vec::new();
    for c in text.chars().chain([' ']) {
        match figure(c) {
            Some(figure) => run.push(figure),
            None if run.is_empty() => {}
            None => numbers.push(std::mem::take(&mut run)),
        }
    }
    numbers
}

fn value(number: &[u32]) -> u32 {
    let next = |n: u32, d: &u32| n.saturating_mul(10).saturating_add(*d);
    number.iter().fold(0, next)
}

/// How many years a text holds, 1500 to 2099, a letter after them aside (`2019a`), and how many
/// numbers in all.
fn figures(text: &str) -> (usize, usize) {
    let numbers = numbers(text);
    let year = |n: &&Vec<u32>| n.len() == 4 && (1500..2100).contains(&value(n));
    (numbers.iter().filter(year).count(), numbers.len())
}

/// Whether most lines end with a number and these go up, as the pages of a table of contents do.
fn is_contents(text: &str) -> bool {
    let lines = text.lines().map(str::trim).filter(|line| letters(line) > 0);
    let (mut all, mut ends) = (0, Vec::new());
    for line in lines {
        all += 1;
        if line
            .chars()
            .next_back()
            .is_some_and(|c| figure(c).is_some())
            && let Some(last) = numbers(line).last()
        {
            ends.push(value(last));
        }
    }
    let up = ends.windows(2).filter(|pair| pair[0] <= pair[1]).count();
    ends.len() >= 4 && ends.len() * 2 >= all && up * 10 >= (ends.len() - 1) * 9
}

fn figure(c: char) -> Option<u32> {
    match c {
        '٠'..='٩' => Some(c as u32 - '٠' as u32),
        '۰'..='۹' => Some(c as u32 - '۰' as u32),
        c => c.to_digit(10),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page of prose: a year now and then.
    fn prose(n: usize) -> String {
        (0..n)
            .map(|i| {
                let when = if i % 3 == 1 { "in 1957" } else { "that year" };
                format!(
                    "The association met in the courtyard of the great mosque, where the elders \
                     heard the reports of the delegates sent to the villages of the north and \
                     named those who would travel to the capital {when} with the petition the \
                     teachers had written.\n"
                )
            })
            .collect()
    }

    /// `n` references, one after another.
    fn list(n: usize) -> String {
        (0..n)
            .map(|i| {
                format!(
                    "Diallo, A. ({}). Archives et mémoire du Sahel. Revue des études locales, \
                     12(2), 41–58.\n",
                    1980 + i % 40
                )
            })
            .collect()
    }

    fn numbered(pages: Vec<String>) -> Vec<(u32, String)> {
        (1..).zip(pages).collect()
    }

    fn found(pages: Vec<String>) -> (String, Vec<String>) {
        let at = printed_at(&numbered(pages));
        (page_ranges::written(&at.pages), at.headings)
    }

    #[test]
    fn a_heading_and_the_pages_of_its_list_are_found() {
        let pages = vec![
            // A table of contents names it, and begins nothing.
            format!("Contents\nIntroduction 3\nBibliography\n5\n{}", prose(1)),
            prose(8),
            prose(8),
            format!("{}\nREFERENCES\n{}", prose(4), list(6)),
            list(20),
            // Its end, and a note on the author after it.
            format!("{}\n{}", list(8), prose(5)),
            prose(8),
        ];
        assert_eq!(found(pages), ("4-6".into(), vec!["REFERENCES".into()]));
    }

    #[test]
    fn a_heading_at_the_foot_of_a_page_begins_the_next_ones() {
        let pages = vec![
            prose(8),
            format!("{}\n7. Références bibliographiques\n", prose(8)),
            list(20),
            prose(8),
        ];
        let (pages, headings) = found(pages);
        assert_eq!(pages, "2-3");
        assert_eq!(headings, ["7. Références bibliographiques"]);
    }

    #[test]
    fn a_volume_has_a_list_at_the_end_of_each_chapter() {
        let chapter = |heading: &str| vec![prose(8), format!("{heading}\n{}", list(12)), list(9)];
        let mut pages = chapter("Works Cited");
        pages.extend(chapter("Works cited"));
        pages.extend(chapter("B I B L I O G R A P H I E"));
        let (pages, headings) = found(pages);
        assert_eq!(pages, "2-3, 5-6, 8-9");
        assert_eq!(headings, ["Works Cited", "B I B L I O G R A P H I E"]);
    }

    #[test]
    fn headings_are_known_in_other_languages_and_scripts() {
        for heading in [
            "Literaturverzeichnis",
            "VII. Quellen- und Literaturverzeichnis",
            "Œuvres citées",
            "BIBLIOGRAFÍA",
            "Referências",
            "Kaynakça",
            "Daftar Pustaka",
            "Список литературы",
            "قائمة المراجع",
            "المصادر والمراجع",
            "214 References",
            "VII. Bibliographie des ouvrages consultés",
            "\u{FEE3}\u{FEAE}\u{FE8D}\u{FE9F}\u{FECA}",
        ] {
            assert!(super::heading(heading).is_some(), "{heading}");
        }
        // As a PDF holds it, its last letter first and joined letters in their own order, and as
        // it is read.
        assert_eq!(heading("عجارلما ةمئاق").as_deref(), Some("قائمة المراجع"));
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
            assert_eq!(heading(line), None, "{line}");
        }
        // Years in Arabic figures are years.
        assert_eq!(figures("القاهرة، ١٩٩٨؛ تونس ۲۰۰۱"), (2, 2));
        assert_eq!(figures("12345 pages, 2019a, 1066, 19578"), (1, 4));
    }

    #[test]
    fn without_a_heading_a_list_that_ends_the_document_is_found_by_its_look() {
        let pages = vec![prose(8), prose(8), list(20), list(20), prose(6)];
        assert_eq!(found(pages), ("3-4".into(), Vec::new()));
        // One page full of years is as likely a chronology.
        assert_eq!(found(vec![prose(8), list(20), prose(6)]).0, "");
        assert_eq!(found(vec![prose(8), prose(8)]).0, "");
    }

    #[test]
    fn a_table_of_contents_is_no_list_and_undated_works_are() {
        let contents: String = (1..9)
            .map(|i| {
                format!(
                    "Chapter {i} Of the delegates and the mosque {}\nReferences {}\n",
                    i * 20,
                    i * 20 + 17
                )
            })
            .collect();
        assert_eq!(found(vec![contents, prose(8)]).0, "");
        let undated: String = (1..20)
            .map(|i| {
                format!(
                    "{i}. Al-Razi, Mukhtar al-Sihah, Beirut, vol. {}, pp. {}-{}\n",
                    i % 7,
                    90 - i,
                    97 - i
                )
            })
            .collect();
        let pages = vec![
            prose(8),
            format!("References\n{undated}"),
            undated,
            prose(8),
        ];
        assert_eq!(found(pages).0, "2-3");
    }

    #[test]
    fn a_page_of_few_words_does_not_end_a_list() {
        let pages = vec![
            format!("Bibliography\n{}", list(15)),
            "214\n".into(),
            list(15),
            prose(8),
            prose(8),
        ];
        assert_eq!(found(pages).0, "1-3");
    }

    #[test]
    fn a_scan_without_text_says_so() {
        let scan = printed_at(&numbered(vec![String::new(), " \n".into()]));
        assert!(scan.without_text && scan.pages.is_empty());
        let read = printed_at(&numbered(vec![prose(3)]));
        assert!(!read.without_text && read.pages.is_empty());
    }
}
