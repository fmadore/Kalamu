//! The plain text the review copies: one piece, or the whole document, exactly as the `.txt`
//! export writes it, so Kalamu has one plain text and not two.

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
            let piece = self
                .store
                .source_pieces(job_id, setup_id, source_id)?
                .into_iter()
                .find(|s| s.index == index)
                .map(|s| s.piece)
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
}
