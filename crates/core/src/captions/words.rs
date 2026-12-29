//! A cue's words, without what a player does with them: italics, colours, the place on the
//! screen, the time of each word. A mark of the kind is taken out and said to be; anything else
//! in angle brackets (`<unclear>`) is a transcriber's own and stays with the words. Who speaks
//! is WebVTT's `<v Name>`, read in either format.

use super::CaptionFormat;
use crate::entities;

/// A cue's words as a transcript keeps them.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Said {
    /// The words, one line of the file to a line, none empty.
    pub text: String,
    /// The one voice the cue has.
    pub speaker: Option<String>,
    /// It has several, named among its words.
    pub several: bool,
    pub formatted: bool,
    pub placed: bool,
}

/// The tags that say how words look or sound, in SRT or in WebVTT.
const LOOKS: [&str; 16] = [
    "b", "i", "u", "s", "c", "em", "strong", "strike", "small", "big", "font", "span", "ruby",
    "rt", "lang", "center",
];

/// What a tag, or an instruction in braces, is.
enum Mark {
    Look,
    Place,
    Break,
    /// A voice from here on, or the end of one.
    Voice(Option<String>),
}

/// A cue's lines read as words.
pub(super) fn read(lines: &[&str], format: CaptionFormat) -> Said {
    let raw = lines.join("\n");
    let words = |text: &str| match format {
        CaptionFormat::Vtt => entities::decoded(text),
        CaptionFormat::Srt => text.to_string(),
    };
    let mut said = Said::default();
    // The cue's words, voice by voice, from none.
    let mut spans: Vec<(Option<String>, String)> = vec![(None, String::new())];
    let say = |spans: &mut Vec<(Option<String>, String)>, text: &str| {
        if let Some((_, last)) = spans.last_mut() {
            last.push_str(text);
        }
    };
    let mut rest = raw.as_str();
    while let Some(at) = rest.find(['<', '{']) {
        say(&mut spans, &words(&rest[..at]));
        rest = &rest[at..];
        match mark(rest) {
            Some((found, after)) => {
                match found {
                    Mark::Look => said.formatted = true,
                    Mark::Place => said.placed = true,
                    Mark::Break => say(&mut spans, "\n"),
                    Mark::Voice(name) => spans.push((name.map(|n| words(&n)), String::new())),
                }
                rest = after;
            }
            None => {
                let (bracket, after) = rest.split_at(1);
                say(&mut spans, bracket);
                rest = after;
            }
        }
    }
    say(&mut spans, &words(rest));

    let mut voices: Vec<&str> = Vec::new();
    for voice in spans
        .iter()
        .filter(|(_, text)| !tidy(text).is_empty())
        .filter_map(|(voice, _)| voice.as_deref())
    {
        if !voices.contains(&voice) {
            voices.push(voice);
        }
    }
    if voices.len() > 1 {
        said.several = true;
        said.text = spans
            .iter()
            .filter(|(_, text)| text.contains(|c: char| c != '-' && !c.is_whitespace()))
            .map(|(voice, text)| match voice {
                Some(voice) => format!("{voice}: {}", tidy(text)),
                None => tidy(text),
            })
            .collect::<Vec<_>>()
            .join("\n");
    } else {
        said.speaker = voices.first().map(ToString::to_string);
        said.text = tidy(
            &spans
                .iter()
                .map(|(_, text)| text.as_str())
                .collect::<String>(),
        );
    }
    said
}

