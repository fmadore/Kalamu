use super::lines::{TimesLost, as_corrected, parts, text};
use super::*;

fn of(text: &str) -> Captions {
    read(text.as_bytes()).unwrap()
}

/// Each cue as its times, its speaker and its words.
fn said(captions: &Captions) -> Vec<(u64, u64, Option<&str>, &str)> {
    captions
        .cues
        .iter()
        .map(|c| (c.start_ms, c.end_ms, c.speaker.as_deref(), c.text.as_str()))
        .collect()
}

fn told(captions: &Captions) -> Vec<(CaptionMatter, u32)> {
    captions.notes.iter().map(|n| (n.about, n.count)).collect()
}

fn faults(text: &str) -> Vec<String> {
    let refused = read(text.as_bytes()).unwrap_err();
    assert_eq!(refused.faults.len() as u32, refused.count);
    refused.faults.iter().map(ToString::to_string).collect()
}

/// An interview in French and in Arabic, whose speakers cut in on each other.
const INTERVIEW: &str = "\
1
00:00:01,000 --> 00:00:04,200
Fatou: Où êtes-vous né ?
أين ولدت؟

2
00:00:04,200 --> 00:00:05,000
Oumar: À Gao.
في غاو.

3
00:00:05,000 --> 00:00:05,600
Fatou: Oui.

4
00:00:05,400 --> 00:00:06,000
Oumar: Oui.

5
00:03:10,500 --> 00:03:12,000
Fatou: Et ensuite ?
";

#[test]
fn an_srt_file_keeps_its_times_its_numbers_and_its_line_breaks() {
    let read = of(INTERVIEW);
    assert_eq!(read.format, CaptionFormat::Srt);
    assert_eq!(read.read_as, TextReading::Utf8);
    assert_eq!(
        said(&read),
        [
            (1_000, 4_200, None, "Fatou: Où êtes-vous né ?\nأين ولدت؟"),
            (4_200, 5_000, None, "Oumar: À Gao.\nفي غاو."),
            (5_000, 5_600, None, "Fatou: Oui."),
            (5_400, 6_000, None, "Oumar: Oui."),
            (190_500, 192_000, None, "Fatou: Et ensuite ?"),
        ]
    );
    let ids: Vec<_> = read.cues.iter().map(|c| c.id.as_deref()).collect();
    assert_eq!(ids, [Some("1"), Some("2"), Some("3"), Some("4"), Some("5")]);
    assert_eq!(read.span(), (1_000, 192_000));
    assert_eq!(told(&read), [(CaptionMatter::Overlap, 1)]);
    let at = read.notes[0].first[0];
    assert_eq!((at.number, at.line, at.start_ms), (4, 16, 5_400));
}

#[test]
fn the_names_among_the_words_are_offered_and_taken_when_the_researcher_says_so() {
    let read = of(INTERVIEW);
    let preview = read.preview();
    let name = |name: &str, cues| NameFound {
        name: name.into(),
        cues,
    };
    assert_eq!(preview.names, [name("Fatou", 3), name("Oumar", 2)]);
    assert!(preview.voices.is_empty());
    let named = read.with_speakers(&["Fatou".into(), "Oumar".into()]);
    assert_eq!(
        said(&named)[..2],
        [
            (1_000, 4_200, Some("Fatou"), "Où êtes-vous né ?\nأين ولدت؟"),
            (4_200, 5_000, Some("Oumar"), "À Gao.\nفي غاو."),
        ]
    );
    assert_eq!(named.voices(), preview.names);
    assert!(named.preview().names.is_empty());
}

#[test]
fn a_preview_shows_each_cue_once() {
    let preview = of(INTERVIEW).preview();
    let numbers = |cues: &[Cue]| cues.iter().map(|c| c.number).collect::<Vec<_>>();
    assert_eq!(preview.cues, 5);
    assert_eq!(numbers(&preview.first), [1, 2, 3]);
    assert_eq!(numbers(&preview.last), [4, 5]);
    let short = of("1\n00:00:01,000 --> 00:00:02,000\nOui.\n").preview();
    assert_eq!((short.first.len(), short.last.len()), (1, 0));
}

