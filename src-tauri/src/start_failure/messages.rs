//! The sentences of a launch that cannot finish, in each language the interface has: what
//! stopped it, what to do, and the questions asked before the window opens (a damaged job
//! database, a moved data folder not found). Words only: `super` shows them.

use std::path::Path;

use super::{Cause, Webview};

/// The languages the message is written in, as the interface's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Language {
    English,
    French,
    German,
}

/// The first of the system's languages (`fr-FR`, `de-DE`, `en_US`…) the message is written in,
/// else English: the interface's own rule (`resolveLocale`).
pub(super) fn language(system: &[String]) -> Language {
    system
        .iter()
        .find_map(|tag| {
            let base = tag.split(['-', '_']).next()?.to_ascii_lowercase();
            match base.as_str() {
                "en" => Some(Language::English),
                "fr" => Some(Language::French),
                "de" => Some(Language::German),
                _ => None,
            }
        })
        .unwrap_or(Language::English)
}

/// What to do when the window cannot be made, for each system's webview.
pub(super) fn window_advice(webview: Webview, lang: Language) -> &'static str {
    match (webview, lang) {
        (Webview::WebView2, Language::English) => {
            "Kalamu could not open its window. Windows draws it with Microsoft Edge WebView2, \
             which may be missing or damaged: install the WebView2 Runtime from Microsoft's \
             website, or repair it from Installed apps in Settings, then open Kalamu again."
        }
        (Webview::WebView2, Language::French) => {
            "Kalamu n’a pas pu ouvrir sa fenêtre. Windows l’affiche avec Microsoft Edge \
             WebView2, qui manque peut-être ou est endommagé\u{a0}: installez WebView2 Runtime \
             depuis le site de Microsoft, ou réparez-le depuis Applications installées dans \
             Paramètres, puis rouvrez Kalamu."
        }
        (Webview::WebView2, Language::German) => {
            "Kalamu konnte sein Fenster nicht öffnen. Windows stellt es mit Microsoft Edge \
             WebView2 dar, das möglicherweise fehlt oder beschädigt ist: Installieren Sie die \
             WebView2-Runtime von der Microsoft-Website oder reparieren Sie sie in den \
             Windows-Einstellungen unter Installierte Apps, und öffnen Sie Kalamu dann erneut."
        }
        (Webview::WebKit, Language::English) => {
            "Kalamu could not open its window, which macOS draws with its own WebKit. Restart \
             the Mac, or update macOS, then open Kalamu again."
        }
        (Webview::WebKit, Language::French) => {
            "Kalamu n’a pas pu ouvrir sa fenêtre, que macOS affiche avec son propre WebKit. \
             Redémarrez le Mac, ou mettez macOS à jour, puis rouvrez Kalamu."
        }
        (Webview::WebKit, Language::German) => {
            "Kalamu konnte sein Fenster nicht öffnen, das macOS mit seinem eigenen WebKit \
             darstellt. Starten Sie den Mac neu oder aktualisieren Sie macOS, und öffnen Sie \
             Kalamu dann erneut."
        }
        (Webview::WebKitGtk, Language::English) => {
            "Kalamu could not open its window, which Linux draws with WebKitGTK. Install or \
             update your distribution's WebKitGTK 4.1 package (libwebkit2gtk-4.1), then open \
             Kalamu again."
        }
        (Webview::WebKitGtk, Language::French) => {
            "Kalamu n’a pas pu ouvrir sa fenêtre, que Linux affiche avec WebKitGTK. Installez \
             ou mettez à jour le paquet WebKitGTK 4.1 de votre distribution \
             (libwebkit2gtk-4.1), puis rouvrez Kalamu."
        }
        (Webview::WebKitGtk, Language::German) => {
            "Kalamu konnte sein Fenster nicht öffnen, das Linux mit WebKitGTK darstellt. \
             Installieren oder aktualisieren Sie das Paket WebKitGTK 4.1 Ihrer Distribution \
             (libwebkit2gtk-4.1), und öffnen Sie Kalamu dann erneut."
        }
    }
}

/// The message's title and text.
pub(super) fn message(
    cause: Cause,
    detail: &str,
    logs: Option<&Path>,
    system: &[String],
) -> (String, String) {
    message_for(cause, crate::platform::WEBVIEW, detail, logs, system)
}

