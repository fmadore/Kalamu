//! Why a helper died, read from the end of its standard error and its exit status.

/// Longest stderr reason appended to a helper failure.
const MAX_REASON: usize = 240;

/// The most specific cause found in the helper's standard error, ported from Live Translation's
/// `whisper/gpu.rs`: Vulkan device/memory exceptions, ggml assertions, or the helper's own error
/// line, skipping warnings that the backend recovered from.
pub(super) fn cause(lines: &[String]) -> Option<&str> {
    let found = specific(lines)
        .or_else(|| {
            lines
                .iter()
                .rev()
                .map(String::as_str)
                .find(|line| !is_recovered(line) && !is_load_echo(line) && is_abort(line))
        })
        .or_else(|| {
            lines
                .iter()
                .rev()
                .map(String::as_str)
                .find(|line| !is_recovered(line) && !is_load_echo(line) && has_error_word(line))
        })
        .or_else(|| {
            lines
                .iter()
                .rev()
                .map(String::as_str)
                .find(|line| is_load_echo(line))
        })?;
    let found = found.trim();
    Some(match found.char_indices().nth(MAX_REASON) {
        Some((at, _)) => &found[..at],
        None => found,
    })
}

fn specific(lines: &[String]) -> Option<&str> {
    const LOAD_EXCEPTION: &str = "exception during model load: ";
    const HELPERS: [&str; 2] = ["whisper-vulkan: ", "transcribe-helper: "];
    let find = |test: &dyn Fn(&str) -> Option<usize>| {
        lines
            .iter()
            .rev()
            .find_map(|line| test(line).map(|at| &line[at..]))
    };
    find(&|line| {
        line.find(LOAD_EXCEPTION)
            .map(|at| at + LOAD_EXCEPTION.len())
    })
    .or_else(|| {
        find(&|line| {
            line.find("ggml_vulkan: ")
                .filter(|_| line.contains("error Error"))
        })
    })
    .or_else(|| find(&|line| line.find("vk::").filter(|_| line.contains(": Error"))))
    .or_else(|| {
        find(&|line| {
            HELPERS.iter().find_map(|prefix| {
                line.starts_with(prefix)
                    .then_some(prefix.len())
                    .filter(|&at| !line[at..].trim().is_empty())
            })
        })
    })
}

fn has_error_word(line: &str) -> bool {
    line.split(|c: char| !c.is_ascii_alphabetic()).any(|word| {
        [
            "error",
            "failed",
            "failure",
            "exception",
            "abort",
            "aborted",
        ]
        .iter()
        .any(|w| word.eq_ignore_ascii_case(w))
    })
}

fn is_recovered(line: &str) -> bool {
    (line.contains("pinned memory") && !line.contains("non-pinned"))
        || line.starts_with("WARNING:")
        || line.contains("[Loader Message]")
        || line.contains("Failed getMemoryHostPointerPropertiesEXT")
        || line.contains("Failed ggml_vk_create_buffer")
}

fn is_load_echo(line: &str) -> bool {
    line.contains("failed to load model") || line.contains("failed to initialize whisper context")
}

fn is_abort(line: &str) -> bool {
    let line = line.strip_prefix("WHISPER_ASSERT: ").unwrap_or(line);
    let Some(first) = line.split_whitespace().next() else {
        return false;
    };
    let Some(rest) = first.strip_suffix(':') else {
        return false;
    };
    let Some((file, number)) = rest.rsplit_once(':') else {
        return false;
    };
    !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit())
        && [".c", ".cpp", ".cu", ".cuh", ".h"]
            .iter()
            .any(|ext| file.ends_with(ext))
}

/// Plain-language cause for common Windows NTSTATUS exit codes a helper fails with.
pub(super) fn windows_status(code: i32) -> Option<String> {
    #[allow(
        clippy::cast_sign_loss,
        reason = "an NTSTATUS is an unsigned 32-bit value that Windows hands back as an i32"
    )]
    let status = code as u32;
    let name = match status {
        0xC000_0135 => "a library it needs is missing (STATUS_DLL_NOT_FOUND)",
        0xC000_0139 => "a library it needs is too old (STATUS_ENTRYPOINT_NOT_FOUND)",
        0xC000_007B => "a library it needs is for another processor (STATUS_INVALID_IMAGE_FORMAT)",
        0xC000_0005 => "it crashed (STATUS_ACCESS_VIOLATION)",
        0xC000_001D => "the processor lacks an instruction it uses (STATUS_ILLEGAL_INSTRUCTION)",
        0xC000_0409 => "it stopped itself (STATUS_STACK_BUFFER_OVERRUN)",
        _ => return None,
    };
    Some(format!("{name}, exit code {status:#010x}"))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn cause_picks_specific_vulkan_and_helper_errors_over_warnings() {
        let lines = |s: &str| s.lines().map(str::to_owned).collect::<Vec<_>>();
        assert_eq!(
            cause(&lines(concat!(
                "WARNING: failed to allocate pinned memory, falling back\n",
                "ggml_vulkan: error ErrorDeviceLost at ggml-vulkan.cpp:2209\n",
                "whisper_init_with_params_no_state: failed to load model\n",
            ))),
            Some("ggml_vulkan: error ErrorDeviceLost at ggml-vulkan.cpp:2209")
        );
        assert_eq!(
            cause(&lines(
                "whisper_init_with_params_no_state: exception during model load: vk::Device::createBuffer: ErrorOutOfDeviceMemory"
            )),
            Some("vk::Device::createBuffer: ErrorOutOfDeviceMemory")
        );
        assert_eq!(
            cause(&lines("transcribe-helper: a request without samples")),
            Some("a request without samples")
        );
        // When a persistent helper logs an earlier recovered error and later hits a fatal one,
        // the most recent specific cause wins over the stale earlier line.
        assert_eq!(
            cause(&lines(concat!(
                "ggml_vulkan: error ErrorDeviceLost at ggml-vulkan.cpp:2209\n",
                "ggml_vulkan: error ErrorOutOfDeviceMemory at ggml-vulkan.cpp:2310\n",
            ))),
            Some("ggml_vulkan: error ErrorOutOfDeviceMemory at ggml-vulkan.cpp:2310")
        );
        assert_eq!(cause(&lines("all is well\nloaded")), None);
        assert!(
            windows_status(0xC000_0135_u32 as i32)
                .unwrap()
                .contains("STATUS_DLL_NOT_FOUND")
        );
        assert!(
            windows_status(0xC000_001D_u32 as i32)
                .unwrap()
                .contains("STATUS_ILLEGAL_INSTRUCTION")
        );
        assert_eq!(windows_status(1), None);
    }
}
