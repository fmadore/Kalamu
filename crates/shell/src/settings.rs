//! User preferences, stored by Rust in the app data folder (not the WebView's `localStorage`),
//! so the engine and the interface read the same values.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use kalamu_core::{ExportFormat, ExportOptions, LanguageCode, OutputDestination, ProviderId};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct Settings {
    /// Pages sent at the same time; applies from the next launch.
    pub concurrency: u32,
    pub text_formats: Vec<ExportFormat>,
    pub audio_formats: Vec<ExportFormat>,
    pub destination: OutputDestination,
    pub export_options: ExportOptions,
    /// `system`, `light` or `dark`.
    pub theme: String,
    /// The interface language: `system` (the first of the system's languages Kalamu has, else
    /// English), `en`, `fr` or `de`.
    pub language: String,
    /// Check the repository for a newer model catalogue at startup.
    pub refresh_catalog: bool,
    /// Languages starred in New job, listed first.
    pub favourite_languages: Vec<LanguageCode>,
    /// The folder last chosen for results, offered first when a job needs one.
    pub last_folder: Option<String>,
    /// The cloud providers the researcher agreed to send their files to, asked once each before
    /// the first job, run or proposal sent to it (App Review Guideline 5.1.2(i), and plain
    /// courtesy on Windows too). Only ever added to.
    pub ai_consent: Vec<ProviderId>,
    /// Offline OCR models read on the graphics processor when Kalamu finds one it can use
    /// (Windows and Linux, through Vulkan); off, they read on the processor.
    pub ocr_graphics_processor: bool,
    /// The graphics processor the offline engines run on, by the name its driver gives, chosen
    /// in Settings among those Kalamu may use; `None` for Kalamu's own choice (a graphics card
    /// before integrated graphics, then the one with more memory). One no longer there, or that
    /// an engine cannot use, leaves that engine to its own choice. Applies at once, from the next
    /// page or piece.
    pub graphics_processor: Option<String>,
    /// The most requests a minute each cloud provider is sent, set under *More choices* for
    /// an account whose tier allows few; a provider left out is sent as fast as it answers.
    /// Applies at once, to jobs already running too.
    pub requests_per_minute: BTreeMap<ProviderId, u32>,
    /// The ceiling New job's Start offers, in US dollars, and that a job started without one of
    /// its own takes (a workflow's steps, the rest of a sample); `None` for none.
    pub default_ceiling_usd: Option<f64>,
    /// Pause a job whose cost passes its estimate by half as much again (and ten cents).
    pub pause_past_estimate: bool,
    /// What all the work of a month may spend, in US dollars, in the computer's own time zone:
    /// once reached, every job pauses before its next paid call. `None` for none.
    pub month_ceiling_usd: Option<f64>,
    /// The display currency (`USD`, `EUR`, `GBP`, `CAD`, `CHF`, `AUD`): used to show estimates,
    /// spending and ceilings in the window using the catalogue's approximate exchange rates.
    /// Prices, ceilings and the spending ledger stay in US dollars.
    pub currency: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            concurrency: 2,
            text_formats: vec![ExportFormat::Txt, ExportFormat::Docx, ExportFormat::Json],
            audio_formats: vec![
                ExportFormat::Txt,
                ExportFormat::Docx,
                ExportFormat::Srt,
                ExportFormat::Json,
            ],
            destination: OutputDestination::BesideSources,
            export_options: ExportOptions::default(),
            theme: "system".into(),
            language: "system".into(),
            refresh_catalog: true,
            favourite_languages: Vec::new(),
            last_folder: None,
            ai_consent: Vec::new(),
            ocr_graphics_processor: true,
            graphics_processor: None,
            requests_per_minute: BTreeMap::new(),
            default_ceiling_usd: None,
            pause_past_estimate: true,
            month_ceiling_usd: None,
            currency: "USD".into(),
        }
    }
}

