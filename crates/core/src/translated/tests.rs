#![allow(clippy::unwrap_used)]
use super::*;

/// What is told of a page, in words, with the passages it points at.
fn told(original: &str, translation: &str, terms: &str) -> Vec<String> {
    let terms = crate::glossary::terms(terms);
    told_beside(original, translation, &terms, None)
}

fn told_beside(
    original: &str,
    translation: &str,
    terms: &[Term],
    usual: Option<Usual>,
) -> Vec<String> {
    let at = |text: &str, span: TextSpan| -> String {
        let units: Vec<u16> = text.encode_utf16().collect();
        String::from_utf16(&units[span.start as usize..span.end as usize]).unwrap()
    };
    doubts(original, translation, terms, usual)
        .into_iter()
        .map(|d| {
            let about = match &d.about {
                TranslationDoubtAbout::Paragraphs { count } => format!("{count} missed"),
                TranslationDoubtAbout::Number { written, instead } => {
                    format!("{written} not there, {}", instead.join(" "))
                }
                TranslationDoubtAbout::Term { translation, .. } => {
                    format!("{translation} not used")
                }
                TranslationDoubtAbout::Length { percent } => format!("{percent}% long"),
            };
            // The number or the term, which stands in the passage given.
            if let Some(named) = d.named {
                assert!(at(original, d.original).contains(&at(original, named)));
            }
            let from = at(original, d.named.unwrap_or(d.original));
            let to = at(translation, d.translation);
            format!("{about}: {from:.24} | {to:.24}")
        })
        .collect()
}

/// What is usual when so many other pages are about as long as their translations.
fn usual(others: usize) -> Option<Usual> {
    let other = PageMeasure::of(
        &"Une ligne de texte. ".repeat(50),
        &"A line of text. ".repeat(60),
    );
    Usual::of(Some(Alphabet::Latin), std::iter::repeat_n(&other, others))
}

const ORIGINAL: &str = "La médersa de Bobo-Dioulasso fut ouverte en 1957 par des commerçants de la ville, qui \
payaient les maîtres.\n\nElle comptait 1 250 élèves à la rentrée, et trois classes pour les filles que le \
commandant fit fermer.\n\nEl Hadj Moussa Traoré y enseigna jusqu'à son départ pour Le Caire, d'où il \
envoya des livres et un peu d'argent.";
const WHOLE: &str = "The madrasa of Bobo-Dioulasso was opened in 1957 by merchants of the town, who paid \
the teachers.\n\nIt had 1,250 pupils at the start of the year, and three classes for the girls which the \
commandant had closed.\n\nEl Hadj Moussa Traoré taught there until he left for Cairo, from where he sent \
books and a little money.";

#[test]
fn a_whole_translation_has_nothing_to_look_at() {
    assert_eq!(told(ORIGINAL, WHOLE, "médersa = madrasa"), [""; 0]);
    // Two paragraphs joined, or one cut in two, lose nothing.
    let joined = WHOLE.replacen("\n\n", " ", 1);
    assert_eq!(told(ORIGINAL, &joined, ""), [""; 0]);
    let cut = WHOLE.replacen(", and three", ".\n\nAnd three", 1);
    assert_eq!(told(ORIGINAL, &cut, ""), [""; 0]);
}

#[test]
fn a_paragraph_left_out_is_told_with_the_place_it_would_have() {
    let paragraphs: Vec<&str> = WHOLE.split("\n\n").collect();
    let without = |n: usize| {
        let kept = paragraphs.iter().enumerate().filter(|(i, _)| *i != n);
        kept.map(|(_, p)| *p).collect::<Vec<_>>().join("\n\n")
    };
    assert_eq!(
        told(ORIGINAL, &without(1), ""),
        ["1 missed: Elle comptait 1 250 élèv | "]
    );
    assert_eq!(
        told(ORIGINAL, &without(2), ""),
        ["1 missed: El Hadj Moussa Traoré y  | "]
    );
    let place = doubts(ORIGINAL, &without(1), &[], None)[0].translation;
    assert_eq!(place.start as usize, paragraphs[0].encode_utf16().count());
    // The end cut off: what is missing is told once, beside pages that say how long it should be.
    assert_eq!(
        told_beside(ORIGINAL, paragraphs[0], &[], usual(5)),
        ["2 missed: Elle comptait 1 250 élèv | "]
    );
}

#[test]
fn a_number_changed_is_told_with_what_stands_there() {
    let changed = WHOLE.replace("1957", "1975").replace("1,250", "1.250");
    assert_eq!(
        told(ORIGINAL, &changed, ""),
        ["1957 not there, 1975: 1957 | The madrasa of Bobo-Diou"]
    );
    // In Arabic figures, and the other way round.
    let arabic = "فتحت المدرسة سنة ١٩٥٧ وكان بها ١٢٥٠ تلميذا";
    assert_eq!(
        told(arabic, "It opened in 1957 with 1,250 pupils", ""),
        [""; 0]
    );
    assert_eq!(
        told(arabic, "It opened in 1975 with 1,250 pupils", ""),
        ["١٩٥٧ not there, 1975: ١٩٥٧ | It opened in 1975 with 1"]
    );
}

#[test]
fn a_term_of_the_glossary_is_told_when_nothing_like_it_is_there() {
    let glossary = "médersa = madrasa\ncommandant = district commander\nEl Hadj Moussa Traoré = El Hadj Moussa Traoré";
    assert_eq!(
        told(ORIGINAL, WHOLE, glossary),
        ["district commander not used: commandant | It had 1,250 pupils at t"]
    );
    // A name the researcher keeps as it is, and a term inflected.
    let plural = WHOLE.replace("The madrasa", "One of the madrasas");
    assert_eq!(told(ORIGINAL, &plural, "médersa = madrasa"), [""; 0]);
}

