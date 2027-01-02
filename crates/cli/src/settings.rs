//! Settings read and changed (`settings`, `settings set`): the researcher's `settings.json`, the
//! file the app's Settings write, read and saved through the same code (`kalamu_shell::settings`,
//! [`Settings::into_saved`]), so a value is kept as the app keeps it: pages at once and limits a
//! minute bounded, a ceiling in cents above nothing, consent untouched.
//!
//! Every setting is listed. Each is changed as one control of the app's Settings changes it,
//! with the same choices; the window's own (its theme, the interface's language) are changed
//! too, for the window, and say so. Consent to send stays the app's to record, by design
//! ([decision](../../../docs/decisions/2026-12-12-a-command-line-beside-the-app.md)); the
//! window's bookkeeping and what no control of the app sets are listed and never changed.

use clap::Subcommand;
use kalamu_core::{LanguageCode, ProviderId};
use serde_json::{Value, json};

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;
use kalamu_shell::settings::{
    CURRENCIES, INTERFACE_LANGUAGES, MOST_AT_ONCE, MOST_PER_MINUTE, Settings, THEMES, ceiling,
};

#[derive(Subcommand)]
pub enum SettingsAction {
    /// Change one setting, checked as the app's Settings check it; `none` clears one that may
    /// be empty. `requests_per_minute.<provider>` sets one provider's limit.
    Set {
        /// The setting's name, as `settings` lists it.
        name: String,
        /// Its new value: a number, on or off, a choice, or none.
        value: String,
    },
}

/// `settings`, or `settings set`.
pub fn dispatch(
    shell: &mut Shell,
    action: Option<SettingsAction>,
    out: Out,
) -> Result<Code, CliError> {
    match action {
        None => {
            list(&shell.settings, out);
            Ok(Code::Done)
        }
        Some(SettingsAction::Set { name, value }) => set(shell, &name, &value, out),
    }
}

/// Who may change a setting, and why not when it cannot be.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    /// Changed here as in the app.
    Settable,
    /// Changed here, for the window: the command line itself does not use it.
    Window,
    /// Listed only, for the reason given.
    Fixed,
}

impl Scope {
    fn as_str(self) -> &'static str {
        match self {
            Self::Settable => "settable",
            Self::Window => "window",
            Self::Fixed => "fixed",
        }
    }
}

/// One setting as `settings` lists it: its name in `settings.json`, the app's label for it
/// (Settings' English words), who may change it and a note.
struct Entry {
    name: &'static str,
    label: &'static str,
    scope: Scope,
    note: &'static str,
}

const ENTRIES: &[Entry] = &[
    Entry {
        name: "concurrency",
        label: "Pages sent at the same time",
        scope: Scope::Settable,
        note: "from 1 to 8",
    },
    Entry {
        name: "requests_per_minute",
        label: "Requests a minute, at most",
        scope: Scope::Settable,
        note: "one provider's with requests_per_minute.<provider>; 0 or none for no limit",
    },
    Entry {
        name: "default_ceiling_usd",
        label: "Stop a job at (USD)",
        scope: Scope::Settable,
        note: "none for no ceiling",
    },
    Entry {
        name: "month_ceiling_usd",
        label: "Stop all work in a month at (USD)",
        scope: Scope::Settable,
        note: "none for no ceiling",
    },
    Entry {
        name: "pause_past_estimate",
        label: "Pause a job whose cost runs well past its estimate",
        scope: Scope::Settable,
        note: "on or off",
    },
    Entry {
        name: "ocr_graphics_processor",
        label: "Run Whisper, the OCR and the language models on the graphics processor",
        scope: Scope::Settable,
        note: "on or off",
    },
    Entry {
        name: "graphics_processor",
        label: "Graphics processor to use",
        scope: Scope::Settable,
        note: "its name as Settings lists it; none for Kalamu's own choice",
    },
    Entry {
        name: "favourite_languages",
        label: "Languages starred in New job",
        scope: Scope::Settable,
        note: "codes separated by commas (fr,ar); none for no star",
    },
    Entry {
        name: "refresh_catalog",
        label: "Check at startup",
        scope: Scope::Settable,
        note: "the app's startup; models --refresh checks now",
    },
    Entry {
        name: "theme",
        label: "Theme",
        scope: Scope::Window,
        note: "the window's own: system, light or dark",
    },
    Entry {
        name: "language",
        label: "Language of the interface",
        scope: Scope::Window,
        note: "the window's own (system, en, fr or de): the command line writes English",
    },
    Entry {
        name: "currency",
        label: "Display currency",
        scope: Scope::Window,
        note: "the window's own (USD, EUR, GBP, CAD, CHF or AUD): the command line writes US dollars",
    },
    Entry {
        name: "ai_consent",
        label: "Providers you agreed to send files to",
        scope: Scope::Fixed,
        note: "given in the app only; run --allow-send agrees for one run",
    },
    Entry {
        name: "last_folder",
        label: "The folder last chosen for results",
        scope: Scope::Fixed,
        note: "the window's own bookkeeping",
    },
    Entry {
        name: "text_formats",
        label: "Formats New job ticks for text",
        scope: Scope::Fixed,
        note: "no control of the app sets it; a pipeline names its own",
    },
    Entry {
        name: "audio_formats",
        label: "Formats New job ticks for recordings",
        scope: Scope::Fixed,
        note: "no control of the app sets it; a pipeline names its own",
    },
    Entry {
        name: "destination",
        label: "Where New job writes results",
        scope: Scope::Fixed,
        note: "no control of the app sets it; a pipeline names its own",
    },
    Entry {
        name: "export_options",
        label: "Page markers, speakers and times in exports",
        scope: Scope::Fixed,
        note: "no control of the app sets it",
    },
];

