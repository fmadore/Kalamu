use super::*;
use crate::{ProjectId, Timestamp};

fn entry(namespace: &str, label: &str, forms: &[&str]) -> Entry {
    Entry {
        id: EntryId::new(),
        project_id: ProjectId::new(),
        namespace: namespace.into(),
        label: label.into(),
        forms: forms.iter().map(|f| f.to_string()).collect(),
        reviewed: true,
        translations: Default::default(),
        created_at: Timestamp(0),
        updated_at: Timestamp(0),
    }
}

fn applied(text: &str, entries: &[(Entry, &str)], kept: &[u32]) -> Applied {
    let list: Vec<Entry> = entries.iter().map(|(e, _)| e.clone()).collect();
    let replacements: Vec<(EntryId, String)> =
        entries.iter().map(|(e, r)| (e.id, r.to_string())).collect();
    apply(
        text,
        &rules(&list, &replacements),
        &kept.iter().copied().collect(),
    )
}

#[test]
fn every_spelling_of_an_entry_is_replaced_whole_words_only() {
    let person = entry(
        "people",
        "Moussa Ouédraogo",
        &["Moussa Ouedraogo", "M. Ouédraogo"],
    );
    let place = entry("places", "Koupéla", &["Koupela"]);
    let text = "MOUSSA OUÉDRAOGO left Koupéla in 1998.\nM. Ouédraogo said: “Koupelanese \
                people are not from koupela.” Moussa\n  Ouedraogo agreed.";
    let out = applied(text, &[(person, "Person 1"), (place, "Place 1")], &[]);
    assert_eq!(
        out.text(),
        "Person 1 left Place 1 in 1998.\nPerson 1 said: “Koupelanese people are not from \
         Place 1.” Person 1 agreed."
    );
    assert_eq!(out.names(), 5);
    assert_eq!(out.found.len(), 2);
    assert_eq!(
        out.found[0].written,
        ["MOUSSA OUÉDRAOGO", "M. Ouédraogo", "Moussa Ouedraogo"]
    );
    assert_eq!(out.found[1].replaced, 2);
}

#[test]
fn a_name_is_found_where_words_are_written_without_spaces() {
    // Chinese, Japanese, Thai: the letters beside a name are other words'.
    for (text, name, copy) in [
        (
            "昨天王小明去了北京，王小明很高兴。",
            "王小明",
            "昨天P1去了北京，P1很高兴。",
        ),
        ("田中さんは田中太郎です。", "田中", "P1さんはP1太郎です。"),
        ("เมื่อวานสมชายไปตลาด", "สมชาย", "เมื่อวานP1ไปตลาด"),
        // A name in another script with no space around it.
        ("我见到Moussa了。", "Moussa", "我见到P1了。"),
    ] {
        let out = applied(text, &[(entry("people", name, &[]), "P1")], &[]);
        assert_eq!(out.text(), copy);
    }
    // Korean and every script with spaces keep whole words.
    let out = applied(
        "Moussabah 김철수가",
        &[(entry("people", "Moussa", &["김철"]), "P1")],
        &[],
    );
    assert_eq!(out.text(), "Moussabah 김철수가");
}

#[test]
fn the_longest_spelling_wins_and_a_replacement_is_not_read_again() {
    let full = entry("people", "Awa Diallo", &[]);
    let first = entry("people", "Awa", &[]);
    let out = applied(
        "Awa Diallo met Awa. Diallo",
        &[(first, "Awa Diallo"), (full, "Person 2")],
        &[],
    );
    assert_eq!(out.text(), "Person 2 met Awa Diallo. Diallo");
}

#[test]
fn a_name_can_be_left_as_written_one_by_one() {
    let rose = entry("people", "Rose", &[]);
    let out = applied(
        "Rose picked a rose for Rose’s mother.",
        &[(rose, "Person 3")],
        &[1],
    );
    assert_eq!(out.text(), "Person 3 picked a rose for Person 3’s mother.");
    assert_eq!(out.found[0].replaced, 2);
    assert_eq!(out.found[0].kept, 1);
    assert!(
        matches!(&out.pieces[0], Piece::Name { occurrence: 0, kept: false, written, .. } if written == "Rose")
    );
}

