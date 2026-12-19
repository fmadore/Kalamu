//! A volume from a library's IIIF manifest address (#286), as New job's *Add from a digital
//! library* adds one: `kalamu-cli library ADDRESS` reads the manifest and says what it holds,
//! nothing fetched; `run --library ADDRESS` reads it, fetches its pages politely into the data
//! folder (`libraries/`), makes them one document in the manifest's order and runs on it. The
//! reading, the address rule (`https` only, never this computer or the local network) and the
//! fetching are `kalamu-iiif`'s, what the shells do around them `headless/library.rs`'s.
//!
//! Nothing of the researcher's is sent to the library: only the addresses the manifest gives.
//! A fetch stopped with Ctrl+C keeps the pages that came, and the next one goes on from them.

use clap::Args;
use kalamu_core::{SourceFile, StopSignal};
use kalamu_iiif::{IiifError, Library, LibraryRead, Volume};
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::headless::library as shared;
use crate::output::Out;
use crate::shell::Shell;

/// What `library` takes.
#[derive(Args)]
pub struct LibraryArgs {
    /// The address of a IIIF manifest (or of a collection of them), https:// as the library
    /// gives it.
    address: String,
}

/// What `run` takes to read a library's volume rather than files.
#[derive(Args, Default, Clone)]
pub struct FromLibrary {
    /// Read the volume at this IIIF manifest address: its pages are fetched into Kalamu's data
    /// folder and read as one document, in the manifest's order.
    #[arg(long = "library", value_name = "ADDRESS", conflicts_with = "project")]
    pub address: Option<String>,
    /// With --library: only these pages, by their place in the manifest (`1-20,25`).
    #[arg(long, value_name = "LIST", requires = "address")]
    pub pages: Option<String>,
    /// With --library: fetch more than 300 pages, which Kalamu otherwise asks about first.
    #[arg(long, requires = "address")]
    pub many_pages: bool,
}

/// The client to libraries of the command line, `kalamu-cli`'s version naming it.
pub fn client() -> Library {
    Library::new(env!("CARGO_PKG_VERSION"))
}

/// `kalamu-cli library ADDRESS`: the manifest or collection read and said; nothing fetched.
pub async fn read(
    shell: &Shell,
    library: &Library,
    args: LibraryArgs,
    out: Out,
) -> Result<Code, CliError> {
    match library
        .read(&args.address, &languages(shell))
        .await
        .map_err(refused)?
    {
        LibraryRead::Volume(volume) => said(&volume, out),
        LibraryRead::Collection(collection) => {
            out.say(
                format!(
                    "“{}”: a collection of {} volume(s) or collection(s); run on one by its \
                     address",
                    collection.label,
                    collection.parts.len()
                ),
                json!({ "event": "library_collection", "collection": collection }),
            );
            for part in &collection.parts {
                let what = if part.collection {
                    "collection"
                } else {
                    "volume"
                };
                out.note(format!("  {} ({what}): {}", part.label, part.address));
            }
        }
    }
    Ok(Code::Done)
}

/// The languages the manifest's labels are read in: the interface's, as Settings sets it.
fn languages(shell: &Shell) -> Vec<String> {
    let system = crate::headless::settings::system_languages();
    let interface =
        crate::headless::settings::interface_language_in(&shell.settings.language, &system);
    shared::languages(interface)
}

/// A volume said as the app shows it before anything is fetched: its title, pages and their
/// sizes, its rights, and the description it offers.
fn said(volume: &Volume, out: Out) {
    let sizes: Vec<(u32, u32)> = volume
        .pages
        .iter()
        .filter_map(|c| {
            let image = c.image.as_ref();
            image
                .and_then(|i| i.width.zip(i.height))
                .or_else(|| c.width.zip(c.height))
        })
        .collect();
    let size = match (
        sizes.iter().min_by_key(|(w, h)| w * h),
        sizes.iter().max_by_key(|(w, h)| w * h),
    ) {
        (Some(small), Some(large)) if small == large => {
            format!(", {}×{} pixels", small.0, small.1)
        }
        (Some(small), Some(large)) => format!(
            ", {}×{} to {}×{} pixels",
            small.0, small.1, large.0, large.1
        ),
        _ => String::new(),
    };
    let without = volume.pages.iter().filter(|c| c.image.is_none()).count();
    out.say(
        format!(
            "“{}”: {} page(s){size} (IIIF Presentation {})",
            volume.label,
            volume.pages.len(),
            volume.version
        ),
        json!({
            "event": "library_volume",
            "address": volume.address,
            "title": volume.label,
            "version": volume.version,
            "pages": volume.pages.len(),
            "without_image": without,
            "summary": volume.summary,
            "rights": volume.rights,
            "metadata": volume.metadata,
            "offered": volume.offered,
            "canvases": volume.pages,
        }),
    );
    if without > 0 {
        out.note(format!(
            "  {without} page(s) paint no image and are left out"
        ));
    }
    if let Some(licence) = &volume.rights.licence {
        out.note(format!("  Rights: {licence}"));
    }
    if let Some(statement) = &volume.rights.statement {
        out.note(format!("  {}: {}", statement.label, statement.value));
    }
    for offered in &volume.offered {
        let field = serde_json::to_value(offered.field)
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default()
            .replace('_', " ");
        out.note(format!(
            "  Description offered, {field}: {} (from “{}”)",
            offered.value, offered.from
        ));
    }
}

