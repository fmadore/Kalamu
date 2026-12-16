# What the command line can do, beside the app

Every new feature, and every existing one, is to be doable with `kalamu-cli` as well as in the
window ([AGENTS.md](../AGENTS.md#before-writing-code)), through the same engine, crates and
`src-tauri/src/headless/`, never a second implementation. This file is the list that rule points
to: what `kalamu-cli` does today, what it does not do yet, and what it never will, with why.
A pull request that closes a gap moves its line to *Done*; one that adds something to the app
adds its line here unless the command line does it in the same pull request.

Inventory of 15 December 2026, from the app's commands (`src-tauri/src/command_names.rs`,
`src-tauri/src/commands/`) against `kalamu-cli`'s subcommands (`crates/cli/src/main.rs`) at
1.16.0; brought up to date on 16 December 2026 with the first two waves of gaps closed (jobs,
projects, Settings and keys; then pipelines, prompts, workflows and runs, a project's search
and themes, servers and offline models) and the third's (among them descriptions, the dictionary
and pseudonyms). The app's command names are given so a gap can be traced to the code that does it.

- **Done**: `kalamu-cli` does it.
- **Missing**: a researcher can do it in the app and not yet on the command line. Order within
  an area is roughly how much a batch would need it.
- **In progress**: being added in an open pull request.
- **Not applicable**: a screen by nature, or the window's own housekeeping; the reason is given.

## Jobs