#[test]
fn apostrophes_accents_written_apart_and_one_letter_spellings() {
    let place = entry("places", "Côte d’Ivoire", &["C", "Cote d'Ivoire"]);
    // The accent written apart from its letter (decomposed), the apostrophe straight.
    let text = "In Co\u{0302}te d'Ivoire, C is a letter.";
    let out = applied(text, &[(place, "Country 1")], &[]);
    assert_eq!(out.text(), "In Country 1, C is a letter.");
}

#[test]
fn a_spelling_two_entries_hold_goes_to_the_one_made_first() {
    let town = entry("places", "Bobo", &[]);
    let person = entry("people", "Bobo", &[]);
    let out = applied(
        "Bobo",
        &[(town.clone(), "Town 1"), (person, "Person 4")],
        &[],
    );
    assert_eq!(out.text(), "Town 1");
    assert_eq!(out.found[0].entry, town.id);
}

#[test]
fn an_entry_with_no_replacement_and_a_text_with_no_name_are_left_alone() {
    let a = entry("people", "Ali", &[]);
    let rules = rules(std::slice::from_ref(&a), &[]);
    assert!(rules.is_empty());
    let text = "Nothing here — not even Ali.";
    let out = apply(text, &rules, &BTreeSet::new());
    assert_eq!(out.text(), text);
    assert_eq!(out.names(), 0);
    assert_eq!(apply("", &rules, &BTreeSet::new()).text(), "");
}

#[test]
fn a_name_is_placed_by_its_byte_and_a_choice_holds_only_there() {
    let rose = entry("people", "Rose", &[]);
    let out = applied("Éa Rose, Rose.", &[(rose.clone(), "Person 3")], &[]);
    let ats: Vec<u32> = out
        .pieces
        .iter()
        .filter_map(|p| match p {
            Piece::Name { at, .. } => Some(*at),
            Piece::Text { .. } | Piece::Part { .. } => None,
        })
        .collect();
    // "É" is two bytes: the first Rose starts at byte 4.
    assert_eq!(ats, [4, 10]);
    let left = LeftAsWritten {
        sha256: "a".into(),
        at: 10,
        entry: rose.id,
        written: "Rose".into(),
    };
    assert!(left.is("a", &out.pieces[3]));
    assert!(!left.is("b", &out.pieces[3]), "another text");
    assert!(!left.is("a", &out.pieces[1]), "another place");
}

#[test]
fn the_fingerprint_follows_every_rule_and_every_choice() {
    let a = entry("people", "Awa Diallo", &["Awa"]);
    let made = |forms: &[&str], replacement: &str, kept: &[u32]| {
        let mut e = a.clone();
        e.forms = forms.iter().map(|f| f.to_string()).collect();
        fingerprint(
            &rules(&[e], &[(a.id, replacement.into())]),
            &kept.iter().copied().collect(),
        )
    };
    let shown = made(&["Awa"], "Person 1", &[]);
    assert_eq!(made(&["Awa"], "Person 1", &[]), shown);
    assert_ne!(made(&["Awa"], "Person 2", &[]), shown);
    assert_ne!(made(&["Awa", "A. Diallo"], "Person 1", &[]), shown);
    assert_ne!(made(&["Awa"], "Person 1", &[0]), shown);
    assert_ne!(fingerprint(&[], &BTreeSet::new()), shown);
}

#[test]
fn spellings_compare_folded() {
    assert!(same_spelling("  Moussa   OUÉDRAOGO ", "moussa ouedraogo"));
    assert!(!same_spelling("Person 1", "Moussa"));
}

/// Moussa Ouédraogo as *Person 1*, Bobo-Dioulasso as *Place 1*.
fn two_names() -> Vec<(Entry, &'static str)> {
    vec![
        (entry("people", "Moussa Ouédraogo", &[]), "Person 1"),
        (entry("places", "Bobo-Dioulasso", &[]), "Place 1"),
    ]
}

