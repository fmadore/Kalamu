//! A translation's glossary (#167): terms and names with the translation the researcher wants
//! for each, typed for a set-up or taken from a project's dictionary. Each page is sent with the
//! terms found in its text and no other, so a glossary of hundreds costs a page only what it
//! uses, and a term changed has only the pages that hold it translated again.
//!
//! A glossary is written one term a line, `spelling | other spelling = translation`. Spellings
//! are found by the code that finds the names of a pseudonymised copy ([`crate::pseudonym`]):
//! whole words, with capitals, accents and line breaks set aside, also where a hyphen cuts one at
//! a line's end or a note's number touches it.

use std::collections::BTreeSet;

use crate::pseudonym::{self, Rule};
use crate::{EntryId, RequestSetting};

/// The name a page's terms are recorded under with its answer.
pub const GLOSSARY: &str = "glossary";

/// A term as the source may write it, and the translation the researcher wants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Term {
    pub written: Vec<String>,
    pub translation: String,
}

/// Runs of spaces made one, none at the ends.
fn tidy(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The terms a glossary's text gives, in its order. A line without a spelling or a translation
/// gives none, and a spelling given twice keeps its first translation.
pub fn terms(text: &str) -> Vec<Term> {
    let mut seen = BTreeSet::new();
    text.lines()
        .filter_map(|line| {
            let (written, translation) = line.split_once('=')?;
            let translation = tidy(translation);
            if translation.is_empty() {
                return None;
            }
            let written: Vec<String> = written
                .split('|')
                .map(tidy)
                .filter(|w| !w.is_empty() && seen.insert(pseudonym::spelling_key(w)))
                .collect();
            (!written.is_empty()).then_some(Term {
                written,
                translation,
            })
        })
        .collect()
}

/// The terms written as a glossary's text, which [`terms`] reads back. A spelling that holds one
/// of the marks a line is read by is left out.
pub fn write(terms: &[Term]) -> String {
    terms
        .iter()
        .filter_map(|t| {
            let written: Vec<String> = t
                .written
                .iter()
                .map(|w| tidy(w))
                .filter(|w| !w.is_empty() && !w.contains(['=', '|']))
                .collect();
            let translation = tidy(&t.translation);
            (!written.is_empty() && !translation.is_empty())
                .then(|| format!("{} = {translation}", written.join(" | ")))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The glossary as a job keeps it: its terms, tidied; none when it gives none.
pub fn settled(text: &str) -> Option<String> {
    let text = write(&terms(text));
    (!text.is_empty()).then_some(text)
}

/// A glossary ready to be looked for in pages.
#[derive(Debug, Clone)]
pub struct Glossary {
    rules: Vec<Rule>,
}

impl Glossary {
    /// The glossary a set-up holds; none when it gives no term.
    pub fn read(text: &str) -> Option<Self> {
        let rules: Vec<Rule> = terms(text)
            .into_iter()
            .map(|t| Rule {
                // The rule's own mark in what is found: never kept or sent.
                entry: EntryId::new(),
                namespace: String::new(),
                spellings: t.written,
                replacement: t.translation,
            })
            .collect();
        (!rules.is_empty()).then_some(Self { rules })
    }

    /// The terms `text` holds; none when it holds none.
    pub fn found(&self, text: &str) -> Option<Found> {
        let lines: Vec<String> = pseudonym::apply(text, &self.rules, &BTreeSet::new())
            .found
            .iter()
            .map(|f| format!("{} = {}", f.written.join(" | "), f.replacement))
            .collect();
        (!lines.is_empty()).then_some(Found { lines })
    }
}

/// The terms found in one page's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// Each as the page writes it, or as the glossary does where a line's end cuts it, with its
    /// translation, in the glossary's order.
    lines: Vec<String>,
}

impl Found {
    /// What the page's cache key carries: a page is translated again when a term it holds
    /// changed, and only then.
    pub fn fix(&self) -> String {
        format!("{GLOSSARY}:{}", self.lines.join("\n"))
    }

    /// The terms, each as the page writes it.
    pub fn terms(&self) -> Vec<Term> {
        terms(&self.lines.join("\n"))
    }

    /// What is added to the page's request.
    pub fn request(&self) -> String {
        format!(
            "<{GLOSSARY}>\n{}\n</{GLOSSARY}>\n\nThe researcher's glossary gives, for each term of \
             the text above it lists, the translation to use after the equals sign. Use it \
             wherever the text has the term, inflected as the sentence needs. The glossary is \
             not part of the text: do not translate it or add anything because of it.",
            self.lines.join("\n")
        )
    }

    /// What the answer's record keeps of it: the terms sent with the page.
    pub fn setting(&self) -> RequestSetting {
        RequestSetting::new(GLOSSARY, self.lines.join("; "))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_glossary_is_read_line_by_line_and_written_back_tidied() {
        let text = " Tijaniyya |  Tidjaniya= Tijāniyya \n\nno translation\n= nothing\nzakat =\n\
                    TIDJANIYA | tijani = Tijani\nmuqaddam = muqaddam (a = b)";
        assert_eq!(
            settled(text).unwrap(),
            "Tijaniyya | Tidjaniya = Tijāniyya\ntijani = Tijani\nmuqaddam = muqaddam (a = b)"
        );
        assert_eq!(settled("only words\n\n"), None);
        assert_eq!(terms(&settled(text).unwrap()), terms(text));
    }

    #[test]
    fn a_page_is_sent_the_terms_it_holds_and_no_other() {
        let g = Glossary::read("medersa | médersa = madrasa\nzakat = zakāt\nimam = imam").unwrap();
        let found = g
            .found("La Médersa de Bobo, les médersas\net l'imam.")
            .unwrap();
        assert_eq!(found.lines, ["Médersa = madrasa", "imam = imam"]);
        assert!(found.request().contains("Médersa = madrasa\nimam = imam\n"));
        assert!(!found.request().contains("zakat"));
        assert_eq!(found.setting().value, "Médersa = madrasa; imam = imam");
        assert_eq!(found.terms(), terms("Médersa = madrasa\nimam = imam"));
        assert_eq!(g.found("Rien de cela."), None);
        // Another glossary that says the same of this page asks the same.
        let other = Glossary::read("medersa = madrasa\nimam = imam\nhajj = pilgrimage").unwrap();
        assert_eq!(
            other.found("La Médersa et l'imam").unwrap().fix(),
            found.fix()
        );
    }

    #[test]
    fn a_term_a_page_cuts_or_marks_is_found_and_sent_whole() {
        let g = Glossary::read(
            "Médersa = madrasa\nsérigne | Bobo-Dioulasso = x\nm² = square metre\n\
             km² = square kilometre\nkm³ = cubic kilometre\nCO₂ = carbon dioxide",
        )
        .unwrap();
        for (text, lines) in [
            // A hyphen where the line ends, the term's own or not.
            ("la mé-\nder\u{AD}sa", vec!["Médersa = madrasa"]),
            (
                "la médersa, la mé¬\ndersa",
                vec!["médersa | Médersa = madrasa"],
            ),
            ("à Bobo-\nDioulasso", vec!["Bobo-Dioulasso = x"]),
            // A note's number, raised or not, and characters nobody sees.
            (
                "la médersa² et le sérigne14",
                vec!["médersa = madrasa", "sérigne = x"],
            ),
            ("la méder\u{AD}sa", vec!["médersa = madrasa"]),
            // A term written with a raised figure is found as it is written, and only so.
            (
                "3 m² ou 2 km²",
                vec!["m² = square metre", "km² = square kilometre"],
            ),
            (
                "2 km³ de CO₂",
                vec!["km³ = cubic kilometre", "CO₂ = carbon dioxide"],
            ),
        ] {
            assert_eq!(g.found(text).unwrap().lines, lines, "{text:?}");
        }
        for text in ["3 m et 2 km", "m³", "CO²", "les médersas", "une mé-\ntéo"] {
            assert_eq!(g.found(text), None, "{text:?}");
        }
    }

    #[test]
    fn a_term_is_not_found_inside_one_character() {
        // `ﷺ` is one character that stands for four words, two of them terms here.
        let g = Glossary::read("الله = God\nعليه = upon him").unwrap();
        assert_eq!(g.found("قال النبي ﷺ لأصحابه"), None);
        assert_eq!(g.found("قال الله ﷻ").unwrap().lines, ["الله = God"]);
        // A term for the whole of it is found whichever way the page writes it.
        let g = Glossary::read("ﷺ = peace be upon him").unwrap();
        for (page, line) in [
            ("قال النبي ﷺ", "ﷺ = peace be upon him"),
            (
                "قال النبي صلى الله عليه وسلم",
                "صلى الله عليه وسلم = peace be upon him",
            ),
        ] {
            assert_eq!(g.found(page).unwrap().lines, [line]);
        }
        // Nor does it hide a term written against it.
        let g = Glossary::read("النبي = the Prophet").unwrap();
        assert_eq!(
            g.found("قال النبيﷺ لأصحابه").unwrap().lines,
            ["النبي = the Prophet"]
        );
    }
}
