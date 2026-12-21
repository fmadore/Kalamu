//! Windows: WebView2 (Chromium) plays the review's recordings, Notepad opens JSON files, and the
//! window closes as Windows apps do, with the notification-area icon keeping running jobs.

use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::{Mutex, OnceLock, PoisonError};

use kalamu_media::Playback;
use tauri::image::Image;
use tauri::utils::config::AppDirectoriesOverride;
use tauri::{App, AppHandle, RunEvent};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_INSUFFICIENT_BUFFER, ERROR_INVALID_FUNCTION, ERROR_NOT_SUPPORTED,
    ERROR_SUCCESS, HANDLE, INVALID_HANDLE_VALUE, LocalFree,
};
use windows_sys::Win32::Security::Authorization::{
    EXPLICIT_ACCESS_W, GRANT_ACCESS, NO_MULTIPLE_TRUSTEE, SE_FILE_OBJECT, SetEntriesInAclW,
    SetNamedSecurityInfoW, TRUSTEE_IS_SID, TRUSTEE_IS_USER, TRUSTEE_W,
};
use windows_sys::Win32::Security::{
    ACL, DACL_SECURITY_INFORMATION, GetTokenInformation, NO_INHERITANCE,
    PROTECTED_DACL_SECURITY_INFORMATION, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::FILE_ALL_ACCESS;
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};
use windows_sys::Win32::System::Power::{
    PowerClearRequest, PowerCreateRequest, PowerRequestSystemRequired, PowerSetRequest,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, OpenProcessToken, POWER_REQUEST_CONTEXT_SIMPLE_STRING, REASON_CONTEXT,
    REASON_CONTEXT_0,
};

use super::Moved;
use crate::grants::Access;
use crate::start_failure::Webview;
use kalamu_shell::folders;

/// The app a job's JSON files open in: Windows often has none for them, and every PC has
/// Notepad.
pub const JSON_APP: Option<&str> = Some("notepad");

/// Closing the window ends the app when no job runs, as on any Windows app.
pub const CLOSE_HIDES_WINDOW: bool = false;

/// A left click on the notification-area icon opens the window, as Windows users expect; the
/// menu is on right click.
pub const TRAY_MENU_ON_LEFT_CLICK: bool = false;

/// The notification area shows icons in colour: the tray uses the bundle icon, as the taskbar
/// does.
pub const TRAY_TEMPLATE: Option<Image<'static>> = None;

/// What the review view's player (Chromium, in WebView2) plays.
pub const PLAYBACK: Playback = Playback::CHROMIUM;

/// What draws the window, named when it cannot be made: WebView2, which may be missing or
/// damaged.
pub const WEBVIEW: Webview = Webview::WebView2;

/// Why the window cannot be made, asked before Tauri is: WebView2 not found. Tauri asks the
/// same question when it makes the window and answers with an English message of its own, then
/// ends the app; asked first, the answer goes through Kalamu's message, which says what to do in
/// the researcher's language and names the logs folder. Asked of WebView2's own loader, as Tauri
/// asks it, so `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` counts as it does there. `None` when found.
pub fn webview_missing() -> Option<String> {
    missing(tauri::webview_version())
}

/// The failure's detail, when the loader found no WebView2.
fn missing<E: std::fmt::Display>(found: Result<String, E>) -> Option<String> {
    found
        .err()
        .map(|e| format!("the WebView2 Runtime was not found ({e})"))
}

/// Where Tauri keeps the app's data and WebView2's (the folder itself) and its logs (`logs`
/// inside it), after moving an earlier data folder there once.
///
/// Runs before Tauri builds the window, since WebView2 creates its data as soon as the window
/// exists.
pub fn data_folder() -> (AppDirectoriesOverride, Moved) {
    let Some(usual) = folders::usual() else {
        let folder = PathBuf::from("$LOCALDATA").join(folders::DATA_FOLDER);
        return (AppDirectoriesOverride::Root(folder), Moved::Nothing);
    };
    let (folder, moved) = super::settle(usual.data, &usual.earlier);
    (AppDirectoriesOverride::Root(folder), moved)
}

