use super::*;

fn line(start_ms: u64, end_ms: u64, speaker: Option<&str>, text: &str) -> Segment {
    Segment {
        start_ms,
        end_ms,
        speaker: speaker.map(str::to_string),
        text: text.to_string(),
        cue: None,
    }
}

/// An interview as Whisper gives it, its lines cut where they are long enough to be subtitles.
fn interview() -> Vec<Segment> {
    vec![
        line(1_000, 3_400, Some("Speaker 1"), "Bonjour, vous êtes né où"),
        line(3_400, 4_600, Some("Speaker 1"), "exactement ?"),
        line(
            5_000,
            9_000,
            Some("Speaker 2"),
            "Je suis né à Gao, en mil neuf cent",
        ),
        line(
            9_000,
            12_000,
            Some("Speaker 2"),
            "cinquante-sept. Mon père était tailleur.",
        ),
        line(18_000, 19_000, Some("Speaker 1"), "Et votre mère ?"),
        line(
            40_000,
            44_000,
            Some("Speaker 2"),
            "Elle vendait du mil au marché.",
        ),
    ]
}

const HEARD: &str = "Bonjour, vous êtes né où exactement ?\nJe suis né à Gao, en mil neuf cent \
                     cinquante-sept.\nMon père était tailleur.\nEt votre mère ?\nElle vendait du \
                     mil au marché.";

type Shown = (u64, u64, Option<String>, String);

fn shown(lines: Option<Vec<Segment>>) -> Vec<Shown> {
    lines
        .unwrap_or_else(|| panic!("the times are lost"))
        .into_iter()
        .map(|l| (l.start_ms, l.end_ms, l.speaker, l.text))
        .collect()
}

/// What each line says after `corrected`, with who says it.
fn said(lines: &[Segment], corrected: &str) -> Vec<String> {
    shown(on(lines, corrected))
        .into_iter()
        .map(|(start, _, speaker, text)| match speaker {
            Some(speaker) => format!("{} {speaker}: {text}", start / 1000),
            None => format!("{} {text}", start / 1000),
        })
        .collect()
}

#[test]
fn a_text_left_as_it_was_has_its_lines_as_they_were() {
    let as_given = shown(Some(interview()));
    assert_eq!(shown(on(&interview(), HEARD)), as_given);
}

#[test]
fn a_corrected_word_stays_in_its_line_with_its_time_and_its_speaker() {
    let corrected = HEARD
        .replace("né où", "née où")
        .replace("mil neuf cent cinquante-sept", "1957")
        .replace("tailleur", "un tailleur, à Tombouctou")
        .replace(
            "Elle vendait du mil au marché",
            "Elle vendait le mil, au marché de Gao",
        );
    let mut left = shown(on(&interview(), &corrected));
    // The year stood on two lines: it is on the one it begins.
    let texts: Vec<String> = left.iter_mut().map(|l| std::mem::take(&mut l.3)).collect();
    assert_eq!(
        texts,
        [
            "Bonjour, vous êtes née où",
            "exactement ?",
            "Je suis né à Gao, en 1957.",
            "Mon père était un tailleur, à Tombouctou.",
            "Et votre mère ?",
            "Elle vendait le mil, au marché de Gao.",
        ]
    );
    for (line, given) in left.iter().zip(interview()) {
        assert_eq!((line.0, line.2.clone()), (given.start_ms, given.speaker));
    }
}

#[test]
fn words_added_go_with_those_beside_them() {
    let left = |corrected: String| said(&interview(), &corrected);
    let inside = left(HEARD.replace("était tailleur", "était, je crois bien, tailleur"));
    assert_eq!(
        inside[3],
        "9 Speaker 2: cinquante-sept. Mon père était, je crois bien, tailleur."
    );
    let ending = left(HEARD.replace("où exactement", "où, dites-moi, exactement"));
    assert_eq!(
        ending[0],
        "1 Speaker 1: Bonjour, vous êtes né où, dites-moi,"
    );
    let opening = left(HEARD.replace("\nEt votre", "\nAh bon, d'accord, et votre"));
    assert_eq!(
        opening[3],
        "9 Speaker 2: cinquante-sept. Mon père était tailleur."
    );
    assert_eq!(
        opening[4],
        "18 Speaker 1: Ah bon, d'accord, et votre mère ?"
    );
}

