//! What a model reads of the two publications `scripts/sample-publications.mjs` makes
//! (`samples/cited-article.pdf` and `cited-scan.jpg`), set against what they print, as
//! `references.json` lists it: the references left out, the rows that are none, those given
//! twice and the parts that are not as printed, each counted apart. None of it fails a run: what
//! a reading is worth is for a person to say.

use std::collections::{BTreeMap, HashMap};
use std::fmt;

use kalamu_core::bibliography::WorkKind;
use kalamu_core::{CitedReference, FieldValue, Job, ReferencePart, Setup};
use kalamu_engine::Engine;
use serde::Deserialize;
use serde_json::Value;

/// The share of their words past which two references are the same one, read twice or badly.
const SAME: f64 = 0.6;

/// A reference as its publication prints it.
#[derive(Debug, Deserialize)]
pub struct Listed {
    pub printed: String,
    /// The parts that may be filled or left empty: the reference can be read both ways.
    #[serde(default)]
    either: Vec<ReferencePart>,
    /// Its parts by their names, a list for those that hold names; and what the script that sets
    /// the pages reads: those it is `on`, and its last words before a page break (`cut`).
    #[serde(flatten)]
    pub parts: BTreeMap<String, Value>,
}

/// The references each publication prints, by its file's name.
pub fn listed() -> HashMap<String, Vec<Listed>> {
    serde_json::from_str(include_str!("references.json")).unwrap_or_default()
}

/// What was read, against the list.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Compared {
    /// How many references the publications print.
    pub printed: usize,
    /// Those nothing was read of.
    pub left_out: Vec<String>,
    /// The rows that are no reference of the list: a note, a running head, half of one.
    pub none: Vec<String>,
    pub twice: Vec<String>,
    /// How many parts were compared, and those that are not as printed.
    pub parts: usize,
    pub otherwise: Vec<String>,
}

impl Compared {
    fn add(&mut self, other: Self) {
        self.printed += other.printed;
        self.left_out.extend(other.left_out);
        self.none.extend(other.none);
        self.twice.extend(other.twice);
        self.parts += other.parts;
        self.otherwise.extend(other.otherwise);
    }

    /// Each difference on a line of its own.
    pub fn lines(&self) -> Vec<String> {
        let told = |what: &str, of: &[String]| -> Vec<String> {
            of.iter().map(|words| format!("{what}: {words}")).collect()
        };
        [
            told("left out", &self.left_out),
            told("no reference", &self.none),
            told("given twice", &self.twice),
            told("not as printed", &self.otherwise),
        ]
        .concat()
    }
}

/// The counts alone, which is all the run's table says.
impl fmt::Display for Compared {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} of {} references read, {} left out, {} row(s) that are none, {} given twice; \
             {} of {} parts not as printed",
            self.printed - self.left_out.len(),
            self.printed,
            self.left_out.len(),
            self.none.len(),
            self.twice.len(),
            self.otherwise.len(),
            self.parts,
        )
    }
}

/// What a set-up read of the publications listed; `None` when its job reads none of them, or
/// asks them for anything else.
pub fn read(engine: &Engine, job: &Job, setup: &Setup) -> Option<Compared> {
    let listed = listed();
    let documents = job.sources.iter().filter_map(|source| {
        let listed = listed.get(&source.file_name)?;
        let read = engine.references(job.id, setup.id, source.id).ok()?;
        Some(compare(listed, &read.references))
    });
    documents.reduce(|mut all, document| {
        all.add(document);
        all
    })
}

