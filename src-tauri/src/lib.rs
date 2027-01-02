//! The Tauri shell: wires the engine to the operating system (its keychain, the app data
//! folder, the window, taskbar or Dock) and exposes it to the interface through typed commands
//! and events. What differs between Windows and macOS is in [`platform`].

mod activity;
mod command_names;
mod commands;
mod database;
mod errors;
mod forward;
mod grants;
mod ipc;
mod logging;
mod platform;
mod secrets;
mod setup;
mod start_failure;
mod storage;
#[cfg(feature = "test-overrides")]
mod test_overrides;
mod tray;

// The test build leaves out the single-instance plugin and Tauri's dialogs (`run`), their
// dependencies still declared.
#[cfg(feature = "test-overrides")]
use {tauri_plugin_dialog as _, tauri_plugin_single_instance as _};

use tauri::{Emitter, Manager};

use crate::commands::AppState;
// The settings file and the list of files exports wrote, shared with `kalamu-cli`
// (`kalamu-shell`).
use kalamu_shell::{exports, settings};

/// Locks `mutex`, taking the value back from a thread that panicked while holding it: what
/// the shell keeps behind a lock (settings, lists, a stop signal) is whole after each write,
/// so a panic elsewhere never leaves the window without it. Every lock in the shell goes here.
pub(crate) fn lock<T: ?Sized>(mutex: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Name of the event carrying [`kalamu_core::ProgressEvent`]s.
pub const PROGRESS_EVENT: &str = "progress";
/// Sent when the follower of the engine's events fell behind and some were dropped: what they
/// said cannot be sent, so the interface reads the jobs, the runs and what waits again.
pub const PROGRESS_RESYNC_EVENT: &str = "progress-resync";
/// Sent when the window is closed or the app quit while jobs run or changes are not saved, so
/// the interface can ask first; it carries whether jobs run, to ask about them next.
pub const CLOSE_REQUESTED_EVENT: &str = "close-requested";
/// Sent by the application menu's Settings… on macOS, so the interface opens Settings.
pub const OPEN_SETTINGS_EVENT: &str = "open-settings";
/// Name of the event carrying [`kalamu_search::SearchProgress`]: how far a project's text is
/// prepared for searching.
pub const SEARCH_PROGRESS_EVENT: &str = "search-progress";
/// Name of the event carrying [`kalamu_engine::MeaningProgress`]: how far a project's text is
/// prepared for the search by meaning, after each batch.
pub const MEANING_PROGRESS_EVENT: &str = "meaning-progress";
/// Sent when what the offline status reports changed outside a command: the graphics processor
/// the OCR models use, found after start-up.
pub const OFFLINE_CHANGED_EVENT: &str = "offline-changed";
/// Name of the event carrying [`commands::offline::DownloadProgress`]: how many bytes of an
/// offline model's download have come, twice a second while it runs.
pub const OFFLINE_DOWNLOAD_EVENT: &str = "offline-download";
/// Sent when events of the search by meaning's progress were dropped on their way: the
/// interface reads the project's preparation again.
pub const MEANING_RESYNC_EVENT: &str = "meaning-resync";
/// Name of the event carrying [`StateChanged`]: a command `kalamu-cli` handed to the running app
/// changed its settings, its keys or its servers, which the window holds a copy of.
pub const STATE_CHANGED_EVENT: &str = "state-changed";

/// What a command handed by `kalamu-cli` changed of the app's state, for the window to read
/// again ([`STATE_CHANGED_EVENT`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum StateChanged {
    Settings,
    Keys,
    Servers,
    /// Jobs renamed or deleted.
    Jobs,
    /// The list of projects: one made, renamed, archived, kept on this computer or deleted.
    Projects,
}

