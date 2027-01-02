---
title: The command line in scripts
nav: Scripts
lede: JSON lines a script can read, exit codes it can rely on, examples in PowerShell and a POSIX shell, and what the command line does not do yet.
description: Script kalamu-cli with --json and its events, exit codes, and examples in PowerShell and a POSIX shell, and see what stays in the desktop app.
---

[Français](fr/command-line-scripts.md)

## JSON lines (`--json`)

With `--json`, `kalamu-cli` writes one JSON object per line on the standard output, each with an
`event` naming what it says, instead of sentences. Nothing else is written there, so a pipe or a
JSON parser receives clean lines. With `--json`, a command never asks a question: where it would
ask at a terminal, it refuses instead, so pass `--allow-send` or `--yes` where you mean them
([What every command shares](command-line.md#what-every-command-shares)).

```bash
kalamu-cli --json run -p Letters --allow-send --ceiling 5.00 --out results scans
```

Typical lines on the standard output:

```json
{"event":"job_created","job":"3f2a91c0-…","name":"Letters","pipeline":"…","files":12,"estimate_usd":0.42}
{"event":"progress","progress":{"type":"piece_updated","job_id":"3f2a91c0-…","status":"done",…}}
{"event":"job_finished","job":{"id":"3f2a91c0-…","status":"completed","pieces_finished":48,"pieces_total":48,"pieces_failed":0,"cost_usd":0.39}}
```

A job's `status` is `pending`, `running`, `paused`, `interrupted`, `completed`,
`completed_with_errors` or `cancelled`. A job run without a pipeline says `"pipeline":null`; one
made by `interview`, `projects screen` or `pseudonyms analyse` names its `project` instead, and one
made by `projects continue` its `project`, its `pipeline` and its `selection`.

**Errors.** A command that fails writes its reason as a sentence on the standard error, starting
`kalamu-cli:`. With `--json` it also writes an `error` line on the standard output, with the same
`message` and the `exit_code` it ends with:

```json
{"event":"error","message":"this job sends your files to Google Gemini, which you have not agreed to in Kalamu: run again with --allow-send to agree for this run","exit_code":4}
```

Set `RUST_LOG=warn` (or `RUST_LOG=info`) to print more diagnostics on the standard error.

### More examples

`run --project` says each document left out, the job tied and the titles a list gave; `run
--library` says the volume, the fetch's progress and the pages kept:

```json
{"event":"left_out","document":"Interview 9","why":"missing"}
{"event":"tied","job":"3f2a91c0-…","project":"…","collection":null,"documents":["…","…"]}
{"event":"titled","project":"…","documents":[{"document":"…","title":"An attack at Djibo"}]}
{"event":"library_progress","progress":{"done":12,"failed":0,"total":20}}
{"event":"library_fetched","folder":"…/libraries/5be1c0d2a9e3f417","pages":20,"failed":0,"stopped":false}
```

`decide --dry-run` writes a `file` line for each file, then the `counts`. When the files are sorted
by several questions, `answers` holds what each question said, `group` where all of them put the
file, and `criteria` each question with its thresholds and its own counts:

```json
{"event":"file","group":"check","file":"article-012.txt","path":"…/press/article-012.txt","source":"…","answers":[{"question":"in_five_countries","option":null,"value":0.94,"group":"kept","why":null},{"question":"pilgrimage","option":null,"value":0.52,"group":"check","why":"uncertain"}],"why":"uncertain","decision":null,"by_hand":false}
{"event":"counts","kept":212,"check":97,"set_aside":491,"together":"every","criteria":[{"question":"in_five_countries","option":null,"keep_at":0.7,"set_aside_below":0.3,"kept":388,"check":41,"set_aside":371},{"question":"pilgrimage","option":null,"keep_at":0.7,"set_aside_below":0.3,"kept":240,"check":133,"set_aside":427}]}
```

With `--turn` or `--split-double-pages`, `pages_prepared` says for each file by how many degrees its pages
are turned (`null` without `--turn`), and which of them are read as two:

```json
{"event":"pages_prepared","file":"IMG_0012.jpg","path":"…/scans/IMG_0012.jpg","turn":90,"split":[1]}
```

`run --dry-run` ends with one `estimate` line, and `text` writes one `text` line per file:

```json
{"event":"estimate","name":"Letters","pipeline":"…","files":12,"estimate_usd":0.42,"pace":"fast","needs_consent":["Google Gemini"],"estimate":{"rows":[…],"total_usd":0.42,"total_economy_usd":0.21}}
{"event":"text","job":"3f2a91c0-…","file":"letter.pdf","source":"…","setup":"Gemini Helium","original":false,"text":"--- Page 1 ---\n\n…"}
```

`compare with`, `sample rest` and `sample compare` say the price first, then make the job as `run`
does; `compare diff` writes one line with the differences:

```json
{"event":"compare_estimate","job":"3f2a91c0-…","provider":"gemini","model":"gemini-4-carbon","files":1,"estimate_usd":0.02,"cached_pieces":3,"read_again_pieces":0,"retired":[],"needs_consent":[],"estimate":{"rows":[…],"total_usd":0.02,"total_economy_usd":0.01}}
{"event":"job_created","job":"9b1c22e4-…","name":"Letters (compared)","from_job":"3f2a91c0-…","setups":["Gemini Helium","Gemini 4 Carbon"],"files":1,"estimate_usd":0.02}
{"event":"diff","job":"9b1c22e4-…","file":"letter.pdf","setup":"Gemini Helium","with":"Gemini 4 Carbon","differences":1,"spans":[{"kind":"same","text":"Le gouverneur est "},{"kind":"removed","text":"venu"},{"kind":"added","text":"parti"}]}
```

A searchable PDF, ALTO or PAGE XML asked for is written only from a model that says where its text
sits on the page. `not_written` names the others under `setups`, or, for a correction, the files whose
text came without its place under `files`; with neither, the job has none of these formats at all.
`status` gives the same in its own line:

```json
{"event":"not_written","formats":["alto"],"setups":["Gemini Helium"],"files":[]}
```

Once a job has ended, a `warning` line names each page to check. What was noticed is its `warning`:

- `truncated`, an answer that stopped before its end, with why under `reason`: `limit`, `filter` or `other`.
- `no_speakers`, `empty_transcript`, `bad_timestamps`.
- `wordless`, a transcript with no words for a minute or more, with where under `stretches`: each has its
  `from_ms` and `to_ms`, counted from the start of the recording.
- `untranslated`, a translation that gives its text back word for word.
- `other_letters`, with the words under `letters`, by alphabet.

`status` lists the same under `warnings`:

```json
{"event":"warning","file":"dictionary.pdf","piece":"7","setup":"Soma-1X Lite","warning":"other_letters","letters":[{"alphabet":"cyrillic","words":["dáлары"],"more":0}],"message":"letters from another alphabet, to check against the source: Cyrillic in “dáлары”"}
```

When you use `resume` or `retry` on a workflow step, the CLI reports `job_finished` for that
job and follows the run until it finishes or needs you. Later steps can send files to the
providers you agreed to and incur their usual charges. The final `run_ended` line and exit
code describe the run.

`runs start`, `runs approve` and `runs resume` say each step's start, its job's `progress` with the
run and the step, and end with one `run_ended` line:

```json
{"event":"step_started","run":"7c41e2d9-…","step":1,"job":"5d0b9e13-…"}
{"event":"run_ended","run":"7c41e2d9-…","name":"Box 12","status":"needs_you","cost_usd":0.12,"steps":[{"step":1,"name":"Extract","state":"review","needs_you":true,"job":"5d0b9e13-…","error":null},{"step":2,"name":"People and places","state":"waiting","needs_you":false,"job":null,"error":null}]}
```

`watch` says what it watches, then the lines of each `run` it makes, and ends with what it did.
`run --only-new` names each file it leaves out:

```json
{"event":"watching","folder":"…/scans","pipeline":"…","name":"Letters","task":"text_extraction","models":["Gemini Helium"],"sends_to":["Google Gemini"],"results":null,"ceiling_usd":10.0,"already_there":3,"existing":false}
{"event":"already_in_job","file":"letter.pdf","path":"…/scans/letter.pdf","job":"3f2a91c0-…","status":"completed"}
{"event":"own_result","file":"letter.txt","path":"…/scans/letter.txt","written_from":"letter.pdf"}
{"event":"not_read","file":"broken.pdf","path":"…/scans/broken.pdf","message":"…"}
{"event":"watch_ended","jobs":2,"files":5,"unfinished":0,"not_read":1,"waiting":0,"cost_usd":0.03}
```

Each change to a workflow's steps writes `workflow_saved`, with the workflow and, for each step,
what it may read (`inputs`) and whether a later step reads it (`read`):

```json
{"event":"workflow_saved","workflow":{"id":"workflow-…","name":"Read and list","version":2,"steps":[…],"updated_at":1797434084},"steps":[{"inputs":[{"kind":"sources"}],"read":true},{"inputs":[{"kind":"sources"},{"kind":"step","step":0}],"read":false}]}
```

### Every event, by command

Several commands share an event: `progress` and `job_finished` come from every command that follows
a job, `written` from every command that writes a file, and `error` from any command that fails.

| Command | Events |
| --- | --- |
| `run` | `warning`, `set_aside`, `frozen`, `left_out`, `tied`, `titled`, `estimate`, `job_created`, `progress`, `job_finished`, `not_written`, plus `project` and `collection` with `--make-project`, `library_volume`, `library_progress`, `library_failed`, `library_fetched`, `library_unread` with `--library`, `pages_prepared` with `--turn` or `--split-double-pages`, `pages_chosen` with `--pages` or `--bibliography-pages`, `already_in_job`, `own_result`, `not_read`, `nothing_new` with `--only-new`, `decision` for a quick decision, and `waiting_for_connection` with `--wait-for-connection` |
| `watch` | `watching`, `folder_gone`, `folder_back`, `waiting_for_kalamu`, `watch_ended`, and those of `run --only-new --wait-for-connection` |
| `resume`, `retry` | `progress`, `job_finished`, `not_written`, plus `waiting_for_connection` with `--wait-for-connection`, and `step_started` and `run_ended` when following a workflow |
| `pause`, `cancel` | `job_pausing`, `job_cancelling` |
| `decide` | `models_mixed`, `file`, `counts`, `applied`, `written` |
| `calibrate` | `file`, `threshold_sample`, `threshold_step`, `thresholds_measured`, `thresholds_suggested`, `sample_agreement`, `sample_disagreement`, `written` |
| `library` | `library_volume`, `library_collection`, `warning` |
| `jobs`, `status` | `job` |
| `rename`, `delete` | `renamed`, `deleted` |
| `text` | `text`, `decision` |
| `export` | `written`, `not_written` |
| `qda` | `left_out`, `written` |
| `compare with`, `projects compare` | `compare_estimate`, `selection_comparison`, `job_created`, `progress`, `job_finished`, `not_written` |
| `compare reviewed`, `scores`, `agreement`, `diff`, `diff-files` | `reviewed`, `scores`, `comparison`, `agreement`, `diff` |
| `sample rest`, `sample compare` | `rest_estimate`, `compare_estimate`, `job_created`, `progress`, `job_finished`, `not_written` |
| `sample review` | `review_sample`, `review_sample_removed` |
| `interview`, `projects screen`, `projects pseudonyms analyse` | `left_out`, `estimate`, `job_created`, `progress`, `job_finished` |
| `projects continue`, `continued` | `selection_preview`, `job_created`, `progress`, `job_finished`; `selection`, `selection_record` |
| `units` | `unit`, `units`, `units_made`, `seed_problem`, `unit_removed`, `written` |
| `references` | `bibliography`, `cited_reference`, `cited_reference_gone`, `bibliographies`, `references_written` |
| `translation` | `translation_page`, `translation_checks`, `translation_checked`, `written` |
| `checks` | `check_set`, `check_set_saved`, `check_set_deleted`, `check_sets_exported`, `check_set_imported`, `check_preview`, `check_report`, `check_finding`, `check_set_detached`, `check_finding_decided`, `check_finding_reopened`, `written` |
| `transcripts` | `subtitles`, `not_read`, `imported`, `transcript`, `tied`, `titled`, `paired` |
| `ocr` | `ocr_xml`, `not_read`, `imported`, `tied`, `titled`, `paired` |
| `models` | `model`, `catalog` |
| `pipelines` | `pipeline`, `pipeline_saved`, `pipeline_deleted`, `pipeline_exported`, `pipeline_imported` |
| `prompts` | `prompt`, `prompt_saved`, `prompt_deleted`, `prompt_reset`, `prompts_exported`, `prompt_imported` |
| `questions` | `question_set`, `question_set_saved`, `question_set_deleted`, `question_sets_exported`, `question_set_imported` |
| `workflows` | `workflow`, `workflow_saved`, `workflow_deleted`, `workflow_exported`, `workflow_imported` |
| `runs` | `run`, `project`, `collection`, `left_out`, `pages_prepared`, `run_started`, `titled`, `step_started`, `progress`, `step_approved`, `run_resumed`, `run_ended`, `run_cancelled`, `run_deleted`, `job_step` |
| `projects` (organising) | `project`, `project_view`, `document`, `collection`, `collected`, `uncollected`, `merged`, `renamed`, `deleted`, `tagged`, `untagged`, `tag_renamed`, `decided`, `titled`, `warning`, `not_read` |
| `projects new-files` | `project_folder`, `new_file`, `nothing_new`, `read_like`; with `add`, `document`, `not_read`, `warning` |
| `projects link`, `attach`, `detach`, `prefer` | `match`, `tied`, `untied`, `preferred` |
| `projects save`, `open`, `find-originals`, `memos`, `export` | `project_file_plan`, `project_file_check`, `project_opened`, `original_found`, `original_missing`, `relinked`, `memo`, `deleted`, `left_out`, `written` |
| `projects search`, `prepare-search`, `rebuild-search-index` | `search_document`, `search_done`, `search_prepared`, `search_index_rebuilt` |
| `projects concordance`, `quotation`, `check-draft`, `timeline` | `concordance_line`, `concordance_done`, `quotation_checked`, `quotations_done`, `timeline`, `written` |
| `projects reuse` | `reuse_passage`, `reuse_done`, `reuse_decided`, `reuse_decision`, `reuse_decisions_done`, `written` |
| `projects matrix`, `models` | `matrix`, `matrix_document`, `model_scores`, `written` |
| `projects meaning` | `meaning_status`, `meaning_model_chosen`, `meaning_progress`, `meaning_prepared`, `meaning_document`, `meaning_done`, `answer_estimate`, `answer`, `neighbour`, `meaning_space_removed` |
| `projects themes` | `theme`, `absent_guide_theme`, `theme_matrix`, `estimate`, `theme_synthesis`, `next_interview_brief`, `written` |
| `projects describe`, `references` | `description`, `match`, `several`, `document_alone`, `reference_alone`, `set_aside`, `references`, `filled`, `unfilled`, `reference_forgotten` |
| `projects dictionary` | `field`, `row`, `dictionary`, `evidence`, `entry`, `split`, `reviewed`, `apart`, `term_translated`, `glossary`, `written`; `propose` and `proposals`: `estimate`, `job_created`, `request`, `proposal`, `entry`, `forgotten` |
| `projects pseudonyms` | `replacement`, `replacements`, `suggested`, `pseudonymised_copy`, `left_as_written`, `written` |
| `profiles` | `profile`, `profile_saved`, `profile_problem`, `profile_checked`, `profile_deleted`, `profile_shared`, `profile_imported`, `answer_field` |
| `settings` | `setting`, `setting_saved` |
| `keys` | `key`, `key_saved`, `key_works`, `key_removed` |
| `servers` | `server`, `server_found`, `found_model`, `model_tried`, `model_gone`, `model_left_out`, `server_saved`, `server_removed` |
| `ollama` | `ollama_here`, `ollama_memory`, `ollama_suggestion`, `pull_progress`, `pull_done`, `pull_stopped` |
| `offline` | `offline_engine`, `offline_model`, `offline_licence`, `offline_hardware`, `offline_processor`, `download_progress`, `model_downloaded`, `download_stopped`, `model_removed` |
| `spending` | `spending`, `spending_total`, `written` |
| `storage` | `storage`, `storage_part`, `storage_previous`, `storage_move_waiting`, `storage_move_failed`, `unused_results`, `unused_cleared`, `listening_cleared` |
| `copies` | `copy`, `copy_brought_in`, `second_place`, `second_place_checked`, `second_place_set`, `second_place_given_up` |
| `diagnostics` | `diagnostics_entry`, `written` |
| `about` | `about` |
| any command | `error` |

## Exit codes

The exit code tells a script how the command ended:

| Code | Meaning |
| --- | --- |
| `0` | Done: the job finished, or the list or export succeeded. |
| `1` | An error: the database, an input file, a job stopped by an error (such as a missing API key), an export that could not be written, or a damaged project file (`projects open --check`). |
| `2` | The command or its arguments were not understood, or what it asks cannot be done: a format that produces no files for that job, a choice a model does not take, files already there without `--replace`, nothing to delete without `--yes`. |
| `3` | The data folder is in use (by Kalamu or another `kalamu-cli`), awaits a move, or cannot be found. A `watch` waits until it can be used. |
| `4` | Sending needs your consent: run again with `--allow-send` (or `--yes`). |
| `5` | Refused: a project marked **Keep on this computer**. |
| `6` | The job ended unfinished: some pieces failed, or it was cancelled; or some files could not be read (`run --only-new`, `projects add` on a folder, `projects new-files add`, `transcripts check`, `ocr check`). |
| `7` | The job is paused: a spending ceiling, its estimate, or Kalamu paused it (a lost connection, a disk too full). A `watch` ends so at its ceiling, or when a job is paused. |
| `8` | Not found: the pipeline, job, model, prompt, task, file or export format does not exist. |
| `9` | Kalamu waits for you: a workflow run, whose step you check before `runs approve`; or a selection that changed since the code given to `projects continue --approve`, shown again with its new code. |
| `130` | Stopped with <kbd>Ctrl</kbd>+<kbd>C</kbd>: the job is paused and can be resumed; a download or a library's fetch is stopped, what came down kept; an answer already asked for by a project is kept, and asking again costs nothing; nothing is saved of a server being found or tried. A `watch` always ends so, or by itself with the code of what ended it. |

## Examples

### A folder of boxes, one job each

Each sub-folder of `boxes` is read as one job, named after it, with its results in a folder of the
same name. The loop stops at the first job that does not finish, and says why.

In PowerShell on Windows:

```powershell
foreach ($box in Get-ChildItem D:\boxes -Directory) {
    kalamu-cli run -p Letters --name $box.Name --out "D:\results\$($box.Name)" --allow-send $box.FullName
    switch ($LASTEXITCODE) {
        0 { continue }
        7 { Write-Host "$($box.Name): paused at its ceiling; resume it with a higher one"; return }
        default { Write-Host "$($box.Name): ended with exit code $LASTEXITCODE"; return }
    }
}
```

In bash or zsh on macOS and Linux:

```bash
for box in boxes/*/; do
  name=$(basename "$box")
  kalamu-cli run -p Letters --name "$name" --out "results/$name" --allow-send "$box"
  code=$?
  case $code in
    0) ;;
    7) echo "$name: paused at its ceiling; resume it with a higher one"; break ;;
    *) echo "$name: ended with exit code $code"; break ;;
  esac
done
```

### Thousands of articles screened, the kept ones read {#screen-then-read}

A list of new articles, one a line, is screened by a quick decision for a project, sorted by two of its
questions, and those kept are read by a pipeline. Nothing is copied by hand but the job's id:

```bash
kalamu-cli run --task quick_decision --questions "Press" --files-from new-articles.txt \
    --project press --make-project --collection "December" --out screening
kalamu-cli decide 3f2a91c0 --question in_five_countries --question pilgrimage \
    --keep-at 0.7 --set-aside-below 0.3
kalamu-cli decide 3f2a91c0 --question in_five_countries --question pilgrimage \
    --keep-at 0.7 --set-aside-below 0.3 --list kept --out kept.txt
kalamu-cli run -p "Full analysis" --files-from kept.txt --project press
```

In PowerShell, end a line that goes on with a backtick (`` ` ``) instead of `\`. The first `decide`
tags the documents and writes the memo; the second only lists. In a script run again, add
`--replace` after `--out kept.txt`: a list already there is not written over otherwise.

### A folder watched from the start of your session

To have scans read whenever the computer is on, give [`watch`](command-line-jobs.md#watch) to what
starts programs with your session: Task Scheduler on Windows, a LaunchAgent on macOS, a user service
of systemd on Linux. Write every path in full, that of `kalamu-cli` included, add `--existing` for
what landed while no watch was running, and `--allow-send`, as nobody is there to be asked:

```bash
/full/path/to/kalamu-cli watch /full/path/to/scans -p Letters --existing --allow-send --ceiling 10
```

### Reading the JSON lines

The jobs that stopped before the end, from `jobs --json`, in PowerShell:

```powershell
kalamu-cli --json jobs | ConvertFrom-Json |
    Where-Object { $_.event -eq 'job' -and $_.job.status -in 'paused', 'interrupted', 'completed_with_errors' } |
    ForEach-Object { "{0}  {1}  {2}" -f $_.job.id, $_.job.status, $_.job.name }
```

In a POSIX shell with [jq](https://jqlang.org/), this keeps the id of the job a run made, to
export it afterwards:

```bash
job=$(kalamu-cli --json run -p Letters --allow-send --out results scans \
      | jq -r 'select(.event == "job_created") | .job')
kalamu-cli export "$job" page-xml --to results
```

To write over the files of an earlier export in the same folder, add `--replace`.

## Not in this version

These stay in the desktop app:

- What is by nature a screen: the review and its player, regions drawn on a page, correcting a
  text, the map of a project's documents.
- Preparing a photograph (turning, cropping, a fold): `run` reads it as you prepared it in the app.
- A server model's limits and prices, set under **More choices**.
- Moving the data folder, and opening a safety copy in place of the job database.

[What the command line can do](https://github.com/fmadore/Kalamu/blob/main/docs/command-line-parity.md),
beside the app, is listed feature by feature in the repository.