/// The references read of one publication against those it prints. Each is paired with the one
/// it shares most words with; what is left on either side is left out, given twice or none.
pub fn compare(listed: &[Listed], read: &[CitedReference]) -> Compared {
    let mut pairs = Vec::new();
    for (at, of) in listed.iter().enumerate() {
        for (row, reference) in read.iter().enumerate() {
            let share = shared(&words(&of.printed), &words(&reference.printed()));
            if share >= SAME {
                pairs.push((share, at, row));
            }
        }
    }
    pairs.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut found = vec![None; listed.len()];
    let mut taken = vec![false; read.len()];
    for (_, at, row) in &pairs {
        if found[*at].is_none() && !taken[*row] {
            found[*at] = Some(*row);
            taken[*row] = true;
        }
    }

    let mut compared = Compared {
        printed: listed.len(),
        ..Compared::default()
    };
    for (of, row) in listed.iter().zip(found) {
        match row {
            Some(row) => of.against(&read[row], &mut compared),
            None => compared.left_out.push(of.printed.clone()),
        }
    }
    for (row, reference) in read.iter().enumerate().filter(|(row, _)| !taken[*row]) {
        let again = pairs.iter().any(|(_, _, of)| *of == row);
        let to = if again {
            &mut compared.twice
        } else {
            &mut compared.none
        };
        to.push(reference.printed());
    }
    compared
}

impl Listed {
    /// The pages it is on, each with what is printed of it there.
    #[cfg(test)]
    pub fn pages(&self) -> Vec<(u32, &str)> {
        let on = self.parts["on"].as_array().into_iter().flatten();
        let on = on.filter_map(|page| page.as_u64()).map(|page| page as u32);
        let cut = self.parts.get("cut").and_then(Value::as_str);
        let at = cut.and_then(|cut| Some(self.printed.find(cut)? + cut.len()));
        let (before, after) = self.printed.split_at(at.unwrap_or(self.printed.len()));
        on.zip([before, after.trim_start()]).collect()
    }

    /// Counts the parts of `read`, and says which are not as this prints them. One it leaves
    /// empty that was filled is not: nothing is to be completed from memory.
    fn against(&self, read: &CitedReference, compared: &mut Compared) {
        for part in ReferencePart::ALL {
            // What a model is unsure of is its own to say.
            if part == ReferencePart::Doubt || self.either.contains(&part) {
                continue;
            }
            let (printed, given) = (self.items(part), items(read, part));
            if printed.is_empty() && given.is_empty() {
                continue;
            }
            compared.parts += 1;
            if meant(part, &printed) != meant(part, &given) {
                compared.otherwise.push(format!(
                    "{}, {}: “{}” for “{}”",
                    read.key,
                    part.as_str(),
                    given.join("; "),
                    printed.join("; ")
                ));
            }
        }
    }

    fn items(&self, part: ReferencePart) -> Vec<String> {
        if part == ReferencePart::Printed {
            return vec![self.printed.clone()];
        }
        match self.parts.get(part.as_str()) {
            Some(Value::String(text)) => vec![text.clone()],
            Some(Value::Array(names)) => {
                let names = names.iter().filter_map(Value::as_str);
                names.map(String::from).collect()
            }
            _ => Vec::new(),
        }
    }
}

/// What a reference read has for a part, a name to an item.
fn items(read: &CitedReference, part: ReferencePart) -> Vec<String> {
    let items = match (part, read.cell(part).map(|cell| &cell.value)) {
        (ReferencePart::Printed, _) => vec![read.printed()],
        (_, Some(FieldValue::List(items))) => items.clone(),
        (_, Some(value)) => vec![value.joined()],
        (_, None) => Vec::new(),
    };
    items.into_iter().filter(|i| !i.trim().is_empty()).collect()
}

/// A part as it is compared: its words, whatever their case and what stands between them; each
/// name's; an identifier without what leads to it; a number without *vol.* or *p.*
fn meant(part: ReferencePart, items: &[String]) -> Vec<String> {
    const LABELS: [&str; 8] = ["vol", "volume", "no", "n", "nº", "p", "pp", "pages"];
    let text = items.join(" ").to_lowercase();
    let after = |mark: &str| {
        words(
            text.split_once(mark)
                .map_or(text.as_str(), |(_, rest)| rest),
        )
    };
    match part {
        ReferencePart::Kind => vec![format!("{:?}", WorkKind::read(&text))],
        ReferencePart::Doi => after("doi.org/")
            .into_iter()
            .skip_while(|w| w == "doi")
            .collect(),
        ReferencePart::Url => after("://"),
        ReferencePart::Isbn | ReferencePart::Issn => {
            let digits = |c: &char| c.is_ascii_digit() || *c == 'x';
            vec![text.chars().filter(digits).collect()]
        }
        ReferencePart::Volume | ReferencePart::Issue | ReferencePart::Pages => {
            let mut words = words(&text);
            words.retain(|w| !LABELS.contains(&w.as_str()));
            words
        }
        _ if part.is_names() => items.iter().map(|name| words(name).join(" ")).collect(),
        _ => words(&text),
    }
}

