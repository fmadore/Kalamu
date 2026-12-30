//! What a document is called until the researcher names it: a video's title, a file's name
//! without its extension, or, of a file named after a web page's address
//! (`burkina-faso-une-attaque-a-djibo`), the words that name is made of.

use std::path::Path;

use kalamu_core::{Document, SourceFile};

/// The document's name before the researcher gives one.
pub(crate) fn default_title(source: &SourceFile) -> String {
    let name = file_title(source);
    match named(source) {
        Some(_) => name,
        None => readable(&name).unwrap_or(name),
    }
}

/// Whether a document still has the name Kalamu gave it, today's or, for a project of an earlier
/// version, the file's as it is written.
pub(crate) fn still_default(document: &Document) -> bool {
    let (title, source) = (&document.title, &document.source);
    *title == default_title(source) || *title == file_title(source)
}

/// The name someone gave it: a video's title, or a document of pages', which is no file with an
/// extension.
fn named(source: &SourceFile) -> Option<&str> {
    let title = source.title.as_deref().map(str::trim);
    title
        .filter(|title| !title.is_empty())
        .or_else(|| source.names_itself().then_some(source.file_name.as_str()))
}

/// A video's title, or the file's name without its extension: what a document may still be named
/// by once it is called something else.
pub fn file_title(source: &SourceFile) -> String {
    if let Some(name) = named(source) {
        return name.to_string();
    }
    Path::new(&source.file_name)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| source.file_name.clone())
}

/// The words of a name made as a web page's address is: small letters and figures, joined by
/// hyphens, words for the most part. Dates in it keep their hyphens, and the first word takes a
/// capital, unless a number begins the sentence. None of any other name: a shelf mark, or one
/// chosen with care, stays as it is.
fn readable(name: &str) -> Option<String> {
    /// Fewer words are a name someone chose, not a headline.
    const WORDS: usize = 4;
    let parts: Vec<&str> = name.split(['-', '_']).collect();
    let (mut said, mut words, mut others) = (Vec::new(), 0, 0);
    let mut at = 0;
    while at < parts.len() {
        if let Some(date) = parts.get(at..at + 3).filter(|three| is_date(three)) {
            said.push(date.join("-"));
            at += 3;
            continue;
        }
        let part = parts[at];
        match Part::of(part)? {
            Part::Word => {
                said.push(if words + others == 0 {
                    capital(part)
                } else {
                    part.into()
                });
                words += 1;
            }
            Part::Other => {
                said.push(part.into());
                others += 1;
            }
        }
        at += 1;
    }
    // Figures after every other word are a box and its folders, not a sentence.
    (words >= WORDS && others * 4 <= words + others).then(|| said.join(" "))
}

/// What a part of a web address's name is.
enum Part {
    Word,
    /// A number, letters then figures (`m23`, `covid19`), or a number with the few letters read
    /// with it (`1er`, `20h30`).
    Other,
}

impl Part {
    /// None of what such a name does not hold: capitals, spaces, marks, an identifier.
    fn of(part: &str) -> Option<Self> {
        let figure = |c: char| c.is_ascii_digit();
        let begun = part.trim_start_matches(figure);
        let letters = begun.trim_end_matches(figure);
        // macOS writes an accent beside its letter.
        let small = letters.chars().all(|c| {
            (c.is_alphabetic() && !c.is_uppercase()) || matches!(c, '\u{300}'..='\u{36f}')
        });
        // After a number, more letters are an identifier's.
        let read_with_it = begun.len() == part.len() || letters.chars().count() <= 3;
        match (
            small && read_with_it && !part.is_empty(),
            letters.len() == part.len(),
        ) {
            (false, _) => None,
            (true, true) => Some(Self::Word),
            (true, false) => Some(Self::Other),
        }
    }
}

/// Year, month and day.
fn is_date(parts: &[&str]) -> bool {
    let number = |part: &str, figures: usize| {
        (part.len() == figures && part.bytes().all(|b| b.is_ascii_digit()))
            .then(|| part.parse::<u32>().ok())
            .flatten()
    };
    let [year, month, day] = parts else {
        return false;
    };
    number(year, 4).is_some_and(|y| (1000..=2999).contains(&y))
        && number(month, 2).is_some_and(|m| (1..=12).contains(&m))
        && number(day, 2).is_some_and(|d| (1..=31).contains(&d))
}

fn capital(word: &str) -> String {
    let mut letters = word.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_made_of_a_web_address_s_words_is_read_as_words() {
        for (name, title) in [
            (
                "burkina-faso-une-attaque-a-djibo-fait-19-morts",
                "Burkina faso une attaque a djibo fait 19 morts",
            ),
            (
                "2024-05-12-niger-les-imams-appellent-au-calme",
                "2024-05-12 Niger les imams appellent au calme",
            ),
            (
                "rdc_le_m23_avance_vers_goma_2025_01_27",
                "Rdc le m23 avance vers goma 2025-01-27",
            ),
            (
                "burkina-faso-au-moins-onze-soldats-tues_6144482_3212",
                "Burkina faso au moins onze soldats tues 6144482 3212",
            ),
            (
                "état-d-urgence-prolongé-à-gao",
                "État d urgence prolongé à gao",
            ),
            ("e\u{301}tat-d-urgence-a-gao", "E\u{301}tat d urgence a gao"),
            (
                "19-morts-dans-une-attaque-a-djibo",
                "19 morts dans une attaque a djibo",
            ),
            (
                "tabaski-le-1er-jour-ferie-du-mois-a-20h30",
                "Tabaski le 1er jour ferie du mois a 20h30",
            ),
        ] {
            assert_eq!(readable(name).as_deref(), Some(title));
        }
    }

    #[test]
    fn a_shelf_mark_or_a_name_chosen_with_care_stays_as_it_is() {
        for name in [
            "ms-12-f-34r",
            "ANOM_14MI_1623",
            "fonds-moreau-boite-12-dossier-3",
            "lettre-de-fatou-1957-03-12",
            "Lettre-de-Fatou-a-son-frere-Oumar",
            "entretien avec les anciens du village",
            "le-monde--une--du-soir-meme",
            "articles-c0m2zv8x7x2o-bbc-afrique-politique-niger",
            "articles-3f2a91c0-bbc-afrique-politique-niger",
            "lettre-12abcd-de-fatou-a-son-frere",
            "page-0001",
            "2024-05-12",
            "",
        ] {
            assert_eq!(readable(name), None, "{name}");
        }
    }
}
