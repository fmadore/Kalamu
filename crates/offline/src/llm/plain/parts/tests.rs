use super::*;

/// The parts of a text as they are given.
fn given(text: &str) -> Vec<String> {
    let (_, parts) = Form::of_text(text);
    parts.into_iter().map(|part| part.text).collect()
}

#[test]
fn a_text_is_cut_where_its_paragraphs_and_its_sentences_end() {
    let parts = |text: &str| {
        let parts = cut(text);
        let again = parts.iter().flat_map(|part| [part.before, &part.text]);
        let again: String = again.collect();
        let parts = parts.into_iter().map(|part| part.text);
        (parts.collect::<Vec<_>>(), again)
    };
    let text = "\n \nUn.\r\nDeux.\r\n\r\n\r\nTrois";
    assert_eq!(
        parts(text),
        (
            vec!["Un.".into(), "Deux.".into(), "Trois".into()],
            "Un.\nDeux.\n\nTrois".into()
        )
    );
    // A Word file: a heading goes with the paragraph under it, each on a line.
    let word = "Le voyage\nIl part à Gao « en 1957. »\nOù va-t-il ?\nበ1957 ሄደ።\nمتى؟";
    let cut_so = [
        "Le voyage\nIl part à Gao « en 1957. »",
        "Où va-t-il ?",
        "በ1957 ሄደ።",
        "متى؟",
    ];
    assert_eq!(
        parts(word),
        (cut_so.map(String::from).to_vec(), word.into())
    );
    // The printed lines of a page: a sentence is never cut.
    let page =
        "Le journal annonce la\nvisite du gouverneur. Il\narrivera mardi.\nLa ville est prête.";
    assert_eq!(parts(page).0.len(), 2);
    // A list has no sentence to end with.
    let list = vec!["Diallo, Amadou, commerçant à Kayes"; 200].join("\n");
    let (cut_so, again) = parts(&list);
    assert!(cut_so.len() > 2 && cut_so.iter().all(|part| part.len() < LONG + 40));
    assert_eq!(again, list);
    assert!(cut("\n\n").is_empty());
}

/// The model goes on by itself where a text stops in the middle of a sentence: an ellipsis says
/// that there is no more, and is not kept in the translation.
#[test]
fn what_stops_in_the_middle_of_a_sentence_is_given_with_an_ellipsis() {
    let (_, parts) = Form::of_text("Rahoto\n\nSanarwar ta ce kusan\n\n— 12 —");
    // A heading is followed by what it is of; a page's number is not what the page ends with.
    let given: Vec<_> = parts.iter().map(|part| part.text.as_str()).collect();
    assert_eq!(given, ["Rahoto", "Sanarwar ta ce kusan …", "— 12 —"]);
    for said in [
        "The statement also said about …",
        "The statement also said about…",
        "The statement also said about ...",
        "The statement also said about [...]\n",
        "The statement also said about",
    ] {
        let kept = parts[1].translated(said);
        assert_eq!(kept.as_deref(), Some("The statement also said about"));
    }
    assert_eq!(parts[1].translated(" … "), None);
    assert_eq!(parts[2].translated("").as_deref(), Some("— 12 —"));

    // One that the text itself has stays.
    let (_, parts) = Form::of_text("Ya ce : « Ban sani ba… »");
    assert!(!parts[0].open);
    let said = "He said: \"I don't know...\"";
    assert_eq!(parts[0].translated(said).as_deref(), Some(said));
    // So does a list cut because it is long: each piece stops where nothing ends.
    let list = vec!["Diallo, Amadou, commerçant à Kayes"; 200].join("\n");
    assert!(
        self::given(&list)
            .iter()
            .all(|part| part.ends_with("Kayes …"))
    );
}

/// A table of contents and a form are given with three of the marks that fill their lines, and
/// nothing else of a text is changed.
#[test]
fn a_row_of_dots_or_of_lines_is_given_as_three() {
    for (printed, given) in [
        (
            "Sura ya kwanza .................. 17",
            "Sura ya kwanza ... 17",
        ),
        ("Faharasa . . . . . . . . 101", "Faharasa . . . 101"),
        (
            "Jina: ______________ Tarehe: ____ ",
            "Jina: ___ Tarehe: ___ ",
        ),
        (
            "Kwanan wata: ....../....../19....",
            "Kwanan wata: .../.../19...",
        ),
        ("————————", "———"),
    ] {
        assert_eq!(shortened(printed), given);
    }
    let text = "* * *\nA.B.C.D., 1914–1918… Eh!!!! Sannu -- to... « a - b »  c\n--- ọ̀rọ̀ 我们……";
    assert_eq!(shortened(text), text);
    let given = given("Dibaji ........ iii\n\nHitimisho ........ 96");
    assert_eq!(given, ["Dibaji ... iii", "Hitimisho ... 96 …"]);
}

/// Each sentence with the numbers of its lines, which another person's words end too.
#[test]
fn a_transcript_s_lines_are_joined_into_its_sentences() {
    let lines = "[8] Sun kashe su,\n[9] a 1885.\n[10] Me ya sa\n\n[11] [dariya] Ban sani ba.";
    let (form, parts) = Form::of_lines(lines);
    let given: Vec<_> = parts.iter().map(|part| part.text.as_str()).collect();
    assert_eq!(
        given,
        [
            "Sun kashe su, a 1885.",
            "Me ya sa …",
            "[dariya] Ban sani ba."
        ]
    );
    let expected = [vec![(8, 13), (9, 7)], vec![(10, 8)], vec![(11, 21)]];
    assert_eq!(form, Form::Lines(expected.to_vec()));
    assert_eq!(form.place(0), " for lines 8 to 9");
    assert_eq!(form.place(1), " for line 10");
}

#[test]
fn a_translation_is_shared_out_by_the_length_of_the_lines() {
    let sentence = "The Uganda Martyrs are a group of 23 Anglicans and 22 Roman Catholics.";
    assert_eq!(
        spread(sentence, &[32, 30, 13]),
        [
            "The Uganda Martyrs are a group",
            "of 23 Anglicans and 22 Roman",
            "Catholics."
        ]
    );
    // Cut after a comma that is near, not at one that is far.
    assert_eq!(
        spread("When he came, he said that nobody had seen him.", &[14, 30]),
        ["When he came,", "he said that nobody had seen him."]
    );
    assert_eq!(
        spread("No, he said that nobody had seen him there.", &[20, 20]),
        ["No, he said that nobody", "had seen him there."]
    );
    assert_eq!(spread(sentence, &[4]), [sentence]);
    // Each line has something, and one for which nothing is left says so.
    assert_eq!(spread("Yes, sir.", &[1, 90]), ["Yes,", "sir."]);
    assert_eq!(spread("Yes.", &[3, 5, 2]), ["Yes.", "…", "…"]);
}
