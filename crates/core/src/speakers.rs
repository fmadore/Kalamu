//! Speaker labels in transcriptions: finding them, and the names a researcher gives them.
//!
//! A rename is a layer over the model's output, like a correction: the review and every export
//! apply it, and the stored output keeps the model's own labels.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::timed::parse_stamp;
use crate::{Segment, SetupId, SourceId};

/// How a speaker's label begins as the models and the engines on this computer give it.
const GIVEN_LABEL: &str = "Speaker ";

/// What role a speaker plays in an interview or discussion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SpeakerRole {
    Interviewer,
    Interlocutor,
    Interpreter,
    Other,
}

impl SpeakerRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Interviewer => "interviewer",
            Self::Interlocutor => "interlocutor",
            Self::Interpreter => "interpreter",
            Self::Other => "other",
        }
    }
}

/// The names and roles given to one set-up's speakers in one recording: model label → name / role.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpeakerNames {
    pub setup_id: SetupId,
    pub source_id: SourceId,
    pub names: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub roles: BTreeMap<String, SpeakerRole>,
}

/// Whether a label is one a model or a program gives, naming no one: `Speaker 2`.
pub(crate) fn is_given_label(label: &str) -> bool {
    label
        .get(..GIVEN_LABEL.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(GIVEN_LABEL))
}

/// Whether the text before a colon reads as a speaker label (`Speaker 2`, `Imam Traoré`, `A`)
/// rather than a clause or a time.
pub fn looks_like_label(label: &str) -> bool {
    !label.is_empty()
        && label.chars().count() <= 40
        && label.split_whitespace().count() <= 4
        && !label.contains('[')
        && label.chars().any(char::is_alphabetic)
}

/// Where the label sits in a transcript line, after an optional `[hh:mm:ss]` stamp: its byte
/// range, ending before the colon that follows it.
pub(crate) fn label_span(line: &str) -> Option<(usize, usize)> {
    let mut at = line.len() - line.trim_start().len();
    if line[at..].starts_with('[') {
        at += line[at..].find(']')? + 1;
        at += line[at..].len() - line[at..].trim_start().len();
    }
    let colon = at + line[at..].find(':')?;
    let label = line[at..colon].trim_end();
    looks_like_label(label).then_some((at, at + label.len()))
}

/// The distinct speaker labels of a transcription, in order of first appearance: from its timed
/// segments when it has any, else from the start of its lines.
pub fn labels(text: &str, segments: &[Segment]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let found: Vec<String> = if segments.iter().any(|s| s.speaker.is_some()) {
        segments.iter().filter_map(|s| s.speaker.clone()).collect()
    } else {
        text.lines()
            .filter_map(|line| label_span(line).map(|(a, b)| line[a..b].to_string()))
            .collect()
    };
    for label in found {
        if !out.contains(&label) {
            out.push(label);
        }
    }
    out
}

/// The names that actually rename something: blank names and unchanged labels are dropped.
fn effective(names: &BTreeMap<String, String>) -> BTreeMap<&str, &str> {
    names
        .iter()
        .map(|(label, name)| (label.as_str(), name.trim()))
        .filter(|(label, name)| !name.is_empty() && label != name)
        .collect()
}

/// The labels a name really replaces, in order, as provenance lists them.
pub fn renamed_labels(names: &BTreeMap<String, String>) -> Vec<String> {
    effective(names).into_keys().map(str::to_string).collect()
}