/// The same interview as WebVTT writes it.
#[test]
fn a_webvtt_file_names_its_cues_its_voices_and_its_language() {
    let read = of(
        "\u{feff}WEBVTT - Entretien\r\nKind: captions\r\nLanguage: fr-FR\r\n\r\n\
STYLE\r\n::cue { color: yellow }\r\n\r\nREGION\r\nid:fred\r\n\r\nNOTE\r\nRelu par Awa.\r\n\r\n\
début\r\n00:01.000 --> 00:04.200 align:start\r\n<v Fatou Diallo>Où êtes-vous né&nbsp;?</v>\r\n\
\u{200f}أين ولدت؟\r\n\r\n\
00:04.200 --> 00:05.000\r\n<v Oumar>À <i>Gao</i>, &lt;unclear&gt;</v>\r\n",
    );
    assert_eq!(read.format, CaptionFormat::Vtt);
    assert_eq!(read.language, Some(LanguageCode::new("fr")));
    assert_eq!(
        said(&read),
        [
            (
                1_000,
                4_200,
                Some("Fatou Diallo"),
                "Où êtes-vous né ?\n\u{200f}أين ولدت؟"
            ),
            (4_200, 5_000, Some("Oumar"), "À Gao, <unclear>"),
        ]
    );
    assert_eq!(read.cues[0].id.as_deref(), Some("début"));
    assert_eq!(read.cues[1].id, None);
    assert_eq!(
        told(&read),
        [
            (CaptionMatter::Position, 1),
            (CaptionMatter::Formatting, 1),
            // Its title and its comment.
            (CaptionMatter::Comments, 2),
            (CaptionMatter::Styles, 2),
        ]
    );
}

#[test]
fn what_programs_write_is_read() {
    // Whisper: no hours, no names, no numbers.
    let read = of("WEBVTT\n\n00:00.000 --> 00:04.000\n Bonjour à tous.\n\n\
00:04.000 --> 00:06.000\n Merci.\n");
    assert_eq!(
        said(&read),
        [
            (0, 4_000, None, "Bonjour à tous."),
            (4_000, 6_000, None, "Merci.")
        ]
    );
    assert!(read.notes.is_empty());
    // Zoom: names before a colon.
    let read = of(
        "WEBVTT\n\n1\n00:00:05.000 --> 00:00:08.000\nFatou Diallo: Bonjour.\n\n\
2\n00:00:08.500 --> 00:00:09.000\nFatou Diallo: Commençons.\n",
    );
    assert_eq!(read.preview().names[0].name, "Fatou Diallo");
    // Teams and Stream: long names of cues, a voice, a comment on each.
    let read = of(
        "WEBVTT\n\nNOTE duration:\"00:14:42\"\n\nNOTE language:en-us\n\nNOTE Confidence: 0.89\n\n\
4a5e3c1b-7f/12-0\n00:00:05.123 --> 00:00:08.456\n<v Fatou Diallo>Hello</v>\n",
    );
    assert_eq!(read.language, Some(LanguageCode::new("en")));
    assert_eq!(read.cues[0].id.as_deref(), Some("4a5e3c1b-7f/12-0"));
    assert_eq!(read.cues[0].speaker.as_deref(), Some("Fatou Diallo"));
    assert_eq!(told(&read), [(CaptionMatter::Comments, 2)]);
    // An SRT file without numbers, its hours on one digit.
    let read = of("0:00:01.5 --> 0:00:02.0\nOui.\n\n0:00:03.0 --> 0:00:04.0\nNon.");
    assert_eq!(
        said(&read),
        [(1_500, 2_000, None, "Oui."), (3_000, 4_000, None, "Non.")]
    );
    assert_eq!(told(&read), [(CaptionMatter::ShortFraction, 2)]);
}