/// Sent when the catalogue was refreshed at start-up, after the interface first read it: the
/// models it lists and the release it names are read again.
pub const CATALOG_CHANGED_EVENT: &str = "catalog-changed";
/// Name of the event carrying [`kalamu_core::ProjectFileProgress`]: how far a project file is
/// written or opened, in bytes of the files it carries.
pub const PROJECT_FILE_PROGRESS_EVENT: &str = "project-file-progress";
/// Name of the event carrying [`kalamu_core::LookProgress`]: how far a search of a folder for
/// a project's missing originals has looked.
pub const ORIGINALS_PROGRESS_EVENT: &str = "originals-progress";
/// The same for a look in a project's folders for what is new.
pub const NEW_FILES_PROGRESS_EVENT: &str = "new-files-progress";
/// Name of the event carrying [`kalamu_iiif::FetchProgress`]: how many pages of a library's
/// volume are fetched, after each page.
pub const LIBRARY_PROGRESS_EVENT: &str = "library-progress";
/// Name of the event carrying [`kalamu_core::pull::PullProgress`]: how far Ollama on this
/// computer has come downloading a model asked from Settings (#374).
pub const OLLAMA_PULL_EVENT: &str = "ollama-pull";

/// The data folder each system keeps (`platform`); in the test build, the one its run names,
/// with nothing of a researcher's read or moved.
fn data_folder() -> (
    tauri::utils::config::AppDirectoriesOverride,
    platform::Moved,
) {
    #[cfg(feature = "test-overrides")]
    if let Some(folder) = test_overrides::data_folder() {
        return (
            tauri::utils::config::AppDirectoriesOverride::Root(folder),
            platform::Moved::Nothing,
        );
    }
    // A moved data folder, and the switch of a move waiting for this launch (`storage`).
    let (folders, moved) = platform::data_folder();
    (storage::settle(folders), moved)
}

