//! BibTeX, as Zotero writes it: UTF-8, the characters LaTeX gives a meaning escaped, and the
//! capitals a style would lower protected by braces. A date that is more than a year is given
//! twice, whole for BibLaTeX, Zotero and JabRef (`date`) and by its year and month for BibTeX's
//! own styles.

use kalamu_core::ReferencePart::{
    Container, Edition, Isbn, Issn, Issue, Language, Pages, Place, Publisher, Series, Title, Url,
    Volume,
};
use kalamu_core::bibliography::{ReferenceLosses, WorkKind, names};
use kalamu_core::reference::Name;

use super::when::When;
use super::work::Work;

pub(super) fn write(works: &[Work], lost: &mut ReferenceLosses) -> Vec<u8> {
    let entries: Vec<String> = works.iter().map(|work| entry(work, lost)).collect();
    entries.join("\n").into_bytes()
}

/// The abbreviations every BibTeX style defines for the months, written without braces.
const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];

fn entry(work: &Work, lost: &mut ReferenceLosses) -> String {
    let text = |part| work.text(part).map(|t| escaped(&t));
    let titled = |part| work.text(part).map(|t| protected(&t));
    let (kind, publisher) = match work.kind {
        WorkKind::JournalArticle | WorkKind::NewspaperArticle | WorkKind::MagazineArticle => {
            ("article", "publisher")
        }
        WorkKind::Book => ("book", "publisher"),
        WorkKind::Chapter => ("incollection", "publisher"),
        WorkKind::Thesis => ("phdthesis", "school"),
        WorkKind::Report => ("techreport", "institution"),
        WorkKind::ConferencePaper => ("inproceedings", "publisher"),
        WorkKind::Manuscript => ("unpublished", "publisher"),
        WorkKind::WebPage | WorkKind::Other => ("misc", "publisher"),
    };
    let container = match work.kind {
        WorkKind::Book | WorkKind::Chapter | WorkKind::ConferencePaper => {
            ("booktitle", titled(Container))
        }
        _ => ("journal", text(Container)),
    };
    let (mut whole, mut month) = (None, None);
    let year = work.date.as_ref().map(|date| match date {
        When::On {
            year,
            month: known,
            day,
        } => {
            whole = known.is_some().then(|| figures(*year, *known, *day));
            month = known.and_then(|m| MONTHS.get(usize::from(m).checked_sub(1)?));
            year.to_string()
        }
        When::Years(from, to) => {
            whole = Some(format!("{from:04}/{to:04}"));
            format!("{from}--{to}")
        }
        When::Words(words) => escaped(words),
    });
    lost.year_letters += u32::from(work.letter.is_some());
    let accessed = work.accessed.as_ref().and_then(|when| match when {
        When::On { year, month, day } => Some(figures(*year, *month, *day)),
        // Its field takes a date in figures alone.
        When::Years(..) | When::Words(_) => {
            lost.access_dates += 1;
            None
        }
    });
    let fields = [
        ("author", people(&work.authors)),
        ("editor", people(&work.editors)),
        ("translator", people(&work.translators)),
        ("title", titled(Title)),
        container,
        ("series", text(Series)),
        ("volume", text(Volume)),
        ("number", text(Issue)),
        ("pages", text(Pages).map(|pages| ranges(&pages))),
        ("edition", text(Edition)),
        (publisher, text(Publisher)),
        ("address", text(Place)),
        ("date", whole),
        ("year", year),
        ("isbn", text(Isbn)),
        ("issn", text(Issn)),
        ("doi", work.doi.as_deref().map(address)),
        ("url", work.text(Url).map(|url| address(&url))),
        ("urldate", accessed),
        ("language", text(Language)),
        ("note", work.note.as_deref().map(escaped)),
    ];
    let mut out = format!("@{kind}{{{}", work.key);
    for (name, value) in fields {
        if let Some(value) = value {
            out.push_str(&format!(",\n\t{name} = {{{value}}}"));
        }
        if name == "year"
            && let Some(month) = month
        {
            out.push_str(&format!(",\n\tmonth = {month}"));
        }
    }
    out.push_str("\n}\n");
    out
}

/// `1957-03-12`, as much of it as is known.
fn figures(year: i32, month: Option<u8>, day: Option<u8>) -> String {
    let known = [month, day].into_iter().flatten();
    known.fold(format!("{year:04}"), |date, part| {
        format!("{date}-{part:02}")
    })
}

