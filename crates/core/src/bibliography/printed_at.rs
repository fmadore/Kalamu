//! Where a document prints its bibliography, looked for in the text of its pages: a heading
//! (*References*, *Bibliographie*, *المراجع*), then the pages that follow it for as long as they
//! are dense in years, as a list of references is and prose is not. No model reads anything: this
//! proposes the pages to read, and the researcher chooses them.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{PageRange, page_ranges};

mod headings;

use headings::folded;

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
/// The letters of a few lines. A heading with no more under it has its list on the page after,
/// whatever they say (how it is arranged, what was left out), and a page with no more between two
/// of a list is one of it.
const FEW_LINES: usize = 600;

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
        let Some((heading, by)) = begun(&read, at) else {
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

/// The first heading of a page that begins a list: what follows it looks like one, on its page,
/// or on the next when it stands near its foot. The same words in a table of contents, or in the
/// middle of a chapter, begin nothing.
fn begun(pages: &[Page], at: usize) -> Option<(&Heading, By)> {
    let by = |look: &Look| {
        [By::Years, By::Numbers]
            .into_iter()
            .find(|by| look.is_list(*by))
    };
    let next = pages.get(at + 1).and_then(|page| page.look.as_ref());
    pages[at].headings.iter().find_map(|heading| {
        let here = heading.after.as_ref().and_then(by);
        let after = || next.filter(|_| heading.near_the_foot).and_then(by);
        Some((heading, here.or_else(after)?))
    })
}

/// The last page of the list that begins on `first`. A page that does not look like it between
/// two that do is one of the list still when it holds few words.
fn last_of(pages: &[Page], first: usize, by: By) -> usize {
    let list = |at: usize| pages.get(at).is_some_and(|page| page.goes_on(by));
    let mut last = first;
    loop {
        if list(last + 1) {
            last += 1;
        } else if pages.get(last + 1).is_some_and(|page| page.is_short) && list(last + 2) {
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
    headings: Vec<Heading>,
    /// It holds a few lines at most.
    is_short: bool,
    /// None for a page of too few words to say.
    look: Option<Look>,
    /// The same of its beginning.
    beginning: Option<Look>,
}

struct Heading {
    words: String,
    /// What follows it on its page; none when too little does to say.
    after: Option<Look>,
    /// A few lines at most follow it.
    near_the_foot: bool,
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

impl Heading {
    /// Those of a page, each on a line or two.
    fn of(text: &str) -> Vec<Self> {
        let mut end = 0;
        let lines: Vec<(&str, usize)> = text
            .split_inclusive('\n')
            .map(|line| {
                end += line.len();
                (line, end)
            })
            .filter(|(line, _)| !line.trim().is_empty())
            .collect();
        let mut found = Vec::new();
        let mut at = 0;
        while let Some(&(line, end)) = lines.get(at) {
            at += 1;
            if let Some(words) = headings::read(line) {
                found.push(Self::over(words, &text[end..]));
            } else if let Some(&(next, end)) = lines.get(at)
                && let Some(words) = headings::in_two(line, next)
            {
                at += 1;
                found.push(Self::over(words, &text[end..]));
            }
        }
        found
    }

    fn over(words: String, after: &str) -> Self {
        Self {
            words,
            after: Look::of(after),
            near_the_foot: letters(after) < FEW_LINES,
        }
    }
}

impl Page {
    fn of(text: &str) -> Self {
        let beginning: String = text.chars().take(BEGINNING).collect();
        Self {
            headings: Heading::of(text),
            is_short: letters(text) < FEW_LINES,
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
    fn a_heading_over_a_few_lines_and_the_page_after_begins_a_list() {
        let note = "Books of the publisher's list\nThe edition used is given when it is not the \
                    one of the catalogue, and the works left out are in the file beside it.\n92\n";
        let pages = vec![
            prose(8),
            format!("{}\nFuentes y\nbibliografía\n{note}", prose(5)),
            list(20),
            // An archive's papers, with no year among them.
            "Manuscript of the anthology of the poet, revised and with notes. Box 775\n".into(),
            list(20),
            prose(8),
        ];
        assert_eq!(
            found(pages),
            ("2-5".into(), vec!["Fuentes y bibliografía".into()])
        );
        // The rest of a page of prose under it begins none, and hides none lower down.
        let sources = format!("Sources\n{}", prose(8));
        let mut pages = vec![sources.clone(), list(20), prose(8), prose(8), prose(8)];
        assert_eq!(found(pages.clone()).0, "");
        pages[0] = format!("{sources}\nWorks cited\n");
        assert_eq!(found(pages), ("1-2".into(), vec!["Works cited".into()]));
    }

    #[test]
    fn years_are_known_in_other_figures() {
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
