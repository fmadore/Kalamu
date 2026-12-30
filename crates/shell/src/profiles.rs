//! Export profiles, the columns of a project's descriptions export saved for reuse, as both
//! shells keep and share them: the library in the data folder, a profile written as a template
//! another Kalamu imports, and one imported from such a file.

use std::path::{Path, PathBuf};

use kalamu_prompts::{ProfileLibrary, PromptError};

/// The library's folder in the data folder.
pub const FOLDER: &str = "export-profiles";

/// The saved profiles of the data folder `data`.
pub fn open(data: &Path) -> Result<ProfileLibrary, PromptError> {
    ProfileLibrary::open(&data.join(FOLDER))
}

/// Why a profile was not shared or imported.
#[derive(Debug)]
pub enum NotShared {
    /// The library refused: no such profile, or a file that holds none.
    Library(PromptError),
    /// The file could not be read or written.
    File(std::io::Error),
}

/// Writes the profile `id` at `path` as `.json`, a template another Kalamu imports, its fixed
/// texts only when `fixed_texts`. Returns the file written.
pub fn share(
    library: &ProfileLibrary,
    id: &str,
    fixed_texts: bool,
    path: &Path,
) -> Result<PathBuf, NotShared> {
    let json = library
        .file(id, fixed_texts, env!("CARGO_PKG_VERSION"))
        .map_err(NotShared::Library)?;
    let path = path.with_extension("json");
    super::exports::write_whole(&path, json.as_bytes()).map_err(NotShared::File)?;
    Ok(path)
}

/// Adds the profile a shared file at `path` holds, under a name not yet taken.
pub fn import(
    library: &mut ProfileLibrary,
    path: &Path,
) -> Result<kalamu_core::ExportProfile, NotShared> {
    let json = super::exports::read_whole(path).map_err(NotShared::File)?;
    library.import(&json).map_err(NotShared::Library)
}