/// A folder of the app's as File Explorer finds it. The Store's package keeps what the app
/// writes to `%LOCALAPPDATA%` in its own folder, `Packages\<family>\LocalCache\Local`, so the
/// path the app uses is not where the researcher would look; the installer's app is.
pub fn shown_path(path: &Path) -> PathBuf {
    let family = std::env::current_exe()
        .ok()
        .and_then(|exe| folders::package_family(&exe));
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    match (family, local) {
        (Some(family), Some(local)) => path.strip_prefix(&local).map_or_else(
            |_| path.to_path_buf(),
            |rest| {
                local
                    .join("Packages")
                    .join(family)
                    .join("LocalCache")
                    .join("Local")
                    .join(rest)
            },
        ),
        _ => path.to_path_buf(),
    }
}

/// Whether a store keeps this copy up to date: the Microsoft Store's package, known by where it
/// runs. It must not offer updates of its own; the installer's copy is told of a new release.
pub fn updated_by_store() -> bool {
    folders::updated_by_store()
}

/// Where this copy came from, in the bug form's words, for the diagnostics file.
pub fn copy_source() -> &'static str {
    if updated_by_store() {
        "Microsoft Store"
    } else {
        "installer"
    }
}

/// Nothing to add: Windows apps have no application menu.
pub fn init(_app: &mut App) -> tauri::Result<()> {
    Ok(())
}

/// No run event is Windows-only: the programs the app started end with it through their job
/// ([`keep_children`]), however it ends.
pub fn on_run_event(_app: &AppHandle, _event: RunEvent) {}

/// Every program the app starts (FFmpeg and ffprobe, llama.cpp, the Whisper helper) is put in
/// one Job Object that ends them all when it closes. The app holds the job's only handle until
/// its process ends, and Windows closes it then however the process ended: a second Quit, a
/// crash, Task Manager.
///
/// Each program is put in the job as it starts, rather than the app's own process at start-up
/// (which every child would then inherit): the opener starts the browser, File Explorer or
/// Notepad from inside the app's process (`ShellExecuteExW`), and those must outlive it; so
/// must WebView2's own processes go on as WebView2 decides. Nesting is allowed since Windows
/// 8, so the Microsoft Store's package, whose processes already run in a job, and `tauri dev`
/// work the same.
pub fn keep_children() {
    kalamu_media::program::keep_with(kalamu_media::program::Keeper {
        adopt: |child| {
            let Some(job) = job() else { return };
            if !job.assign(child) {
                tracing::warn!(
                    error = %std::io::Error::last_os_error(),
                    "a program the app started is not in its job: it may outlive the app"
                );
            }
        },
        // A job holds processes, not ids: nothing to forget.
        release: |_| {},
    });
}

/// The job of the programs the app starts, made with the first of them (when logging has
/// started, so a refusal is logged) and kept open until the process ends.
fn job() -> Option<&'static Job> {
    static JOB: OnceLock<Option<Job>> = OnceLock::new();
    JOB.get_or_init(|| {
        let job = Job::new();
        if job.is_none() {
            tracing::warn!(
                error = %std::io::Error::last_os_error(),
                "no job for the programs the app starts: they may outlive it"
            );
        }
        job
    })
    .as_ref()
}

/// A Job Object that ends its processes when its last handle closes.
struct Job(HANDLE);

// SAFETY: a kernel handle may be used and closed from any thread.
#[allow(unsafe_code)]
unsafe impl Send for Job {}
// SAFETY: as above; the job is only assigned to, which Windows serialises.
#[allow(unsafe_code)]
unsafe impl Sync for Job {}

// The crate denies unsafe code; these Job Object calls are the exception, since every call to
// the system's own API through windows-sys is unsafe.
#[allow(unsafe_code)]
impl Job {
    /// A new job with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, or `None` if Windows refused it.
    /// Its handle is not inheritable, so no program started from the app keeps it open.
    fn new() -> Option<Self> {
        // SAFETY: no security attributes (a handle that is not inherited) and no name.
        let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if handle.is_null() {
            return None;
        }
        let job = Self(handle);
        // SAFETY: a plain structure of numbers, for which zero is a valid value.
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let size = u32::try_from(std::mem::size_of_val(&limits)).ok()?;
        // SAFETY: `limits` lives for the whole call and `size` is its size.
        let set = unsafe {
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size,
            )
        };
        (set != 0).then_some(job)
    }

    /// Puts a running program in the job; `false` if Windows refused.
    fn assign(&self, child: &Child) -> bool {
        // SAFETY: both handles are open: the job's until it is dropped, the child's while
        // `child` is borrowed.
        unsafe { AssignProcessToJobObject(self.0, child.as_raw_handle()) != 0 }
    }
}

