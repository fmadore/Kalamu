//! Which packages carry `kalamu-cli`, held to the decision
//! (docs/decisions/2026-12-15-the-command-line-in-the-app.md): the Windows installer and the
//! Microsoft Store's MSIX package (via a console `uap5:AppExecutionAlias`), in a folder of its
//! own; the macOS disk image, as a sidecar beside every other; the Linux `.deb`, in `/usr/bin`.
//! Never the Mac App Store's sandboxed build or the Linux AppImage.

use std::path::{Path, PathBuf};

use serde_json::Value;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default()
}

fn text(relative: &str) -> String {
    std::fs::read_to_string(root().join(relative)).unwrap_or_else(|e| panic!("{relative}: {e}"))
}

fn json(relative: &str) -> Value {
    serde_json::from_str(&text(relative)).unwrap_or_else(|e| panic!("{relative}: {e}"))
}

fn sidecars(config: &Value) -> Vec<String> {
    config["bundle"]["externalBin"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn the_disk_image_lists_every_sidecar_and_the_command_line() {
    // A list merged later replaces the earlier: the disk image's must be the App Store's and
    // kalamu-cli, so neither drifts from the other.
    let store = sidecars(&json("src-tauri/tauri.ffmpeg.conf.json"));
    let disk_image = sidecars(&json("src-tauri/tauri.cli.macos.conf.json"));
    let mut expected = store.clone();
    expected.push("binaries/kalamu-cli".to_string());
    assert_eq!(disk_image, expected);
    assert!(!store.iter().any(|s| s.contains("kalamu-cli")));
}

#[test]
fn the_mac_app_store_and_plain_configs_carry_no_command_line() {
    for config in [
        "src-tauri/tauri.ffmpeg.conf.json",
        "src-tauri/tauri.ffmpeg.windows-x64.conf.json",
        "src-tauri/tauri.ffmpeg.windows-arm64.conf.json",
        "src-tauri/tauri.appstore.conf.json",
    ] {
        assert!(!text(config).contains("kalamu-cli"), "{config}");
    }
    assert!(!text(".github/workflows/app-store.yml").contains("tauri.cli."));
}

#[test]
fn the_microsoft_store_package_exposes_the_command_line_alias() {
    assert!(text("scripts/bundle-msix.mjs").contains("tauri.cli.windows.conf.json"));
    let manifest = text("src-tauri/gen/windows/AppxManifest.xml.template");
    assert!(manifest.contains(r#"Executable="cli\kalamu-cli.exe""#));
    assert!(manifest.contains(r#"Category="windows.appExecutionAlias""#));
    assert!(manifest.contains(r#"Alias="kalamu-cli.exe""#));
    // An alias of the app itself: the Store refuses an application hidden from the Start list.
    assert_eq!(manifest.matches("<Application Id=").count(), 1);
    assert!(!manifest.contains("AppListEntry"));
}

#[test]
fn the_windows_installer_puts_it_in_the_folder_settings_adds() {
    let config = json("src-tauri/tauri.cli.windows.conf.json");
    assert_eq!(
        config["bundle"]["resources"]["binaries/cli/kalamu-cli.exe"],
        "cli/kalamu-cli.exe"
    );
    let hooks = config["bundle"]["windows"]["nsis"]["installerHooks"]
        .as_str()
        .unwrap_or_default();
    let hooks = text(&format!("src-tauri/{hooks}"));
    assert!(hooks.contains(r"$INSTDIR\cli"));
    // The folder Settings puts on the PATH, and the one the program finds the others above.
    assert!(
        text("src-tauri/src/platform/command_line/windows.rs").contains(r#"FOLDER: &str = "cli""#)
    );
    assert!(text("crates/shell/src/folders/windows.rs").contains(r#"&[".", ".."]"#));
    assert!(
        text(".github/actions/windows-packages/action.yml").contains("tauri.cli.windows.conf.json")
    );
}

#[test]
fn the_deb_puts_it_on_the_path_and_the_appimage_does_not() {
    let config = json("src-tauri/tauri.ffmpeg.linux.conf.json");
    assert_eq!(
        config["bundle"]["linux"]["deb"]["files"]["/usr/bin/kalamu-cli"],
        "binaries/kalamu-cli-x86_64-unknown-linux-gnu"
    );
    assert!(config["bundle"]["linux"]["appimage"].is_null());
    assert!(
        !config["bundle"]["resources"]
            .to_string()
            .contains("kalamu-cli")
    );
}

#[test]
fn the_release_signs_it_with_the_disk_image() {
    let release = text(".github/workflows/release.yml");
    assert!(release.contains("scripts/build-kalamu-cli.mjs"));
    assert!(release.contains("--config src-tauri/tauri.cli.macos.conf.json"));
    assert!(release.contains(r#""$app/Contents/MacOS/kalamu-cli""#));
}
