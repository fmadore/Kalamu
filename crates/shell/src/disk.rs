//! The room on a disk, asked before work that writes much (#288): a project file saved or
//! opened, an export, a download. Shared by both shells so that each refuses the same work.

use std::path::Path;

/// The free space on the disk that holds `path`, as the system says it.
pub fn free_space(path: &Path) -> std::io::Result<u64> {
    fs4::available_space(path)
}

/// Refuses work that needs `needed` bytes on the disk that holds `path` when that disk has
/// less free (#288). A file or folder not made yet is on the disk of the nearest folder above it
/// that exists; a disk that cannot say lets the work go, and a full disk is then told by the
/// write itself.
pub fn room_at(path: &Path, needed: u64) -> Result<(), kalamu_core::disk::TooLittleRoom> {
    let Some(there) = path
        .ancestors()
        .find(|p| !p.as_os_str().is_empty() && p.is_dir())
    else {
        return Ok(());
    };
    match free_space(there) {
        Ok(free) => kalamu_core::disk::room(free, needed).inspect_err(|_| {
            tracing::warn!(folder = %there.display(), free, needed, "too little room for the work asked");
        }),
        Err(_) => Ok(()),
    }
}