| What | App command(s) | Command line |
| --- | --- | --- |
| Run a saved pipeline on files, follow it to the end | `create_job`, `start_job`, `job_progress` | **Done**: `run --pipeline` |
| Read the files first: warnings (spreads, resolution, levels), the estimate | `inspect_files`, `source_warnings`, `estimate_cost` | **Done**: `run` prints both before sending |
| List jobs; one job's state | `list_jobs`, `get_job`, `job_sources` | **Done**: `jobs`, `status` |
| Resume a paused or interrupted job; raise its ceiling | `start_job`, `set_job_ceiling`, `job_ceiling` | **Done**: `resume`, `resume --ceiling` |
| Pause a running job | `pause_job` | **Done**: Ctrl+C pauses (exit 130) |
| Batch mode (Cheaper), collected later | `create_job` (pace), `start_job` | **Done**: `pipelines new --pace economy`, `resume` |
| A YouTube link as a source | `inspect_links`, `create_job` | **Done** (#476): `run` takes `https://` links beside files, with `--out`; the video's title is not looked up |
| A folder dropped as files (expanded as New job expands it) | `expand_paths`, `folders_to_ask` | **Done**: `run` takes folders, walked by `kalamu_media::expand`; what the task cannot read is set aside and named, as New job does. `folders_to_ask` is Not applicable: it asks the Mac App Store's sandbox for a folder to write beside, and the command line runs outside any sandbox |
| A job without a saved pipeline (model, prompt and settings as options) | `create_job` | **Done**: `run --task/--model/--prompt/--reasoning/--language/--pace/--format`, the options of `pipelines new` and its checks (`pipelines/make.rs`); without `--model`, the model New job starts with (`Catalog::first_choice` among the models that can run) |
| Several set-ups at once (a comparison) | `create_job` | **Done**: `pipelines new` and `run` take `--model` once per set-up, with `--prompt` and `--reasoning` once for all or once per model in the same order; each set-up is the one New job opens for its model (`Catalog::choice_of`, `request`). `run` runs a pipeline of several set-ups, every set-up priced by `--dry-run`, consent asked once for all their providers, one ceiling for the job. Missing: a set-up's own label and its other New job options (names to spell, translation, the page before) |
| *Analyse this interview*: a transcript analysed with the interview prompt and a question | `interview_job`, `create_job` | **Done**: `interview <job>` (`--setup`, `--source`, `--question`, `--theme`, `--prompt`, `--counter-reading`, `--model`, `--language`, `--project`, `--dry-run`, `--ceiling`, `--allow-send`), the job made by the engine (`kalamu_engine::interview_job`) as the app's dialog makes it; refused for a kept project, for a text too long for the model, and without consent |
| *Which of these speak of my question?*: a project's documents screened | `document_sources`, `screening_job`, `create_job`, `link_job` | **Done**: `projects screen <project> [documents]` (`--question`, `--model`, `--language`, `--dry-run`, `--ceiling`, `--allow-send`), the texts frozen by `headless/starts.rs`, those too long for the model left out as the dialog leaves them, the job made by `kalamu_engine::screening_job` and tied to the project |
| An estimate without running (`--dry-run`) | `estimate_cost` | **Done**: `run --dry-run` |
| Retry a job's failed pieces | `retry_failed` | **Done**: `retry` |
| Rename, delete jobs | `rename_job`, `delete_job`, `delete_jobs` | **Done**: `rename`, `delete` (batches stopped first, `Engine::delete_jobs_and_batches`) |
| Cancel a running job | `cancel_job` | Not applicable: a job runs only while the `kalamu-cli` that started it follows it, holding the data folder, so no second command reaches it; Ctrl+C pauses it (twice stops it at once) and `delete` removes it |
| A sample of pages first, then the rest; compare a sample | `set_review_sample`, `rest_estimate`, `rest_of_sample`, `compare_sample`, `compare_estimate` | **Done**: `run --sample N` (`--spread`), `sample rest` (`--setup`), `sample compare --model` (`--all`), each priced first (`--estimate` stops there), refused for a kept project, joined to the sample's projects (`headless/projects.rs`'s `join_projects`, moved from the app's command), then followed; `sample review` (`--size`, `--seed`, `--collection`, `--document`, `--remove`) draws the review list's random pages |
| Compare with finished work; its scores and agreement | `compare_job`, `job_scores`, `job_agreement`, `reviewed_sources` | **Done**: `compare with` (`--model`, `--prompt`, `--reasoning`, `--file`, `--all`, `--estimate`), `compare scores` (`--file`), `compare agreement`, `compare reviewed`. The app's dialog and the command line send what was chosen, and the engine builds the request once for both (`Engine::compare_request`, `crates/engine/src/compare_asked.rs`) |
| A volume from a library's IIIF manifest address | `read_library_address`, `fetch_library_pages`, `stop_library_fetch` | Missing |
| A photograph's preparation (turn, crop, fold) saved and applied | `check_photos`, `page_to_prepare`, `save_preparations`, `stop_photo_checks` | **Done** for applying saved ones: `run` reads each photograph as its kept preparation says (the engine attaches it when the job is made). Missing: the photographs' checks against each other (`check_photos`). Drawing a crop is a screen (`library_thumbnail` too) |
| Page labels after a page | `labels_after` | Missing: the labels number the pages of several images read as one document (`image_document`), which the command line does not make yet; both would come together |
| A job's snapshot (frozen corrected text) | `snapshot_job` | **Done**: `run --text-of <job>` (`--setup`, `--source`), as *Use this text in a new job* |
| Open a result or an original in another app | `open_output`, `open_original`, `job_text_outputs`, `job_outputs` | Not applicable: the files `export` writes are opened by the researcher's own tools |
| Which providers' jobs wait ahead | `providers_ahead` | Not applicable while one Kalamu at a time runs a folder: the command line runs one job |
| The interface's derived state, prompt fingerprints, access kept | `derived_state`, `prompt_fingerprints`, `keep_access`, `image_document` | Not applicable: the window's own bookkeeping |

## Pipelines, prompts and workflows

| What | App command(s) | Command line |
| --- | --- | --- |
| List, show, make, replace, delete pipelines | `list_pipelines`, `save_pipeline`, `delete_pipeline` | **Done**: `pipelines`, `pipelines show/new/delete` |
| List and show prompts; make one's own from a file | `list_presets`, `save_preset` | **Done**: `prompts`, `prompts show/new` |
| Export a pipeline to cite or share; import one | `export_pipeline`, `import_pipeline` | **Done**: `pipelines export`, `pipelines import`, the record written by the app's code (`headless/exports.rs`'s `write_record`). Missing: `run` taking an exported file without importing it, an open question in #345 |
| Delete, duplicate a prompt; edit a ready-made one; an analysis's fields | `delete_preset`, `duplicate_preset`, `save_preset` | **Done**: `prompts delete` (a ready-made one reset), `prompts duplicate`, `prompts edit` (`--fields`, `--combine`, `--question`, `--themes`), `prompts show --fields` |
| Export and import prompts | `export_presets`, `import_presets` | **Done**: `prompts export`, `prompts import` |
| Workflows: list, save, duplicate, delete, export, import | `list_workflows`, `save_workflow`, `duplicate_workflow`, `delete_workflow`, `export_workflow`, `import_workflow` | **Done**: `workflows`, `workflows show/save/duplicate/delete/export/import`; a workflow is saved from a JSON file (`workflows show --json` writes one) |
| Workflows: built step by step in the editor (a step added, moved, removed; what it reads, its review, prompt and language) | `edit_workflow`, `save_workflow` | **Done**: `workflows new --step`, `workflows step add/move/remove/set`, through the editor's rules in `prompts` (`Workflow::edit`, which `edit_workflow` gives the app), each change saved and checked as **Save** does. Missing: a step made from a prompt alone, on the model New job would offer (its model choice is the front end's, `newJobModels.ts`; `pipelines new` makes the pipeline first), *With the page* and a replaced model's button in a step (a step holds its own copy of the pipeline: change the pipeline and add it again, or change the JSON and `workflows save` it), and the ready-made example workflows, built in the front end from New job's model choice |
| Workflow runs: start, follow, approve a step, cancel, delete | `start_run`, `list_runs`, `get_run`, `job_step`, `approve_step`, `cancel_run`, `delete_run`, `run_providers_ahead` | **Done**: `runs start` (followed until it finishes or waits), `runs`, `runs show` (`--job`), `runs approve`, `runs resume`, `runs cancel`, `runs delete`; consent for `run_providers_ahead` asked before `approve` and `resume`. Missing: a run started on a project's documents (`StartRun::project`), with `run --project`; a run straight from an exported workflow file without importing it, as for `run` (#345's open question): the prompts the file brings must be in the library for the run to freeze them, so `workflows import` then `runs start` does it in two commands |