#[allow(unsafe_code)]
impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: the handle is open and owned by this value alone.
        unsafe { CloseHandle(self.0) };
    }
}

/// Whether a keychain error means there is no keychain to keep keys in: never on Windows, whose
/// Credential Manager every account has.
pub fn keychain_missing(_error: &keyring::Error) -> bool {
    false
}

/// Nothing beyond the window itself to bring back.
pub fn show_app(_app: &AppHandle) {}

/// The folders in the data folder that are the window's own data, left behind when the data
/// folder is moved: WebView2's, which it holds open while the window exists. The interface's
/// conveniences kept there (panes, sorting) start afresh in the new folder.
pub const WEBVIEW_DATA: &[&str] = &["EBWebView"];

/// No sandbox: every path stays reachable, so nothing is kept. The Microsoft Store's package
/// is a full-trust app, which may read and write wherever the researcher can.
pub fn access() -> Access {
    Access {
        sandboxed: false,
        bookmark: |_| None,
        open: |_| None,
    }
}

/// Keeps the computer from going to sleep while `on` (a job runs at once), and lets it sleep
/// again when off, through a power request that names Kalamu (`powercfg /requests` lists it).
/// The screen may still turn off. A request Windows refuses is logged and changes nothing else.
pub fn keep_awake(on: bool) {
    static REQUEST: Mutex<Option<PowerRequest>> = Mutex::new(None);
    let mut held = REQUEST.lock().unwrap_or_else(PoisonError::into_inner);
    if on && held.is_none() {
        *held = PowerRequest::new();
        if held.is_none() {
            tracing::warn!(
                error = %std::io::Error::last_os_error(),
                "the computer may sleep while a job runs"
            );
        }
    } else if !on {
        // Dropped: cleared and closed.
        *held = None;
    }
}

/// A power request keeping the system awake, cleared and closed when dropped.
struct PowerRequest(HANDLE);

// SAFETY: a kernel handle may be used and closed from any thread.
#[allow(unsafe_code)]
unsafe impl Send for PowerRequest {}

// The crate denies unsafe code; these power calls are the exception, as the Job Object's are.
#[allow(unsafe_code)]
impl PowerRequest {
    fn new() -> Option<Self> {
        let mut reason: Vec<u16> = "Kalamu is running a job"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let context = REASON_CONTEXT {
            // POWER_REQUEST_CONTEXT_VERSION, which windows-sys keeps in another module.
            Version: 0,
            Flags: POWER_REQUEST_CONTEXT_SIMPLE_STRING,
            Reason: REASON_CONTEXT_0 {
                SimpleReasonString: reason.as_mut_ptr(),
            },
        };
        // SAFETY: `context` and the string it points to live for the whole call, which copies
        // what it keeps.
        let handle = unsafe { PowerCreateRequest(&context) };
        if handle.is_null() || handle == INVALID_HANDLE_VALUE {
            return None;
        }
        let request = Self(handle);
        // SAFETY: the handle is open, and owned by `request`.
        let set = unsafe { PowerSetRequest(request.0, PowerRequestSystemRequired) };
        (set != 0).then_some(request)
    }
}

#[allow(unsafe_code)]
impl Drop for PowerRequest {
    fn drop(&mut self) {
        // SAFETY: the handle is open and owned by this value alone.
        unsafe {
            PowerClearRequest(self.0, PowerRequestSystemRequired);
            CloseHandle(self.0);
        }
    }
}