/// Names as BibTeX separates and divides them; one written whole is between braces, which keep
/// its commas and its *and*.
fn people(names: &[Name]) -> Option<String> {
    let written: Vec<String> = names.iter().map(person).collect();
    (!written.is_empty()).then(|| written.join(" and "))
}

fn person(name: &Name) -> String {
    let Some(given) = &name.given else {
        return match name.is_others() {
            true => "others".to_string(),
            false => format!("{{{}}}", escaped(&name.family)),
        };
    };
    // A family name of two joined by *and* would be read as two people.
    let family = match name.family.contains(" and ") {
        true => format!("{{{}}}", escaped(&name.family)),
        false => escaped(&name.family),
    };
    match names::suffix(given) {
        (given, Some(suffix)) => format!("{family}, {}, {}", escaped(suffix), escaped(given)),
        (given, None) => format!("{family}, {}", escaped(given)),
    }
}

/// A range's dash as BibTeX writes it: `41--58`.
fn ranges(pages: &str) -> String {
    pages.replace('\u{2013}', "--")
}

/// A DOI or an address, which is not LaTeX: as it is, but for a brace, which would close its
/// field.
fn address(value: &str) -> String {
    value.replace('{', "%7B").replace('}', "%7D")
}

/// The characters LaTeX gives a meaning written so that they print. Braces are named rather than
/// escaped: BibTeX counts even an escaped one.
fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' | '%' | '$' | '#' | '_' => {
                out.push('\\');
                out.push(c);
            }
            '\\' => out.push_str("{\\textbackslash}"),
            '{' => out.push_str("{\\textbraceleft}"),
            '}' => out.push_str("{\\textbraceright}"),
            '~' => out.push_str("{\\textasciitilde}"),
            '^' => out.push_str("{\\textasciicircum}"),
            '<' => out.push_str("{\\textless}"),
            '>' => out.push_str("{\\textgreater}"),
            '|' => out.push_str("{\\textbar}"),
            c => out.push(c),
        }
    }
    out
}

/// The small words an English title written with capitals leaves without one.
const SMALL_WORDS: [&str; 24] = [
    "a", "an", "and", "as", "at", "but", "by", "down", "for", "from", "in", "into", "nor", "of",
    "on", "or", "so", "the", "to", "up", "via", "vs", "with", "yet",
];

/// A title with the capitals to keep between braces. Many styles write a title in small letters,
/// all but its first: in one printed that way every other capital is a name's (`au Sahel`); in
/// one printed With a Capital at Each Word only those inside a word are certain (`UNESCO`).
fn protected(title: &str) -> String {
    let words: Vec<&str> = title.split(' ').collect();
    let small = |word: &&str| {
        let letters: String = word.chars().filter(|c| c.is_alphabetic()).collect();
        letters.chars().next().is_some_and(char::is_lowercase)
            && !SMALL_WORDS.contains(&letters.as_str())
    };
    let in_small_letters = words.iter().skip(1).any(small);
    let written: Vec<String> = words
        .iter()
        .enumerate()
        .map(|(at, word)| {
            let first = word.find(char::is_alphabetic).unwrap_or(0);
            let mut letters = word[first..].chars();
            let begins = letters.next().is_some_and(char::is_uppercase);
            let within = letters.any(char::is_uppercase);
            if within || (begins && in_small_letters && at > 0) {
                format!("{{{}}}", escaped(word))
            } else {
                escaped(word)
            }
        })
        .collect();
    written.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_keeps_the_capitals_that_are_names() {
        for (title, written) in [
            (
                "Archives et mémoire au Burkina Faso",
                "Archives et mémoire au {Burkina} {Faso}",
            ),
            (
                "The Hausa and the UNESCO General History",
                "The Hausa and the {UNESCO} General History",
            ),
            ("L’État & l’islam", "{L’État} \\& l’islam"),
            ("Islam", "Islam"),
            (
                "50% de {x} : une_étude",
                "50\\% de {\\textbraceleft}x{\\textbraceright} : une\\_étude",
            ),
        ] {
            assert_eq!(protected(title), written);
        }
    }

    #[test]
    fn a_name_is_divided_or_kept_whole() {
        for (name, written) in [
            (Name::person("Diallo", "A."), "Diallo, A."),
            (
                Name::person("King", "Martin Luther, Jr."),
                "King, Jr., Martin Luther",
            ),
            (Name::whole("Archives & Co"), "{Archives \\& Co}"),
            (Name::whole("others"), "others"),
            (
                Name::person("Smith and Sons", "Ltd"),
                "{Smith and Sons}, Ltd",
            ),
        ] {
            assert_eq!(person(&name), written);
        }
    }
}