/// The pages `list` names, by their place in the manifest (`1-20,25`); all when none is named.
pub fn pages(list: Option<&str>, volume: &Volume) -> Result<Vec<u32>, CliError> {
    let Some(list) = list else {
        return Ok(Vec::new());
    };
    let count = volume.pages.len() as u32;
    let bad = |part: &str| {
        CliError::Usage(format!(
            "“{part}” is not a page or a range of pages (1 to {count}): name them as 1-20,25"
        ))
    };
    let mut out = Vec::new();
    for part in list.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let (from, to) = match part.split_once('-') {
            Some((a, b)) => (a.trim().parse::<u32>(), b.trim().parse::<u32>()),
            None => (part.parse::<u32>(), part.parse::<u32>()),
        };
        let (Ok(from), Ok(to)) = (from, to) else {
            return Err(bad(part));
        };
        if from == 0 || to < from || to > count {
            return Err(bad(part));
        }
        for page in from..=to {
            if !out.contains(&page) {
                out.push(page);
            }
        }
    }
    if out.is_empty() {
        return Err(bad(list));
    }
    Ok(out)
}

/// What `run --library` reads: the volume's pages, fetched into the data folder as the app
/// fetches them and made one document named `name` (the volume's title when none). `None` when
/// Ctrl+C stopped the fetch: what came is kept, and running again goes on from it.
pub async fn sources(
    shell: &Shell,
    library: &Library,
    from: &FromLibrary,
    name: Option<&str>,
    out: Out,
) -> Result<Option<Vec<SourceFile>>, CliError> {
    let address = from.address.as_deref().unwrap_or_default();
    let volume = match library
        .read(address, &languages(shell))
        .await
        .map_err(refused)?
    {
        LibraryRead::Volume(volume) => volume,
        LibraryRead::Collection(collection) => {
            return Err(CliError::Usage(format!(
                "“{}” is a collection, not a volume: `kalamu-cli library {address}` lists its \
                 volumes, each run by its own address",
                collection.label
            )));
        }
    };
    said(&volume, out);
    let pages = pages(from.pages.as_deref(), &volume)?;
    if let Some(count) = shared::to_confirm(&volume, &pages)
        && !from.many_pages
        && !crate::commands::confirmed(out, &format!("Fetch {count} pages? [y/N] "))
    {
        return Err(CliError::Usage(format!(
            "{count} pages is more than Kalamu fetches without asking: run again with \
             --many-pages, or choose some with --pages"
        )));
    }
    let stop = StopSignal::default();
    let fetching = shared::fetch(library, &volume, &pages, &shell.data, &stop, move |p| {
        out.say(
            format!(
                "[{}/{}] page(s) fetched{}",
                p.done,
                p.total,
                if p.failed > 0 {
                    format!(", {} could not be", p.failed)
                } else {
                    String::new()
                }
            ),
            json!({ "event": "library_progress", "progress": p }),
        );
    });
    tokio::pin!(fetching);
    let mut cancel = crate::session::cancel_handle();
    let report = loop {
        tokio::select! {
            report = &mut fetching => break report.map_err(refused)?,
            _ = cancel.next() => {
                out.note("Stopping: the pages being fetched finish, and every page that came is kept…");
                stop.stop();
            }
        }
    };
    for failed in &report.failed {
        out.say(
            format!(
                "Page {} “{}”: not fetched ({}{})",
                failed.index,
                failed.label,
                failed.error,
                failed
                    .detail
                    .as_deref()
                    .map_or_else(String::new, |d| format!(", {d}"))
            ),
            json!({ "event": "library_failed", "page": failed }),
        );
    }
    let folder = shared::folder(&shell.data, &volume);
    out.say(
        format!(
            "{} page(s) kept in {}",
            report.pages.len(),
            folder.display()
        ),
        json!({
            "event": "library_fetched",
            "folder": folder,
            "pages": report.pages.len(),
            "failed": report.failed.len(),
            "stopped": report.stopped,
        }),
    );
    if report.stopped {
        out.note("Stopped: run the same command again to go on from the pages kept.");
        return Ok(None);
    }
    let name = name
        .filter(|n| !n.trim().is_empty())
        .unwrap_or(&volume.label);
    let made = shared::library_files(&shell.engine, &volume.address, name, report.pages)?;
    for page in &made.files {
        if let Err(e) = &page.read {
            out.say(
                format!("{}: cannot be read: {e}", page.path),
                json!({ "event": "library_unread", "path": page.path, "error": e.to_string() }),
            );
        }
    }
    let Some(document) = made.document else {
        return Err(CliError::Other(
            "no page of the volume could be fetched and read".into(),
        ));
    };
    for warning in &document.warnings {
        out.say(
            format!(
                "{}: warning, {}",
                document.source.file_name,
                warning_kind(warning)
            ),
            json!({ "event": "warning", "file": document.source.file_name, "warning": warning }),
        );
    }
    Ok(Some(vec![document.source]))
}

/// A warning's kind in words, as `run` says a file's.
fn warning_kind(warning: &kalamu_core::InputWarning) -> String {
    let value = serde_json::to_value(&warning.kind).unwrap_or_default();
    value["kind"]
        .as_str()
        .unwrap_or("warning")
        .replace('_', " ")
}

/// A library's refusal as the command line says it.
fn refused(e: IiifError) -> CliError {
    match e {
        IiifError::AddressEmpty
        | IiifError::AddressUnreadable
        | IiifError::AddressScheme
        | IiifError::AddressCredentials
        | IiifError::AddressLocal
        | IiifError::NotAManifest
        | IiifError::NoPages
        | IiifError::TooManyPages(_)
        | IiifError::NoImage => CliError::Usage(e.to_string()),
        IiifError::NotFound(_) => CliError::NotFound(e.to_string()),
        _ => CliError::Other(e.to_string()),
    }
}
