//! What the researcher is told of a subtitle file: each matter once, with how many cues it is
//! true of and the first of them.

use super::{CaptionMatter, CaptionNote, Cue, CueAt};

/// The cues named beside a note's count: enough to find what it is about.
const NAMED: usize = 3;

/// What is told of a file, each matter once, in the order it is met.
#[derive(Default)]
pub(super) struct Notes(pub(super) Vec<CaptionNote>);

impl Notes {
    fn of(&mut self, about: CaptionMatter) -> &mut CaptionNote {
        let at = match self.0.iter().position(|n| n.about == about) {
            Some(at) => at,
            None => {
                self.0.push(CaptionNote {
                    about,
                    count: 0,
                    first: Vec::new(),
                });
                self.0.len() - 1
            }
        };
        &mut self.0[at]
    }

    pub(super) fn add(&mut self, about: CaptionMatter, at: CueAt, so: bool) {
        if so {
            let note = self.of(about);
            note.count += 1;
            if note.first.len() < NAMED {
                note.first.push(at);
            }
        }
    }

    pub(super) fn count(&mut self, about: CaptionMatter, count: u32) {
        if count > 0 {
            self.of(about).count = count;
        }
    }

    /// What is told of the cues one after the other: those that begin too early, and words said
    /// again by the cue after, when they are too many to be someone repeating themselves.
    pub(super) fn of_the_order(&mut self, cues: &[Cue]) {
        let mut latest_end = 0;
        let mut rolling = Notes::default();
        for (i, cue) in cues.iter().enumerate() {
            let at = CueAt {
                number: cue.number,
                line: cue.line,
                start_ms: cue.start_ms,
            };
            let before = i.checked_sub(1).map(|b| &cues[b]);
            let early = before.is_some_and(|b| cue.start_ms < b.start_ms);
            self.add(CaptionMatter::OutOfOrder, at, early);
            self.add(
                CaptionMatter::Overlap,
                at,
                !early && cue.start_ms < latest_end,
            );
            latest_end = latest_end.max(cue.end_ms);
            let again = before.and_then(|b| b.text.lines().last());
            rolling.add(
                CaptionMatter::Rolling,
                at,
                again.is_some() && again == cue.text.lines().next(),
            );
        }
        if let Some(note) = rolling.0.pop()
            && note.count as usize * 3 >= cues.len()
            && note.count > 2
        {
            self.0.push(note);
        }
    }
}