#[test]
fn a_name_a_page_cuts_or_touches_is_replaced() {
    for (text, copy) in [
        // A hyphen where the line ends, only cutting the name or part of it.
        ("Moussa Oué-\ndraogo est venu.", "Person 1 est venu."),
        ("Mous-\r\n  sa Ouédraogo est venu.", "Person 1 est venu."),
        ("à Bobo-\nDioulasso.", "à Place 1."),
        ("à Bobo-Diou-\nlasso.", "à Place 1."),
        (
            "Moussa Oué\u{AD}\ndraogo, Moussa Oué¬\ndraogo",
            "Person 1, Person 1",
        ),
        // Its hyphen written as a typesetter does.
        ("Bobo\u{2011}Dioulasso, Bobo–Dioulasso", "Place 1, Place 1"),
        // A note's number beside it, raised or not: never read as another person's.
        ("Moussa Ouédraogo12 a dit", "Person 1 12 a dit"),
        ("Moussa Ouédraogo² a dit", "Person 1² a dit"),
        ("14Moussa Ouédraogo a dit", "14Person 1 a dit"),
        // Characters nobody sees, and ligatures.
        ("Mous\u{AD}sa Ouédra\u{200B}ogo.", "Person 1."),
        (
            "\u{FEFF}Moussa\u{A0}Ouédraogo\u{200E}.",
            "\u{FEFF}Person 1.",
        ),
    ] {
        let out = applied(text, &two_names(), &[]);
        assert_eq!(out.text(), copy, "{text:?}");
    }
    let filali = entry("people", "Filali", &[]);
    let out = applied(
        "ﬁlali, Ｆｉｌａｌｉ, Filali™ et №Filali",
        &[(filali, "Person 2")],
        &[],
    );
    assert_eq!(out.text(), "Person 2, Person 2, Person 2™ et №Person 2");
    // Written stretched, and as a PDF writes its letters.
    let muhammad = entry("people", "محمد", &[]);
    let out = applied("محـــمد و ﻣﺤﻤﺪ", &[(muhammad, "شخص 1")], &[]);
    assert_eq!(out.text(), "شخص 1 و شخص 1");
    // A longer number, another word: not this name.
    let coded = entry("people", "Informateur 1", &[]);
    let out = applied("Informateur 12, Informateur 1", &[(coded, "Person 3")], &[]);
    assert_eq!(out.text(), "Informateur 12, Person 3");
}

#[test]
fn the_spellings_found_are_listed_whole_and_each_once() {
    let text = "Moussa Oué-\ndraogo, Mous\u{AD}sa Ouédraogo et Moussa\nOuedraogo, à Bobo-\n\
                Dioulasso et à Bobo–Dioulasso.";
    let out = applied(text, &two_names(), &[]);
    assert_eq!(out.names(), 5);
    assert_eq!(
        out.found[0].written,
        ["Moussa Ouédraogo", "Moussa Ouedraogo"]
    );
    assert_eq!(out.found[1].written, ["Bobo-Dioulasso", "Bobo–Dioulasso"]);
}

#[test]
fn a_name_written_with_a_raised_figure_is_found_as_it_is_written() {
    let coded = entry("people", "A²", &["Témoin³"]);
    let text = "A², A³ et A2 ; Témoin³, Témoin et Témoin²";
    let out = applied(text, &[(coded, "Person 5")], &[]);
    assert_eq!(
        out.text(),
        "Person 5, A³ et A2 ; Person 5, Témoin et Témoin²"
    );
}

