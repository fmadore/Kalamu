//! A volume's pages fetched into a folder of Kalamu's data folder, one file per canvas named
//! by its place in the manifest (`p0001.jpg`), so the files sort in the manifest's order and a
//! range chosen later finds the pages already there.
//!
//! `volume.json` beside them records each page fetched: its canvas, the address asked, its
//! fingerprint. A page whose file is there with that fingerprint is not asked again, so a
//! fetch stopped, or cut by a restart, goes on with the pages still missing. A page is written
//! under a temporary name and renamed once whole, so a page cut half-way is never taken.
//!
//! A page fetched is never replaced by another nor deleted, since the jobs made on it read its
//! file there: when the library changes the volume, a page it moved keeps its file, and a new
//! one whose name is taken has its fingerprint added to it (`p0001-9f86d081884c.jpg`).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use kalamu_core::{StopSignal, Timestamp};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ts_rs::TS;

use crate::fetch::{Library, PAGE_BYTES};
use crate::image::{Asked, ImageService, READING_EDGE};
use crate::{IiifError, Volume};

/// What to fetch: the manifest and, for each canvas chosen, what to ask.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchPlan {
    pub manifest: String,
    pub pages: Vec<PlannedPage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedPage {
    pub index: u32,
    pub canvas: String,
    pub label: String,
    pub asked: Asked,
}

impl PlannedPage {
    /// Whether a page kept is this one: of the same canvas, and of the image it has now, since
    /// many libraries name a volume's canvases by their places and give a page's to another.
    fn is(&self, kept: &Kept) -> bool {
        let same = |asked: &str| asked == kept.image || same_image(asked, &kept.image);
        kept.canvas == self.canvas
            && (same(&self.asked.url) || self.asked.fallback.as_deref().is_some_and(same))
    }
}

/// Whether two addresses ask an image service for one image, at sizes that can differ: a
/// server's limits change, and are not always read.
fn same_image(a: &str, b: &str) -> bool {
    // `{service}/full/{size}/0/{quality}.jpg`, as Kalamu asks for a page.
    let service = |address: &str| {
        let mut parts = address.rsplitn(5, '/');
        let whole = parts.nth(3) == Some("full");
        parts.next().filter(|_| whole).map(str::to_string)
    };
    service(a).is_some() && service(a) == service(b)
}

/// How far a fetch has come.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FetchProgress {
    pub done: u32,
    pub failed: u32,
    pub total: u32,
}

/// A page kept in the data folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FetchedPage {
    pub index: u32,
    pub canvas: String,
    pub label: String,
    pub path: String,
    /// The address the image was fetched from.
    pub image: String,
    pub fetched_at: Timestamp,
}

/// A page that could not be fetched, and why (an [`IiifError::code`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FailedPage {
    pub index: u32,
    pub label: String,
    pub error: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub detail: Option<String>,
}