/// The message's title and text, for the system whose webview is `webview`.
pub(super) fn message_for(
    cause: Cause,
    webview: Webview,
    detail: &str,
    logs: Option<&Path>,
    system: &[String],
) -> (String, String) {
    let lang = language(system);
    let title = match lang {
        Language::English => "Kalamu could not start",
        Language::French => "Kalamu n’a pas pu démarrer",
        Language::German => "Kalamu konnte nicht gestartet werden",
    };
    let what = match (cause, lang) {
        (Cause::Folders, Language::English) => {
            "Kalamu could not find or create its data folder. The disk may be full, or the \
             folder may not allow writing."
        }
        (Cause::Folders, Language::French) => {
            "Kalamu n’a pas pu trouver ou créer son dossier des données. Le disque est peut-être \
             plein, ou le dossier n’autorise pas l’écriture."
        }
        (Cause::Folders, Language::German) => {
            "Kalamu konnte seinen Datenordner weder finden noch anlegen. Möglicherweise ist das \
             Laufwerk voll oder der Ordner ist schreibgeschützt."
        }
        (Cause::Database, Language::English) => {
            "Kalamu could not open its job database (jobs.sqlite). The disk may be full, or the \
             file may be damaged."
        }
        (Cause::Database, Language::French) => {
            "Kalamu n’a pas pu ouvrir sa base de données des traitements (jobs.sqlite). Le \
             disque est peut-être plein, ou le fichier est peut-être endommagé."
        }
        (Cause::Database, Language::German) => {
            "Kalamu konnte seine Auftragsdatenbank (jobs.sqlite) nicht öffnen. Möglicherweise \
             ist das Laufwerk voll oder die Datei ist beschädigt."
        }
        (Cause::NewerDatabase, Language::English) => {
            "Your job database (jobs.sqlite) was last used by a newer version of Kalamu. This \
             version cannot read it safely, so it has left it as it was. Install the newer \
             version again to open your jobs."
        }
        (Cause::NewerDatabase, Language::French) => {
            "Votre base de données des traitements (jobs.sqlite) a été utilisée en dernier par \
             une version plus récente de Kalamu. Cette version ne peut pas la lire sans risque \
             et l’a laissée telle quelle. Installez de nouveau la version plus récente pour \
             retrouver vos traitements."
        }
        (Cause::NewerDatabase, Language::German) => {
            "Ihre Auftragsdatenbank (jobs.sqlite) wurde zuletzt von einer neueren Version von \
             Kalamu verwendet. Diese Version kann sie nicht sicher lesen und hat sie unverändert \
             gelassen. Installieren Sie die neuere Version erneut, um Ihre Aufträge zu öffnen."
        }
        (Cause::Libraries, Language::English) => {
            "Kalamu could not open its saved prompts, pipelines, workflows or export profiles. \
             The disk may be full, or a file may be damaged."
        }
        (Cause::Libraries, Language::French) => {
            "Kalamu n’a pas pu ouvrir ses prompts, configurations, chaînes de traitement ou \
             profils d’export enregistrés. Le disque est peut-être plein, ou un fichier est \
             peut-être endommagé."
        }
        (Cause::Libraries, Language::German) => {
            "Kalamu konnte seine gespeicherten Prompts, Pipelines, Arbeitsabläufe oder \
             Exportprofile nicht öffnen. Möglicherweise ist das Laufwerk voll oder eine Datei \
             ist beschädigt."
        }
        (Cause::CommandLine, Language::English) => {
            "Kalamu’s command line (kalamu-cli) is using your data folder. Let it finish, or stop \
             it, then open Kalamu again."
        }
        (Cause::CommandLine, Language::French) => {
            "La ligne de commande de Kalamu (kalamu-cli) utilise votre dossier des données. \
             Laissez-la finir, ou arrêtez-la, puis rouvrez Kalamu."
        }
        (Cause::CommandLine, Language::German) => {
            "Die Befehlszeile von Kalamu (kalamu-cli) verwendet gerade Ihren Datenordner. Warten \
             Sie, bis der Vorgang abgeschlossen ist, oder beenden Sie ihn, und öffnen Sie Kalamu \
             dann erneut."
        }
        (Cause::Window, lang) => window_advice(webview, lang),
    };
    let details = match lang {
        Language::English | Language::German => "Details",
        Language::French => "Détails",
    };
    // French sets a no-break space before a colon, as the interface does.
    let colon = match lang {
        Language::French => "\u{a0}:",
        Language::English | Language::German => ":",
    };
    let mut text = format!("{what}\n\n{details}{colon} {detail}");
    if let Some(logs) = logs {
        let logs = crate::platform::shown_path(logs);
        let line = match lang {
            Language::English => format!("Kalamu’s logs are in {}", logs.display()),
            Language::French => format!("Les journaux de Kalamu sont dans {}", logs.display()),
            Language::German => format!("Die Protokolle von Kalamu liegen in {}", logs.display()),
        };
        text.push_str("\n\n");
        text.push_str(&line);
    }
    (title.to_owned(), text)
}