#[test]
fn a_name_neither_starts_nor_ends_inside_one_character() {
    // `ﷺ` is four words (صلى الله عليه وسلم) and `½` two figures, each one character of the text.
    let names = [
        (entry("people", "الله", &[]), "Person 1"),
        (entry("people", "عليه", &[]), "Person 2"),
        (entry("places", "Lot 1", &[]), "Place 1"),
        (entry("people", "2 Dupont", &[]), "Person 3"),
    ];
    for text in ["قال النبي ﷺ لأصحابه", "Lot ½ Dupont"] {
        let out = applied(text, &names, &[]);
        assert_eq!((out.text().as_str(), out.names()), (text, 0));
        // One of them alone took the whole character.
        for name in &names {
            assert_eq!(applied(text, std::slice::from_ref(name), &[]).text(), text);
        }
    }
    // The four words are the character, whichever way the text and the dictionary write them.
    for (spelling, text) in [
        ("صلى الله عليه وسلم", "النبي ﷺ قال"),
        ("ﷺ", "النبي صلى الله عليه وسلم قال"),
        ("ﷺ", "النبي ﷺ قال"),
    ] {
        let whole = [(entry("terms", spelling, &[]), "(1)")];
        assert_eq!(applied(text, &whole, &[]).text(), "النبي (1) قال");
    }
}

#[test]
fn a_name_is_found_against_a_character_that_is_several_words() {
    let names = [
        (entry("people", "محمد", &[]), "Person 1"),
        (entry("people", "الله", &[]), "Person 2"),
    ];
    for (text, copy) in [
        ("قال محمدﷺ لأصحابه", "قال Person 1ﷺ لأصحابه"),
        ("ﷺمحمد قال", "ﷺPerson 1 قال"),
        ("قال اللهﷻ", "قال Person 2ﷻ"),
        // A mark of direction between the two, or after the second.
        ("محمد\u{200F}ﷺ\u{200F}محمد", "Person 1ﷺ\u{200F}Person 1"),
        // A longer word is still another word.
        ("محمدينﷺ", "محمدينﷺ"),
        ("\u{FC60}ﷺ", "\u{FC60}ﷺ"),
    ] {
        assert_eq!(applied(text, &names, &[]).text(), copy, "{text:?}");
    }
    // With the character in the name, the space between the two is one or none.
    for spelling in ["محمد ﷺ", "محمدﷺ", "محمد صلى الله عليه وسلم"] {
        let name = [(entry("people", spelling, &[]), "Person 1")];
        for written in ["محمد ﷺ", "محمدﷺ", "محمد صلى الله عليه وسلم"]
        {
            let out = applied(&format!("قال {written} لأصحابه"), &name, &[]);
            assert_eq!(
                out.text(),
                "قال Person 1 لأصحابه",
                "{spelling:?}, {written:?}"
            );
            assert_eq!(out.found[0].written, [written]);
        }
    }
}

#[test]
fn a_name_is_found_whatever_shape_a_pdf_gives_its_marks() {
    let names = [
        (entry("people", "عبد الله", &[]), "Person 1"),
        (entry("people", "محمد", &[]), "Person 2"),
    ];
    // The marks on their own (`ﱠ`), joined to the letters beside them (`ﹽ`), and as typed.
    for written in ["ﻋﺒﺪ اﻟﻠ\u{FC60}ﻪ", "ﻋﺒﺪ اﻟﻠ\u{FCF2}ﻪ", "عبد اللَّه"]
    {
        let out = applied(written, &names, &[]);
        assert_eq!(out.text(), "Person 1", "{written:?}");
        assert_eq!(out.found[0].written, [written]);
    }
    for written in [
        "ﻣﺤﻤ\u{FE7C}ﺪ",
        "ﻣﺤﻤ\u{FE7D}ﺪ",
        "ﻣ\u{FE78}ﺤ\u{FE76}ﻤ\u{FE7C}\u{FE76}ﺪ",
    ] {
        assert_eq!(
            applied(written, &names, &[]).text(),
            "Person 2",
            "{written:?}"
        );
    }
}