/// Restricts `path` to the current Windows user with a protected DACL (no inherited ACEs), used
/// before writing the local CLI channel's session token (`kalamu-ipc.json`). Under the default
/// `%LOCALAPPDATA%\Kalamu` folder the parent already grants only this user access; this keeps
/// the secret private too when the data folder was moved onto a shared directory.
///
/// Volumes that do not support NTFS access lists (FAT32, exFAT) answer `ERROR_INVALID_FUNCTION`
/// or `ERROR_NOT_SUPPORTED`: logged once and ignored so moving the data folder onto an external
/// drive does not prevent the local channel from starting.
// The crate denies unsafe code; these Win32 security calls are the exception, since every call
// to the system's own API through windows-sys is unsafe.
#[allow(unsafe_code)]
pub fn restrict_to_current_user(path: &Path) -> std::io::Result<()> {
    struct OwnedHandle(HANDLE);
    impl Drop for OwnedHandle {
        fn drop(&mut self) {
            // SAFETY: `self.0` was returned by `OpenProcessToken` and is owned here alone.
            unsafe { CloseHandle(self.0) };
        }
    }

    struct LocalAcl(*mut ACL);
    impl Drop for LocalAcl {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: `self.0` was allocated by `SetEntriesInAclW` (`LocalAlloc`).
                unsafe { LocalFree(self.0.cast()) };
            }
        }
    }

    let mut token: HANDLE = std::ptr::null_mut();
    // SAFETY: `GetCurrentProcess` returns a valid pseudo-handle; `token` receives the handle.
    let opened = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) };
    if opened == 0 {
        return Err(std::io::Error::last_os_error());
    }
    let token = OwnedHandle(token);

    let mut needed: u32 = 0;
    // SAFETY: querying required buffer size with a null buffer is documented for `TokenUser`.
    let ok =
        unsafe { GetTokenInformation(token.0, TokenUser, std::ptr::null_mut(), 0, &mut needed) };
    if ok == 0 {
        let err = std::io::Error::last_os_error();
        if err.raw_os_error() != Some(ERROR_INSUFFICIENT_BUFFER as i32) {
            return Err(err);
        }
    }
    let words = (needed as usize)
        .div_ceil(std::mem::size_of::<usize>())
        .max(1);
    let mut buf: Vec<usize> = vec![0; words];
    let buf_bytes = u32::try_from(buf.len() * std::mem::size_of::<usize>())
        .map_err(|_| std::io::Error::other("token user buffer too large"))?;
    // SAFETY: `buf` is word-aligned (sufficient for `TOKEN_USER`) and holds `buf_bytes` bytes.
    let ok = unsafe {
        GetTokenInformation(
            token.0,
            TokenUser,
            buf.as_mut_ptr().cast(),
            buf_bytes,
            &mut needed,
        )
    };
    if ok == 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: `GetTokenInformation(TokenUser)` filled `buf` with a valid `TOKEN_USER` whose
    // `User.Sid` points inside `buf`, which stays live until this function returns.
    let user_sid = unsafe { (*buf.as_ptr().cast::<TOKEN_USER>()).User.Sid };
    if user_sid.is_null() {
        return Err(std::io::Error::other("current user SID was null"));
    }

    let ea = EXPLICIT_ACCESS_W {
        grfAccessPermissions: FILE_ALL_ACCESS,
        grfAccessMode: GRANT_ACCESS,
        grfInheritance: NO_INHERITANCE,
        Trustee: TRUSTEE_W {
            pMultipleTrustee: std::ptr::null_mut(),
            MultipleTrusteeOperation: NO_MULTIPLE_TRUSTEE,
            TrusteeForm: TRUSTEE_IS_SID,
            TrusteeType: TRUSTEE_IS_USER,
            ptstrName: user_sid.cast(),
        },
    };
    let mut raw_dacl: *mut ACL = std::ptr::null_mut();
    // SAFETY: `ea` holds a valid SID pointing into `buf`; `raw_dacl` receives an ACL allocated
    // with `LocalAlloc`, freed when `dacl` drops.
    let status = unsafe { SetEntriesInAclW(1, &ea, std::ptr::null(), &mut raw_dacl) };
    if status != ERROR_SUCCESS {
        return Err(std::io::Error::from_raw_os_error(status as i32));
    }
    let dacl = LocalAcl(raw_dacl);

    let mut wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: `wide` is a null-terminated UTF-16 path; `dacl.0` is a valid ACL owned by `dacl`.
    let status = unsafe {
        SetNamedSecurityInfoW(
            wide.as_mut_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            dacl.0,
            std::ptr::null_mut(),
        )
    };
    if status == ERROR_SUCCESS {
        return Ok(());
    }
    if status == ERROR_INVALID_FUNCTION || status == ERROR_NOT_SUPPORTED {
        tracing::warn!(
            path = %path.display(),
            code = status,
            "volume does not support NTFS access lists; leaving kalamu-ipc.json permissions as inherited"
        );
        return Ok(());
    }
    Err(std::io::Error::from_raw_os_error(status as i32))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::path::Path;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    use super::{Job, missing, webview_missing};
    use kalamu_shell::folders::{EARLIER_FOLDERS, package_family};

    /// The variable WebView2's loader reads for a folder of its own; one that does not exist
    /// stands for WebView2 missing.
    const WEBVIEW2_FOLDER: &str = "WEBVIEW2_BROWSER_EXECUTABLE_FOLDER";

    #[test]
    fn webview2_found_is_no_failure_and_missing_says_so() {
        assert_eq!(missing::<String>(Ok("131.0.2903.70".into())), None);
        let detail = missing(Err("0x80070002")).unwrap();
        assert!(detail.contains("WebView2 Runtime"), "{detail}");
        assert!(detail.contains("0x80070002"), "{detail}");
    }

    /// Run alone, in a process of its own (`webview2_missing_is_found_before_tauri`): says what
    /// the check found.
    #[test]
    #[ignore = "run by webview2_missing_is_found_before_tauri, with WebView2 hidden"]
    fn webview_probe() {
        println!("webview-missing: {:?}", webview_missing());
    }

    /// As the test pass found it (A6): with WebView2's folder pointed where nothing is, the
    /// check fails before Tauri would, so Kalamu's own message is shown. In a process of its own,
    /// since the loader reads the variable from the process's environment.
    #[test]
    fn webview2_missing_is_found_before_tauri() {
        let out = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "platform::windows::tests::webview_probe",
                "--ignored",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(WEBVIEW2_FOLDER, r"C:\Kalamu-test\no WebView2 here")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{said}");
        assert!(
            said.contains("webview-missing: Some(\"the WebView2 Runtime was not found"),
            "{said}"
        );
    }

    /// What Windows does when the app's process ends, however it ends: it closes the job's
    /// handle, and the programs in the job end with it.
    #[test]
    fn a_program_in_the_job_ends_when_the_job_closes() {
        let job = Job::new().unwrap();
        // Every Windows has `ping`; sixty echoes take a minute.
        let mut child = Command::new("ping")
            .args(["-n", "60", "127.0.0.1"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        assert!(job.assign(&child));
        std::thread::sleep(Duration::from_millis(300));
        assert!(
            child.try_wait().unwrap().is_none(),
            "ended before the job closed"
        );

        drop(job);
        let closed = Instant::now();
        // Ended by the job, long before its minute: Windows gives it the exit code 0.
        while child.try_wait().unwrap().is_none() {
            assert!(
                closed.elapsed() < Duration::from_secs(10),
                "still running after the job closed"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// The folder the data moves from is the one earlier versions used: Tauri's, named after
    /// the bundle identifier.
    #[test]
    fn the_newest_earlier_folder_is_the_bundle_identifier() {
        let config = include_str!("../../tauri.conf.json");
        assert!(config.contains(&format!("\"identifier\": \"{}\"", EARLIER_FOLDERS[0])));
    }

    #[test]
    fn a_store_package_is_known_by_where_it_runs() {
        let store = Path::new(
            r"C:\Program Files\WindowsApps\49346FMadore.Kalamu_1.1.2.0_arm64__8wekyb3d8bbwe\Kalamu.exe",
        );
        assert_eq!(
            package_family(store).as_deref(),
            Some("49346FMadore.Kalamu_8wekyb3d8bbwe")
        );
        let installer = Path::new(r"C:\Users\you\AppData\Local\Kalamu\Kalamu.exe");
        assert_eq!(package_family(installer), None);
    }

    /// `restrict_to_current_user` sets a protected DACL with a single ACE for the current user,
    /// and that protection stays on the file after `NamedTempFile::persist` renames it into
    /// place (`kalamu-ipc.json`).
    #[test]
    #[allow(unsafe_code)]
    fn restrict_to_current_user_sets_protected_user_only_dacl() {
        use std::io::Write;
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Foundation::{ERROR_SUCCESS, LocalFree};
        use windows_sys::Win32::Security::Authorization::{GetNamedSecurityInfoW, SE_FILE_OBJECT};
        use windows_sys::Win32::Security::{
            ACCESS_ALLOWED_ACE, ACL, ACL_SIZE_INFORMATION, AclSizeInformation,
            DACL_SECURITY_INFORMATION, EqualSid, GetAce, GetAclInformation,
            GetSecurityDescriptorControl, GetTokenInformation, PSECURITY_DESCRIPTOR,
            SE_DACL_PROTECTED, TOKEN_QUERY, TOKEN_USER, TokenUser,
        };
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

        let dir = tempfile::tempdir().unwrap();
        let mut temp = tempfile::NamedTempFile::new_in(dir.path()).unwrap();
        super::restrict_to_current_user(temp.path()).unwrap();
        temp.write_all(br#"{"token":"secret"}"#).unwrap();
        temp.as_file().sync_all().unwrap();
        let target = dir.path().join("kalamu-ipc.json");
        temp.persist(&target).unwrap();

        // Read back the persisted file's DACL and control flags.
        let wide: Vec<u16> = target
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let mut dacl: *mut ACL = std::ptr::null_mut();
        let mut sd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let status = unsafe {
            GetNamedSecurityInfoW(
                wide.as_ptr(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut dacl,
                std::ptr::null_mut(),
                &mut sd,
            )
        };
        assert_eq!(status, ERROR_SUCCESS);
        assert!(!sd.is_null() && !dacl.is_null());

        let mut control: u16 = 0;
        let mut revision: u32 = 0;
        assert_ne!(
            unsafe { GetSecurityDescriptorControl(sd, &mut control, &mut revision) },
            0
        );
        assert_ne!(
            control & SE_DACL_PROTECTED,
            0,
            "DACL must block inherited ACEs from parent folders"
        );

        let mut size_info = ACL_SIZE_INFORMATION {
            AceCount: 0,
            AclBytesInUse: 0,
            AclBytesFree: 0,
        };
        assert_ne!(
            unsafe {
                GetAclInformation(
                    dacl,
                    (&mut size_info as *mut ACL_SIZE_INFORMATION).cast(),
                    std::mem::size_of::<ACL_SIZE_INFORMATION>() as u32,
                    AclSizeInformation,
                )
            },
            0
        );
        assert_eq!(
            size_info.AceCount, 1,
            "DACL must contain only the current user's ACE"
        );

        let mut ace_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
        assert_ne!(unsafe { GetAce(dacl, 0, &mut ace_ptr) }, 0);
        let ace = unsafe { &*ace_ptr.cast::<ACCESS_ALLOWED_ACE>() };
        let ace_sid: *const std::ffi::c_void = (&ace.SidStart as *const u32).cast();

        // Compare the ACE's SID with the current process token's user SID.
        let mut token = std::ptr::null_mut();
        assert_ne!(
            unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) },
            0
        );
        let mut needed: u32 = 0;
        unsafe { GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut needed) };
        let mut buf: Vec<usize> = vec![0; (needed as usize).div_ceil(std::mem::size_of::<usize>())];
        assert_ne!(
            unsafe {
                GetTokenInformation(
                    token,
                    TokenUser,
                    buf.as_mut_ptr().cast(),
                    (buf.len() * std::mem::size_of::<usize>()) as u32,
                    &mut needed,
                )
            },
            0
        );
        let user_sid = unsafe { (*buf.as_ptr().cast::<TOKEN_USER>()).User.Sid };
        assert_ne!(
            unsafe { EqualSid(ace_sid.cast_mut(), user_sid) },
            0,
            "the single ACE must name the current user"
        );

        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(token);
            LocalFree(sd);
        }

        // The current user can still read and remove the persisted file.
        let content = std::fs::read_to_string(&target).unwrap();
        assert!(content.contains("secret"));
    }
}