/// Live Translation's own files (`src/lib/transcript.ts`): the speaker in brackets or as a
/// voice, what was first said in italics under its translation, a marker as a comment.
#[test]
fn live_translations_files_are_read() {
    let srt = of(
        "1\n00:00:01,000 --> 00:00:03,000\n[Room] Hello & welcome\n<i>Bonjour et bienvenue</i>\n\n\
2\n00:00:03,000 --> 00:00:03,001\n[Online] Thank you\n<i>Merci</i>\n",
    );
    let names: Vec<_> = srt.preview().names.into_iter().map(|n| n.name).collect();
    assert_eq!(names, ["Room", "Online"]);
    let srt = srt.with_speakers(&names);
    let vtt = of(
        "WEBVTT\n\nNOTE\nQuestion de la salle\n\n1\n00:00:01.000 --> 00:00:03.000\n\
<v Room>Hello &amp; welcome</v>\n<i>Bonjour et bienvenue</i>\n\n\
2\n00:00:03.000 --> 00:00:03.001\n<v Online>Thank you</v>\n<i>Merci</i>\n",
    );
    assert_eq!(said(&srt), said(&vtt));
    assert_eq!(
        said(&vtt)[0],
        (
            1_000,
            3_000,
            Some("Room"),
            "Hello & welcome\nBonjour et bienvenue"
        )
    );
}

/// YouTube's own subtitles, as they are downloaded: each line shown twice, and again alone.
#[test]
fn subtitles_that_roll_are_kept_and_said_to() {
    let read = of("WEBVTT\nKind: captions\nLanguage: fr\n\n\
00:00:00.160 --> 00:00:02.310 align:start position:0%\n \nBonjour<00:00:00.480><c> à</c><c> tous</c>\n\n\
00:00:02.310 --> 00:00:02.320 align:start position:0%\nBonjour à tous\n \n\n\
00:00:02.320 --> 00:00:04.150 align:start position:0%\nBonjour à tous\net<c> merci</c>\n\n\
00:00:04.150 --> 00:00:04.160 align:start position:0%\net merci\n \n");
    let words: Vec<_> = said(&read).iter().map(|c| c.3).collect();
    assert_eq!(
        words,
        [
            "Bonjour à tous",
            "Bonjour à tous",
            "Bonjour à tous\net merci",
            "et merci"
        ]
    );
    assert_eq!(
        told(&read),
        [
            (CaptionMatter::Position, 4),
            (CaptionMatter::Formatting, 2),
            (CaptionMatter::Rolling, 3),
        ]
    );
    // Someone who says the same thing twice is not a machine.
    let read = of(
        "1\n00:00:01,000 --> 00:00:02,000\nOui.\n\n2\n00:00:02,000 --> 00:00:03,000\nOui.\n\n\
3\n00:00:03,000 --> 00:00:04,000\nOui.\n",
    );
    assert!(read.notes.is_empty());
    assert_eq!(read.cues.len(), 3);
}

#[test]
fn nothing_is_moved_joined_or_dropped_without_being_told() {
    let read = of("Titre du film\n\n\
1\n00:00:10,000 --> 00:00:12,000\nPremière ligne.\n\nAprès une ligne vide.\n\n\
2\n00:00:05,000 --> 00:00:06,000\nÉcrit trop tôt.\n3\n00:00:13,000 --> 00:00:13,000\nInstant.\n\n\
4\n00:00:14,000 --> 00:00:15,000\n<i></i>\n\n\
5\n00:00:16,000 --> 00:00:17,000\n1998\n\n6\n");
    assert_eq!(
        said(&read),
        [
            (
                10_000,
                12_000,
                None,
                "Première ligne.\nAprès une ligne vide."
            ),
            (5_000, 6_000, None, "Écrit trop tôt."),
            (13_000, 13_000, None, "Instant."),
            (16_000, 17_000, None, "1998"),
        ]
    );
    // The cue left out keeps its place in the count.
    assert_eq!(read.cues[3].number, 5);
    assert_eq!(
        told(&read),
        [
            (CaptionMatter::EmptyLine, 1),
            (CaptionMatter::NoLength, 1),
            (CaptionMatter::Formatting, 1),
            (CaptionMatter::NoWords, 1),
            (CaptionMatter::OutOfOrder, 1),
            // The title, and the number the file ends on.
            (CaptionMatter::Comments, 2),
        ]
    );
}

