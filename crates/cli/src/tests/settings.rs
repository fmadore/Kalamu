//! `settings` and `settings set`: the app's `settings.json` read, and one setting changed as the
//! app's Settings change it (bounded, a ceiling in cents), consent never changed, the window's
//! own changed for the window, and what no control sets refused.

use super::*;
use crate::settings::{self, SettingsAction};
use kalamu_shell::settings::{MOST_AT_ONCE, Settings};

fn set(shell: &mut Shell, name: &str, value: &str) -> Result<Code, CliError> {
    settings::dispatch(
        shell,
        Some(SettingsAction::Set {
            name: name.into(),
            value: value.into(),
        }),
        OUT,
    )
}

fn saved(f: &Folder) -> Settings {
    Settings::load(&f.data().join("settings.json")).0
}

#[test]
fn settings_are_listed_and_changed_as_the_app_changes_them() {
    let f = Folder::new();
    f.agree_in_settings();
    let mut shell = f.shell();
    assert_eq!(
        settings::dispatch(&mut shell, None, OUT).unwrap(),
        Code::Done
    );

    // Bounded as the field bounds it, and a ceiling in cents.
    set(&mut shell, "concurrency", "50").unwrap();
    set(&mut shell, "default_ceiling_usd", "3,456").unwrap();
    set(&mut shell, "month_ceiling_usd", "40").unwrap();
    set(&mut shell, "pause_past_estimate", "off").unwrap();
    set(&mut shell, "requests_per_minute.GEMINI", "99999").unwrap();
    set(&mut shell, "favourite_languages", "fr, ar,fr").unwrap();
    set(&mut shell, "graphics_processor", "NVIDIA GeForce RTX 4070").unwrap();
    // The window's own, changed for it.
    set(&mut shell, "theme", "Dark").unwrap();
    set(&mut shell, "language", "de").unwrap();
    assert_eq!(saved(&f).language, "de");
    set(&mut shell, "language", "fr").unwrap();
    set(&mut shell, "currency", "eur").unwrap();
    let s = saved(&f);
    assert_eq!(s.concurrency, MOST_AT_ONCE);
    assert_eq!(s.default_ceiling_usd, Some(3.46));
    assert_eq!(s.month_ceiling_usd, Some(40.0));
    assert!(!s.pause_past_estimate);
    assert_eq!(
        s.requests_per_minute.get(&ProviderId::new("gemini")),
        Some(&10_000)
    );
    let stars: Vec<&str> = s.favourite_languages.iter().map(|l| l.as_str()).collect();
    assert_eq!(stars, ["fr", "ar"]);
    assert_eq!(
        s.graphics_processor.as_deref(),
        Some("NVIDIA GeForce RTX 4070")
    );
    assert_eq!(
        (s.theme.as_str(), s.language.as_str(), s.currency.as_str()),
        ("dark", "fr", "EUR")
    );
    // Consent, given in the app, is kept through every save.
    assert_eq!(s.ai_consent, [ProviderId::new("gemini")]);
    assert_eq!(shell.settings, s);

    // None, zero or less clear what may be empty.
    set(&mut shell, "default_ceiling_usd", "0").unwrap();
    set(&mut shell, "month_ceiling_usd", "none").unwrap();
    set(&mut shell, "requests_per_minute.gemini", "0").unwrap();
    set(&mut shell, "graphics_processor", "none").unwrap();
    set(&mut shell, "favourite_languages", "none").unwrap();
    let s = saved(&f);
    assert_eq!((s.default_ceiling_usd, s.month_ceiling_usd), (None, None));
    assert!(s.requests_per_minute.is_empty());
    assert_eq!(s.graphics_processor, None);
    assert!(s.favourite_languages.is_empty());
}

#[test]
fn what_settings_does_not_take_is_refused_and_nothing_is_saved() {
    let f = Folder::new();
    f.agree_in_settings();
    let mut shell = f.shell();
    let before = std::fs::read_to_string(f.data().join("settings.json")).unwrap();
    let usage = |r: Result<Code, CliError>| matches!(r, Err(CliError::Usage(_)));
    let missing = |r: Result<Code, CliError>| matches!(r, Err(CliError::NotFound(_)));
    // Consent stays the app's to record, and the window's bookkeeping its own.
    assert!(usage(set(&mut shell, "ai_consent", "openai")));
    assert!(usage(set(&mut shell, "last_folder", "C:/results")));
    assert!(usage(set(&mut shell, "text_formats", "txt")));
    // Values the app's controls would never give.
    assert!(usage(set(&mut shell, "concurrency", "many")));
    assert!(usage(set(&mut shell, "default_ceiling_usd", "a lot")));
    assert!(usage(set(&mut shell, "pause_past_estimate", "maybe")));
    assert!(usage(set(&mut shell, "theme", "blue")));
    assert!(usage(set(&mut shell, "language", "es")));
    assert!(usage(set(&mut shell, "currency", "jpy")));
    assert!(usage(set(&mut shell, "favourite_languages", "fr;ar")));
    assert!(usage(set(&mut shell, "requests_per_minute", "10")));
    // Names it does not have: a setting, a provider whose requests are not limited.
    assert!(missing(set(&mut shell, "colour", "red")));
    assert!(missing(set(
        &mut shell,
        "requests_per_minute.nowhere",
        "10"
    )));
    assert!(missing(set(
        &mut shell,
        "requests_per_minute.tesseract",
        "10"
    )));
    assert!(missing(set(&mut shell, "theme.dark", "on")));
    assert_eq!(
        std::fs::read_to_string(f.data().join("settings.json")).unwrap(),
        before
    );
}
