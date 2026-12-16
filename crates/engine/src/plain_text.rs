//! The plain text the review copies: one piece, or the whole document, exactly as the `.txt`
//! export writes it, so Kalamu has one plain text and not two; and a text source's own text,
//! as the review shows it beside its analysis.

use kalamu_core::{ExportFormat, JobId, SetupId, SourceId, StoreError};

use crate::{Engine, EngineError};

impl Engine {
    /// The text the `.txt` export writes for one source under one set-up, the researcher's
    /// corrections and speakers' names applied: of piece `index` alone, or of the whole
    /// document, its pages marked as in the file, when `index` is `None`. Without the file's
    /// last line break. Reads the store only: nothing is written, nothing is sent.
    pub fn plain_text(
        &self,
        job_id: JobId,
        setup_id: SetupId,
        source_id: SourceId,
        index: Option<u32>,
    ) -> Result<String, EngineError> {
        let job = self.store.job(job_id)?;
        let mut document = self.export_document(&job, setup_id, source_id)?;
        if let Some(index) = index {
            let pieces = self.store.source_pieces(job_id, setup_id, source_id)?;
            let piece = crate::windows::answered(&pieces, index)
                .map(|s| s.piece.clone())
                .ok_or(EngineError::Store(StoreError::NotFound))?;
            // One part alone carries no page marker, as a document of one page has none.
            document.parts.retain(|p| p.piece == piece);
        }
        let exporter = kalamu_export::exporter(ExportFormat::Txt)
            .ok_or_else(|| EngineError::Output("no plain-text exporter".into()))?;
        let bytes = exporter
            .export(&document)
            .map_err(|e| EngineError::Output(e.to_string()))?;
        let text = String::from_utf8(bytes).map_err(|e| EngineError::Output(e.to_string()))?;
        Ok(text.strip_suffix('\n').unwrap_or(&text).to_string())
    }

    /// The text of one of a job's text sources (plain text, Markdown, CSV, Word) as Kalamu reads
    /// it, for reviewing its analysis beside it: read again from the file, never from a result.
    /// A source the job does not have is [`StoreError::NotFound`]; a source that is not a text,
    /// or a file that cannot be read, a [`kalamu_media::MediaError`].
    pub fn source_text(&self, job_id: JobId, source_id: SourceId) -> Result<String, EngineError> {
        let job = self.store.job(job_id)?;
        let source = job
            .sources
            .into_iter()
            .find(|s| s.id == source_id)
            .ok_or(EngineError::Store(StoreError::NotFound))?;
        match kalamu_media::OpenSource::open(&source, None)? {
            kalamu_media::OpenSource::Text(text) => Ok(text.text()?),
            _ => Err(kalamu_media::MediaError::UnsupportedKind.into()),
        }
    }
}
