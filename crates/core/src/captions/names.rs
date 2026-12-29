//! The speakers a subtitle file names in the words themselves: `Fatou: Bonjour`, as most
//! programs write an SRT file, or `[Fatou] Bonjour`, as Live Translation does. Such a name is
//! offered to the researcher, never taken for a speaker by itself: what stands before a colon
//! may be a word like another.

use std::collections::HashMap;

use super::{Cue, NameFound};
use crate::speakers;

/// How a line writes the name it opens on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Written {
    BeforeColon,
    InBrackets,
}

/// Who a cue's words name, among the names given.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Named {
    No,
    One {
        speaker: String,
        text: String,
    },
    /// Two people, or one after words that are someone else's.
    Several,
}

/// The name a line opens on, how it is written, and the words after it.
fn opening(line: &str) -> Option<(&str, Written, &str)> {
    if let Some(inside) = line.strip_prefix('[') {
        let (name, words) = inside.split_once(']')?;
        let name = name.trim();
        return speakers::looks_like_label(name).then_some((
            name,
            Written::InBrackets,
            words.trim_start(),
        ));
    }
    let (from, to) = speakers::label_span(line)?;
    let (name, after) = (&line[from..to], line[to..].split_once(':')?.1);
    // `à 12:30`, `https://`: no one speaks there.
    let digit = |c: char| c.is_ascii_digit();
    if after.starts_with("//") || (name.ends_with(digit) && after.starts_with(digit)) {
        return None;
    }
    Some((name, Written::BeforeColon, after.trim_start()))
}

/// The names written among the words of cues without a voice, in the order they come, with how
/// many cues each has a line in. Before a colon, a name is one that comes back or that a
/// program gives (`Speaker 1`), as for a transcript's words ([`speakers::words_said`]); in
/// brackets, where a sound is as often written (`[applause]`), only when every cue opens so.
pub(super) fn found(cues: &[Cue]) -> Vec<NameFound> {
    let voiceless = || cues.iter().filter(|c| c.speaker.is_none());
    let bracketed =
        |c: &Cue| matches!(opening(&c.text), Some((_, Written::InBrackets, w)) if !w.is_empty());
    let brackets = voiceless().count() > 1 && voiceless().all(bracketed);
    let mut names = Vec::new();
    for cue in voiceless() {
        let before = names.len();
        for (name, written, _) in cue.text.lines().filter_map(opening) {
            let so = (written == Written::InBrackets) == brackets;
            if so && !names[before..].contains(&name) {
                names.push(name);
            }
        }
    }
    let mut found = counted(names.into_iter());
    found.retain(|n| brackets || n.cues > 1 || speakers::is_given_label(&n.name));
    found
}

/// How often each name comes, in the order they first do.
pub(super) fn counted<'a>(names: impl Iterator<Item = &'a str>) -> Vec<NameFound> {
    let mut at: HashMap<&str, usize> = HashMap::new();
    let mut found: Vec<NameFound> = Vec::new();
    for name in names {
        let i = *at.entry(name).or_insert_with(|| {
            found.push(NameFound {
                name: name.to_string(),
                cues: 0,
            });
            found.len() - 1
        });
        found[i].cues += 1;
    }
    found
}