#[test]
fn a_sentence_added_between_two_lines_is_said_in_the_silence_there() {
    // What was said and the model did not hear, on the same line of the text as the question.
    let missed = "Elle est morte quand j'étais petit, c'est ma tante qui m'a élevé.";
    let corrected = HEARD.replace("Et votre mère ?", &format!("Et votre mère ? {missed}"));
    let left = shown(on(&interview(), &corrected));
    let speaker = |name: &str| Some(name.to_string());
    let spoken = 65 * MS_PER_CHAR;
    assert_eq!(
        left[4..],
        [
            (
                18_000,
                19_000,
                speaker("Speaker 1"),
                "Et votre mère ?".into()
            ),
            (19_000, 19_000 + spoken, speaker("Speaker 1"), missed.into()),
            (
                40_000,
                44_000,
                speaker("Speaker 2"),
                "Elle vendait du mil au marché.".into()
            ),
        ]
    );
    // The same words open the next sentence: it is still the one that was added.
    let again = "Elle vendait aussi des tissus. ";
    let corrected = HEARD.replace("Elle vendait du", &format!("{again}Elle vendait du"));
    let left = said(&interview(), &corrected);
    assert_eq!(left[5], "19 Speaker 2: Elle vendait aussi des tissus.");
    assert_eq!(left[6], "40 Speaker 2: Elle vendait du mil au marché.");
    // Before the first line, as near to it as its words allow; after the last, right after it.
    let mut lines = interview();
    lines[0].start_ms = 2_000;
    let left = shown(on(&lines, &format!("Ça tourne.\n{HEARD} Et puis voilà.")));
    assert_eq!(left[0], (1_500, 2_000, None, "Ça tourne.".into()));
    assert_eq!(left[7].0, 44_000);
}

#[test]
fn no_one_says_a_sentence_added_on_a_line_of_its_own_until_someone_is_named() {
    let left = |added: &str| {
        let corrected = HEARD.replace("\nMon père", &format!("\n{added}\nMon père"));
        said(&interview(), &corrected)[3..6].to_vec()
    };
    // Inside a line of the model's, which is cut around it, its time shared.
    assert_eq!(
        left("D'accord."),
        [
            "9 Speaker 2: cinquante-sept.",
            "9 D'accord.",
            "10 Speaker 2: Mon père était tailleur.",
        ]
    );
    for named in ["Speaker 1", "Fatou"] {
        assert_eq!(
            left(&format!("{named} : D'accord."))[1],
            format!("9 {named}: D'accord.")
        );
    }
    // With no silence between two lines, in the time of the one before.
    let corrected = HEARD.replace(" en mil neuf cent", "\nD'accord.\nen mil neuf cent");
    let left = shown(on(&interview(), &corrected));
    assert_eq!(left[3].2, None);
    assert!(left[2].0 == 5_000 && left[2].1 == left[3].0 && left[4].1 == 9_000);
}

#[test]
fn a_paragraph_begun_inside_a_line_is_a_line_of_its_own() {
    let left = said(&interview(), &HEARD.replace("sept.\nMon", "sept.\n \nMon"));
    assert_eq!(left.len(), 7);
    assert_eq!(
        left[3..5],
        [
            "9 Speaker 2: cinquante-sept.",
            "10 Speaker 2: Mon père était tailleur.",
        ]
    );
    // Between two lines of the model's it changes nothing.
    assert_eq!(
        said(&interview(), &HEARD.replace("\nEt votre", "\n\nEt votre")),
        said(&interview(), HEARD)
    );
}

#[test]
fn a_line_with_no_word_left_goes_and_the_others_keep_their_times() {
    let left = said(&interview(), &HEARD.replace("\nEt votre mère ?", ""));
    assert_eq!(left.len(), 5);
    assert_eq!(left[4], "40 Speaker 2: Elle vendait du mil au marché.");
    assert_eq!(on(&interview(), " \n "), Some(Vec::new()));
}