## Results: review, corrections and export

| What | App command(s) | Command line |
| --- | --- | --- |
| Export a job's results in one format, corrections included | `job_outputs`, `export_source` | **Done**: `export <job> <format>` |
| Export one source of a job | `export_source` | **Done**: `export --source` |
| Coded export for QDA software (REFI-QDA) of a job or project | `export_qda`, `export_project_qda` | **Done**: `qda <job> FILE` (`--setup`; a job that quotes nothing refused), `projects export qda <project> FILE`, made and written by `headless/qda.rs` (moved from both app commands: the project's input, Kalamu's name and version, the room on the disk, the file written whole) |
| Export profiles: list, save, check, share, import | `list_export_profiles`, `save_export_profile`, `duplicate_export_profile`, `delete_export_profile`, `check_export_profile`, `project_answer_fields`, `profile_starter`, `share_export_profile`, `import_export_profile` | **Done**: `profiles`, `profiles show` (`--json` writes the profile), `new --from every/dublin-core` (`profile_starter`), `save FILE` (`--replace`), `check FILE`, `duplicate`, `delete`, `share` (`--fixed-texts`), `import`, `fields <project>` (`project_answer_fields`); the library opened, shared and imported through `headless/profiles.rs`, as the app's commands now do. A column is edited in the profile's JSON, as a workflow's step is |
| A job's text as plain text | `plain_text`, `source_text` | **Done**: `text` (`--source`, `--setup`, `--original`) |
| Differences between two texts or set-ups | `diff_texts`, `compare_source` | **Done**: `compare diff <job> --setup --with` (`--file`), `compare diff-files LEFT RIGHT`, marked `[-…-]{+…+}` or as JSON spans; `compare_source` is `compare scores --file` |
| Correct a text, a table's rows, an answer's citations; name speakers; rename listed names | `save_correction`, `save_corrections`, `edit_rows`, `edit_cited`, `cited_source`, `save_speaker_names`, `rename_listed`, `add_listed` | Not applicable as typed: correcting is reading beside the source. Missing: corrections brought in from a file, should a researcher correct elsewhere |
| Regions drawn on a page; a passage or region read again by a model | `page_regions`, `drawn_regions`, `save_region`, `remove_region`, `restore_region`, `passage_estimate`, `ask_passage`, `accept_passage`, `discard_passage`, `undo_passage`, `cancel_passage`, `region_reading_estimate`, `ask_region_reading`, `accept_region_reading`, `discard_region_reading`, `undo_region_reading`, `cancel_region_reading` | Not applicable: chosen on the page or in the text |
| The review's pages, player and thumbnails | `source_pieces`, `piece_as_left`, `piece_audio`, `piece_preview`, `piece_thumbnail` | Not applicable: the review's screen |
| Analytic units: seed, edit, join, split, export | `units_view`, `seed_units`, `save_unit`, `delete_unit`, `join_units`, `split_unit`, `unit_sources`, `export_units` | **Done**: `units <job>` (`--source`, `--setup`), `units seed`, `add`, `edit` (`--title`, `--pages`), `delete`, `join`, `split --at`, `export FOLDER` (`--unit`), each the engine's call as the *Items* list makes it. Missing: `unit_sources`, the items read in a new job (*Extract the text*, *Analyse*), which `run` would take as it takes `--text-of` (`run --units`, with the files of `run`, which another batch changes) |