/// The words line by line, each without the spaces around it, those left empty gone.
fn tidy(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// What a text opens with, when that is a mark and not words, and the text after it.
fn mark(text: &str) -> Option<(Mark, &str)> {
    if let Some(inside) = text.strip_prefix('{') {
        // Another subtitle format's instructions, which SRT files carry: `{\an8}`, `{i}`.
        let (inside, after) = inside.split_once('}')?;
        let mark = match inside.strip_prefix('\\') {
            Some(code) if code.starts_with("an") || code.starts_with("pos") => Mark::Place,
            Some(_) => Mark::Look,
            None if ["b", "i", "u", "s"]
                .iter()
                .any(|l| inside.trim_start_matches('/').eq_ignore_ascii_case(l)) =>
            {
                Mark::Look
            }
            None => return None,
        };
        return Some((mark, after));
    }
    let (inside, after) = text.strip_prefix('<')?.split_once('>')?;
    let closes = inside.starts_with('/');
    let tag = inside.trim_matches('/').trim_end();
    let end = tag
        .find(|c: char| c == '.' || c.is_whitespace())
        .unwrap_or(tag.len());
    let name = tag[..end].to_ascii_lowercase();
    let mark = match name.as_str() {
        "v" if closes => Mark::Voice(None),
        // `<v.loud Fatou Diallo>`: the name after the tag and its classes.
        "v" => match tag.split_once(char::is_whitespace) {
            Some((_, name)) => {
                Mark::Voice(Some(name.split_whitespace().collect::<Vec<_>>().join(" ")))
            }
            None => Mark::Look,
        },
        "br" => Mark::Break,
        look if LOOKS.contains(&look) => Mark::Look,
        // `<00:00:01.500>`: when the next word is said.
        _ if inside.starts_with(|c: char| c.is_ascii_digit())
            && inside.contains(':')
            && inside
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, ':' | '.' | ',')) =>
        {
            Mark::Look
        }
        _ => return None,
    };
    Some((mark, after))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vtt(text: &str) -> Said {
        read(&text.split('\n').collect::<Vec<_>>(), CaptionFormat::Vtt)
    }

    fn srt(text: &str) -> Said {
        read(&text.split('\n').collect::<Vec<_>>(), CaptionFormat::Srt)
    }

    #[test]
    fn what_a_player_does_with_the_words_is_taken_out_and_said() {
        let said =
            srt("{\\an8}<i>Bonjour</i> à <font color=\"#ffff00\">tous</font><br/>et à toutes");
        assert_eq!(said.text, "Bonjour à tous\net à toutes");
        assert!(said.formatted && said.placed && said.speaker.is_none());
        let said = vtt("<c.yellow>Il</c> <00:00:01.500><b>dit</b> <lang fr>oui</lang>");
        assert_eq!(said.text, "Il dit oui");
        assert!(said.formatted && !said.placed);
        assert_eq!(srt("{i}Bonjour{/i} {y:i}").text, "Bonjour {y:i}");
    }

    #[test]
    fn a_transcribers_own_marks_stay_with_the_words() {
        for text in [
            "Il a dit <unclear>Gao</unclear>, je crois",
            "a < b et c > d",
            "{rires} Oui",
            "<inaudible 00:12:03>",
            "Q&A",
        ] {
            let said = srt(text);
            assert_eq!(said.text, text);
            assert!(!said.formatted, "{text}");
        }
        // WebVTT writes them by their names.
        assert_eq!(
            vtt("&lt;unclear&gt; Q&amp;A, 12&nbsp;h, &rlm;نعم").text,
            "<unclear> Q&A, 12 h, \u{200f}نعم"
        );
        assert_eq!(srt("Q&amp;A").text, "Q&amp;A");
    }

    #[test]
    fn one_voice_is_the_cues_speaker() {
        let one = |said: Said| (said.speaker, said.text, said.several);
        let fatou = |text: &str| (Some("Fatou Diallo".to_string()), text.to_string(), false);
        assert_eq!(one(vtt("<v Fatou  Diallo>Bonjour")), fatou("Bonjour"));
        assert_eq!(
            one(vtt("<v.loud.first Fatou Diallo>Bonjour</v>")),
            fatou("Bonjour")
        );
        // What was said first, as its translation's second line.
        assert_eq!(
            one(vtt("<v Fatou Diallo>Hello</v>\n<i>Bonjour</i>")),
            fatou("Hello\nBonjour")
        );
        assert_eq!(
            one(vtt("<v Fatou Diallo>Oui.\n<v Fatou Diallo>Non.")),
            fatou("Oui.\nNon.")
        );
        assert_eq!(one(vtt("<v>Bonjour")).0, None);
        assert_eq!(
            one(vtt("<v Dupont &amp; fils>Oui")).0.as_deref(),
            Some("Dupont & fils")
        );
    }

    #[test]
    fn several_voices_are_named_among_the_words() {
        let said = vtt("- <v Fatou>Oui.</v>\n- <v Awa>Non, jamais.\nJamais.</v>");
        assert!(said.several && said.speaker.is_none());
        assert_eq!(said.text, "Fatou: Oui.\nAwa: Non, jamais.\nJamais.");
        // A voice with nothing to say is not one of them.
        let said = vtt("<v Fatou>Oui.</v><v Awa></v>");
        assert_eq!(said.speaker.as_deref(), Some("Fatou"));
        assert!(!said.several);
    }

    #[test]
    fn lines_left_without_words_go() {
        assert_eq!(
            vtt(" \nBonjour<00:00:00.480><c> à</c><c> tous</c>\n ").text,
            "Bonjour à tous"
        );
        assert_eq!(srt("<i></i>").text, "");
    }
}
