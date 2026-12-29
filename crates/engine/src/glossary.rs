//! A translation sent with its glossary (#167): the terms each page holds, found once as the
//! source is planned ([`kalamu_core::glossary`]), which its cache key, its request and its record
//! then carry, however it is sent: at once, in a batch, or on its own after a batch refused it. A
//! page that holds none is sent, keyed and recorded as if there were no glossary.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use kalamu_core::glossary::{Found, Glossary};
use kalamu_core::{AnalysisSchema, Job, PieceRef, ProcessOutput, RequestSetting, SetupId, Task};
use kalamu_media::OpenSource;

use crate::aligned::Lines;
use crate::check::AnswerCheck;
use crate::piece::Input;
use crate::{Engine, EngineError};

/// The terms found in a source, by set-up and piece; pieces that hold none are not listed.
pub(crate) struct Glossed(HashMap<(SetupId, String), Found>);

impl Glossed {
    pub(crate) fn found(&self, setup: SetupId, piece: &PieceRef) -> Option<&Found> {
        self.0.get(&(setup, piece.descriptor()))
    }
}

impl Engine {
    /// The glossary terms each piece of a source holds, for every set-up with a glossary, whose
    /// pieces `pieces` gives; none when no set-up has one. A page whose text cannot be read has
    /// none: it fails when it is sent, with the reason.
    pub(crate) async fn glossed(
        &self,
        job: &Job,
        opened: &Arc<OpenSource>,
        pieces: impl Fn(SetupId) -> Vec<PieceRef>,
        lines: Option<Arc<Lines>>,
    ) -> Result<Option<Arc<Glossed>>, EngineError> {
        if job.task != Task::Translation {
            return Ok(None);
        }
        let asked: Vec<(SetupId, Glossary, Vec<PieceRef>)> = job
            .setups
            .iter()
            .filter_map(|s| {
                let glossary = Glossary::read(s.options.glossary.as_deref()?)?;
                Some((s.id, glossary, pieces(s.id)))
            })
            .collect();
        if asked.is_empty() {
            return Ok(None);
        }
        let opened = opened.clone();
        let found = tokio::task::spawn_blocking(move || {
            let mut seen = HashSet::new();
            let read = asked.iter().flat_map(|(_, _, pieces)| pieces);
            let read: Vec<&PieceRef> = read.filter(|piece| seen.insert(*piece)).collect();
            let texts = match &lines {
                Some(lines) => read.iter().map(|p| lines.source_text(p)).collect(),
                None => opened.texts_of(&read),
            };
            let texts: HashMap<&PieceRef, Option<String>> = read.into_iter().zip(texts).collect();
            let mut found = HashMap::new();
            for (setup, glossary, pieces) in &asked {
                for piece in pieces {
                    let text = texts.get(piece).and_then(|text| text.as_deref());
                    if let Some(terms) = text.and_then(|text| glossary.found(text)) {
                        found.insert((*setup, piece.descriptor()), terms);
                    }
                }
            }
            found
        })
        .await
        .map_err(|e| EngineError::Output(e.to_string()))?;
        Ok(Some(Arc::new(Glossed(found))))
    }
}

/// A piece's call with its glossary's terms added to its request, whatever else it is checked
/// for.
pub(crate) fn with_terms(input: Input, terms: &Found) -> Input {
    let with = |inner: Option<Box<dyn AnswerCheck>>| -> Box<dyn AnswerCheck> {
        let request = match inner.as_ref().and_then(|c| c.request()) {
            Some(own) => format!("{own}\n\n{}", terms.request()),
            None => terms.request(),
        };
        Box::new(WithTerms {
            inner,
            request,
            setting: terms.setting(),
        })
    };
    match input {
        Input::Open(opened) => Input::OpenChecked {
            opened,
            check: with(None),
        },
        Input::Ready(input) => Input::Checked {
            input,
            check: with(None),
        },
        Input::Lines(passage) => Input::Checked {
            input: passage.input.clone(),
            check: with(Some(Box::new(passage))),
        },
        Input::Checked { input, check } => Input::Checked {
            input,
            check: with(Some(check)),
        },
        Input::OpenChecked { opened, check } => Input::OpenChecked {
            opened,
            check: with(Some(check)),
        },
        // Neither is a translation's.
        other @ (Input::Cited(_) | Input::WithPage { .. }) => other,
    }
}

/// A check with a glossary's terms added to its request and its record.
struct WithTerms {
    inner: Option<Box<dyn AnswerCheck>>,
    request: String,
    setting: RequestSetting,
}

impl AnswerCheck for WithTerms {
    fn schema(&self) -> Option<AnalysisSchema> {
        self.inner.as_ref().and_then(|c| c.schema())
    }

    fn request(&self) -> Option<&str> {
        Some(&self.request)
    }

    fn settings(&self) -> Vec<RequestSetting> {
        let mut settings = self
            .inner
            .as_ref()
            .map(|c| c.settings())
            .unwrap_or_default();
        settings.push(self.setting.clone());
        settings
    }

    fn check(&self, output: ProcessOutput) -> Result<ProcessOutput, String> {
        match &self.inner {
            Some(check) => check.check(output),
            None => Ok(output),
        }
    }
}