#[test]
fn a_line_with_more_words_than_its_time_holds_takes_the_silence_around_it() {
    let longer = "Et votre mère, dites-moi, elle faisait quoi comme travail ?";
    let left = shown(on(&interview(), &HEARD.replace("Et votre mère ?", longer)));
    assert_eq!((left[4].0, left[4].1), (18_000, 18_000 + 59 * MS_PER_CHAR));
    assert_eq!((left[5].0, left[5].1), (40_000, 44_000));
    // No silence after it: the one before.
    let mut lines = interview();
    lines[5].start_ms = 19_000;
    let left = shown(on(&lines, &HEARD.replace("Et votre mère ?", longer)));
    assert_eq!((left[4].0, left[4].1), (19_000 - 59 * MS_PER_CHAR, 19_000));
}

#[test]
fn a_speaker_named_in_the_text_cuts_a_line_and_holds_until_someone_else_speaks() {
    // One voice where there were two: the researcher says who, in the names of the review.
    let corrected = HEARD.replace(
        "Mon père était tailleur.",
        "Speaker 1: Et votre père ?\nSpeaker 2: Mon père était tailleur.",
    );
    assert_eq!(
        said(&interview(), &corrected)[2..],
        [
            "5 Speaker 2: Je suis né à Gao, en mil neuf cent",
            "9 Speaker 2: cinquante-sept.",
            "9 Speaker 1: Et votre père ?",
            "10 Speaker 2: Mon père était tailleur.",
            "18 Speaker 1: Et votre mère ?",
            "40 Speaker 2: Elle vendait du mil au marché.",
        ]
    );
    // One turn given to another speaker, and the next still the model's.
    let corrected = HEARD.replace("Et votre mère", "Speaker 3 : Et votre mère");
    let left = said(&interview(), &corrected);
    assert_eq!(left[4], "18 Speaker 3: Et votre mère ?");
    assert_eq!(left[5], "40 Speaker 2: Elle vendait du mil au marché.");
}

#[test]
fn names_written_over_a_transcript_without_speakers_are_its_speakers() {
    let lines: Vec<Segment> = interview()
        .into_iter()
        .map(|l| Segment { speaker: None, ..l })
        .collect();
    let named = "Fatou : Bonjour, vous êtes né où exactement ?\nOumar : Je suis né à Gao, en mil \
                 neuf cent cinquante-sept.\nMon père était tailleur.\nFatou : Et votre mère ?\n\
                 Oumar : Elle vendait du mil au marché.";
    assert_eq!(
        said(&lines, named),
        [
            "1 Fatou: Bonjour, vous êtes né où",
            "3 Fatou: exactement ?",
            "5 Oumar: Je suis né à Gao, en mil neuf cent",
            "9 Oumar: cinquante-sept. Mon père était tailleur.",
            "18 Fatou: Et votre mère ?",
            "40 Oumar: Elle vendait du mil au marché.",
        ]
    );
    // Named here and there only, a name is a word of its line, and holds for no other.
    let some = HEARD
        .replace("Et votre", "Fatou : Et votre")
        .replace("Bonjour", "Allô ?\nFatou : Bonjour");
    let left = shown(on(&lines, &some));
    assert!(
        left.iter().all(|(_, _, speaker, _)| speaker.is_none()),
        "{left:?}"
    );
    assert_eq!(left[4].3, "Fatou : Et votre mère ?");
}

#[test]
fn a_colon_in_what_is_said_names_no_one() {
    let lines = [
        line(0, 2_000, Some("Speaker 1"), "Il a dit : oui."),
        line(2_000, 4_000, Some("Speaker 1"), "Il a dit : non."),
        line(4_000, 6_000, Some("Speaker 1"), "Mon père : tailleur."),
    ];
    let left = said(
        &lines,
        "Il a dit : oui.\nIl a dit : non !\nMon père : un tailleur.",
    );
    assert_eq!(
        left,
        [
            "0 Speaker 1: Il a dit : oui.",
            "2 Speaker 1: Il a dit : non !",
            "4 Speaker 1: Mon père : un tailleur.",
        ]
    );
}

