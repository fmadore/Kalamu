//! Windows: a power request.

use std::sync::{Mutex, PoisonError};

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Power::{
    PowerClearRequest, PowerCreateRequest, PowerRequestSystemRequired, PowerSetRequest,
};
use windows_sys::Win32::System::Threading::{
    POWER_REQUEST_CONTEXT_SIMPLE_STRING, REASON_CONTEXT, REASON_CONTEXT_0,
};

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

// The crate denies unsafe code; these power calls are the exception, since every call to the
// system's own API through windows-sys is unsafe.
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