/// What remains of the names in a text's copy: each word, how often, and the names it is part
/// of; and the copy, the words marked between brackets.
fn left(text: &str, entries: &[(Entry, &str)]) -> (Vec<(String, u32, Vec<String>)>, String) {
    let list: Vec<Entry> = entries.iter().map(|(e, _)| e.clone()).collect();
    let replacements: Vec<(EntryId, String)> =
        entries.iter().map(|(e, r)| (e.id, r.to_string())).collect();
    let rules = rules(&list, &replacements);
    let mut copy = apply(text, &rules, &BTreeSet::new());
    let before = copy.text();
    let listed = remains(&mut copy, &rules)
        .into_iter()
        .map(|r| {
            let of = r.of.into_iter().map(|o| o.replacement).collect();
            (r.written, r.times, of)
        })
        .collect();
    assert_eq!(copy.text(), before, "marking changes nothing of the copy");
    let marked = copy.pieces.iter().map(|p| match p {
        Piece::Part { written } => format!("[{written}]"),
        Piece::Text { text } => text.clone(),
        Piece::Name { replacement, .. } => replacement.clone(),
    });
    (listed, marked.collect())
}

fn row(written: &str, times: u32, of: &[&str]) -> (String, u32, Vec<String>) {
    let of = of.iter().map(|o| o.to_string()).collect();
    (written.into(), times, of)
}

#[test]
fn a_surname_on_its_own_is_listed_and_marked_never_replaced() {
    let salif = entry("people", "Salif Ouédraogo", &[]);
    let mut names = two_names();
    names.push((salif, "Person 2"));
    let (listed, marked) = left(
        "Moussa Ouédraogo parle. M. Ouédraogo rit ; OUÉDRAO-\nGO se tait. Moussa part, et les \
         Ouédraogos avec, à Bobo.",
        &names,
    );
    assert_eq!(
        listed,
        [
            row("Ouédraogo", 2, &["Person 1", "Person 2"]),
            row("Moussa", 1, &["Person 1"]),
            row("Ouédraogos", 1, &["Person 1", "Person 2"]),
            row("Bobo", 1, &["Place 1"]),
        ]
    );
    assert_eq!(
        marked,
        "Person 1 parle. M. [Ouédraogo] rit ; [OUÉDRAO-\nGO] se tait. [Moussa] part, et les \
         [Ouédraogos] avec, à [Bobo]."
    );
}

#[test]
fn words_that_follow_each_other_in_a_name_are_listed_as_one() {
    let names = [
        (entry("people", "Amadou Hampâté Bâ", &[]), "Person 1"),
        (entry("people", "Jean-Baptiste N'Diaye", &[]), "Person 2"),
    ];
    let (listed, _) = left(
        "Hampaté Ba écrit à Jean-Baptiste. Bâ répond à N’Diaye, Baptiste à Diaye.",
        &names,
    );
    assert_eq!(
        listed,
        [
            row("Hampaté Ba", 1, &["Person 1"]),
            row("Jean-Baptiste", 1, &["Person 2"]),
            row("Bâ", 1, &["Person 1"]),
            row("N’Diaye", 1, &["Person 2"]),
            row("Baptiste", 1, &["Person 2"]),
            row("Diaye", 1, &["Person 2"]),
        ]
    );
}

#[test]
fn ordinary_words_are_not_taken_for_a_name() {
    let names = [
        (entry("people", "Rose de Souza", &[]), "Person 1"),
        (entry("organisations", "La Poste", &[]), "Organisation 1"),
        (entry("people", "Oumar Sy", &[]), "Person 2"),
    ];
    // *de* and *rose* written small, *La* as the article it is elsewhere; *Sy* only as a name.
    let (listed, _) = left(
        "La rose de la maison. De là, Sy la porte à Souza. La porte de Rose. S’y tenir.",
        &names,
    );
    assert_eq!(
        listed,
        [
            row("Sy", 1, &["Person 2"]),
            row("Souza", 1, &["Person 1"]),
            row("Rose", 1, &["Person 1"]),
        ]
    );
    // A transcript written without a capital: its words of four letters and more count.
    let (listed, _) = left("oui rose est venue avec oumar et sy", &names);
    assert_eq!(
        listed,
        [
            row("rose", 1, &["Person 1"]),
            row("oumar", 1, &["Person 2"])
        ]
    );
}