pub(super) fn missing_message(folder: &Path, usual: &Path, system: &[String]) -> Asked {
    let lang = language(system);
    let folder = crate::platform::shown_path(folder);
    let usual = crate::platform::shown_path(usual);
    let (title, text, go, quit) = match lang {
        Language::English => (
            "Kalamu’s data folder cannot be found",
            format!(
                "Kalamu’s data was moved to {}, which cannot be found. If it is on a disk that \
                 is not connected, quit, connect it, and open Kalamu again.\n\nKalamu can also \
                 open with the folder on this computer, {}, as it was before the move. Work done \
                 there is not in the moved folder.",
                folder.display(),
                usual.display()
            ),
            "Use the folder on this computer",
            "Quit",
        ),
        Language::French => (
            "Le dossier des données de Kalamu est introuvable",
            format!(
                "Les données de Kalamu ont été déplacées dans {}, introuvable. S’il est sur un \
                 disque qui n’est pas branché, quittez, branchez-le et rouvrez Kalamu.\n\nKalamu \
                 peut aussi s’ouvrir avec le dossier de cet ordinateur, {}, tel qu’il était \
                 avant le déplacement. Le travail fait là n’est pas dans le dossier déplacé.",
                folder.display(),
                usual.display()
            ),
            "Utiliser le dossier de cet ordinateur",
            "Quitter",
        ),
        Language::German => (
            "Der Datenordner von Kalamu wurde nicht gefunden",
            format!(
                "Die Daten von Kalamu wurden nach {} verschoben, aber dieser Ordner wurde nicht \
                 gefunden. Falls er auf einem nicht angeschlossenen Laufwerk liegt, beenden Sie \
                 Kalamu, schließen Sie das Laufwerk an und öffnen Sie Kalamu erneut.\n\nKalamu \
                 kann auch mit dem Ordner auf diesem Computer ({}) starten, so wie er vor dem \
                 Verschieben war. Dort erledigte Arbeit ist im verschobenen Ordner nicht \
                 enthalten.",
                folder.display(),
                usual.display()
            ),
            "Ordner auf diesem Computer verwenden",
            "Beenden",
        ),
    };
    Asked {
        title: title.to_owned(),
        text,
        go: go.to_owned(),
        quit: quit.to_owned(),
    }
}

/// A question asked before the window opens (a damaged database, a moved folder not found): its
/// title and text, and its two buttons.
pub(super) struct Asked {
    pub(super) title: String,
    pub(super) text: String,
    /// The button that goes on: sets the damaged file aside, or uses the usual folder.
    pub(super) go: String,
    pub(super) quit: String,
}

impl Asked {
    /// The two buttons, **Quit** in the default slot (the first, in rfd 0.18 the task dialog's
    /// default button on Windows and the alert's on macOS): the one Return presses, and the
    /// answer macOS gave when Kalamu was quit while the question was up (the Dock's *Quit*).
    pub(super) fn buttons(&self) -> rfd::MessageButtons {
        rfd::MessageButtons::OkCancelCustom(self.quit.clone(), self.go.clone())
    }

    /// Whether the answer goes on: only a click on the button that goes on. Anything else (Quit,
    /// Escape, the window closed, a quit sent to the app, a dialog that could not be shown)
    /// quits.
    pub(super) fn went_on(&self, answer: rfd::MessageDialogResult) -> bool {
        matches!(answer, rfd::MessageDialogResult::Custom(label) if label == self.go)
    }
}

