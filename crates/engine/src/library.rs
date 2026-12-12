//! A volume fetched from a library made one ordered document (#286): the pages in the
//! manifest's order, each with the canvas's label and where it came from, read as the pages
//! of any document of images (#52). Fetching is `kalamu-iiif`'s and the shell's; the engine
//! only makes the document of files already in the data folder, so the cache, resume and
//! provenance hold as for photographs.

use kalamu_core::{PageOrigin, SourceFile};
use kalamu_media::OpenSource;

use crate::{Engine, EngineError, ImageDocument};

/// One page fetched: the image file inspected, the canvas's label, where it came from.
pub struct LibraryPage {
    pub source: SourceFile,
    pub label: Option<String>,
    pub origin: PageOrigin,
}

impl Engine {
    /// The document of `pages`, in the order given (the manifest's), named `name`. A page's
    /// origin names the manifest, the canvas and its label, and the image asked.
    pub fn library_document(
        &self,
        name: &str,
        pages: Vec<LibraryPage>,
    ) -> Result<ImageDocument, EngineError> {
        let mut files = Vec::new();
        for page in pages {
            let mut file = kalamu_core::PageFile::of(&page.source)
                .ok_or_else(|| EngineError::UnsupportedSource(page.source.file_name.clone()))?;
            // The canvas's label stays with where the page came from: offered in New job, it
            // names the page once the researcher takes it (#52).
            let mut origin = page.origin;
            origin.label = page
                .label
                .as_deref()
                .and_then(kalamu_core::ordered::settled_label);
            file.origin = Some(origin);
            files.push(file);
        }
        if files.is_empty() {
            return Err(EngineError::EmptyJob);
        }
        let notes = kalamu_core::page_notes(&files);
        let name = if name.trim().is_empty() { "IIIF" } else { name };
        let source = SourceFile::image_document(name, files);
        let warnings = OpenSource::open(&source, None)
            .map(|open| open.warnings(source.id))
            .unwrap_or_default();
        Ok(ImageDocument {
            source,
            notes,
            warnings,
        })
    }
}