/// What a fetch kept and what it could not, in the manifest's order.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FetchReport {
    pub pages: Vec<FetchedPage>,
    pub failed: Vec<FailedPage>,
    /// Stopped before every page was asked.
    pub stopped: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Record {
    manifest: String,
    pages: BTreeMap<u32, Kept>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Kept {
    canvas: String,
    image: String,
    file: String,
    sha256: String,
    fetched_at: Timestamp,
}

const RECORD: &str = "volume.json";

impl Record {
    /// Puts each page of `plan` already fetched at the place the manifest gives it now: a cover
    /// added at the front moves every other page, and none of them is asked again. A file is one
    /// page's only, though a manifest can name one canvas twice.
    fn follow(&mut self, plan: &FetchPlan) {
        let at_its_place = |page: &&PlannedPage| {
            let kept = self.pages.get(&page.index);
            kept.is_some_and(|kept| page.is(kept))
        };
        let (still, others): (Vec<_>, Vec<_>) = plan.pages.iter().partition(at_its_place);
        let mut taken: HashSet<&str> = still
            .iter()
            .filter_map(|page| Some(self.pages.get(&page.index)?.file.as_str()))
            .collect();
        let mut by_canvas: HashMap<&str, Vec<&Kept>> = HashMap::new();
        for kept in self.pages.values() {
            by_canvas.entry(&kept.canvas).or_default().push(kept);
        }
        let mut moved = Vec::new();
        for page in others {
            let of_canvas = by_canvas.get(page.canvas.as_str()).into_iter().flatten();
            if let Some(kept) = of_canvas
                .filter(|kept| page.is(kept) && !taken.contains(kept.file.as_str()))
                .copied()
                .next()
            {
                taken.insert(&kept.file);
                moved.push((page.index, kept.clone()));
            }
        }
        self.pages.extend(moved);
    }
}

/// The folder under `root` a manifest's pages are kept in: named by its address's fingerprint,
/// so two volumes never share one and the same volume always finds its own.
pub fn folder_for(root: &Path, manifest: &str) -> PathBuf {
    let hash = hex::encode(Sha256::digest(manifest.as_bytes()));
    root.join(&hash[..16])
}

impl FetchPlan {
    /// The pages of `volume` whose places are `indexes` (all of them when empty), each asked at
    /// the reading size; `limits`, an `info.json` read for the volume, gives the level and
    /// largest sizes of every service on the same server.
    pub fn of(volume: &Volume, indexes: &[u32], limits: Option<&ImageService>) -> Self {
        let pages = volume
            .pages
            .iter()
            .filter(|c| indexes.is_empty() || indexes.contains(&c.index))
            .filter_map(|c| {
                let image = c.image.as_ref()?;
                let full = match (image.width, image.height) {
                    (Some(w), Some(h)) => Some((w, h)),
                    _ => c.width.zip(c.height),
                };
                let asked = match &image.service {
                    Some(service) => {
                        let service = match limits {
                            Some(l) if same_server(&l.id, &service.id) => ImageService {
                                level: l.level.or(service.level),
                                max_width: l.max_width.or(service.max_width),
                                max_height: l.max_height.or(service.max_height),
                                max_area: l.max_area.or(service.max_area),
                                ..service.clone()
                            },
                            _ => service.clone(),
                        };
                        let mut asked = service.reading(full, READING_EDGE);
                        // The file the manifest names is the last resort.
                        if asked.fallback.is_none() {
                            asked.fallback = image.resource.clone().filter(|r| *r != asked.url);
                        }
                        asked
                    }
                    None => Asked {
                        url: image.resource.clone()?,
                        fallback: None,
                    },
                };
                Some(PlannedPage {
                    index: c.index,
                    canvas: c.id.clone(),
                    label: c.label.clone(),
                    asked,
                })
            })
            .collect();
        Self {
            manifest: volume.address.clone(),
            pages,
        }
    }

    /// The service whose `info.json` is read before fetching: the first page's.
    pub fn first_service(volume: &Volume, indexes: &[u32]) -> Option<ImageService> {
        volume
            .pages
            .iter()
            .filter(|c| indexes.is_empty() || indexes.contains(&c.index))
            .find_map(|c| c.image.as_ref()?.service.clone())
    }
}

fn same_server(a: &str, b: &str) -> bool {
    let host = |s: &str| {
        url::Url::parse(s)
            .ok()
            .and_then(|u| u.host_str().map(str::to_string))
    };
    host(a).is_some() && host(a) == host(b)
}

/// The extension a fetched image is kept under, from its first bytes: the kinds Kalamu reads.
fn extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        Some("png")
    } else if bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else if bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*") {
        Some("tif")
    } else {
        None
    }
}

