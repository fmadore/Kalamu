//! The system's name and version, read from what each system says of itself: the shell asks
//! (`ver` on Windows, `SystemVersion.plist` on macOS, `os-release` on Linux) and these read the answer, so neither
//! reading depends on the system the tests run on.

/// `Windows 11 (10.0.26100.2314)`, from what `ver` prints
/// (`Microsoft Windows [Version 10.0.26100.2314]`). Windows 11 keeps the version 10.0 and is
/// told apart by its build, 22000 or later.
pub fn windows_version(ver: &str) -> Option<String> {
    let start = ver.find('[')? + 1;
    let end = start + ver[start..].find(']')?;
    let number = ver[start..end].split_whitespace().last()?;
    let build: u32 = number.split('.').nth(2)?.parse().ok()?;
    let name = if number.starts_with("10.0.") && build >= 22000 {
        "Windows 11"
    } else if number.starts_with("10.0.") {
        "Windows 10"
    } else {
        "Windows"
    };
    Some(format!("{name} ({number})"))
}

/// `macOS 15.2 (24C101)`, from `/System/Library/CoreServices/SystemVersion.plist`.
pub fn macos_version(plist: &str) -> Option<String> {
    let version = plist_string(plist, "ProductVersion")?;
    Some(match plist_string(plist, "ProductBuildVersion") {
        Some(build) => format!("macOS {version} ({build})"),
        None => format!("macOS {version}"),
    })
}

/// `Ubuntu 24.04.1 LTS (Linux 6.8.0-49-generic)`, from `/etc/os-release` (its `PRETTY_NAME`,
/// or `NAME` and `VERSION_ID`) and the kernel's release (`/proc/sys/kernel/osrelease`), which
/// may be missing.
pub fn linux_version(os_release: &str, kernel: Option<&str>) -> Option<String> {
    let value = |key: &str| {
        os_release.lines().find_map(|line| {
            let rest = line.trim().strip_prefix(key)?.strip_prefix('=')?;
            let unquoted = rest.trim().trim_matches(|c| c == '"' || c == '\'');
            (!unquoted.is_empty()).then(|| unquoted.to_owned())
        })
    };
    let name = value("PRETTY_NAME").or_else(|| {
        let name = value("NAME").unwrap_or_else(|| "Linux".to_owned());
        Some(match value("VERSION_ID") {
            Some(version) => format!("{name} {version}"),
            None => name,
        })
    })?;
    Some(match kernel.map(str::trim).filter(|k| !k.is_empty()) {
        Some(kernel) => format!("{name} (Linux {kernel})"),
        None => name,
    })
}

/// The string after `<key>{key}</key>` in a property list written as XML.
fn plist_string(plist: &str, key: &str) -> Option<String> {
    let at = plist.find(&format!("<key>{key}</key>"))?;
    let rest = &plist[at..];
    let start = rest.find("<string>")? + "<string>".len();
    let end = start + rest[start..].find("</string>")?;
    Some(rest[start..end].trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_eleven_is_told_by_its_build() {
        assert_eq!(
            windows_version("\r\nMicrosoft Windows [Version 10.0.26100.2314]\r\n").as_deref(),
            Some("Windows 11 (10.0.26100.2314)")
        );
        assert_eq!(
            windows_version("Microsoft Windows [version 10.0.19045.5131]").as_deref(),
            Some("Windows 10 (10.0.19045.5131)")
        );
        assert_eq!(windows_version("nothing"), None);
    }

    #[test]
    fn macos_reads_its_property_list() {
        let plist = r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
	<key>ProductBuildVersion</key>
	<string>24C101</string>
	<key>ProductName</key>
	<string>macOS</string>
	<key>ProductVersion</key>
	<string>15.2</string>
</dict></plist>"#;
        assert_eq!(macos_version(plist).as_deref(), Some("macOS 15.2 (24C101)"));
        assert_eq!(macos_version("<plist/>"), None);
    }

    #[test]
    fn linux_reads_os_release() {
        let ubuntu = "NAME=\"Ubuntu\"\nVERSION_ID=\"24.04\"\nPRETTY_NAME=\"Ubuntu 24.04.1 LTS\"\n";
        assert_eq!(
            linux_version(ubuntu, Some("6.8.0-49-generic\n")).as_deref(),
            Some("Ubuntu 24.04.1 LTS (Linux 6.8.0-49-generic)")
        );
        assert_eq!(
            linux_version("NAME=Fedora\nVERSION_ID=41", None).as_deref(),
            Some("Fedora 41")
        );
        assert_eq!(linux_version("", None).as_deref(), Some("Linux"));
    }
}
