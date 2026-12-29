//! RIS, a tag and a value a line, each line ended as the format asks (CR LF). What a tag says
//! depends on the kind of work: a book's editors are its `A3` and its series its `T2`, a
//! chapter's its `A2` and `T3`. A name written whole that holds a comma would be read as a
//! person's, and nothing in the format says otherwise: it is written as it is, and counted.

use kalamu_core::ReferencePart::{
    Container, Edition, Isbn, Issn, Issue, Language, Pages, Place, Publisher, Series, Title, Url,
    Volume,
};
use kalamu_core::bibliography::{ReferenceLosses, WorkKind};
use kalamu_core::reference::Name;

use super::when::When;
use super::work::Work;

pub(super) fn write(works: &[Work], lost: &mut ReferenceLosses) -> Vec<u8> {
    let mut out = String::new();
    for work in works {
        for (tag, value) in entry(work, lost) {
            out.push_str(&format!("{tag}  - {value}\r\n"));
        }
        out.push_str("ER  - \r\n\r\n");
    }
    out.into_bytes()
}

fn entry(work: &Work, lost: &mut ReferenceLosses) -> Vec<(&'static str, String)> {
    let kind = match work.kind {
        WorkKind::JournalArticle => "JOUR",
        WorkKind::NewspaperArticle => "NEWS",
        WorkKind::MagazineArticle => "MGZN",
        WorkKind::Book => "BOOK",
        WorkKind::Chapter => "CHAP",
        WorkKind::Thesis => "THES",
        WorkKind::Report => "RPRT",
        WorkKind::ConferencePaper => "CPAPER",
        WorkKind::WebPage => "ELEC",
        WorkKind::Manuscript => "MANSCPT",
        WorkKind::Other => "GEN",
    };
    let mut out = vec![("TY", kind.to_string()), ("ID", work.key.to_string())];
    let mut comma = false;
    let editors = match work.kind {
        WorkKind::Book => "A3",
        _ => "A2",
    };
    for (tag, names) in [
        ("AU", &work.authors),
        (editors, &work.editors),
        ("A4", &work.translators),
    ] {
        for name in names {
            comma |= name.given.is_none() && name.family.contains(',');
            out.push((tag, written(name)));
        }
    }
    lost.names_with_comma += u32::from(comma);
    lost.year_letters += u32::from(work.letter.is_some());
    let mut add = |tag, value: Option<String>| out.extend(value.map(|v| (tag, v)));
    add("TI", work.text(Title));
    // What contains the work, then its series; a work that stands alone has its series first.
    let (container, series) = (work.text(Container), work.text(Series));
    let alone = matches!(
        work.kind,
        WorkKind::Book | WorkKind::Report | WorkKind::Manuscript
    );
    let (second, third) = match alone && series.is_some() {
        true => (series, container),
        false => (container, series),
    };
    add("T2", second);
    add("T3", third);
    match &work.date {
        Some(When::On { year, month, day }) => {
            add("PY", Some(year.to_string()));
            if month.is_some() {
                add("DA", Some(figures(*year, *month, *day)));
            }
        }
        Some(When::Years(from, to)) => add("PY", Some(format!("{from}\u{2013}{to}"))),
        Some(When::Words(words)) => add("PY", Some(words.clone())),
        None => {}
    }
    add("VL", work.text(Volume));
    add("IS", work.text(Issue));
    let pages = work.text(Pages).unwrap_or_default();
    let ends: Vec<&str> = pages
        .split(['-', '\u{2013}', '\u{2014}'])
        .map(str::trim)
        .collect();
    match ends.as_slice() {
        [""] => {}
        [start, end] if !start.is_empty() && !end.is_empty() => {
            add("SP", Some(start.to_string()));
            add("EP", Some(end.to_string()));
        }
        _ => add("SP", Some(pages.clone())),
    }
    add("ET", work.text(Edition));
    add("PB", work.text(Publisher));
    add("CY", work.text(Place));
    add("SN", work.text(Isbn));
    add("SN", work.text(Issn));
    add("DO", work.doi.clone());
    add("UR", work.text(Url));
    let accessed = work.accessed.as_ref().map(|when| match when {
        When::On { year, month, day } => figures(*year, *month, *day),
        When::Years(from, to) => format!("{from}\u{2013}{to}"),
        When::Words(words) => words.clone(),
    });
    add("Y2", accessed);
    add("LA", work.text(Language));
    add("N1", work.note.clone());
    out
}

/// `1957/03/12/`, a part not known left empty.
fn figures(year: i32, month: Option<u8>, day: Option<u8>) -> String {
    let part = |n: Option<u8>| n.map(|n| format!("{n:02}")).unwrap_or_default();
    format!("{year:04}/{}/{}/", part(month), part(day))
}

fn written(name: &Name) -> String {
    match &name.given {
        _ if name.is_others() => "et al.".to_string(),
        // A suffix is already where RIS has it: `Family, Given, Jr.`.
        Some(given) => format!("{}, {given}", name.family),
        None => name.family.clone(),
    }
}