#[test]
fn a_cue_that_cannot_be_read_is_named_with_its_line() {
    let file = "1\n00:00:01,000 --> 00:00:02,000\nOui.\n\n\
2\n00:00:0x,000 --> 00:00:04,000\nNon.\n\n\
3\n00:00:06,000 --> 00:00:05,000\nSi.\n\n\
4\nSans minutage.\n\n\
5\n00:00:08,000 --> 00:00:09,000\nFin.\n";
    assert_eq!(
        faults(file),
        [
            "subtitle 2, line 6: its times cannot be read: 00:00:0x,000 --> 00:00:04,000",
            "subtitle 3, line 10: it ends before it begins: 00:00:06,000 --> 00:00:05,000",
            "subtitle 4, line 13: no times under its number: 4",
        ]
    );
    for empty in ["", "Un texte sans minutage.\n", "WEBVTT\n\nNOTE rien\n"] {
        assert_eq!(
            faults(empty),
            ["no line of the file holds a subtitle's times"],
            "{empty:?}"
        );
    }
    let long = format!("1\n00:00:0x,000 --> {}\nOui.\n", "0:".repeat(80));
    let refused = read(long.as_bytes()).unwrap_err();
    assert!(refused.to_string().chars().count() < 150, "{refused}");
}

#[test]
fn a_refused_file_lists_its_first_faults_and_counts_them_all() {
    let file: String = (1..=30)
        .map(|n| format!("{n}\n00:00:0x,000 --> 00:00:04,000\nNon.\n\n"))
        .collect();
    let refused = read(file.as_bytes()).unwrap_err();
    assert_eq!((refused.faults.len(), refused.count), (LISTED, 30));
}

#[test]
fn an_older_programs_accents_are_read() {
    let bytes = b"1\r\n00:00:01,000 --> 00:00:02,000\r\nN\xe9 \xe0 S\xe9gou.\r\n";
    let read = read(bytes).unwrap();
    assert_eq!(read.read_as, TextReading::Windows1252);
    assert_eq!(read.cues[0].text, "Né à Ségou.");
}

fn cue(number: u32, start_ms: u64, end_ms: u64) -> Cue {
    Cue {
        number,
        id: None,
        start_ms,
        end_ms,
        speaker: None,
        text: format!("Ligne {number}"),
        line: number * 4,
    }
}

/// Where each part begins and ends, and how many cues it has.
fn cut(cues: &[Cue]) -> Vec<(u64, u64, usize)> {
    parts(cues)
        .iter()
        .map(|p| match p.piece {
            crate::PieceRef::Segment {
                start_ms, end_ms, ..
            } => (start_ms, end_ms, p.lines.len()),
            _ => panic!("{:?}", p.piece),
        })
        .collect()
}

const MINUTE: u64 = 60_000;

#[test]
fn a_long_transcript_is_cut_at_its_longest_pauses() {
    // A cue every ten seconds for forty minutes, with a longer pause after nine.
    let cues: Vec<Cue> = (0..240)
        .map(|i| {
            let late = if i >= 54 { 3_000 } else { 0 };
            cue(i as u32 + 1, i * 10_000 + late, i * 10_000 + late + 9_000)
        })
        .collect();
    let cut = cut(&cues);
    assert_eq!(cut[0], (0, 543_000, 54));
    assert_eq!(cut.iter().map(|c| c.2).sum::<usize>(), 240);
    assert!(cut.windows(2).all(|w| w[0].1 == w[1].0));
    assert_eq!(cut.last().unwrap().1, 2_402_000);
    assert!(
        cut.iter().all(|(start, end, _)| end - start <= 13 * MINUTE),
        "{cut:?}"
    );
    // Every line keeps the time it had, counted from its part's start.
    let all = parts(&cues);
    let times: Vec<u64> = all
        .iter()
        .zip(&cut)
        .flat_map(|(p, (start, ..))| p.lines.iter().map(move |l| l.start_ms + start))
        .collect();
    assert_eq!(times, cues.iter().map(|c| c.start_ms).collect::<Vec<_>>());
}

