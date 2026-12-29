//! A text an analysis's model surely cannot read, refused when the job is made, before anything
//! is sent or recorded, and named by the estimate before Start: a cited analysis's text one
//! passage of which is too long even read in parts ([`Engine::too_long_at`]), and any other
//! analysis's text longer than its model reads at once, since that text is sent whole. A quick
//! decision sends its texts whole too, and is held to its model's limit the same way. Measured
//! as the catalogue measures it ([`kalamu_catalog::ModelInfo::too_long`]), never by a provider's
//! or a model's name; a model the catalogue gives no limit, and a text that cannot be read now,
//! are left to the provider and the run.

use kalamu_catalog::Catalog;
use kalamu_core::{InputKind, SetupRequest, SourceFile, Task};

use crate::setup::NewJob;
use crate::{Engine, EngineError, TextTooLong};

impl Engine {
    /// Refuses a new analysis holding a text one of its set-ups' models cannot read
    /// ([`Engine::unreadable_texts`]), with the first such text and the model's name.
    pub(crate) fn check_length(&self, catalog: &Catalog, new: &NewJob) -> Result<(), EngineError> {
        if !matches!(new.task, Task::Analysis | Task::QuickDecision) {
            return Ok(());
        }
        let in_pages = self.reads_references(new.task, &new.setups);
        for request in &new.setups {
            let cites = self.request_cites(new.task, request)?;
            if let Some((_, long)) = self
                .unreadable_texts(catalog, new.task, request, cites, in_pages, &new.sources)
                .into_iter()
                .next()
            {
                let model = catalog
                    .model(&request.provider, &request.model)
                    .map_or_else(|| request.model.clone(), |m| m.name.clone());
                return Err(EngineError::TextTooLong {
                    file: long.file,
                    model,
                    words: long.words,
                    most: long.most_words,
                });
            }
        }
        Ok(())
    }

    /// The texts an analysis's set-up cannot read, each with its place among the sources, in the
    /// order given: for a set-up that cites the text (`cites`), those it cannot read even in
    /// parts; for any other, and for a quick decision's, those longer than its model reads at
    /// once. None for another task, nor for a job that reads its texts page by page
    /// (`in_pages`, [`Engine::reads_references`]).
    pub(crate) fn unreadable_texts(
        &self,
        catalog: &Catalog,
        task: Task,
        request: &SetupRequest,
        cites: bool,
        in_pages: bool,
        sources: &[SourceFile],
    ) -> Vec<(usize, TextTooLong)> {
        match (task, cites) {
            _ if in_pages => Vec::new(),
            (Task::Analysis, true) => self.too_long_at(catalog, request, sources),
            (Task::Analysis, false) | (Task::QuickDecision, _) => {
                too_long_whole(catalog, request, sources)
            }
            _ => Vec::new(),
        }
    }
}

/// The text sources an analysis that cites nothing cannot send, each read whole in one request
/// and longer than its model reads at once.
fn too_long_whole(
    catalog: &Catalog,
    request: &SetupRequest,
    sources: &[SourceFile],
) -> Vec<(usize, TextTooLong)> {
    let Some(model) = catalog.model(&request.provider, &request.model) else {
        return Vec::new();
    };
    let Some(most) = model.most_chars() else {
        return Vec::new();
    };
    sources
        .iter()
        .enumerate()
        .filter(|(_, s)| s.kind == InputKind::Text)
        .filter_map(|(at, source)| {
            let text = kalamu_media::TextSource::of_job(source).ok()?;
            // One that cannot hold more than the model reads surely fits, unread.
            if text
                .most_chars(source.size_bytes)
                .is_some_and(|held| held <= most)
            {
                return None;
            }
            let long = model.too_long_chars(text.text().ok()?.chars().count() as u64)?;
            Some((
                at,
                TextTooLong {
                    source: source.id,
                    file: source.file_name.clone(),
                    words: long.words,
                    most_words: long.most_words,
                },
            ))
        })
        .collect()
}