/// The text with each renamed label replaced where it opens a line.
pub fn rename_text(text: &str, names: &BTreeMap<String, String>) -> String {
    let names = effective(names);
    if names.is_empty() {
        return text.to_string();
    }
    text.split('\n')
        .map(|line| match label_span(line) {
            Some((a, b)) => match names.get(&line[a..b]) {
                Some(name) => format!("{}{name}{}", &line[..a], &line[b..]),
                None => line.to_string(),
            },
            None => line.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The words said in a transcript: each turn without the time and the speaker's label that open
/// it. What two readings of a recording are compared on, since a time a second apart, or a
/// speaker the researcher named in one of them alone, is no word misheard. After a time, a label
/// is what the timed lines take for one ([`crate::timed::segments_from_text`]); on a line without,
/// it is told from the line's own first words by opening two lines or more, or by being one a
/// model gives (`Speaker 2`).
pub fn words_said(text: &str) -> String {
    let turns: Vec<(bool, &str)> = text
        .split('\n')
        .map(|line| match parse_stamp(line.trim_start()) {
            Some((_, turn)) => (true, turn),
            None => (false, line),
        })
        .collect();
    let mut opening: HashMap<&str, u32> = HashMap::new();
    for (_, turn) in &turns {
        if let Some((from, to)) = label_span(turn) {
            *opening.entry(&turn[from..to]).or_default() += 1;
        }
    }
    let is_label =
        |words: &str| is_given_label(words) || opening.get(words).is_some_and(|lines| *lines > 1);
    let mut said = String::with_capacity(text.len());
    for (at, (timed, turn)) in turns.into_iter().enumerate() {
        if at > 0 {
            said.push('\n');
        }
        let label = label_span(turn).filter(|(from, to)| timed || is_label(&turn[*from..*to]));
        let parted = label.and_then(|(from, to)| {
            let (_, words) = turn[to..].split_once(':')?;
            Some((&turn[..from], words.trim_start()))
        });
        let (before, words) = parted.unwrap_or(("", turn));
        said.push_str(before);
        said.push_str(words);
    }
    said
}

/// Format speaker roles for inclusion in a transcript analysis request: e.g.
/// `Speakers: Dr. Diallo (interviewer), Awa (interlocutor)`. Returns `None` when no role is set.
pub fn format_speaker_roles(roles: &BTreeMap<String, SpeakerRole>) -> Option<String> {
    if roles.is_empty() {
        return None;
    }
    let list = roles
        .iter()
        .map(|(name, role)| format!("{name} ({})", role.as_str()))
        .collect::<Vec<_>>()
        .join(", ");
    Some(format!("Speaker roles: {list}."))
}

/// Map `label -> role` into `resolved_speaker_name -> role` using `names`.
pub fn resolved_speaker_roles(
    names: &BTreeMap<String, String>,
    roles: &BTreeMap<String, SpeakerRole>,
) -> BTreeMap<String, SpeakerRole> {
    let renamed = effective(names);
    roles
        .iter()
        .map(|(label, &role)| {
            let resolved = renamed
                .get(label.as_str())
                .map_or_else(|| label.clone(), |name| (*name).to_string());
            (resolved, role)
        })
        .collect()
}

/// The names and roles given to the speakers of every recording of one job, by set-up and source, read
/// once from the job's [`SpeakerNames`]: what the review, comparison, search, exports and
/// profiles all look up piece by piece.
#[derive(Debug, Clone, Default)]
pub struct SpeakerIndex {
    names: HashMap<(SetupId, SourceId), BTreeMap<String, String>>,
    roles: HashMap<(SetupId, SourceId), BTreeMap<String, SpeakerRole>>,
}

/// The names of a recording no one has renamed.
static NO_NAMES: BTreeMap<String, String> = BTreeMap::new();
/// The roles of a recording with no speaker roles set.
static NO_ROLES: BTreeMap<String, SpeakerRole> = BTreeMap::new();

impl SpeakerIndex {
    pub fn new(list: Vec<SpeakerNames>) -> Self {
        let mut names = HashMap::new();
        let mut roles = HashMap::new();
        for n in list {
            let key = (n.setup_id, n.source_id);
            names.insert(key, n.names);
            if !n.roles.is_empty() {
                roles.insert(key, n.roles);
            }
        }
        Self { names, roles }
    }

    /// The names given to one set-up's speakers in one recording; empty when none was given.
    pub fn of(&self, setup: SetupId, source: SourceId) -> &BTreeMap<String, String> {
        self.names.get(&(setup, source)).unwrap_or(&NO_NAMES)
    }

    /// The roles given to one set-up's speakers in one recording; empty when none was given.
    pub fn roles_of(&self, setup: SetupId, source: SourceId) -> &BTreeMap<String, SpeakerRole> {
        self.roles.get(&(setup, source)).unwrap_or(&NO_ROLES)
    }
}

/// A piece's text as the researcher left it: `corrected` (a correction's text, or an
/// analysis's corrected answers set out again) where there is one, else the model's, with the
/// speakers' names applied. What the review shows, search indexes and every export writes.
pub fn text_as_left(
    corrected: Option<&str>,
    model: &str,
    names: &BTreeMap<String, String>,
) -> String {
    rename_text(corrected.unwrap_or(model), names)
}

/// The segments with their speakers renamed.
pub fn rename_segments(segments: &[Segment], names: &BTreeMap<String, String>) -> Vec<Segment> {
    let names = effective(names);
    segments
        .iter()
        .map(|s| {
            let mut s = s.clone();
            if let Some(name) = s.speaker.as_deref().and_then(|l| names.get(l)) {
                s.speaker = Some((*name).to_string());
            }
            s
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(a, b)| ((*a).to_string(), (*b).to_string()))
            .collect()
    }

    #[test]
    fn finds_labels_after_a_stamp_or_at_the_start() {
        let text = "[00:00:01] Speaker 1: Bonjour.\n[00:00:04] Speaker 2: Merci.\nSpeaker 1: Oui.\n\
                    Dakar, le 3 mai 1957, au cours de la séance du conseil municipal: rien.";
        assert_eq!(labels(text, &[]), ["Speaker 1", "Speaker 2"]);
        assert!(labels("12:30 the meeting", &[]).is_empty());
    }

    #[test]
    fn segments_win_over_the_text() {
        let segments = [Segment {
            start_ms: 0,
            end_ms: 1,
            speaker: Some("A".into()),
            text: "Bonjour".into(),
            cue: None,
        }];
        assert_eq!(labels("Speaker 1: Bonjour", &segments), ["A"]);
        let renamed = rename_segments(&segments, &names(&[("A", "Imam Traoré")]));
        assert_eq!(renamed[0].speaker.as_deref(), Some("Imam Traoré"));
    }

    #[test]
    fn renames_only_labels_opening_a_line() {
        let text = "[00:00:01] Speaker 1: Speaker 1: is me.\nSpeaker 2: Merci.\n\nSpeaker 10: Non.";
        let map = names(&[
            ("Speaker 1", "Imam Traoré"),
            ("Speaker 2", " "),
            ("Speaker 10", ""),
        ]);
        assert_eq!(
            rename_text(text, &map),
            "[00:00:01] Imam Traoré: Speaker 1: is me.\nSpeaker 2: Merci.\n\nSpeaker 10: Non."
        );
    }

    #[test]
    fn the_words_said_leave_out_each_turn_s_time_and_speaker() {
        let said = words_said(
            "[00:00:01] Speaker 1: Qui a fondé l'école ?\n\n[00:00:04] Imam Traoré: [laughter] Mon \
             père : en 1962.\nIl a dit: oui.\n  [01:07] Speaker 3 : لا\n[00:01:09] [music]",
        );
        assert_eq!(
            said,
            "Qui a fondé l'école ?\n\n[laughter] Mon père : en 1962.\nIl a dit: oui.\nلا\n[music]"
        );
        // Without a time, words before a colon that open one line alone are words.
        for text in [
            "Il a dit: oui.\nPuis rien.",
            "Note bene: rien.",
            "Bonjour.",
            "",
        ] {
            assert_eq!(words_said(text), text);
        }
        assert_eq!(words_said("[music] Speaker 2: Merci."), "[music] Merci.");
        assert_eq!(words_said("Awa: Oui.\nAwa: Non."), "Oui.\nNon.");
    }

    #[test]
    fn speaker_roles_resolve_and_format() {
        let names = names(&[("Speaker 1", "Dr. Diallo"), ("Speaker 2", "Awa")]);
        let roles = BTreeMap::from([
            ("Speaker 1".to_string(), SpeakerRole::Interviewer),
            ("Speaker 2".to_string(), SpeakerRole::Interlocutor),
        ]);
        let resolved = resolved_speaker_roles(&names, &roles);
        assert_eq!(resolved.get("Dr. Diallo"), Some(&SpeakerRole::Interviewer));
        assert_eq!(resolved.get("Awa"), Some(&SpeakerRole::Interlocutor));
        let formatted = format_speaker_roles(&resolved).unwrap_or_default();
        assert!(formatted.contains("Awa (interlocutor)"));
        assert!(formatted.contains("Dr. Diallo (interviewer)"));
        assert_eq!(format_speaker_roles(&BTreeMap::new()), None);
    }
}