#[test]
fn no_part_begins_among_cues_that_overlap_or_are_out_of_order() {
    // Two people talking over each other all along: cut where one of them begins.
    let cues: Vec<Cue> = (0..180)
        .map(|i| cue(i as u32 + 1, i * 10_000, i * 10_000 + 12_000))
        .collect();
    let two = cut(&cues);
    assert!(two.len() > 1);
    assert_eq!(two.iter().map(|c| c.2).sum::<usize>(), 180);
    // The last cue of the file is said first: nothing can be cut before it.
    let mut cues = cues;
    cues.push(cue(181, 1_000, 2_000));
    assert_eq!(cut(&cues).len(), 1);
    // A silence of half an hour.
    let cues = [
        cue(1, 1_000, 2_000),
        cue(2, 30 * MINUTE, 30 * MINUTE + 1_000),
    ];
    assert_eq!(
        cut(&cues),
        [(0, 30 * MINUTE, 1), (30 * MINUTE, 30 * MINUTE + 1_000, 1)]
    );
    // A broadcast's own clock.
    let cues = [cue(1, 600 * MINUTE, 600 * MINUTE + 1_000)];
    assert_eq!(cut(&cues), [(600 * MINUTE, 600 * MINUTE + 1_000, 1)]);
    assert!(parts(&[]).is_empty());
}

#[test]
fn a_correction_keeps_the_times_while_it_keeps_the_paragraphs() {
    let names = ["Fatou".to_string(), "Oumar".to_string()];
    let part = parts(&of(INTERVIEW).with_speakers(&names).cues).remove(0);
    assert_eq!(
        part.text,
        "Fatou: Où êtes-vous né ?\nأين ولدت؟\n\nOumar: À Gao.\nفي غاو.\n\nFatou: Oui.\n\n\
Oumar: Oui.\n\nFatou: Et ensuite ?"
    );
    assert_eq!(
        as_corrected(&part.lines, &part.text),
        Ok(part.lines.clone())
    );

    // A word put right, a line break taken out, a reply given to its speaker, one to someone new.
    let corrected = "Fatou: Où êtes-vous née ? أين ولدت؟\n\nOumar: À Gao.\nفي غاو.\n   \n\
Oumar : Oui.\r\n\r\nAwa: Oui.\n\nEt ensuite : rien.\n";
    let lines = as_corrected(&part.lines, corrected).unwrap();
    let left: Vec<_> = lines
        .iter()
        .map(|l| (l.start_ms, l.speaker.as_deref(), l.text.as_str()))
        .collect();
    assert_eq!(
        left,
        [
            (1_000, Some("Fatou"), "Où êtes-vous née ? أين ولدت؟"),
            (4_200, Some("Oumar"), "À Gao.\nفي غاو."),
            (5_000, Some("Oumar"), "Oui."),
            (5_400, Some("Awa"), "Oui."),
            (190_500, Some("Et ensuite"), "rien."),
        ]
    );
    assert!(lines.iter().zip(&part.lines).all(|(a, b)| a.cue == b.cue));

    // Two paragraphs made one: the times are lost, and said to be.
    let joined = part.text.replacen("\n\n", "\n", 1);
    assert_eq!(
        as_corrected(&part.lines, &joined),
        Err(TimesLost {
            paragraphs: 4,
            subtitles: 5
        })
    );
}

#[test]
fn a_colon_in_a_cues_own_words_names_no_one() {
    let lines = |text: &str, speaker: Option<&str>| {
        let mut cue = cue(1, 0, 1_000);
        cue.text = text.into();
        cue.speaker = speaker.map(str::to_string);
        parts(&[cue]).remove(0).lines
    };
    // Its name taken out of a cue whose words have a colon of their own.
    let left = as_corrected(&lines("Il a dit: non.", Some("Fatou")), "Il a dit: jamais.").unwrap();
    assert_eq!(
        (left[0].speaker.as_deref(), left[0].text.as_str()),
        (None, "Il a dit: jamais.")
    );
    let left = as_corrected(&lines("Une chose: le port.", None), "Une chose: la mer.").unwrap();
    assert_eq!(left[0].speaker, None);
    // A name longer than a label is known all the same.
    let long = "Mme la présidente de la coopérative de Gao";
    let left = as_corrected(&lines("Oui.", Some(long)), &format!("{long}: Non.")).unwrap();
    assert_eq!(
        (left[0].speaker.as_deref(), left[0].text.as_str()),
        (Some(long), "Non.")
    );
    assert_eq!(text(&left), format!("{long}: Non."));
}