## Projects

| What | App command(s) | Command line |
| --- | --- | --- |
| A project kept on this computer refused work that leaves it | (engine, `kept.rs`) | **Done**: refused from `run` and `resume` (exit 5) |
| List, create, update, archive, delete projects; keep one on this computer | `list_projects`, `create_project`, `update_project`, `archive_project`, `delete_project`, `set_project_kept_here`, `job_kept_here`, `sources_kept_here`, `project_view` | **Done**: `projects` (`list`, `show`, `new`, `update`, `archive`, `restore`, `keep`, `lift-lock`, `delete`); `job_kept_here` and `sources_kept_here` are the window's way to offer only local engines, which `run` and `resume` enforce through the engine |
| Documents, collections, tags; jobs linked, preferred results | `add_documents`, `rename_document`, `delete_documents`, `create_collection`, `rename_collection`, `delete_collection`, `add_to_collection`, `remove_from_collection`, `tag_documents`, `untag_documents`, `rename_tag`, `merge_documents`, `document_detail`, `document_sources`, `set_preferred`, `attach_plan`, `attach_job`, `link_job`, `link_jobs`, `detach_job`, `set_source_defaults` | **Done**: `projects add`, `document`, `rename-document`, `delete-documents`, `merge-documents`, `collections`, `tag`, `untag`, `rename-tag`, `prefer`, `attach` (`--plan`), `link`, `detach`. `set_source_defaults` is `projects describe --shared`. Missing: `run --project` (a job made from a project's documents, `document_sources`, linked at once), an option of `run`, whose files another batch of this wave changes |
| Descriptions: one, many from a bibliography, exported | `describe_document`, `read_references`, `fill_references`, `unfill_references`, `export_descriptions` | **Done**: `projects describe` (`--set PART=VALUE`, `--clear`, `--shared`), `projects references read` (the preview, nothing written), `fill --undo-file` (`--document` for some matches only), `unfill`, matched and filled by `headless/references.rs`, as the app's commands; `projects export descriptions` (`--collection`, `--profile`). The undo record is a file of the researcher's, where the dialog keeps it until it closes |
| A project's answers and comparisons exported | `export_answers`, `selection_comparison` | **Done**: `projects export answers`; `projects compare <project> <documents>` (with `--model`, the comparison made on them) |
| A review queue, a sample, results set aside, a review manifest | `review_queue`, `set_result_aside`, `keep_aside`, `export_review_manifest` | **Done** for the manifest: `projects export review` (`--collection`, `--document`); the queue is the review's screen |
| A project saved as one file, opened, checked; originals found again | `plan_project_file`, `save_project_file`, `open_project_file`, `check_project_file`, `find_originals`, `stop_finding_originals`, `relink_originals` | **Done**: `projects save` (`--plan`, `--with-originals`), `open` (`--check`), `find-originals` (`--relink`); stopping a search is Ctrl+C |
| Memos | `list_memos`, `save_memo`, `delete_memo`, `export_memos_markdown` | **Done**: `projects memos` (`new`, `delete`, `export`); a memo on a quotation is written in the app |
| Themes, quotations, a synthesis across interviews, the next interview's brief | `project_theme_matrix`, `export_theme_matrix_csv`, `export_theme_quotations_csv`, `estimate_theme_synthesis`, `synthesise_theme`, `estimate_next_interview`, `next_interview_brief` | **Done**: `projects themes` (`export-matrix`, `export-quotations --theme`, `synthesise --counter-reading`, `next-interview --question --guide --lead`), each call with its estimate first (`--estimate` stops there), refused for a kept project, sent only with consent (`--allow-send` for the run). Stopping the wait (`cancel_cross_interview`) is Ctrl+C, which ends the command; an answer that still comes is kept |

## Search and the dictionary

| What | App command(s) | Command line |
| --- | --- | --- |
| Search a project's text; its index rebuilt | `project_search`, `rebuild_search_index`, `prepare_project_search` | **Done**: `projects search` (`--mode phrase/all-words/near`, `--near`, `--collection`, `--tag`, `--task`, `--review`, `--all-results`, `--generated`), `projects prepare-search`, `projects rebuild-search-index` |
| Search by meaning: model, consent, preparation, questions, map, neighbours, an answer from passages | `meaning_status`, `choose_meaning_model`, `consent_meaning`, `prepare_meaning`, `pause_meaning`, `cancel_meaning`, `remove_meaning_space`, `meaning_search`, `meaning_neighbours`, `meaning_answer_estimate`, `meaning_answer`, `cancel_meaning_answer` | **Done**: `projects meaning` (status), `choose`, `prepare` (followed to its end; Ctrl+C pauses, twice cancels), `ask` (the filters of `search`; `--answer-with MODEL`, `--estimate`), `neighbours`, `remove` (asks, or `--yes`). Consent is for the run only (`--allow-send`, held by the engine's `Meaning::consent_for_now` and never recorded), as the decision of 12 December keeps it; recording it stays the app's. `cancel_meaning_answer` is Ctrl+C. Not applicable: the map (`meaning_map`), a screen |
| The dictionary: names gathered, merged, split, kept apart, exported | `dictionary_plan`, `dictionary_propose`, `dictionary_proposals`, `dictionary_dismiss`, `dictionary_forget_request`, `dictionary_view`, `dictionary_evidence`, `dictionary_merge`, `dictionary_split`, `dictionary_relabel`, `dictionary_set_reviewed`, `dictionary_keep_apart`, `dictionary_undo_apart`, `export_dictionary` | **Done**: `projects dictionary` (`list --field --collection --to-review`), `evidence`, `merge --label`, `split`, `relabel`, `reviewed` (`--undo`), `apart` (`--undo` is `dictionary_undo_apart`), `export`; `propose` (`--estimate`, `--allow-send` for the run, `--ceiling`, `--pace`; the job made by `headless/dictionary.rs`, refused for a kept project, then followed as `resume` follows a job), `proposals` (`accept --label --leave-out`, `dismiss --undo`, `forget`) |
| A pseudonymised copy and its replacements | `dictionary_set_replacement`, `dictionary_suggest_replacement`, `dictionary_replacement_count`, `export_replacement_table`, `pseudonymised_document`, `pseudonym_leave_as_written`, `export_pseudonymised`, `create_pseudonymised_snapshot` | **Done**: `projects pseudonyms` (the replacements and their count), `set` (`--none`), `suggest`, `table`, `copy` (`--names`), `leave` (`--undo`, `--shown`), `export` (`--shown`, `--made-with`), the copy made by `headless/pseudonyms.rs` and never stored. `create_pseudonymised_snapshot` is `pseudonyms analyse <document>` (`--check-identifiers`, and the interview's options): the copy frozen by `headless/pseudonyms.rs`, analysed as *Analyse this pseudonymised copy…* does |

## Models, keys and servers

| What | App command(s) | Command line |
| --- | --- | --- |
| The catalogue's models, by task, with their reasoning levels | `get_catalog`, `task_rules` | **Done**: `models` |
| Keys read: the environment, then the keychain | `key_status` | **Done**: `KALAMU_<PROVIDER>_API_KEY`, then the keychain; `--no-keychain` |
| Consent to send to a provider | `providers_to_consent`, `consent_providers` | **Done** for one run: `--allow-send`, or the prompt at a terminal. Not applicable to save: kept as the app's choice by design ([decision](decisions/2026-12-12-a-command-line-beside-the-app.md)) |
| A key saved in, tested, removed from the keychain; where each key comes from | `set_api_key`, `test_api_key`, `clear_api_key`, `key_status` | **Done**: `keys`, `keys save` (read from the standard input or typed unseen, refused with `--no-keychain`), `keys test`, `keys remove`; a server's key stays with the server |
| The model list checked for an update | `refresh_catalog`, `catalog_refused` | **Done**: `models --refresh`; `models` says when the list kept fails its checks |
| A server of one's own: found, models tried, saved, removed | `list_servers`, `find_server`, `try_server_model`, `cancel_server_trial`, `save_server`, `remove_server` | **Done**: `servers`, `servers find`, `servers add`, `servers try` (models tried again, a new address, name or key), `servers remove`; found, tried and saved in one command, since trials live in memory; Ctrl+C stops a trial, nothing saved. A model's limits and prices set under *More choices* stay in the app |
| Ollama on this computer; a suggested model downloaded | `ollama_here`, `ollama_suggestions`, `pull_ollama_model`, `stop_ollama_pull` | **Done**: `ollama`, `ollama pull MODEL`; Ctrl+C stops the download |
| Offline models: status, download, remove | `offline_status`, `download_model`, `cancel_model_download`, `remove_model` | **Done**: `offline`, `offline download MODEL`, `offline remove MODEL`; Ctrl+C stops a download, what came down kept. The graphics processor is chosen with `settings set` |

## Settings, spending, storage and diagnostics

| What | App command(s) | Command line |
| --- | --- | --- |
| A job's ceiling; Settings' limits applied | `set_job_ceiling` | **Done**: `--ceiling`; Settings' limits apply |
| Settings read and changed (pages at once, pace, language, …) | `get_settings`, `save_settings` | **Done**: `settings`, `settings set <name> <value>`, kept as the app keeps them; the theme and the interface's language are the window's own, marked so; consent stays the app's by design; the formats, folder and export choices New job starts from have no control in the app and are listed only |
| The spending ledger, and its export | `spending_report`, `export_spending` | **Done**: `spending [--year]`, `spending export [FILE]` |
| The data folder: what it takes; answers no job uses cleared; listening copies cleared | `storage_report`, `unused_results`, `clear_unused_results`, `clear_listening_copies` | **Done**: `storage`, `storage unused`, `storage clear-unused` (asks, or `--yes`), `storage clear-listening` |
| The data folder moved | `check_data_move`, `move_data_folder`, `cancel_data_move`, `restart_to_move` | Not applicable as it stands: the command line never switches folders ([decision](decisions/2026-12-12-a-command-line-beside-the-app.md)); a copy made by it, switched at the app's next launch, would be the way |
| The job database's copies, their second place, a copy brought in or opened | `database_copies`, `check_second_place`, `set_second_place`, `bring_in_database_copy`, `open_database_copy` | **Done**: `copies`, `copies bring-in`, `copies second-place FOLDER` (`--check` only checks, `--none` gives it up), refused while a project is kept on this computer. Opening a copy is left to the app, which restarts on it |
| The diagnostics file saved | `diagnostics_contents`, `save_diagnostics` | **Done**: `diagnostics`, `diagnostics save [FILE]`, gathered and cut down by the app's code; without what only the window knows (its webview, the offline engines it found, what the servers hold in memory) |
| A newer release | `newer_release`, `app_info` | **Done**: `about`, from the model list in use (`models --refresh` brings the newest); the command line is in no store's package |
| Settings' *Command line* itself | `command_line`, `put_command_line_on_path`, `take_command_line_off_path` | Not applicable: the window's way to put the command line on the `PATH` |
| The window, the tray, the interface's errors and labels, a folder shown | `set_shell_labels`, `hide_window`, `set_draft_open`, `quit_app`, `log_interface_error`, `show_folder` | Not applicable: the window's own |
