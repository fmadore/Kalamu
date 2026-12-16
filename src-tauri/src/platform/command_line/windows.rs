//! Windows: the installer puts `kalamu-cli.exe` in a folder of its own, `cli` in the app's
//! folder, and Settings adds that folder to the researcher's own `PATH`
//! (`HKEY_CURRENT_USER\Environment`), never the machine's, with no elevation; taking it out
//! removes that entry alone. Windows is then told the environment changed, so terminals opened
//! afterwards find the program.

use std::path::PathBuf;

use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_SUCCESS};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_EXPAND_SZ, REG_SZ, REG_VALUE_TYPE,
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
};

use super::{CommandLine, CommandLineAbsent, CommandLineReach, PROGRAM, Refused, path_list};

/// The folder of its own the installer puts the command line in, inside the app's.
const FOLDER: &str = "cli";

/// The command line's folder, when this copy carries it.
fn folder() -> Option<PathBuf> {
    let folder = super::app_executable()?.parent()?.join(FOLDER);
    folder.join(PROGRAM).is_file().then_some(folder)
}

/// The command line in this copy, and whether its folder is on the researcher's `PATH`.
pub fn state() -> CommandLine {
    // The Store's package carries no command line: an execution alias would be its way to a
    // terminal, which it does not have yet.
    if crate::platform::updated_by_store() {
        return CommandLine::Absent {
            why: CommandLineAbsent::Store,
        };
    }
    let Some(folder) = folder() else {
        return CommandLine::Absent {
            why: CommandLineAbsent::Development,
        };
    };
    let at = folder.display().to_string();
    let added = user_path()
        .ok()
        .flatten()
        .is_some_and(|path| path_list::holds(&path.text, &folder));
    CommandLine::Here {
        program: folder.join(PROGRAM).display().to_string(),
        reach: if added {
            CommandLineReach::Added {
                at,
                password: false,
            }
        } else {
            CommandLineReach::Addable {
                at,
                password: false,
            }
        },
    }
}

/// Adds the command line's folder at the end of the researcher's `PATH`. `_prompt` is macOS's.
pub fn put(_prompt: &str) -> Result<(), Refused> {
    let folder = folder().ok_or(Refused::Unavailable)?;
    if crate::platform::updated_by_store() {
        return Err(Refused::Unavailable);
    }
    let found = user_path().map_err(system)?;
    let (text, kind) = found.map_or((String::new(), REG_EXPAND_SZ), |p| (p.text, p.kind));
    if let Some(next) = path_list::with(&text, &folder) {
        set_user_path(&next, kind).map_err(system)?;
        announce();
    }
    Ok(())
}

/// Takes the command line's folder out of the researcher's `PATH`, every other entry kept.
pub fn take(_prompt: &str) -> Result<(), Refused> {
    let folder = folder().ok_or(Refused::Unavailable)?;
    let Some(found) = user_path().map_err(system)? else {
        return Ok(());
    };
    if let Some(next) = path_list::without(&found.text, &folder) {
        set_user_path(&next, found.kind).map_err(system)?;
        announce();
    }
    Ok(())
}

fn system(e: std::io::Error) -> Refused {
    Refused::System(e.to_string())
}

/// The researcher's own `PATH` as the registry holds it: its entries unexpanded, and its kind.
struct UserPath {
    text: String,
    kind: REG_VALUE_TYPE,
}

/// The key of the researcher's environment, closed when dropped.
struct Key(HKEY);

const ENVIRONMENT: &str = "Environment";
const PATH: &str = "Path";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn failed(code: u32) -> std::io::Error {
    // A WIN32_ERROR is a system error code, which `io::Error` words.
    std::io::Error::from_raw_os_error(i32::try_from(code).unwrap_or(i32::MAX))
}

