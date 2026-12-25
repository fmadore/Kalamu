//! macOS: a power assertion.

use std::sync::{Mutex, PoisonError};

use objc2_foundation::NSString;

/// Keeps the computer from going to sleep while `on` (a job runs at once), and lets it sleep
/// again when off, through a power assertion that names Kalamu (`pmset -g assertions` lists
/// it). The screen may still turn off. An assertion macOS refuses is logged and changes nothing
/// else.
pub fn keep_awake(on: bool) {
    static ASSERTION: Mutex<Option<u32>> = Mutex::new(None);
    let mut held = ASSERTION.lock().unwrap_or_else(PoisonError::into_inner);
    match (on, *held) {
        (true, None) => {
            *held = prevent_idle_sleep();
            if held.is_none() {
                tracing::warn!("the computer may sleep while a job runs");
            }
        }
        (false, Some(id)) => {
            release_assertion(id);
            *held = None;
        }
        _ => {}
    }
}

/// `kIOPMAssertionLevelOn`.
const ASSERTION_LEVEL_ON: u32 = 255;

// The crate denies unsafe code; declaring these two IOKit functions is the exception, as
// calling them is below: Rust 2024 marks every `extern` block unsafe.
#[allow(unsafe_code)]
#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOPMAssertionCreateWithName(
        assertion_type: *const std::ffi::c_void,
        level: u32,
        name: *const std::ffi::c_void,
        id: *mut u32,
    ) -> i32;
    fn IOPMAssertionRelease(id: u32) -> i32;
}

/// A new assertion against idle sleep, by its id; `None` if macOS refused it.
// The crate denies unsafe code; these two IOKit calls are the exception, since every call to the
// system's C API is unsafe.
#[allow(unsafe_code)]
fn prevent_idle_sleep() -> Option<u32> {
    // `kIOPMAssertionTypePreventUserIdleSystemSleep`, a CFString constant: an NSString is the
    // same object (toll-free bridged).
    let kind = NSString::from_str("PreventUserIdleSystemSleep");
    let name = NSString::from_str("Kalamu is running a job");
    let mut id = 0u32;
    // SAFETY: both strings live for the whole call, which retains what it keeps, and `id` is
    // a valid place for the answer.
    let result = unsafe {
        IOPMAssertionCreateWithName(
            std::ptr::from_ref::<NSString>(&kind).cast(),
            ASSERTION_LEVEL_ON,
            std::ptr::from_ref::<NSString>(&name).cast(),
            &mut id,
        )
    };
    (result == 0).then_some(id)
}

#[allow(unsafe_code)]
fn release_assertion(id: u32) {
    // SAFETY: `id` names an assertion this process made and has not released.
    unsafe { IOPMAssertionRelease(id) };
}