impl Settings {
    /// The saved settings, or the defaults when there are none; why, when the file is there and
    /// cannot be read or understood. Nothing is moved: what a shell without a window asks, since
    /// it cannot show the researcher that their limits and consents are gone.
    pub fn read(path: &Path) -> Result<Self, String> {
        match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).map_err(|e| e.to_string()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.to_string()),
        }
    }

    /// The saved settings, or the defaults when there are none. A file that cannot be read or
    /// understood does not block the launch, and is not overwritten at the next save either: it
    /// is moved aside ([`set_aside_name`]), and where it went is returned for the interface to
    /// say once.
    pub fn load(path: &Path) -> (Self, Option<PathBuf>) {
        let failure = match Self::read(path) {
            Ok(settings) => return (settings, None),
            Err(failure) => failure,
        };
        let aside = set_aside_name(path, |p| p.symlink_metadata().is_ok());
        match std::fs::rename(path, &aside) {
            Ok(()) => {
                tracing::warn!(
                    error = %failure,
                    "the settings could not be read: the defaults are in use, the file is kept as {}",
                    aside.display()
                );
                (Self::default(), Some(aside))
            }
            Err(e) => {
                tracing::warn!(
                    error = %failure,
                    "the settings could not be read, nor moved aside ({e}): the defaults are in use"
                );
                (Self::default(), None)
            }
        }
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        write_json(path, self)
    }

    /// Pages sent at the same time as the engine takes them, from 1 to [`MOST_AT_ONCE`]: saved so,
    /// so that Settings never shows a number the engine does not use.
    pub fn pages_at_once(&self) -> u32 {
        self.concurrency.clamp(1, MOST_AT_ONCE)
    }

    /// The limits per minute as the engine takes them: those above zero, at most
    /// [`MOST_PER_MINUTE`].
    pub fn per_minute(&self) -> std::collections::HashMap<ProviderId, u32> {
        self.requests_per_minute
            .iter()
            .filter(|(_, n)| **n > 0)
            .map(|(id, n)| (id.clone(), (*n).min(MOST_PER_MINUTE)))
            .collect()
    }
}

impl Settings {
    /// These settings as they are saved when a shell is asked to save them, `current` being
    /// those in use: consent kept as it is (given by the shell's consent alone, and withdrawn
    /// only when a server of the researcher's own changes, so a copy read before either never
    /// undoes the one nor brings back the other), the pages at once and the limits a minute
    /// bounded, and each ceiling made one Settings › Spending takes ([`ceiling`]). The fields'
    /// bounds in the interface are only hints: a typed 50 is saved as what runs.
    #[must_use]
    pub fn into_saved(mut self, current: &Settings) -> Settings {
        self.ai_consent = current.ai_consent.clone();
        self.concurrency = self.pages_at_once();
        self.requests_per_minute = self
            .requests_per_minute
            .into_iter()
            .filter(|(_, n)| *n > 0)
            .map(|(id, n)| (id, n.min(MOST_PER_MINUTE)))
            .collect();
        self.default_ceiling_usd = self.default_ceiling_usd.and_then(ceiling);
        self.month_ceiling_usd = self.month_ceiling_usd.and_then(ceiling);
        self.currency = currency_code(&self.currency).into();
        self
    }

    /// The spending choices as the engine takes them: a ceiling above nothing, or none.
    pub fn spending_rules(&self) -> kalamu_engine::SpendingRules {
        kalamu_engine::SpendingRules {
            default_ceiling_usd: self
                .default_ceiling_usd
                .filter(|c| c.is_finite() && *c > 0.0),
            pause_past_estimate: self.pause_past_estimate,
            month_ceiling_usd: self.month_ceiling_usd.filter(|c| c.is_finite() && *c > 0.0),
        }
    }
}

/// The most requests a minute that may be set for a provider; more is no limit worth naming.
pub const MOST_PER_MINUTE: u32 = 10_000;

/// The most pages sent at the same time; Settings' field says the same.
pub const MOST_AT_ONCE: u32 = 8;

/// The themes Settings › General offers.
pub const THEMES: [&str; 3] = ["system", "light", "dark"];

/// The display currencies Settings › Spending offers, as `src/lib/i18n/index.ts` lists them
/// (a test holds the two together). US dollars first, the base currency the catalogue prices in.
pub const CURRENCIES: [&str; 6] = ["USD", "EUR", "GBP", "CAD", "CHF", "AUD"];

/// Normalises a currency code to one of [`CURRENCIES`], falling back to `"USD"`.
pub fn currency_code(value: &str) -> &'static str {
    let upper = value.trim().to_ascii_uppercase();
    CURRENCIES
        .into_iter()
        .find(|c| *c == upper)
        .unwrap_or("USD")
}

/// The interface's languages, as `src/lib/i18n/index.ts` lists them (a test holds the two
/// together), besides `system`.
pub const INTERFACE_LANGUAGES: [&str; 3] = ["en", "fr", "de"];