pub fn run() {
    // Before any program is started: none may outlive the app.
    platform::keep_children();
    // The data folder is settled, and an earlier one moved into it, before Tauri builds the
    // window, whose webview data goes there too.
    let (folders, moved) = data_folder();
    // Known now, for a launch that fails before setup has started logging there.
    let logs = platform::log_folder(&folders);
    // WebView2 missing, said in Kalamu's message before Tauri says it in its own (Windows).
    if let Some(detail) = platform::webview_missing() {
        setup::fail_before_setup(
            &start_failure::StartError::new(start_failure::Cause::Window, detail),
            logs.as_deref(),
        );
    }
    let mut context = tauri::generate_context!();
    context.config_mut().app.app_directories_override = Some(folders);
    // The test build's window opens the DevTools protocol for its driver, when asked.
    #[cfg(feature = "test-overrides")]
    if let Some(arguments) = test_overrides::browser_arguments() {
        for window in &mut context.config_mut().app.windows {
            window.additional_browser_args = Some(arguments.clone());
        }
    }
    let builder = tauri::Builder::default();
    // The test build, its data apart, runs beside an installed Kalamu rather than focusing it.
    #[cfg(not(feature = "test-overrides"))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
        // Also when the window was hidden in the tray.
        commands::window::show_main_window(app);
    }));
    // In the test build, dialogs answered from a queue the driver writes (`test_overrides`).
    #[cfg(not(feature = "test-overrides"))]
    let builder = builder.plugin(tauri_plugin_dialog::init());
    #[cfg(feature = "test-overrides")]
    let builder = builder.plugin(test_overrides::dialogs());
    let result = builder
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .setup(move |app| setup::setup(app, moved))
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                // While something runs, or while changes not saved would be lost with the window
                // (not when it only hides, on macOS), the interface asks first: about the changes,
                // then about what the event says runs. Otherwise the window closes, or on macOS
                // hides with the app left in the Dock.
                let state = window.state::<AppState>();
                let work = commands::window::at_work(&state);
                let draft = !platform::CLOSE_HIDES_WINDOW && commands::window::draft_open(&state);
                if work.any() || draft {
                    api.prevent_close();
                    let _ = window.emit(CLOSE_REQUESTED_EVENT, work);
                } else if platform::CLOSE_HIDES_WINDOW {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::settings::app_info,
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::settings::providers_to_consent,
            commands::settings::consent_providers,
            commands::settings::get_catalog,
            commands::settings::refresh_catalog,
            commands::settings::catalog_refused,
            commands::settings::task_rules,
            commands::settings::newer_release,
            commands::settings::clear_unused_results,
            commands::settings::unused_results,
            commands::database::database_copies,
            commands::database::open_database_copy,
            commands::database::check_second_place,
            commands::database::set_second_place,
            commands::database::bring_in_database_copy,
            commands::storage::storage_report,
            commands::storage::show_folder,
            commands::storage::clear_listening_copies,
            commands::storage::check_data_move,
            commands::storage::move_data_folder,
            commands::storage::cancel_data_move,
            commands::storage::restart_to_move,
            commands::command_line::command_line,
            commands::command_line::put_command_line_on_path,
            commands::command_line::take_command_line_off_path,
            commands::keys::key_status,
            commands::keys::set_api_key,
            commands::keys::clear_api_key,
            commands::keys::test_api_key,
            commands::servers::list_servers,
            commands::servers::find_server,
            commands::servers::try_server_model,
            commands::servers::cancel_server_trial,
            commands::servers::save_server,
            commands::servers::remove_server,
            commands::ollama_here::ollama_here,
            commands::ollama_pull::ollama_suggestions,
            commands::ollama_pull::pull_ollama_model,
            commands::ollama_pull::stop_ollama_pull,
            commands::offline::offline_status,
            commands::offline::download_model,
            commands::offline::cancel_model_download,
            commands::offline::remove_model,
            commands::presets::list_presets,
            commands::presets::save_preset,
            commands::presets::delete_preset,
            commands::presets::duplicate_preset,
            commands::presets::export_presets,
            commands::presets::import_presets,
            commands::pipelines::list_pipelines,
            commands::pipelines::job_pipeline,
            commands::pipelines::save_pipeline,
            commands::pipelines::delete_pipeline,
            commands::pipelines::export_pipeline,
            commands::pipelines::import_pipeline,
            commands::workflows::list_workflows,
            commands::workflows::save_workflow,
            commands::workflows::edit_workflow,
            commands::workflows::preset_pipeline,
            commands::workflows::example_workflow,
            commands::workflows::duplicate_workflow,
            commands::workflows::delete_workflow,
            commands::workflows::export_workflow,
            commands::workflows::import_workflow,
            commands::workflows::start_run,
            commands::workflows::list_runs,
            commands::workflows::get_run,
            commands::workflows::job_step,
            commands::workflows::approve_step,
            commands::workflows::run_providers_ahead,
            commands::workflows::cancel_run,
            commands::workflows::delete_run,
            commands::jobs::expand_paths,
            commands::jobs::folders_to_ask,
            commands::jobs::keep_access,
            commands::jobs::inspect_files,
            commands::jobs::image_document,
            commands::jobs::check_photos,
            commands::jobs::check_sides,
            commands::jobs::stop_photo_checks,
            commands::jobs::page_to_prepare,
            commands::jobs::save_preparations,
            commands::jobs::source_warnings,
            commands::jobs::labels_after,
            commands::library::read_library_address,
            commands::library::library_thumbnail,
            commands::library::fetch_library_pages,
            commands::library::stop_library_fetch,
            commands::jobs::inspect_links,
            commands::jobs::estimate_cost,
            commands::jobs::create_job,
            commands::jobs::prompt_fingerprints,
            commands::jobs::interview_job,
            commands::jobs::screening_job,
            commands::jobs::task_choices,
            commands::jobs::resolve_setups,
            commands::jobs::start_job,
            commands::jobs::providers_ahead,
            commands::spending::set_job_ceiling,
            commands::spending::spending_report,
            commands::spending::export_spending,
            commands::sample::rest_estimate,
            commands::sample::rest_of_sample,
            commands::sample::compare_job,
            commands::sample::compare_estimate,
            commands::sample::reviewed_sources,
            commands::jobs::pause_job,
            commands::jobs::cancel_job,
            commands::jobs::retry_failed,
            commands::jobs::delete_job,
            commands::jobs::delete_jobs,
            commands::jobs::list_jobs,
            commands::jobs::job_summary,
            commands::jobs::job_sources,
            commands::jobs::get_job,
            commands::jobs::job_progress,
            commands::jobs::job_text_outputs,
            commands::jobs::snapshot_job,
            commands::jobs::derived_state,
            commands::units::units_view,
            commands::units::seed_units,
            commands::units::save_unit,
            commands::units::delete_unit,
            commands::units::join_units,
            commands::units::split_unit,
            commands::units::unit_sources,
            commands::units::export_units,
            commands::jobs::job_outputs,
            commands::jobs::open_output,
            commands::jobs::open_original,
            commands::jobs::rename_job,
            commands::review::source_pieces,
            commands::review::piece_as_left,
            commands::review::piece_preview,
            commands::review::page_regions,
            commands::review::plain_text,
            commands::review::drawn_regions,
            commands::review::save_region,
            commands::review::remove_region,
            commands::review::restore_region,
            commands::review::piece_thumbnail,
            commands::review::piece_audio,
            commands::review::source_text,
            commands::review::save_correction,
            commands::review::save_corrections,
            commands::review::edit_rows,
            commands::review::edit_cited,
            commands::review::cited_source,
            commands::review::rename_listed,
            commands::review::add_listed,
            commands::passage::passage_estimate,
            commands::passage::ask_passage,
            commands::passage::cancel_passage,
            commands::passage::accept_passage,
            commands::passage::discard_passage,
            commands::passage::undo_passage,
            commands::region_reading::region_reading_estimate,
            commands::region_reading::ask_region_reading,
            commands::region_reading::cancel_region_reading,
            commands::region_reading::accept_region_reading,
            commands::region_reading::discard_region_reading,
            commands::region_reading::undo_region_reading,
            commands::review::save_speaker_names,
            commands::review::compare_source,
            commands::review::job_scores,
            commands::review::job_agreement,
            commands::review::diff_texts,
            commands::projects::list_projects,
            commands::projects::create_project,
            commands::projects::update_project,
            commands::projects::archive_project,
            commands::projects::set_project_kept_here,
            commands::projects::job_kept_here,
            commands::projects::sources_kept_here,
            commands::review::export_qda,
            commands::projects::delete_project,
            commands::projects::project_view,
            commands::project_documents::create_collection,
            commands::project_documents::rename_collection,
            commands::project_documents::delete_collection,
            commands::project_documents::add_documents,
            commands::project_documents::rename_document,
            commands::project_documents::delete_documents,
            commands::project_documents::add_to_collection,
            commands::project_documents::remove_from_collection,
            commands::project_documents::tag_documents,
            commands::project_documents::untag_documents,
            commands::project_documents::describe_document,
            commands::project_documents::set_source_defaults,
            commands::project_documents::rename_tag,
            commands::projects::export_descriptions,
            commands::references::read_references,
            commands::references::fill_references,
            commands::references::unfill_references,
            commands::references::forget_reference,
            commands::projects::export_answers,
            commands::project_documents::document_sources,
            commands::project_documents::selection_comparison,
            commands::profiles::list_export_profiles,
            commands::profiles::save_export_profile,
            commands::profiles::duplicate_export_profile,
            commands::profiles::delete_export_profile,
            commands::profiles::check_export_profile,
            commands::profiles::profile_starter,
            commands::profiles::project_answer_fields,
            commands::profiles::share_export_profile,
            commands::profiles::import_export_profile,
            commands::questions::list_question_sets,
            commands::questions::edit_question_set,
            commands::questions::save_question_set,
            commands::questions::duplicate_question_set,
            commands::questions::delete_question_set,
            commands::questions::export_question_sets,
            commands::questions::import_question_sets,
            commands::decisions::decision_table,
            commands::decisions::export_job_to,
            commands::decisions::decision_sort,
            commands::decisions::decision_calibration,
            commands::decisions::export_decision_sample,
            commands::decisions::compare_decision_sample,
            commands::decisions::apply_decisions,
            commands::decisions::decide_documents,
            commands::project_documents::merge_documents,
            commands::project_documents::document_detail,
            commands::project_jobs::set_preferred,
            commands::project_jobs::attach_plan,
            commands::project_jobs::attach_job,
            commands::project_jobs::link_job,
            commands::project_jobs::link_jobs,
            commands::project_jobs::detach_job,
            commands::project_jobs::review_queue,
            commands::project_jobs::set_review_sample,
            commands::project_jobs::set_result_aside,
            commands::project_jobs::keep_aside,
            commands::project_jobs::export_review_manifest,
            commands::project_jobs::project_models,
            commands::project_jobs::export_project_models,
            commands::handoff::handoff_preview,
            commands::handoff::approve_handoff,
            commands::handoff::handoffs,
            commands::handoff::handoff,
            commands::handoff::handoff_of_job,
            commands::handoff::export_handoff,
            commands::matrix::answer_matrix,
            commands::matrix::export_answer_matrix,
            commands::matrix::export_matrix_evidence,
            commands::bibliography::typed_pages,
            commands::bibliography::bibliography_pages,
            commands::bibliography::document_references,
            commands::bibliography::edit_reference,
            commands::bibliography::reference_counts,
            commands::bibliography::export_references,
            commands::translation::translation_checks,
            commands::translation::accept_translation_doubt,
            commands::translation::export_translation_report,
            commands::transcripts::look_at_captions,
            commands::transcripts::look_at_recording,
            commands::transcripts::import_captions,
            commands::transcripts::paired_recordings,
            commands::transcripts::pair_recording,
            commands::ocr_xml::look_at_ocr_xml,
            commands::ocr_xml::look_at_scan,
            commands::ocr_xml::import_ocr_xml,
            commands::ocr_xml::paired_scans,
            commands::ocr_xml::pair_scan,
            commands::project_file::plan_project_file,
            commands::project_file::save_project_file,
            commands::project_file::open_project_file,
            commands::project_file::check_project_file,
            commands::originals::find_originals,
            commands::originals::stop_finding_originals,
            commands::originals::relink_originals,
            commands::new_files::count_new_files,
            commands::new_files::find_new_files,
            commands::new_files::stop_looking_for_new_files,
            commands::new_files::leave_new_files_out,
            commands::new_files::ask_of_project_folder,
            commands::dictionary::dictionary_view,
            commands::dictionary::dictionary_evidence,
            commands::dictionary::dictionary_merge,
            commands::dictionary::dictionary_split,
            commands::dictionary::dictionary_relabel,
            commands::dictionary::dictionary_set_reviewed,
            commands::dictionary::dictionary_keep_apart,
            commands::dictionary::dictionary_undo_apart,
            commands::dictionary::export_dictionary,
            commands::dictionary::dictionary_plan,
            commands::dictionary::dictionary_propose,
            commands::dictionary::dictionary_proposals,
            commands::dictionary::dictionary_dismiss,
            commands::dictionary::dictionary_forget_request,
            commands::pseudonyms::dictionary_set_replacement,
            commands::dictionary::dictionary_set_translation,
            commands::dictionary::dictionary_glossary,
            commands::pseudonyms::dictionary_suggest_replacement,
            commands::pseudonyms::dictionary_replacement_count,
            commands::pseudonyms::export_replacement_table,
            commands::pseudonyms::pseudonymised_document,
            commands::pseudonyms::pseudonym_leave_as_written,
            commands::pseudonyms::pseudonym_replace_too,
            commands::pseudonyms::export_pseudonymised,
            commands::search::project_search,
            commands::search::rebuild_search_index,
            commands::search::prepare_project_search,
            commands::search::project_concordance,
            commands::search::export_concordance,
            commands::search::check_quotation,
            commands::search::check_draft,
            commands::search::export_quotations,
            commands::reuse::project_reused,
            commands::reuse::documents_read,
            commands::reuse::say_reused,
            commands::reuse::reuse_decisions,
            commands::reuse::export_reused,
            commands::reuse::export_reuse_decisions,
            commands::search::project_timeline,
            commands::search::export_timeline,
            commands::meaning::meaning_status,
            commands::meaning::choose_meaning_model,
            commands::meaning::consent_meaning,
            commands::meaning::prepare_meaning,
            commands::meaning::prepare_meaning_media,
            commands::meaning::pause_meaning,
            commands::meaning::cancel_meaning,
            commands::meaning::remove_meaning_space,
            commands::meaning::meaning_search,
            commands::meaning::meaning_map,
            commands::meaning::meaning_neighbours,
            commands::meaning::meaning_answer_estimate,
            commands::meaning::meaning_answer,
            commands::meaning::cancel_meaning_answer,
            commands::window::set_shell_labels,
            commands::window::hide_window,
            commands::window::set_draft_open,
            commands::window::quit_app,
            commands::interface_errors::log_interface_error,
            commands::diagnostics::diagnostics_contents,
            commands::diagnostics::save_diagnostics,
            commands::themes::project_theme_matrix,
            commands::themes::export_theme_matrix_csv,
            commands::themes::export_theme_quotations_csv,
            commands::themes::export_project_qda,
            commands::themes::estimate_theme_synthesis,
            commands::themes::synthesise_theme,
            commands::themes::estimate_next_interview,
            commands::themes::next_interview_brief,
            commands::themes::cancel_cross_interview,
            commands::memos::list_memos,
            commands::memos::save_memo,
            commands::memos::delete_memo,
            commands::memos::export_memos_markdown,
            commands::pseudonyms::create_pseudonymised_snapshot,
            commands::register_checks::list_register_check_sets,
            commands::register_checks::save_register_check_set,
            commands::register_checks::duplicate_register_check_set,
            commands::register_checks::delete_register_check_set,
            commands::register_checks::export_register_check_sets,
            commands::register_checks::import_register_check_sets,
            commands::register_checks::preview_register_checks,
            commands::register_checks::attach_register_checks,
            commands::register_checks::detach_register_checks,
            commands::register_checks::register_check_report,
            commands::register_checks::decide_register_finding,
            commands::register_checks::reopen_register_finding,
            commands::register_checks::export_register_exceptions,
        ])
        .build(context)
        .map(|app| {
            app.run(|app, event| {
                // Every way of quitting ends here: the files corrections left out of date are
                // written before the process ends, and Whisper's model is released before the
                // process's own clean-up would find it loaded.
                if matches!(event, tauri::RunEvent::Exit) {
                    ipc::stop(app);
                    commands::window::write_before_exit(app);
                    commands::window::release_before_exit(app);
                    tracing::info!("the app ends");
                }
                platform::on_run_event(app, event);
            });
        });
    // Tauri could not start at all (its event loop, a plugin): said as setup's failures are,
    // through the same message. A window that cannot be made is setup's own (`"create": false`).
    if let Err(e) = result {
        setup::fail_before_setup(
            &start_failure::StartError::new(start_failure::Cause::Window, e),
            logs.as_deref(),
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::command_names::COMMANDS;
    use kalamu_catalog::Catalog;

    /// The bounds Settings keeps its fields within as they are typed: the pages sent at the same
    /// time and a provider's requests a minute, as the settings bound them. `cargo test` keeps
    /// `src/lib/settingsLimits.json` current, as core does `coreLists.json`; the interface
    /// imports it, so the two cannot drift.
    #[test]
    fn export_settings_limits_for_the_interface() -> Result<(), Box<dyn std::error::Error>> {
        let limits = serde_json::json!({
            "most_at_once": crate::settings::MOST_AT_ONCE,
            "most_per_minute": crate::settings::MOST_PER_MINUTE,
        });
        kalamu_core::test_support::write_interface_json("src/lib/settingsLimits.json", &limits)
    }

    /// The handler, the command list and the capability must agree: a command missing from
    /// any of them is a rejected call at run time, and a name listed twice hides a mistake.
    #[test]
    fn every_command_is_registered_listed_and_granted() {
        use std::collections::BTreeSet;

        fn duplicates<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
            let mut seen = BTreeSet::new();
            names.into_iter().filter(|n| !seen.insert(*n)).collect()
        }

        let lib = include_str!("lib.rs");
        let handler_start = lib.find("generate_handler![").unwrap();
        let handler_end = handler_start + lib[handler_start..].find("])").unwrap();
        let handler: Vec<&str> = lib[handler_start..handler_end]
            .lines()
            .filter_map(|l| l.trim().strip_prefix("commands::")?.strip_suffix(','))
            .map(|path| path.rsplit("::").next().unwrap())
            .collect();
        assert_eq!(
            duplicates(COMMANDS.iter().copied()),
            [] as [&str; 0],
            "listed twice"
        );
        assert_eq!(
            duplicates(handler.iter().copied()),
            [] as [&str; 0],
            "registered twice"
        );
        assert_eq!(handler, COMMANDS, "generate_handler! and COMMANDS differ");

        let capability: serde_json::Value =
            serde_json::from_str(include_str!("../capabilities/main.json")).unwrap();
        let granted: Vec<String> = capability["permissions"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|p| p.as_str())
            .filter_map(|p| p.strip_prefix("allow-"))
            .map(|p| p.replace('-', "_"))
            .collect();
        assert_eq!(
            duplicates(granted.iter().map(String::as_str)),
            [] as [&str; 0],
            "granted twice"
        );
        let granted: BTreeSet<&str> = granted.iter().map(String::as_str).collect();
        let listed: BTreeSet<&str> = COMMANDS.iter().copied().collect();
        assert_eq!(
            listed.difference(&granted).collect::<Vec<_>>(),
            [] as [&&str; 0],
            "commands not granted"
        );
        assert_eq!(
            granted.difference(&listed).collect::<Vec<_>>(),
            [] as [&&str; 0],
            "permissions for commands that do not exist"
        );
    }

    /// The commands that are not `async` and are handed the app or its state, each with why
    /// that is safe: Tauri runs them on the window's thread, so none may read or write the job
    /// database, the disk or the keychain, nor wait on anything (`commands::off_thread`).
    const ON_THE_WINDOWS_THREAD: &[(&str, &str)] = &[
        ("get_settings", "the settings held in memory"),
        ("get_catalog", "the catalogue held in memory"),
        ("task_rules", "the catalogue held in memory"),
        ("newer_release", "the catalogue held in memory"),
        (
            "providers_to_consent",
            "the settings and the providers held in memory",
        ),
        ("folders_to_ask", "the grants held in memory"),
        ("list_servers", "the servers held in memory"),
        ("list_pipelines", "the library held in memory"),
        ("list_workflows", "the library held in memory"),
        ("list_export_profiles", "the library held in memory"),
        ("list_question_sets", "the library held in memory"),
        ("list_presets", "the prompts held in memory"),
        (
            "edit_workflow",
            "the editor's rules on the prompts held in memory",
        ),
        ("stop_photo_checks", "raises stop signals"),
        ("pause_meaning", "raises a stop signal"),
        ("cancel_meaning", "raises a stop signal"),
        ("cancel_cross_interview", "raises a stop signal"),
        ("cancel_meaning_answer", "raises a stop signal"),
        ("cancel_model_download", "raises a stop signal"),
        ("cancel_passage", "raises a stop signal"),
        ("cancel_region_reading", "raises a stop signal"),
        ("cancel_server_trial", "ends a task"),
        ("set_draft_open", "sets a flag"),
        (
            "set_shell_labels",
            "the tray's and the menus' words, which the system wants on this thread",
        ),
        ("hide_window", "the window itself"),
    ];

    /// Every command handed the app or its state is `async`, so that what it reads or writes
    /// runs off the window's thread (`commands::off_thread`, `with_state`): a command written
    /// without `async` runs there, and one that reads the job database freezes the window
    /// while a job writes. Those that only read memory or raise a signal are listed, with why.
    #[test]
    fn a_command_handed_the_apps_state_is_async() {
        use std::collections::BTreeSet;

        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/commands");
        let mut on_the_windows_thread = BTreeSet::new();
        let mut commands = 0;
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            for after in source.split("#[tauri::command]").skip(1) {
                // The signature: from the attribute to the body's brace.
                let signature = &after[..after.find('{').unwrap()];
                let Some(at) = signature.find("fn ") else {
                    continue;
                };
                commands += 1;
                let name: String = signature[at + 3..]
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                let is_async = signature[..at].contains("async");
                let handed = ["State<", "AppHandle", "Window"]
                    .iter()
                    .any(|taken| signature[at..].contains(taken));
                if handed && !is_async {
                    on_the_windows_thread.insert(name);
                }
            }
        }
        assert!(commands >= COMMANDS.len(), "the commands were not found");
        let allowed: BTreeSet<String> = ON_THE_WINDOWS_THREAD
            .iter()
            .map(|(name, _)| (*name).to_string())
            .collect();
        assert_eq!(
            on_the_windows_thread
                .difference(&allowed)
                .collect::<Vec<_>>(),
            [] as [&String; 0],
            "not async: make each `async` and do its work through `commands::with_state` or \
             `off_thread`, or list it in ON_THE_WINDOWS_THREAD with why it may run on the \
             window's thread"
        );
        assert_eq!(
            allowed
                .difference(&on_the_windows_thread)
                .collect::<Vec<_>>(),
            [] as [&String; 0],
            "listed in ON_THE_WINDOWS_THREAD, but async now or gone"
        );
        assert!(ON_THE_WINDOWS_THREAD.iter().all(|(_, why)| !why.is_empty()));
    }

    /// Tauri makes no window before setup, which makes them itself, so a webview that cannot be
    /// made is told in the start-up message rather than ending in Tauri's own panic. A system's
    /// configuration that listed its windows again would replace the list, `create` with it.
    #[test]
    fn setup_makes_the_windows() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let windows = config["app"]["windows"].as_array().unwrap();
        assert!(!windows.is_empty());
        assert!(windows.iter().all(|w| w["create"] == false), "{windows:?}");
        for other in [
            include_str!("../tauri.macos.conf.json"),
            include_str!("../tauri.appstore.conf.json"),
            include_str!("../tauri.linux.conf.json"),
            include_str!("../tauri.ffmpeg.conf.json"),
            include_str!("../tauri.ffmpeg.linux.conf.json"),
            include_str!("../tauri.ffmpeg.windows-arm64.conf.json"),
            include_str!("../tauri.ffmpeg.windows-x64.conf.json"),
        ] {
            let other: serde_json::Value = serde_json::from_str(other).unwrap();
            assert!(other["app"]["windows"].is_null(), "{other}");
        }
    }

    /// The opener opens only the addresses its permission lists, and `opener:allow-open-url`
    /// alone lists none: every link in the built app did nothing. The app opens only https
    /// pages (videos, where keys are made, credits, support).
    #[test]
    fn web_pages_are_allowed_to_open() {
        let capability: serde_json::Value =
            serde_json::from_str(include_str!("../capabilities/main.json")).unwrap();
        let allowed: Vec<&str> = capability["permissions"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|p| p["identifier"] == "opener:allow-open-url")
            .flat_map(|p| p["allow"].as_array().into_iter().flatten())
            .filter_map(|entry| entry["url"].as_str())
            .collect();
        assert_eq!(allowed, ["https://*"]);
        // The addresses that come from data rather than code.
        for provider in Catalog::bundled().providers {
            let url = &provider.key_url;
            assert!(url.is_empty() || url.starts_with("https://"), "{url}");
        }
    }
}
