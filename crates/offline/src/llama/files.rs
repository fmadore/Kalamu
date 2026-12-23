//! What a run reads from disk: the page image, in a folder of its own in the scratch folder,
//! deleted afterwards, and swept at start-up when a crash left it.

use std::path::{Path, PathBuf};

use kalamu_core::ProviderError;

/// The names of the folders a run's files are written in, inside the scratch folder: only
/// folders with these names are swept from it. The first held a text's files, which no run
/// writes since texts are sent to the server: still swept, for what an earlier version left.
const SCRATCH_PREFIXES: [&str; 2] = ["kalamu-text-", PAGE_PREFIX];
const PAGE_PREFIX: &str = "kalamu-page-";

/// A folder of its own for one run's files, in `root` (the app's scratch folder, or the
/// system's temporary folder when there is none), deleted when dropped.
fn scratch_dir(root: &Path, prefix: &str) -> std::io::Result<tempfile::TempDir> {
    let builder = {
        let mut builder = tempfile::Builder::new();
        builder.prefix(prefix);
        builder
    };
    if root.as_os_str().is_empty() {
        builder.tempdir()
    } else {
        std::fs::create_dir_all(root)?;
        builder.tempdir_in(root)
    }
}

/// Deletes what runs left in the scratch folder when the app was killed or crashed before it
/// could delete their files: the page images and a text's instructions and contents, the
/// researcher's material. Only the folders runs make are touched, so a wrong root deletes
/// nothing else. Called once, before any run.
pub(crate) fn sweep_scratch(root: &Path) {
    if root.as_os_str().is_empty() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    let mut swept = 0;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let ours = SCRATCH_PREFIXES
            .iter()
            .any(|prefix| name.to_string_lossy().starts_with(prefix));
        if ours
            && entry.file_type().is_ok_and(|t| t.is_dir())
            && std::fs::remove_dir_all(entry.path()).is_ok()
        {
            swept += 1;
        }
    }
    if swept > 0 {
        tracing::info!(swept, "files of interrupted offline runs deleted");
    }
}

/// A page written where the program can read it, deleted afterwards.
pub struct PageFile {
    _dir: tempfile::TempDir,
    path: PathBuf,
}