/// Who of these names a cue's words say speaks in it.
pub(super) fn speaker_of(cue: &Cue, names: &[String]) -> Named {
    if cue.speaker.is_some() {
        return Named::No;
    }
    let mut speaker: Option<&str> = None;
    let mut words: Vec<&str> = Vec::new();
    for (i, line) in cue.text.lines().enumerate() {
        match opening(line).filter(|(name, ..)| names.iter().any(|n| n == name)) {
            Some((name, _, after)) => {
                if speaker.is_some_and(|s| s != name) || (speaker.is_none() && i > 0) {
                    return Named::Several;
                }
                speaker = Some(name);
                words.push(after);
            }
            None => words.push(line),
        }
    }
    words.retain(|w| !w.is_empty());
    match speaker {
        Some(speaker) if !words.is_empty() => Named::One {
            speaker: speaker.to_string(),
            text: words.join("\n"),
        },
        _ => Named::No,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cues(texts: &[&str]) -> Vec<Cue> {
        texts
            .iter()
            .zip(1..)
            .map(|(text, number)| Cue {
                number,
                id: None,
                start_ms: u64::from(number) * 1_000,
                end_ms: u64::from(number) * 1_000 + 900,
                speaker: None,
                text: (*text).to_string(),
                line: number,
            })
            .collect()
    }

    fn names(texts: &[&str]) -> Vec<(String, u32)> {
        found(&cues(texts))
            .into_iter()
            .map(|n| (n.name, n.cues))
            .collect()
    }

    fn of(text: &str, names: &[&str]) -> Named {
        let names: Vec<String> = names.iter().map(ToString::to_string).collect();
        speaker_of(&cues(&[text])[0], &names)
    }

    fn one(speaker: &str, text: &str) -> Named {
        Named::One {
            speaker: speaker.to_string(),
            text: text.to_string(),
        }
    }

    #[test]
    fn a_name_before_a_colon_is_one_that_comes_back() {
        let said = [
            "Fatou: Bonjour.",
            "Imam Traoré: Bonjour à vous.",
            "Fatou: Commençons\nà 12:30, si vous voulez.",
            "Il a dit une chose: jamais.",
            "Imam Traoré: Oui.\nFatou: Bien.",
            "https://example.org",
            "https://example.org/2",
            "Rendez-vous à 12:30",
            "Rendez-vous à 12:45",
        ];
        assert_eq!(
            names(&said),
            [("Fatou".to_string(), 3), ("Imam Traoré".to_string(), 2)]
        );
        // One a program gives is a speaker's from its first line.
        assert_eq!(names(&["Speaker 1: Oui."]), [("Speaker 1".to_string(), 1)]);
        assert!(names(&["Oui.", "Non."]).is_empty());
    }

    #[test]
    fn a_name_in_brackets_is_one_only_where_every_cue_has_one() {
        assert_eq!(
            names(&["[Room] Bonjour", "[Online] Hello", "[Room] Merci"]),
            [("Room".to_string(), 2), ("Online".to_string(), 1)]
        );
        assert!(names(&["[Musique] La la", "[Musique] La", "Bonjour"]).is_empty());
        assert!(names(&["[Applaudissements]", "[Applaudissements]"]).is_empty());
        // A sound before a name that comes back.
        assert_eq!(
            names(&["Awa: Oui.", "[rires] Non.", "Awa: Si."]),
            [("Awa".to_string(), 2)]
        );
    }

    #[test]
    fn a_name_taken_leaves_the_words() {
        assert_eq!(of("Fatou: Bonjour.", &["Fatou"]), one("Fatou", "Bonjour."));
        assert_eq!(of("[Room] Bonjour", &["Room"]), one("Room", "Bonjour"));
        // Each language of a cue with the name before it.
        assert_eq!(
            of("Fatou: Bonjour.\nFatou: Hello.", &["Fatou"]),
            one("Fatou", "Bonjour.\nHello.")
        );
        assert_eq!(
            of("Fatou:\nBonjour.\nNote: oui", &["Fatou"]),
            one("Fatou", "Bonjour.\nNote: oui")
        );
    }

    #[test]
    fn a_name_is_never_given_anothers_words() {
        let both = ["Fatou", "Awa"];
        assert_eq!(of("Fatou: Oui.\nAwa: Non.", &both), Named::Several);
        assert_eq!(of("et puis voilà.\nAwa: Non.", &both), Named::Several);
        assert_eq!(of("Fatou: Oui.", &["Awa"]), Named::No);
        assert_eq!(of("Oui.", &both), Named::No);
        assert_eq!(of("Fatou:", &both), Named::No);
    }
}
