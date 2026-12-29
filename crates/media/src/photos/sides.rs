//! Pages of any file looked at one by one for which way their lines run ([`super::lines`]): a
//! photograph's, a multi-page TIFF's, a document of images', a PDF's, drawn small as the review
//! draws it. A photograph the checks of a batch decode anyway is seen there instead.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use kalamu_core::{SourceFile, StopSignal};

use super::grey::Grey;
use super::lines::{Lines, lines};
use super::measure::{WORK_SIDE, work_copy};
use crate::at_once::{parallel, workers};
use crate::{MediaError, OpenSource, render};

/// Which way the lines run on the pages asked of each source (numbers from 1), as its file
/// shows them, in the order asked. A page that cannot be read or drawn is [`Lines::Unsure`], as
/// are those of a source that has no pages. [`MediaError::Stopped`] when `stop` is raised before
/// the end.
pub fn check_lines(
    asked: &[(SourceFile, Vec<u32>)],
    stop: &StopSignal,
) -> Result<Vec<Vec<Lines>>, MediaError> {
    let files: Vec<File> = asked.iter().map(|(s, pages)| File::of(s, pages)).collect();
    let pages: Vec<(usize, u32)> = asked
        .iter()
        .enumerate()
        .flat_map(|(n, (_, pages))| pages.iter().map(move |&page| (n, page)))
        .collect();
    let mut seen =
        parallel(&pages, workers(), stop, |&(n, page)| files[n].look_at(page))?.into_iter();
    Ok(asked
        .iter()
        .map(|(_, pages)| seen.by_ref().take(pages.len()).collect())
        .collect())
}

/// A file whose pages are looked at by several threads: opened by the first, and let go with
/// the last, so that a folder of a thousand is never held in memory.
struct File<'a> {
    source: &'a SourceFile,
    open: Mutex<Option<Arc<OpenSource>>>,
    left: AtomicUsize,
}

impl<'a> File<'a> {
    fn of(source: &'a SourceFile, pages: &[u32]) -> Self {
        Self {
            source,
            open: Mutex::new(None),
            left: AtomicUsize::new(pages.len()),
        }
    }

    fn look_at(&self, page: u32) -> Lines {
        let seen = self.opened().and_then(|file| page_lines(&file, page));
        if self.left.fetch_sub(1, Ordering::AcqRel) == 1 {
            *self.held() = None;
        }
        seen.unwrap_or(Lines::Unsure)
    }

    fn opened(&self) -> Result<Arc<OpenSource>, MediaError> {
        let mut open = self.held();
        if let Some(file) = open.as_ref() {
            return Ok(file.clone());
        }
        let file = Arc::new(OpenSource::open(self.source, None)?);
        *open = Some(file.clone());
        Ok(file)
    }

    fn held(&self) -> std::sync::MutexGuard<'_, Option<Arc<OpenSource>>> {
        self.open.lock().unwrap_or_else(|p| p.into_inner())
    }
}

fn page_lines(file: &OpenSource, page: u32) -> Result<Lines, MediaError> {
    let work = match file {
        OpenSource::Pdf(pdf) => {
            let (w, h, px) = render::first_page_grey(pdf.page_pdf(page, None)?, WORK_SIDE as u32)?;
            Grey::from_u8(w, h, &px)
        }
        OpenSource::Image(image) => work_copy(image.photographed(page)?),
        OpenSource::Pages(set) => work_copy(set.photographed(page)?),
        OpenSource::Audio(_)
        | OpenSource::Video(_)
        | OpenSource::Text(_)
        | OpenSource::YouTube(_) => return Err(MediaError::UnsupportedKind),
    };
    Ok(lines(&work))
}