impl PageFile {
    /// Writes the page in a folder of its own in `root`, the app's scratch folder.
    pub fn write(root: &Path, bytes: &[u8], extension: &str) -> Result<Self, ProviderError> {
        let dir = scratch_dir(root, PAGE_PREFIX)
            .map_err(|e| ProviderError::Other(format!("Could not write the page image: {e}")))?;
        let path = dir.path().join(format!("page.{extension}"));
        std::fs::write(&path, bytes)
            .map_err(|e| ProviderError::Other(format!("Could not write the page image: {e}")))?;
        Ok(Self { _dir: dir, path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// The size a model reads a picture at best. A model trained on whole pages of one size reads a
/// smaller scan badly until it is made larger, which adds no detail but gives each letter the
/// pixels it learnt letters at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageSize {
    /// No larger than this on its longest side, in pixels.
    Longest(u32),
    /// A whole page at this many pixels in all, made larger or smaller; a line or a small cutting
    /// is never made larger.
    Page(u32),
    /// At least the first number of pixels in all, though never more than twice as wide, and at
    /// most the second.
    Between(u32, u32),
}

/// The most a picture is widened: past it, letters are only blurred.
const WIDENED_AT_MOST: f64 = 2.0;
/// A whole page is no more than twice as long as it is wide, and no narrower than this, in
/// pixels: a narrower picture is a line, or a cutting whose letters are large enough already.
const PAGE_NARROWEST: u32 = 450;

impl PageSize {
    /// The size a picture of `width` by `height` is sent at; `None` to send it as it is.
    fn of(self, width: u32, height: u32) -> Option<(u32, u32)> {
        let (short, long) = (width.min(height).max(1), width.max(height).max(1));
        let pixels = u64::from(short) * u64::from(long);
        let to = |wanted: u32| (f64::from(wanted) / pixels as f64).sqrt();
        let factor = match self {
            Self::Longest(side) if long > side => f64::from(side) / f64::from(long),
            Self::Page(wanted) if pixels > u64::from(wanted) => to(wanted),
            Self::Page(wanted) if long <= 2 * short && short >= PAGE_NARROWEST => to(wanted),
            Self::Between(_, most) if pixels > u64::from(most) => to(most),
            Self::Between(least, _) if pixels < u64::from(least) => to(least).min(WIDENED_AT_MOST),
            _ => return None,
        };
        let side = |n: u32| (f64::from(n) * factor).round().max(1.0) as u32;
        let size = (side(width), side(height));
        (size != (width, height)).then_some(size)
    }
}

/// The page as the model should see it: no larger than `max_side` on its longest side, as PNG,
/// or the original bytes when they are small enough already.
pub fn page_image(
    bytes: &[u8],
    mime: &str,
    max_side: u32,
) -> Result<(Vec<u8>, &'static str), ProviderError> {
    page_image_at(bytes, mime, PageSize::Longest(max_side))
}

/// The page at the size the model reads best, as PNG, or the original bytes at that size already.
pub fn page_image_at(
    bytes: &[u8],
    mime: &str,
    size: PageSize,
) -> Result<(Vec<u8>, &'static str), ProviderError> {
    let unreadable =
        |e: String| ProviderError::InvalidRequest(format!("The page image is unreadable: {e}"));
    // Its size is in its header: a page small enough already is sent as it is, never decoded.
    let (width, height) = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| unreadable(e.to_string()))?
        .into_dimensions()
        .map_err(|e| unreadable(e.to_string()))?;
    let Some((width, height)) = size.of(width, height) else {
        let extension = if mime == "image/png" { "png" } else { "jpg" };
        return Ok((bytes.to_vec(), extension));
    };
    let image = image::load_from_memory(bytes).map_err(|e| unreadable(e.to_string()))?;
    let resized = image.resize_exact(width, height, image::imageops::FilterType::Lanczos3);
    let mut png = std::io::Cursor::new(Vec::new());
    resized
        .write_to(&mut png, image::ImageFormat::Png)
        .map_err(|e| ProviderError::Other(format!("Could not prepare the page image: {e}")))?;
    Ok((png.into_inner(), "png"))
}
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// A page small enough is told by its header alone and sent as it is; only one that must
    /// be made smaller is decoded.
    #[test]
    fn a_page_small_enough_is_sent_as_it_is_without_being_decoded() {
        let page = image::DynamicImage::new_luma8(64, 48);
        let mut png = std::io::Cursor::new(Vec::new());
        page.write_to(&mut png, image::ImageFormat::Png).unwrap();
        let png = png.into_inner();
        // Cut short inside its pixels: enough to know its size, not to decode it.
        let head = &png[..png.len() - 20];
        assert!(image::load_from_memory(head).is_err());
        let (same, extension) = page_image(head, "image/png", 64).unwrap();
        assert_eq!((same.as_slice(), extension), (head, "png"));
        // Too large: decoded, so a damaged one is refused in words.
        let Err(ProviderError::InvalidRequest(message)) = page_image(head, "image/png", 32) else {
            panic!("a damaged page cannot be resized");
        };
        assert!(message.contains("unreadable"), "{message}");
        let (small, extension) = page_image(&png, "image/png", 32).unwrap();
        let small = image::load_from_memory(&small).unwrap();
        assert_eq!((small.width(), small.height(), extension), (32, 24, "png"));
        assert!(matches!(
            page_image(b"not a picture", "image/png", 32),
            Err(ProviderError::InvalidRequest(_))
        ));
    }

    /// Each model gets the size it was trained at; what is right already is sent as it is.
    #[test]
    fn a_picture_is_sent_at_the_size_its_model_reads() {
        let longest = PageSize::Longest(1540);
        assert_eq!(longest.of(3000, 2000), Some((1540, 1027)));
        assert_eq!(longest.of(1540, 900), None);
        // A small scan of a page is made larger, whatever its size; a line never is.
        let page = PageSize::Page(2_400_000);
        assert_eq!(page.of(612, 792), Some((1362, 1762)));
        assert_eq!(page.of(2400, 3200), Some((1342, 1789)));
        assert_eq!(page.of(1200, 90), None);
        assert_eq!(page.of(440, 600), None);
        assert_eq!(page.of(12_000, 800), Some((6000, 400)));
        // Letters too small to read are made larger, twice as wide at most.
        let between = PageSize::Between(1_600_000, 2_400_000);
        assert_eq!(between.of(400, 200), Some((800, 400)));
        assert_eq!(between.of(1000, 1000), Some((1265, 1265)));
        assert_eq!(between.of(1500, 1200), None);
        assert_eq!(between.of(3000, 2000), Some((1897, 1265)));
    }

    #[test]
    fn run_files_go_in_the_scratch_folder_and_what_a_crash_left_is_swept() {
        let root = tempfile::tempdir().unwrap();
        let scratch = root.path().join("offline-scratch");
        let page = PageFile::write(&scratch, b"png", "png").unwrap();
        assert!(page.path().starts_with(&scratch));
        // A text's folder, as an earlier version left it.
        std::fs::create_dir(scratch.join("kalamu-text-abc")).unwrap();
        // As a kill leaves them: never dropped.
        std::mem::forget(page);
        // Something else in the folder is not the sweep's to delete.
        std::fs::write(scratch.join("notes.txt"), b"kept").unwrap();
        std::fs::create_dir(scratch.join("kept")).unwrap();
        assert_eq!(std::fs::read_dir(&scratch).unwrap().count(), 4);
        sweep_scratch(&scratch);
        let mut left: Vec<String> = std::fs::read_dir(&scratch)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(left, ["kept", "notes.txt"]);
        // No root: the system's temporary folder, never swept.
        sweep_scratch(Path::new(""));
        let page = PageFile::write(Path::new(""), b"png", "png").unwrap();
        assert!(page.path().starts_with(std::env::temp_dir()));
    }
}
