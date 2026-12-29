//! Who made a work, as a reference writes it.

use crate::reference::Name;

/// What a list ends with when it does not name everyone.
const OTHERS: [&str; 9] = [
    "et al",
    "et alii",
    "and others",
    "others",
    "et autres",
    "& al",
    "and al",
    "u.a",
    "وآخرون",
];

/// The words that stand for the author of the reference before, as a dash does.
const SAME: [&str; 12] = [
    "id",
    "idem",
    "eadem",
    "same author",
    "same authors",
    "même auteur",
    "du même",
    "de la même",
    "ders",
    "dies",
    "derselbe",
    "dieselbe",
];

/// The suffixes a name takes after its given names, as they are written.
const SUFFIXES: [&str; 10] = [
    "jr", "sr", "ii", "iii", "iv", "junior", "senior", "fils", "père", "aîné",
];

fn bare(name: &str) -> String {
    name.trim()
        .trim_end_matches(['.', ',', ':', ';'])
        .trim()
        .to_lowercase()
}

/// Whether a name is a dash, or a word such as *Idem*, that stands for the author of the
/// reference before.
pub fn is_dash(name: &str) -> bool {
    let name = bare(name);
    SAME.contains(&name.as_str())
        || (!name.is_empty()
            && name.chars().all(|c| {
                matches!(
                    c,
                    '-' | '_' | '~' | '\u{2010}'
                        ..='\u{2015}' | '\u{2212}' | '\u{2E3A}' | '\u{2E3B}' | ' ' | '\u{A0}'
                )
            }))
}

/// Whether a name is the *et al.* a list ends with.
pub fn is_others(name: &str) -> bool {
    OTHERS.contains(&bare(name).as_str())
}

/// A name as a reference's cell holds it: `Family, Given` is a person's, a name between braces or
/// with no comma is written whole, an organisation's or one that cannot be divided. *et al.* is
/// kept as [`Name`] keeps it, under the word BibTeX has for it.
pub fn read(name: &str) -> Name {
    let name = name.trim();
    if is_others(name) {
        return Name::whole("others");
    }
    if let Some(whole) = name.strip_prefix('{').and_then(|n| n.strip_suffix('}')) {
        return Name::whole(whole);
    }
    match name.split_once(',') {
        Some((family, given)) if !family.trim().is_empty() => Name::person(family, given),
        _ => Name::whole(name),
    }
}

/// A person's given names and the suffix after them, when there is one: `Martin Luther, Jr.`.
pub fn suffix(given: &str) -> (&str, Option<&str>) {
    match given.rsplit_once(',') {
        Some((given, suffix)) if SUFFIXES.contains(&bare(suffix).as_str()) => {
            (given.trim(), Some(suffix.trim()))
        }
        _ => (given.trim(), None),
    }
}

/// The names a reference's dashes stand for, from those of the reference before: one dash is all
/// of them, several are each the one in their place; a name written out stays. `None` when a
/// dash is left with no name to stand for.
pub fn resolved(written: &[String], before: &[String]) -> Option<Vec<String>> {
    let dashes = written.iter().filter(|n| is_dash(n)).count();
    let mut out: Vec<String> = Vec::new();
    for (at, name) in written.iter().enumerate() {
        if !is_dash(name) {
            out.push(name.clone());
        } else if dashes == 1 {
            if before.is_empty() {
                return None;
            }
            out.extend(before.iter().cloned());
        } else {
            out.push(before.get(at)?.clone());
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| n.to_string()).collect()
    }

    #[test]
    fn a_dash_is_told_from_a_name() {
        for dash in [
            "———",
            "---",
            "—",
            "___.",
            "⸻",
            "– –",
            "Id.",
            "Idem",
            "Ders.",
            "— , ",
        ] {
            assert!(is_dash(dash), "{dash}");
        }
        for name in [
            "",
            "Diallo, A.",
            "Al-Hajj, M.",
            "Ide, Y.",
            "Institut-Musée",
            "ibn Fodio",
        ] {
            assert!(!is_dash(name), "{name}");
        }
    }

    #[test]
    fn a_name_is_a_persons_or_written_whole() {
        assert_eq!(read("Diallo, A."), Name::person("Diallo", "A."));
        assert_eq!(read(" ibn Fodio "), Name::whole("ibn Fodio"));
        assert_eq!(read("UNESCO"), Name::whole("UNESCO"));
        assert_eq!(
            read("{Ministry of Culture, Burkina Faso}"),
            Name::whole("Ministry of Culture, Burkina Faso")
        );
        for others in ["et al.", "Et al", "and others", "& al."] {
            assert_eq!(read(others).short(), "et al.", "{others}");
        }
        assert_eq!(suffix("Martin Luther, Jr."), ("Martin Luther", Some("Jr.")));
        assert_eq!(suffix("A., avec S."), ("A., avec S.", None));
        assert_eq!(suffix("Aminata"), ("Aminata", None));
    }

    #[test]
    fn a_dash_takes_the_names_of_the_reference_before() {
        let before = list(&["Diallo, A.", "Koné, S."]);
        assert_eq!(resolved(&list(&["———"]), &before), Some(before.clone()));
        assert_eq!(
            resolved(&list(&["———", "———"]), &before),
            Some(before.clone())
        );
        // A name after the dash is a further author's.
        assert_eq!(
            resolved(&list(&["—", "Traoré, B."]), &before[..1]),
            Some(list(&["Diallo, A.", "Traoré, B."]))
        );
        assert_eq!(resolved(&list(&["———"]), &[]), None);
        assert_eq!(resolved(&list(&["—", "—"]), &before[..1]), None);
        assert_eq!(resolved(&before, &[]), Some(before));
    }
}