fn sha256_of(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn read_record(folder: &Path, manifest: &str) -> Record {
    std::fs::read(folder.join(RECORD))
        .ok()
        .and_then(|b| serde_json::from_slice::<Record>(&b).ok())
        .filter(|r| r.manifest == manifest)
        .unwrap_or_else(|| Record {
            manifest: manifest.to_string(),
            pages: BTreeMap::new(),
        })
}

/// Pages fetched between two writes of the record: a volume of thousands of pages is not
/// written whole after each one. A crash loses at most this many pages' records, which are
/// then fetched again.
const RECORD_EVERY: usize = 20;

fn write_record(folder: &Path, record: &Record) -> Result<(), IiifError> {
    let json = serde_json::to_vec_pretty(record).map_err(|e| IiifError::Write(e.to_string()))?;
    let temporary = folder.join(format!("{RECORD}.part"));
    std::fs::write(&temporary, json).map_err(|e| IiifError::Write(e.to_string()))?;
    std::fs::rename(&temporary, folder.join(RECORD)).map_err(|e| IiifError::Write(e.to_string()))
}

/// A page already kept whole: its file there with the fingerprint recorded.
fn kept_whole(folder: &Path, kept: &Kept) -> bool {
    std::fs::read(folder.join(&kept.file)).is_ok_and(|b| sha256_of(&b) == kept.sha256)
}

/// The name an image fetched for the page at `index` is kept under: the file it had when that
/// one was lost or damaged since (`before`, what the record says of the page); else its place,
/// unless another image is there.
fn name_for(folder: &Path, index: u32, ext: &str, sha256: &str, before: Option<&Kept>) -> String {
    if let Some(before) = before.filter(|kept| kept.sha256 == sha256) {
        return before.file.clone();
    }
    let place = format!("p{index:04}.{ext}");
    let free = match std::fs::read(folder.join(&place)) {
        Ok(there) => sha256_of(&there) == sha256,
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    };
    if free {
        return place;
    }
    format!("p{index:04}-{}.{ext}", &sha256[..12])
}

/// Fetches the plan's pages into `folder`, a few at a time, keeping those already there,
/// telling `progress` after each page. Stops asking new pages once `stop` is raised.
pub async fn fetch(
    library: &Library,
    plan: &FetchPlan,
    folder: &Path,
    stop: &StopSignal,
    progress: impl Fn(FetchProgress) + Send + Sync + 'static,
) -> Result<FetchReport, IiifError> {
    std::fs::create_dir_all(folder).map_err(|e| IiifError::Write(e.to_string()))?;
    let mut record = read_record(folder, &plan.manifest);
    record.follow(plan);
    let record = Arc::new(Mutex::new(record));
    // Pages kept since the record was last written.
    let unsaved = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let total = plan.pages.len() as u32;
    let counts = Arc::new(Mutex::new(FetchProgress {
        done: 0,
        failed: 0,
        total,
    }));
    let progress = Arc::new(progress);
    progress(FetchProgress {
        done: 0,
        failed: 0,
        total,
    });
    let mut tasks = tokio::task::JoinSet::new();
    for page in plan.pages.clone() {
        let (library, record, unsaved, counts, progress, stop) = (
            library.clone(),
            record.clone(),
            unsaved.clone(),
            counts.clone(),
            progress.clone(),
            stop.clone(),
        );
        let folder = folder.to_path_buf();
        tasks.spawn(async move {
            let outcome = one_page(&library, &page, &folder, &record, &unsaved, &stop).await;
            let snapshot = {
                let mut c = counts.lock().unwrap_or_else(|p| p.into_inner());
                match &outcome {
                    Ok(_) => c.done += 1,
                    Err(IiifError::Stopped) => {}
                    Err(_) => c.failed += 1,
                }
                c.clone()
            };
            progress(snapshot);
            (page, outcome)
        });
    }
    let mut report = FetchReport::default();
    while let Some(joined) = tasks.join_next().await {
        let Ok((page, outcome)) = joined else {
            continue;
        };
        match outcome {
            Ok(fetched) => report.pages.push(fetched),
            Err(IiifError::Stopped) => report.stopped = true,
            Err(e) => report.failed.push(FailedPage {
                index: page.index,
                label: page.label.clone(),
                error: e.code().to_string(),
                detail: e.detail(),
            }),
        }
    }
    // What was kept since the last write, whether the fetch ended, failed in part or stopped.
    if unsaved.load(std::sync::atomic::Ordering::SeqCst) > 0 {
        write_record(folder, &record.lock().unwrap_or_else(|p| p.into_inner()))?;
    }
    report.pages.sort_by_key(|p| p.index);
    report.failed.sort_by_key(|p| p.index);
    Ok(report)
}

async fn one_page(
    library: &Library,
    page: &PlannedPage,
    folder: &Path,
    record: &Mutex<Record>,
    unsaved: &std::sync::atomic::AtomicUsize,
    stop: &StopSignal,
) -> Result<FetchedPage, IiifError> {
    let before = record
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .pages
        .get(&page.index)
        .filter(|kept| page.is(kept))
        .cloned();
    if let Some(kept) = before.as_ref().filter(|kept| kept_whole(folder, kept)) {
        return Ok(FetchedPage {
            index: page.index,
            canvas: page.canvas.clone(),
            label: page.label.clone(),
            path: folder.join(&kept.file).display().to_string(),
            image: kept.image.clone(),
            fetched_at: kept.fetched_at,
        });
    }
    if stop.is_stopped() {
        return Err(IiifError::Stopped);
    }
    let (address, fetched) = match ask(library, &page.asked.url, stop).await {
        Ok(fetched) => (page.asked.url.clone(), fetched),
        // A size the server refused: the whole image, once.
        Err(IiifError::Failed(_) | IiifError::NotFound(_) | IiifError::NotAnImage(_))
            if page.asked.fallback.is_some() =>
        {
            if stop.is_stopped() {
                return Err(IiifError::Stopped);
            }
            let fallback = page.asked.fallback.clone().unwrap_or_default();
            let fetched = ask(library, &fallback, stop).await?;
            (fallback, fetched)
        }
        Err(e) => return Err(e),
    };
    let (bytes, ext) = fetched;
    let sha256 = sha256_of(&bytes);
    let file = name_for(folder, page.index, ext, &sha256, before.as_ref());
    let temporary = folder.join(format!("{file}.part"));
    std::fs::write(&temporary, &bytes).map_err(|e| IiifError::Write(e.to_string()))?;
    std::fs::rename(&temporary, folder.join(&file)).map_err(|e| IiifError::Write(e.to_string()))?;
    let kept = Kept {
        canvas: page.canvas.clone(),
        image: address.clone(),
        file: file.clone(),
        sha256,
        fetched_at: Timestamp::now(),
    };
    {
        let mut record = record.lock().unwrap_or_else(|p| p.into_inner());
        record.pages.insert(page.index, kept.clone());
        let since = unsaved.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        if since >= RECORD_EVERY {
            write_record(folder, &record)?;
            unsaved.store(0, std::sync::atomic::Ordering::SeqCst);
        }
    }
    Ok(FetchedPage {
        index: page.index,
        canvas: page.canvas.clone(),
        label: page.label.clone(),
        path: folder.join(&file).display().to_string(),
        image: address,
        fetched_at: kept.fetched_at,
    })
}

/// An image at `address`, with the extension its bytes call for; refused when it is no image
/// Kalamu reads. Given up once `stop` is raised while it waits for its turn.
async fn ask(
    library: &Library,
    address: &str,
    stop: &StopSignal,
) -> Result<(Vec<u8>, &'static str), IiifError> {
    let url = library.address(address)?;
    let fetched = library.get_unless_stopped(&url, PAGE_BYTES, stop).await?;
    match extension(&fetched.bytes) {
        Some(ext) => Ok((fetched.bytes, ext)),
        None => Err(IiifError::NotAnImage(
            fetched
                .content_type
                .unwrap_or_else(|| "unknown".to_string()),
        )),
    }
}

#[cfg(test)]
#[path = "volume/tests.rs"]
mod tests;