/// Each interface language by its own name, as its catalog's `locale.name` writes it (a test
/// holds them together): what a synthesis or a brief asks the model to write in.
const INTERFACE_LANGUAGE_NAMES: [(&str, &str); 3] =
    [("en", "English"), ("fr", "Français"), ("de", "Deutsch")];

/// The system's languages, in its order of preference (`fr-CA`, `de-DE`…), as the app gives
/// them to the interface: asked of the system, since WebKit gives an app only the languages its
/// bundle declares.
pub fn system_languages() -> Vec<String> {
    sys_locale::get_locales().collect()
}

/// The interface language a setting (`system`, `en`, `fr` or `de`) gives on a system with these
/// languages: the one chosen, or for `system` the first of the system's that Kalamu has, else
/// English; `resolveLocale` in `src/lib/i18n/index.ts`, which a test holds to this.
pub fn interface_language_in(setting: &str, system: &[String]) -> &'static str {
    if let Some(chosen) = INTERFACE_LANGUAGES.into_iter().find(|l| *l == setting) {
        return chosen;
    }
    for tag in system {
        let base = tag.to_lowercase();
        let base = base.split(['-', '_']).next().unwrap_or_default();
        if let Some(found) = INTERFACE_LANGUAGES.into_iter().find(|l| *l == base) {
            return found;
        }
    }
    "en"
}

/// The name of the interface language `setting` gives on this computer (`English`,
/// `Français`, `Deutsch`): the language the app's synthesis and brief are written in, and the
/// command line's when none is asked.
pub fn interface_language_name(setting: &str) -> &'static str {
    let code = interface_language_in(setting, &system_languages());
    INTERFACE_LANGUAGE_NAMES
        .iter()
        .find(|(c, _)| *c == code)
        .map_or("English", |(_, name)| name)
}

/// A ceiling as Settings › Spending takes it (`parseCeiling` in `src/lib/spending.ts`): in
/// whole cents, a cent at least; nothing, less or not a number is none.
pub fn ceiling(typed: f64) -> Option<f64> {
    if !typed.is_finite() || typed <= 0.0 {
        return None;
    }
    Some(((typed * 100.0).round() / 100.0).max(0.01))
}

/// Where a settings file that cannot be read is moved: `settings.json.bad` beside it, or, when an
/// earlier one is there (`taken`), the first free of `settings.json.2.bad`,
/// `settings.json.3.bad`…, so no earlier file is lost either.
pub(crate) fn set_aside_name(path: &Path, taken: impl Fn(&Path) -> bool) -> PathBuf {
    let name = path
        .file_name()
        .map_or_else(|| "settings.json".into(), |n| n.to_string_lossy());
    (1..=999)
        .map(|n| match n {
            1 => path.with_file_name(format!("{name}.bad")),
            n => path.with_file_name(format!("{name}.{n}.bad")),
        })
        .find(|candidate| !taken(candidate))
        .unwrap_or_else(|| path.with_file_name(format!("{name}.bad")))
}