#[test]
fn what_remains_is_found_in_scripts_without_capitals_or_spaces() {
    let names = [
        (entry("people", "عمر بن علي", &[]), "شخص 1"),
        (entry("people", "สมชาย ใจดี", &[]), "P2"),
    ];
    let (listed, _) = left("قال عمر بن سعيد إن علي جاء. เมื่อวานสมชายไปตลาด", &names);
    assert_eq!(
        listed,
        [
            row("عمر", 1, &["شخص 1"]),
            row("علي", 1, &["شخص 1"]),
            row("สมชาย", 1, &["P2"]),
        ]
    );
}

#[test]
fn a_name_left_as_written_is_the_researchers_choice_and_not_listed() {
    let names = two_names();
    let list: Vec<Entry> = names.iter().map(|(e, _)| e.clone()).collect();
    let rules = rules(&list, &[(list[0].id, "Person 1".into())]);
    let mut copy = apply("Moussa Ouédraogo, ici.", &rules, &BTreeSet::from([0]));
    assert_eq!(remains(&mut copy, &rules), []);
}

#[test]
fn a_copys_title_holds_no_part_of_a_replaced_name() {
    let names = two_names();
    let list: Vec<Entry> = names.iter().map(|(e, _)| e.clone()).collect();
    let replacements: Vec<(EntryId, String)> =
        names.iter().map(|(e, r)| (e.id, r.to_string())).collect();
    let rules = rules(&list, &replacements);
    for (title, copied) in [
        ("Letter to Moussa Ouédraogo", "Letter to Person 1"),
        ("Rapport_1987-03", "Rapport_1987-03"),
        // A file's name, its words parted by marks.
        ("moussa_ouedraogo_2024", "Person 1 2024"),
        (
            "Entretien-Moussa.Ouedraogo-Bobo-Dioulasso",
            "Person 1, Place 1",
        ),
        // Part of a name, or its words in another order: nothing else of the title is kept.
        ("Ouedraogo_Moussa_entretien_mars", "Person 1"),
        ("OuedraogoM 12 rue des Écoles", "Person 1"),
        ("mouedraogo_1987", "Person 1"),
        ("Entretien M.Ouédraogo2", "Person 1"),
        ("Moussa Ouédraogo et la famille Ouédraogo", "Person 1"),
    ] {
        assert_eq!(copied_title(title, &rules), copied, "{title}");
    }
}

#[test]
fn part_of_a_name_is_listed_without_the_words_of_the_character_it_touches() {
    let names = [(entry("people", "محمد الأمين", &[]), "Person 1")];
    let (listed, marked) = left("كتب محمدﷺ ثم قال محمد", &names);
    assert_eq!(listed, [row("محمد", 2, &["Person 1"])]);
    assert_eq!(marked, "كتب [محمد]ﷺ ثم قال [محمد]");
}

#[test]
fn nothing_remains_of_a_name_inside_one_character() {
    // Two words of `ﷺ` are also words of these names, and neither person is named by it.
    let names = [
        (entry("people", "عبد الله", &[]), "Person 1"),
        (entry("people", "وسلم علي", &[]), "Person 2"),
    ];
    let (listed, marked) = left("كتب عبد الله عن النبي ﷺ ثم قال الله", &names);
    assert_eq!(listed, [row("الله", 1, &["Person 1"])]);
    assert_eq!(marked, "كتب Person 1 عن النبي ﷺ ثم قال [الله]");

    let list: Vec<Entry> = names.iter().map(|(e, _)| e.clone()).collect();
    let rules = rules(&list, &[(list[0].id, "Person 1".into())]);
    for (title, copied) in [
        ("أحاديث النبي ﷺ", "أحاديث النبي ﷺ"),
        ("رسالة عبد الله عن النبي ﷺ", "رسالة Person 1 عن النبي ﷺ"),
    ] {
        assert_eq!(copied_title(title, &rules), copied, "{title}");
    }
}