#[test]
fn a_transcript_in_two_languages_keeps_what_was_said_in_the_other() {
    let original = "[00:00:05] Awa: Wuro ngo wonaa ɗo, ɗum woni ko mawɓe amen mbii min e yontannde nde, 40 ko woni.\n\
        [00:01:15] Issa: He said that the school was opened in 1957, and that the elders paid for it.\n\
        [00:02:20] Awa: Ɗum ko goonga, min njiyii ɗum e gite amen, min fof min ngoodii toon nde o ari.";
    let translation = "The village is not here, that is what our elders told us at the time, 40 it was.\n\
        He said that the school was opened in 1957, and that the elders paid for it.\n\
        That is true, we saw it with our own eyes, all of us were there when he came.";
    assert_eq!(told(original, translation, ""), [""; 0]);
    let lost: Vec<&str> = translation.lines().take(2).collect();
    assert_eq!(
        told(original, &lost.join("\n"), ""),
        ["1 missed: Ɗum ko goonga, min njiyi | "]
    );
}

#[test]
fn a_page_is_told_by_its_length_only_beside_enough_others() {
    let page = "Un paragraphe sans rien de plus que ces mots, qui se suivent et ne disent rien. "
        .repeat(8);
    let half = "A paragraph with nothing but these words. ".repeat(8);
    assert_eq!(told_beside(&page, &half, &[], usual(4)), [""; 0]);
    let short = told_beside(&page, &half, &[], usual(5));
    assert_eq!(short.len(), 1);
    assert!(short[0].starts_with("55% long"), "{short:?}");
    assert_eq!(told_beside(&page, &page, &[], usual(5)), [""; 0]);
    // Pages in another alphabet say nothing of it.
    let chinese = PageMeasure::of(
        &"学校于开办".repeat(100),
        &"A school opened there. ".repeat(60),
    );
    assert_eq!(Usual::of(Some(Alphabet::Latin), &[chinese; 9]), None);
    assert!(Usual::of(Some(Alphabet::Chinese), &[chinese; 9]).is_some());
    // One left empty is told without any other.
    assert_eq!(
        told(ORIGINAL, " \n", ""),
        ["0% long: La médersa de Bobo-Dioul |  \n"]
    );
    assert_eq!(told(" \n", "The end.", ""), [""; 0]);
}

#[test]
fn where_numbers_are_written_in_words_only_one_changed_is_told() {
    let french = "En 1957, 45 hommes partirent pour la foire, et 31 en revinrent.";
    let dyula = "San waa kelen ni keme kononton ni bi duuru ni wolonfila la, mogo bi naani ni duuru \
taara logo la, bi saba ni kelen seginna.";
    let changed = "San 1975 la, mogo bi naani ni duuru taara logo la, bi saba ni kelen seginna.";
    let page = |text: &str| [text; 8].join("\n\n");
    let usual = |translation: &str| {
        let other = PageMeasure::of(&page(french), &page(translation));
        Usual::of(Some(Alphabet::Latin), &[other; 5])
    };
    let of = |translation, usual| told_beside(french, translation, &[], usual);
    // Alone, or where the other pages keep their figures, each number is looked for.
    assert_eq!(of(dyula, None).len(), 3);
    assert_eq!(of(dyula, usual(french)).len(), 3);
    assert_eq!(of(dyula, usual(dyula)), [""; 0]);
    let changed = of(changed, usual(dyula));
    assert_eq!(changed.len(), 3, "{changed:?}");
    assert!(
        changed[0].starts_with("1957 not there, 1975"),
        "{changed:?}"
    );
}

#[test]
fn a_transcript_is_as_long_as_what_was_said() {
    let said = "Il est né en 1957. ".repeat(30);
    let stamped = format!("[00:00:05] Awa: {said}\n[00:01:15] Issa: {said}");
    let alone = PageMeasure::of(&said.repeat(2), &said);
    let timed = PageMeasure::of(&stamped, &said);
    let share =
        |page: &PageMeasure| Usual::of(Some(Alphabet::Latin), &[*page; 5]).map(|u| u.length);
    let (alone, timed) = (share(&alone).unwrap_or(0.0), share(&timed).unwrap_or(9.0));
    assert!((alone - timed).abs() < 0.01, "{alone} {timed}");
}

#[test]
fn what_was_found_right_is_asked_again_only_once_its_passage_changed() {
    let changed = WHOLE.replace("1957", "1975");
    let key = |original: &str, translation: &str| {
        let found = doubts(original, translation, &[], None);
        assert_eq!(found.len(), 1);
        found[0].key.clone()
    };
    let first = key(ORIGINAL, &changed);
    // Another paragraph corrected, or a line broken elsewhere.
    assert_eq!(
        first,
        key(ORIGINAL, &changed.replace("a little money", "some money"))
    );
    assert_eq!(
        first,
        key(ORIGINAL, &changed.replace("by merchants", "by\nmerchants"))
    );
    assert_ne!(
        first,
        key(
            ORIGINAL,
            &changed.replace("by merchants", "by some merchants")
        )
    );
    assert_ne!(
        first,
        key(
            &ORIGINAL.replace("des commerçants", "les commerçants"),
            &changed
        )
    );
}