#[test]
fn marks_go_with_the_words_they_belong_to() {
    let lines = [
        line(0, 2_000, None, "il m'a dit viens ici"),
        line(2_000, 4_000, None, "je suis venu et alors"),
    ];
    let left = |corrected: &str| said(&lines, corrected);
    assert_eq!(
        left("Il m'a dit : « Viens ici ! »\n— Je suis venu… Et alors ?"),
        [
            "0 Il m'a dit : « Viens ici ! »",
            "2 — Je suis venu… Et alors ?"
        ]
    );
    assert_eq!(
        left("Il m'a dit (viens ici) — « je suis venu » [rires] et alors"),
        [
            "0 Il m'a dit (viens ici) —",
            "2 « je suis venu » [rires] et alors"
        ]
    );
}

#[test]
fn other_scripts_are_matched_by_their_letters() {
    let arabic = [
        line(0, 2_000, None, "ولدت في مدينة غاو"),
        line(2_000, 4_000, None, "وكان ابي خياطا"),
    ];
    assert_eq!(
        said(&arabic, "وُلِدتُ في مدينة غاو، وكان أبي خيّاطًا ماهرًا."),
        ["0 وُلِدتُ في مدينة غاو،", "2 وكان أبي خيّاطًا ماهرًا."]
    );
    let japanese = [
        line(0, 2_000, None, "私はガオで生まれました"),
        line(2_000, 4_000, None, "父は仕立て屋でした"),
    ];
    assert_eq!(
        said(
            &japanese,
            "私はガオ市で生まれました。父は腕のいい仕立て屋でした。"
        ),
        [
            "0 私はガオ市で生まれました。",
            "2 父は腕のいい仕立て屋でした。"
        ]
    );
}

#[test]
fn a_text_written_anew_has_no_times_unless_it_is_short() {
    let anew = "She was born in Timbuktu and she has never seen the river again since that day, \
                so she says, but nobody in the family remembers.";
    assert_eq!(on(&interview(), anew), None);
    // Any two texts in Thai have a third of their letters in the same order.
    let thai = "พ่อของฉันเป็นช่างตัดเสื้อ และแม่ขายผ้าอยู่ที่ตลาด";
    let thai = [line(0, 40_000, None, thai)];
    assert_eq!(on(&thai, "วันนี้ฝนตกหนักมาก เราจึงไม่ได้ออกไปที่ไร่"), None);
    let short = [line(0, 1_800, None, "Thank you.")];
    assert_eq!(
        said(&short, "Merci beaucoup, docteur."),
        ["0 Merci beaucoup, docteur."]
    );
    assert_eq!(on(&[line(0, 1_800, None, "…")], "Merci."), None);
}

/// Whatever is changed, every word of the researcher's text is there once, in its order.
#[test]
fn no_word_is_lost_whatever_the_correction() {
    let mut seed = 7u32;
    let mut next = |below: usize| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 16) as usize % below
    };
    let lines = interview();
    for _ in 0..400 {
        let mut text: Vec<String> = HEARD.split(' ').map(str::to_string).collect();
        for _ in 0..next(8) {
            let at = next(text.len());
            match next(5) {
                0 => {
                    text.remove(at);
                }
                1 => text.insert(at, ["« ah »", "oui,", "— non", "(rires)"][next(4)].into()),
                2 => text[at] = ["Gao.", "marché", "…", "être", "le"][next(5)].into(),
                3 => text[at].push('\n'),
                _ => {
                    let to = next(text.len());
                    text.swap(at, to);
                }
            }
        }
        let corrected = text.join(" ");
        let Some(left) = on(&lines, &corrected) else {
            continue;
        };
        let words = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let together: Vec<&str> = left.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(together.join(" "), words(&corrected));
        assert!(
            left.windows(2).all(|w| w[0].start_ms <= w[1].start_ms),
            "{left:?}"
        );
        assert!(left.iter().all(|l| l.start_ms <= l.end_ms), "{left:?}");
    }
}