/// Every setting, with its value.
fn list(settings: &Settings, out: Out) {
    let values = as_map(settings);
    for entry in ENTRIES {
        let value = values.get(entry.name).cloned().unwrap_or(Value::Null);
        say(entry, &value, "setting", out);
    }
}

fn say(entry: &Entry, value: &Value, event: &str, out: Out) {
    let scope = match entry.scope {
        Scope::Settable => "",
        Scope::Window => " [window]",
        Scope::Fixed => " [not changed here]",
    };
    out.say(
        format!(
            "{:<24} {:<20} {}{scope} ({})",
            entry.name,
            shown(value),
            entry.label,
            entry.note
        ),
        json!({
            "event": event,
            "name": entry.name,
            "value": value,
            "label": entry.label,
            "scope": entry.scope.as_str(),
            "note": entry.note,
        }),
    );
}

/// The settings as `settings.json` writes them, by name.
fn as_map(settings: &Settings) -> serde_json::Map<String, Value> {
    match serde_json::to_value(settings) {
        Ok(Value::Object(map)) => map,
        _ => serde_json::Map::new(),
    }
}

/// A value for a person: `none` for nothing, lists joined, on and off.
fn shown(value: &Value) -> String {
    match value {
        Value::Null => "none".into(),
        Value::Bool(true) => "on".into(),
        Value::Bool(false) => "off".into(),
        Value::String(s) => s.clone(),
        Value::Array(items) if items.is_empty() => "none".into(),
        Value::Array(items) => items.iter().map(shown).collect::<Vec<_>>().join(","),
        Value::Object(map) if map.is_empty() => "none".into(),
        Value::Object(map) => map
            .iter()
            .map(|(k, v)| format!("{k}={}", shown(v)))
            .collect::<Vec<_>>()
            .join(","),
        other => other.to_string(),
    }
}

/// One setting changed, checked, saved as the app saves it, and said back as it was saved.
fn set(shell: &mut Shell, name: &str, value: &str, out: Out) -> Result<Code, CliError> {
    let (base, provider) = match name.split_once('.') {
        Some((base, provider)) => (base, Some(provider)),
        None => (name, None),
    };
    let entry = ENTRIES
        .iter()
        .find(|e| e.name == base)
        .ok_or_else(|| CliError::NotFound(format!("no setting is named {name}: see settings")))?;
    if entry.scope == Scope::Fixed {
        return Err(CliError::Usage(format!(
            "{} is not changed from the command line: {}",
            entry.name, entry.note
        )));
    }
    if provider.is_some() && entry.name != "requests_per_minute" {
        return Err(CliError::NotFound(format!(
            "no setting is named {name}: see settings"
        )));
    }
    let mut asked = shell.settings.clone();
    let value = value.trim();
    match entry.name {
        "concurrency" => {
            // As the field keeps it: a whole number between its bounds.
            let n: i64 = whole(value)?;
            asked.concurrency = u32::try_from(n.clamp(1, i64::from(MOST_AT_ONCE))).unwrap_or(1);
        }
        "requests_per_minute" => {
            let Some(provider) = provider else {
                return Err(CliError::Usage(
                    "name the provider: requests_per_minute.<provider> (gemini, openai…)".into(),
                ));
            };
            let provider = limited_provider(shell, provider)?;
            let n = if none(value) { 0 } else { whole(value)?.max(0) };
            let n = u32::try_from(n.min(i64::from(MOST_PER_MINUTE))).unwrap_or(MOST_PER_MINUTE);
            asked.requests_per_minute.insert(provider, n);
        }
        "default_ceiling_usd" => asked.default_ceiling_usd = amount(value)?,
        "month_ceiling_usd" => asked.month_ceiling_usd = amount(value)?,
        "pause_past_estimate" => asked.pause_past_estimate = switch(value)?,
        "ocr_graphics_processor" => asked.ocr_graphics_processor = switch(value)?,
        "refresh_catalog" => asked.refresh_catalog = switch(value)?,
        "graphics_processor" => {
            asked.graphics_processor = (!none(value) && value != "auto").then(|| value.into());
        }
        "favourite_languages" => asked.favourite_languages = languages(value)?,
        "theme" => asked.theme = choice(value, &THEMES, "a theme")?,
        "language" => {
            let mut choices = vec!["system"];
            choices.extend(INTERFACE_LANGUAGES);
            asked.language = choice(value, &choices, "a language of the interface")?;
        }
        "currency" => {
            let upper = value.to_ascii_uppercase();
            if CURRENCIES.contains(&upper.as_str()) {
                asked.currency = upper;
            } else {
                return Err(CliError::Usage(format!(
                    "{value} is not a currency: {}",
                    CURRENCIES.join(", ")
                )));
            }
        }
        _ => {
            return Err(CliError::Usage(format!(
                "{} is not changed from the command line",
                entry.name
            )));
        }
    }
    // What was asked, made on the settings as they are when they are saved: inside the open
    // app those are the app's own, in its turn, which the window may have changed since this
    // command read them.
    let before = shell.settings.clone();
    shell.change_settings(|now| Ok(changed_onto(&before, &asked, now)?.into_saved(now)))?;
    let values = as_map(&shell.settings);
    let value = match provider {
        // The provider's limit as saved; none once cleared.
        Some(_) => values
            .get("requests_per_minute")
            .cloned()
            .unwrap_or(Value::Null),
        None => values.get(entry.name).cloned().unwrap_or(Value::Null),
    };
    say(entry, &value, "setting_saved", out);
    Ok(Code::Done)
}