fn words(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    let words = lower.split(|c: char| !c.is_alphanumeric());
    words.filter(|w| !w.is_empty()).map(String::from).collect()
}

/// The share of the longer one's words that both have.
fn shared(a: &[String], b: &[String]) -> f64 {
    let mut left: Vec<&String> = b.iter().collect();
    let both = a.iter().filter(|word| {
        let at = left.iter().position(|w| w == word);
        at.map(|at| left.swap_remove(at)).is_some()
    });
    both.count() as f64 / a.len().max(b.len()).max(1) as f64
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use kalamu_core::bibliography::printed_at;
    use kalamu_core::{PageRange, StopSignal, Task};
    use kalamu_media::OpenSource;

    use super::*;

    #[test]
    fn a_part_is_the_same_by_its_words_and_by_nothing_less() {
        use ReferencePart::*;
        let same = |part, a: &str, b: &str| meant(part, &[a.into()]) == meant(part, &[b.into()]);
        for (part, a, b) in [
            (Authors, "DIALLO (Awa)", "Diallo, Awa"),
            (Doi, "https://doi.org/10.5555/JIS.71", "10.5555/jis.71"),
            (Doi, "doi:10.5555/jis.71", "10.5555/jis.71"),
            (Isbn, "ISBN 978-3-16-148410-0", "9783161484100"),
            (Kind, "Book chapter", "Chapter"),
            (Pages, "pp. 77-103", "77–103"),
            (Title, "Les mots de l'école", "Les mots de l’école"),
        ] {
            assert!(same(part, a, b), "{a} | {b}");
        }
        for (part, a, b) in [
            // A dash given a name, a name turned round, a letter or an accent lost.
            (Authors, "Diallo, A.", "———"),
            (Authors, "Awa Diallo", "Diallo, Awa"),
            (Date, "1998", "1998a"),
            (Title, "Ecrire la ville", "Écrire la ville"),
        ] {
            assert!(!same(part, a, b), "{a} | {b}");
        }
    }

    /// The list is made by hand and the pages by a script: neither is changed without the other.
    #[test]
    fn the_sample_article_prints_what_is_listed_of_it() {
        let listed = listed();
        assert_eq!(listed["cited-scan.jpg"].len(), 10);
        let samples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../samples");
        let texts = kalamu_media::inspect(&samples.join("cited-article.pdf"), None)
            .and_then(|source| {
                let stop = StopSignal::default();
                OpenSource::open_for_task(Task::Analysis, &source, None, &stop)?.page_texts()
            })
            .unwrap_or_else(|e| panic!("{e}"));

        // Where the samples' README says its list is.
        let proposed = printed_at(&texts).pages;
        assert_eq!(proposed, [PageRange { first: 2, last: 4 }]);

        let texts: HashMap<u32, String> = texts.into_iter().collect();
        for of in &listed["cited-article.pdf"] {
            // A PDF may hold a line of Arabic its last letter first.
            let arabic = |c: char| matches!(c, '\u{0600}'..='\u{06FF}');
            if of.printed.contains(arabic) {
                continue;
            }
            for (page, printed) in of.pages() {
                let (on_page, there) = (words(&texts[&page]).join(" "), words(printed).join(" "));
                assert!(!there.is_empty(), "page {page}: {}", of.printed);
                assert!(on_page.contains(&there), "page {page}: {there}\n{on_page}");
            }
        }
    }
}