/// Writes `value` as JSON whole through a temporary file beside `path`, so a crash never leaves
/// half a file.
pub fn write_json(path: &Path, value: &impl Serialize) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(value).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("json.pending");
    // On the disk before it takes the file's place: a power cut must not leave it empty.
    let mut file = std::fs::File::create(&tmp)?;
    file.write_all(json.as_bytes())?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn pages_at_once_stay_between_one_and_the_most() {
        let at = |concurrency| {
            Settings {
                concurrency,
                ..Settings::default()
            }
            .pages_at_once()
        };
        assert_eq!((at(0), at(3), at(50)), (1, 3, MOST_AT_ONCE));
    }

    #[test]
    fn saved_settings_are_read_and_missing_ones_are_the_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        assert_eq!(Settings::load(&path), (Settings::default(), None));
        let settings = Settings {
            concurrency: 5,
            ..Settings::default()
        };
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path), (settings, None));
    }

    /// A limit of 0 is none, and a limit past the most is the most; settings saved before the
    /// limits existed read as none.
    #[test]
    fn limits_a_minute_reach_the_engine_bounded() {
        let settings = Settings {
            requests_per_minute: BTreeMap::from([
                (ProviderId::new("mistral"), 0),
                (ProviderId::new("google"), 15),
                (ProviderId::new("openai"), 99_999),
            ]),
            ..Settings::default()
        };
        let limits = settings.per_minute();
        assert_eq!(limits.len(), 2);
        assert_eq!(limits[&ProviderId::new("google")], 15);
        assert_eq!(limits[&ProviderId::new("openai")], MOST_PER_MINUTE);
        let old: Settings = serde_json::from_str(r#"{ "concurrency": 3 }"#).unwrap();
        assert!(old.per_minute().is_empty());
    }

    /// Settings saved before the spending choices pause a job past its estimate and set no
    /// ceiling; a ceiling of nothing is none.
    #[test]
    fn spending_choices_reach_the_engine() {
        let old: Settings = serde_json::from_str(r#"{ "concurrency": 3 }"#).unwrap();
        assert!(old.pause_past_estimate);
        assert_eq!(old.spending_rules().default_ceiling_usd, None);
        assert_eq!(old.spending_rules().month_ceiling_usd, None);
        let set = Settings {
            default_ceiling_usd: Some(0.0),
            month_ceiling_usd: Some(-1.0),
            ..Settings::default()
        };
        assert_eq!(set.spending_rules().default_ceiling_usd, None);
        assert_eq!(set.spending_rules().month_ceiling_usd, None);
        let set = Settings {
            default_ceiling_usd: Some(2.5),
            pause_past_estimate: false,
            month_ceiling_usd: Some(40.0),
            ..Settings::default()
        };
        let rules = set.spending_rules();
        assert_eq!(rules.default_ceiling_usd, Some(2.5));
        assert!(!rules.pause_past_estimate);
        assert_eq!(rules.month_ceiling_usd, Some(40.0));
    }

    /// Settings saved before the graphics processor could be chosen leave it to Kalamu; a
    /// choice is kept.
    #[test]
    fn the_graphics_processor_chosen_is_kept() {
        let old: Settings = serde_json::from_str(r#"{ "ocr_graphics_processor": false }"#).unwrap();
        assert!(!old.ocr_graphics_processor);
        assert_eq!(old.graphics_processor, None);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let chosen = Settings {
            graphics_processor: Some("NVIDIA GeForce RTX 4070".into()),
            ..Settings::default()
        };
        chosen.save(&path).unwrap();
        assert_eq!(Settings::load(&path), (chosen, None));
    }

    /// An unreadable file is moved aside rather than overwritten at the next save, and an
    /// earlier one moved aside is kept too.
    #[test]
    fn an_unreadable_file_is_kept_beside_without_replacing_an_earlier_one() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, "{ not json").unwrap();
        let (settings, aside) = Settings::load(&path);
        assert_eq!(settings, Settings::default());
        assert_eq!(aside, Some(dir.path().join("settings.json.bad")));
        assert!(!path.exists());

        std::fs::write(&path, r#"{ "concurrency": "many" }"#).unwrap();
        let (_, aside) = Settings::load(&path);
        assert_eq!(aside, Some(dir.path().join("settings.json.2.bad")));
        assert_eq!(
            std::fs::read_to_string(dir.path().join("settings.json.bad")).unwrap(),
            "{ not json"
        );
        // Nothing is left in its place: the next launch starts from the defaults without a word.
        assert_eq!(Settings::load(&path), (Settings::default(), None));
    }

    /// What is saved is what runs, consent untouched by a save: the same in the app and the
    /// command line.
    #[test]
    fn a_save_keeps_consent_and_bounds_what_was_typed() {
        let current = Settings {
            ai_consent: vec![ProviderId::new("gemini")],
            ..Settings::default()
        };
        let asked = Settings {
            ai_consent: vec![ProviderId::new("openai")],
            concurrency: 50,
            requests_per_minute: BTreeMap::from([
                (ProviderId::new("mistral"), 0),
                (ProviderId::new("openai"), 99_999),
            ]),
            default_ceiling_usd: Some(3.456),
            month_ceiling_usd: Some(-1.0),
            currency: "eur".into(),
            ..Settings::default()
        };
        let saved = asked.into_saved(&current);
        assert_eq!(saved.ai_consent, current.ai_consent);
        assert_eq!(saved.concurrency, MOST_AT_ONCE);
        assert_eq!(
            saved.requests_per_minute,
            BTreeMap::from([(ProviderId::new("openai"), MOST_PER_MINUTE)])
        );
        assert_eq!(saved.default_ceiling_usd, Some(3.46));
        assert_eq!(saved.month_ceiling_usd, None);
        assert_eq!(saved.currency, "EUR");

        let unknown = Settings {
            currency: "ZZZ".into(),
            ..Settings::default()
        }
        .into_saved(&current);
        assert_eq!(unknown.currency, "USD");
    }

    /// The currencies a shell accepts for display are the interface's.
    #[test]
    fn the_currencies_are_the_interfaces() {
        let index = include_str!("../../../src/lib/i18n/index.ts");
        let listed = format!(
            "export const CURRENCIES = [{}] as const;",
            CURRENCIES.map(|c| format!("'{c}'")).join(", ")
        );
        assert!(index.contains(&listed), "{listed} not in index.ts");
    }

    /// As `parseCeiling` in `src/lib/spending.test.ts`.
    #[test]
    fn a_ceiling_is_in_cents_above_nothing() {
        assert_eq!(ceiling(0.0), None);
        assert_eq!(ceiling(-2.0), None);
        assert_eq!(ceiling(f64::NAN), None);
        assert_eq!(ceiling(2.5), Some(2.5));
        assert_eq!(ceiling(3.456), Some(3.46));
        assert_eq!(ceiling(0.001), Some(0.01));
    }

    /// The languages a shell accepts for the interface are the interface's.
    #[test]
    fn the_interface_languages_are_the_interfaces() {
        let index = include_str!("../../../src/lib/i18n/index.ts");
        let listed = format!(
            "export const LOCALES = [{}] as const;",
            INTERFACE_LANGUAGES.map(|l| format!("'{l}'")).join(", ")
        );
        assert!(index.contains(&listed), "{listed} not in index.ts");
    }

    /// Each language's name is its catalog's, which the app sent before Rust chose it.
    #[test]
    fn each_interface_language_is_named_as_its_catalog_names_it() {
        assert_eq!(INTERFACE_LANGUAGE_NAMES.len(), INTERFACE_LANGUAGES.len());
        for ((code, name), catalog) in INTERFACE_LANGUAGE_NAMES.iter().zip([
            include_str!("../../../src/lib/i18n/en/shell.ts"),
            include_str!("../../../src/lib/i18n/fr/shell.ts"),
            include_str!("../../../src/lib/i18n/de/shell.ts"),
        ]) {
            let line = format!("{{ name: '{name}', tag: '{code}' }}");
            assert!(catalog.contains(&line), "{line} not in {code}/shell.ts");
        }
    }

    /// `resolveLocale`'s cases (`src/lib/i18n/index.test.ts`).
    #[test]
    fn the_interface_language_is_chosen_as_the_interface_chooses_it() {
        let system = |tags: &[&str]| tags.iter().map(|t| t.to_string()).collect::<Vec<_>>();
        assert_eq!(interface_language_in("fr", &system(&["en-US"])), "fr");
        assert_eq!(interface_language_in("de", &system(&["en-US"])), "de");
        assert_eq!(interface_language_in("en", &system(&["fr-FR"])), "en");
        assert_eq!(
            interface_language_in("system", &system(&["es-ES", "fr-CA", "en"])),
            "fr"
        );
        assert_eq!(
            interface_language_in("system", &system(&["de-DE", "fr-CA", "en"])),
            "de"
        );
        assert_eq!(interface_language_in("system", &system(&["FR_be"])), "fr");
        assert_eq!(interface_language_in("system", &system(&["de-AT"])), "de");
        assert_eq!(interface_language_in("system", &system(&["es-ES"])), "en");
        assert_eq!(interface_language_in("system", &[]), "en");
        assert_eq!(interface_language_in("es", &system(&["fr"])), "fr");
        assert_eq!(interface_language_name("fr"), "Français");
        assert_eq!(interface_language_name("de"), "Deutsch");
        assert_eq!(interface_language_name("en"), "English");
    }

    #[test]
    fn the_name_set_aside_is_the_first_free_one() {
        let path = Path::new("data").join("settings.json");
        let taken = [
            Path::new("data").join("settings.json.bad"),
            Path::new("data").join("settings.json.2.bad"),
        ];
        assert_eq!(
            set_aside_name(&path, |_| false),
            Path::new("data").join("settings.json.bad")
        );
        assert_eq!(
            set_aside_name(&path, |p| taken.iter().any(|t| t == p)),
            Path::new("data").join("settings.json.3.bad")
        );
    }
}