pub(super) fn damaged_message(
    damage: &kalamu_store::protect::Damage,
    folder: &Path,
    logs: Option<&Path>,
    system: &[String],
) -> Asked {
    let lang = language(system);
    let folder = folder.display();
    let (title, what, go) = match (&damage.latest, lang) {
        (Some(copy), Language::English) => (
            "Kalamu’s job database cannot be read",
            format!(
                "Kalamu’s job database (jobs.sqlite) is damaged and cannot be read. Kalamu can \
                 put it aside, without deleting it, and open in its place the copy it made on \
                 {}. Work done since that copy is not in it.\n\nThe damaged file will be kept \
                 in {folder}",
                day(copy.made, Language::English)
            ),
            "Open the copy",
        ),
        (Some(copy), Language::French) => (
            "La base de données de Kalamu ne peut pas être lue",
            format!(
                "La base de données des traitements de Kalamu (jobs.sqlite) est endommagée et \
                 ne peut pas être lue. Kalamu peut la mettre de côté, sans l’effacer, et ouvrir \
                 à sa place la copie faite le {}. Le travail fait depuis cette copie n’y est \
                 pas.\n\nLe fichier endommagé sera gardé dans {folder}",
                day(copy.made, Language::French)
            ),
            "Ouvrir la copie",
        ),
        (Some(copy), Language::German) => (
            "Die Auftragsdatenbank von Kalamu kann nicht gelesen werden",
            format!(
                "Die Auftragsdatenbank von Kalamu (jobs.sqlite) ist beschädigt und kann nicht \
                 gelesen werden. Kalamu kann sie ohne sie zu löschen beiseitelegen und \
                 stattdessen die Sicherungskopie vom {} öffnen. Seitdem erledigte Arbeit ist \
                 darin nicht enthalten.\n\nDie beschädigte Datei bleibt in {folder} erhalten",
                day(copy.made, Language::German)
            ),
            "Kopie öffnen",
        ),
        (None, Language::English) => (
            "Kalamu’s job database cannot be read",
            format!(
                "Kalamu’s job database (jobs.sqlite) is damaged and cannot be read, and there \
                 is no copy of it yet. Kalamu can put it aside, without deleting it, and start \
                 with an empty list of jobs.\n\nThe damaged file will be kept in {folder}"
            ),
            "Start with an empty list",
        ),
        (None, Language::French) => (
            "La base de données de Kalamu ne peut pas être lue",
            format!(
                "La base de données des traitements de Kalamu (jobs.sqlite) est endommagée et \
                 ne peut pas être lue, et il n’en existe encore aucune copie. Kalamu peut la \
                 mettre de côté, sans l’effacer, et démarrer avec une liste de traitements \
                 vide.\n\nLe fichier endommagé sera gardé dans {folder}"
            ),
            "Démarrer avec une liste vide",
        ),
        (None, Language::German) => (
            "Die Auftragsdatenbank von Kalamu kann nicht gelesen werden",
            format!(
                "Die Auftragsdatenbank von Kalamu (jobs.sqlite) ist beschädigt und kann nicht \
                 gelesen werden, und es gibt noch keine Sicherungskopie. Kalamu kann sie ohne \
                 sie zu löschen beiseitelegen und mit einer leeren Auftragsliste starten.\n\nDie \
                 beschädigte Datei bleibt in {folder} erhalten"
            ),
            "Mit leerer Liste starten",
        ),
    };
    let (details, quit) = match lang {
        Language::English => ("Details:", "Quit"),
        Language::French => ("Détails\u{a0}:", "Quitter"),
        Language::German => ("Details:", "Beenden"),
    };
    let mut text = format!("{what}\n\n{details} {}", damage.reason);
    if let Some(logs) = logs {
        let logs = crate::platform::shown_path(logs);
        text.push_str("\n\n");
        text.push_str(&match lang {
            Language::English => format!("Kalamu’s logs are in {}", logs.display()),
            Language::French => format!("Les journaux de Kalamu sont dans {}", logs.display()),
            Language::German => format!("Die Protokolle von Kalamu liegen in {}", logs.display()),
        });
    }
    Asked {
        title: title.to_owned(),
        text,
        go: go.to_owned(),
        quit: quit.to_owned(),
    }
}

/// A copy's day, in UTC, in words: `24 November 2026`, `24 novembre 2026`, `24. November 2026`.
pub(super) fn day(made: kalamu_core::Timestamp, lang: Language) -> String {
    const EN: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    const FR: [&str; 12] = [
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ];
    const DE: [&str; 12] = [
        "Januar",
        "Februar",
        "März",
        "April",
        "Mai",
        "Juni",
        "Juli",
        "August",
        "September",
        "Oktober",
        "November",
        "Dezember",
    ];
    let months = match lang {
        Language::English => &EN,
        Language::French => &FR,
        Language::German => &DE,
    };
    let date = made.utc_date();
    let mut parts = date.split('-');
    let (Some(year), Some(month), Some(d)) = (parts.next(), parts.next(), parts.next()) else {
        return date;
    };
    let month = month
        .parse::<usize>()
        .ok()
        .and_then(|m| months.get(m.wrapping_sub(1)).copied());
    match (month, d.parse::<u32>()) {
        (Some(month), Ok(d)) if lang == Language::German => format!("{d}. {month} {year}"),
        (Some(month), Ok(d)) => format!("{d} {month} {year}"),
        _ => date,
    }
}