// The crate denies unsafe code; these registry calls are the exception, since every call to the
// system's own API through windows-sys is unsafe.
#[allow(unsafe_code)]
impl Key {
    fn open() -> std::io::Result<Self> {
        let name = wide(ENVIRONMENT);
        let mut key: HKEY = std::ptr::null_mut();
        // SAFETY: `name` is a NUL-ended UTF-16 string alive for the call, and `key` a live
        // local the system writes the opened key to.
        let code = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                name.as_ptr(),
                0,
                KEY_READ | KEY_SET_VALUE,
                &raw mut key,
            )
        };
        if code != ERROR_SUCCESS {
            return Err(failed(code));
        }
        Ok(Self(key))
    }

    /// The value `Path`, unexpanded, or `None` when the researcher has none.
    fn read(&self) -> std::io::Result<Option<UserPath>> {
        let name = wide(PATH);
        let mut kind: REG_VALUE_TYPE = 0;
        let mut size: u32 = 0;
        // Asked twice at most: the size first, then the value; once more if it grew between.
        for _ in 0..3 {
            let mut buffer = vec![0u16; (size as usize).div_ceil(2)];
            let data = if buffer.is_empty() {
                std::ptr::null_mut()
            } else {
                buffer.as_mut_ptr().cast::<u8>()
            };
            // SAFETY: `name` is NUL-ended and alive; `data` is null (asking the size) or
            // `buffer`, which holds `size` bytes; `kind` and `size` are live locals.
            let code = unsafe {
                RegQueryValueExW(
                    self.0,
                    name.as_ptr(),
                    std::ptr::null(),
                    &raw mut kind,
                    data,
                    &raw mut size,
                )
            };
            match code {
                ERROR_FILE_NOT_FOUND => return Ok(None),
                ERROR_MORE_DATA => {}
                ERROR_SUCCESS if data.is_null() && size > 0 => {}
                ERROR_SUCCESS => {
                    if kind != REG_EXPAND_SZ && kind != REG_SZ {
                        return Err(std::io::Error::other(
                            "the user's Path is not text; it is left as it is",
                        ));
                    }
                    buffer.truncate((size as usize) / 2);
                    while buffer.last() == Some(&0) {
                        buffer.pop();
                    }
                    // Text that is not valid UTF-16 is refused rather than written back changed.
                    let text = String::from_utf16(&buffer).map_err(std::io::Error::other)?;
                    return Ok(Some(UserPath { text, kind }));
                }
                code => return Err(failed(code)),
            }
        }
        Err(std::io::Error::other(
            "the user's Path kept changing while it was read",
        ))
    }

    fn write(&self, text: &str, kind: REG_VALUE_TYPE) -> std::io::Result<()> {
        let name = wide(PATH);
        let value = wide(text);
        let bytes = u32::try_from(value.len() * 2).map_err(std::io::Error::other)?;
        // SAFETY: `name` and `value` are NUL-ended UTF-16 strings alive for the call, and
        // `bytes` is `value`'s length in bytes, its NUL included, as a string value needs.
        let code = unsafe {
            RegSetValueExW(
                self.0,
                name.as_ptr(),
                0,
                kind,
                value.as_ptr().cast::<u8>(),
                bytes,
            )
        };
        if code != ERROR_SUCCESS {
            return Err(failed(code));
        }
        Ok(())
    }
}

#[allow(unsafe_code)]
impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: the key is open and owned by this value alone.
        unsafe { RegCloseKey(self.0) };
    }
}

fn user_path() -> std::io::Result<Option<UserPath>> {
    Key::open()?.read()
}

fn set_user_path(text: &str, kind: REG_VALUE_TYPE) -> std::io::Result<()> {
    tracing::info!("the command line's folder put on or taken off the user's PATH");
    Key::open()?.write(text, kind)
}

/// Tells the windows open (File Explorer first, which starts new terminals) that the environment
/// changed, as Windows' own dialog does; a window that does not answer is not waited for.
#[allow(unsafe_code)]
fn announce() {
    let what = wide(ENVIRONMENT);
    let mut answer: usize = 0;
    // SAFETY: `what` is a NUL-ended UTF-16 string alive for the call, which `WM_SETTINGCHANGE`
    // takes as its `lParam`; `answer` is a live local.
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            what.as_ptr() as isize,
            SMTO_ABORTIFHUNG,
            5_000,
            &raw mut answer,
        );
    }
}