/// `now` with every setting `asked` holds otherwise than `before`: one command's change, made
/// on settings that may have moved on since the command read them.
fn changed_onto(before: &Settings, asked: &Settings, now: &Settings) -> Result<Settings, CliError> {
    let before = as_map(before);
    let mut next = as_map(now);
    for (name, value) in as_map(asked) {
        if before.get(&name) != Some(&value) {
            next.insert(name, value);
        }
    }
    serde_json::from_value(Value::Object(next))
        .map_err(|e| CliError::Other(format!("the settings could not be saved: {e}")))
}

/// `none` (or nothing, or `off` for a limit) for a setting that may be empty.
fn none(value: &str) -> bool {
    matches!(value.to_ascii_lowercase().as_str(), "" | "none")
}

fn whole(value: &str) -> Result<i64, CliError> {
    value
        .parse::<i64>()
        .map_err(|_| CliError::Usage(format!("{value} is not a whole number")))
}

/// An amount in US dollars as Settings › Spending reads it (a comma for the decimal point
/// too): none for nothing, zero or less.
fn amount(value: &str) -> Result<Option<f64>, CliError> {
    if none(value) {
        return Ok(None);
    }
    let n: f64 = value.replace(',', ".").parse().map_err(|_| {
        CliError::Usage(format!(
            "{value} is not an amount in US dollars (2.50), nor none"
        ))
    })?;
    Ok(ceiling(n))
}

fn switch(value: &str) -> Result<bool, CliError> {
    match value.to_ascii_lowercase().as_str() {
        "on" | "true" | "yes" | "1" => Ok(true),
        "off" | "false" | "no" | "0" => Ok(false),
        _ => Err(CliError::Usage(format!("{value} is neither on nor off"))),
    }
}

fn choice(value: &str, choices: &[&str], what: &str) -> Result<String, CliError> {
    let value = value.to_ascii_lowercase();
    if choices.contains(&value.as_str()) {
        Ok(value)
    } else {
        Err(CliError::Usage(format!(
            "{value} is not {what}: {}",
            choices.join(", ")
        )))
    }
}

/// The languages to star, each once, as codes the language list takes.
fn languages(value: &str) -> Result<Vec<LanguageCode>, CliError> {
    if none(value) {
        return Ok(Vec::new());
    }
    let asked: Vec<String> = value.split(',').map(str::to_string).collect();
    let mut codes = match crate::choose::languages(&asked)? {
        kalamu_core::LanguageChoice::Explicit(codes) => codes,
        _ => Vec::new(),
    };
    let mut seen = std::collections::HashSet::new();
    codes.retain(|c| seen.insert(c.as_str().to_string()));
    Ok(codes)
}

/// A provider whose requests a minute Settings › API keys may limit: one of the catalogue's
/// online providers, not an offline engine nor a server of the researcher's own.
fn limited_provider(shell: &Shell, asked: &str) -> Result<ProviderId, CliError> {
    let catalog = shell.engine.catalog();
    let online: Vec<&str> = catalog
        .providers
        .iter()
        .filter(|p| !p.local && p.own.is_none())
        .map(|p| p.id.as_str())
        .collect();
    online
        .iter()
        .find(|id| id.eq_ignore_ascii_case(asked))
        .map(|id| ProviderId::new(*id))
        .ok_or_else(|| {
            CliError::NotFound(format!(
                "{asked} is not a provider whose requests a minute can be limited: {}",
                online.join(", ")
            ))
        })
}
