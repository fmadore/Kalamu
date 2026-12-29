// The one bridge to the Rust side, as in Live Translation: typed commands and events, and a
// graceful failure outside the desktop app (a plain `npm run dev` in a browser). Every type
// comes from `src/lib/bindings`, generated from the Rust definitions by `cargo test`.
// The commands of projects, question sets, servers and storage are kept beside it
// (`tauriProjects.ts`, `tauriQuestions.ts`, `tauriServers.ts`, `tauriStorage.ts`) and spread into
// `api`; an interview's themes and memos are `citedApi` (`tauriCited.ts`).

import type { AnswerField } from './bindings/AnswerField.js';
import type { AppInfo } from './bindings/AppInfo.js';
import type { AtWork } from './bindings/AtWork.js';
import type { Catalog } from './bindings/Catalog.js';
import type { FetchProgress } from './bindings/FetchProgress.js';
import type { LibraryFetched } from './bindings/LibraryFetched.js';
import type { LibraryRead } from './bindings/LibraryRead.js';
import type { PullProgress } from './bindings/PullProgress.js';
import type { QdaExported } from './bindings/QdaExported.js';
import type { ComparisonReport } from './bindings/ComparisonReport.js';
import type { Correction } from './bindings/Correction.js';
import type { DownloadProgress } from './bindings/DownloadProgress.js';
import type { PassageAsk } from './bindings/PassageAsk.js';
import type { PassageEstimate } from './bindings/PassageEstimate.js';
import type { PassageProposal } from './bindings/PassageProposal.js';
import type { ReadingEffect } from './bindings/ReadingEffect.js';
import type { RegionAsk } from './bindings/RegionAsk.js';
import type { RegionReading } from './bindings/RegionReading.js';
import type { SpeakerNames } from './bindings/SpeakerNames.js';
import type { StateChanged } from './bindings/StateChanged.js';
import type { TaskRules } from './bindings/TaskRules.js';
import type { Pipeline } from './bindings/Pipeline.js';
import type { ExportProfile } from './bindings/ExportProfile.js';
import type { ProfileColumn } from './bindings/ProfileColumn.js';
import type { ProfileError } from './bindings/ProfileError.js';
import type { ProfileStarter } from './bindings/ProfileStarter.js';
import type { JobStep } from './bindings/JobStep.js';
import type { RunView } from './bindings/RunView.js';
import type { StartRun } from './bindings/StartRun.js';
import type { Workflow } from './bindings/Workflow.js';
import type { EditedWorkflow } from './bindings/EditedWorkflow.js';
import type { StepEdit } from './bindings/StepEdit.js';
import type { DerivedState } from './bindings/DerivedState.js';
import type { DocumentUnit } from './bindings/DocumentUnit.js';
import type { SeedReport } from './bindings/SeedReport.js';
import type { UnitEdit } from './bindings/UnitEdit.js';
import type { UnitsView } from './bindings/UnitsView.js';
import type { DiffSpan } from './bindings/DiffSpan.js';
import type { EstimateRequest } from './bindings/EstimateRequest.js';
import type { Estimate } from './bindings/Estimate.js';
import type { RestEstimate } from './bindings/RestEstimate.js';
import type { CompareAsked } from './bindings/CompareAsked.js';
import type { CompareEstimate } from './bindings/CompareEstimate.js';
import type { ReviewedSource } from './bindings/ReviewedSource.js';
import type { Expanded } from './bindings/Expanded.js';
import type { RowEdit } from './bindings/RowEdit.js';
import type { InspectedFile } from './bindings/InspectedFile.js';
import type { ImageDocument } from './bindings/ImageDocument.js';
import type { InputWarning } from './bindings/InputWarning.js';
import type { Job } from './bindings/Job.js';
import type { JobOutputs } from './bindings/JobOutputs.js';
import type { JobScores } from './bindings/JobScores.js';
import type { JobAgreement } from './bindings/JobAgreement.js';
import type { JobProgress } from './bindings/JobProgress.js';
import type { JobSummary } from './bindings/JobSummary.js';
import type { JobSources } from './bindings/JobSources.js';
import type { KeyStatus } from './bindings/KeyStatus.js';
import type { ListedAdded } from './bindings/ListedAdded.js';
import type { NewJob } from './bindings/NewJob.js';
import type { ExampleWorkflowAsk } from './bindings/ExampleWorkflowAsk.js';
import type { InterviewAsk } from './bindings/InterviewAsk.js';
import type { PresetPipelineAsk } from './bindings/PresetPipelineAsk.js';
import type { ResolvedSetups } from './bindings/ResolvedSetups.js';
import type { ResolvedSetupsAsk } from './bindings/ResolvedSetupsAsk.js';
import type { ScreeningAsk } from './bindings/ScreeningAsk.js';
import type { TaskChoices } from './bindings/TaskChoices.js';
import type { TaskChoicesAsk } from './bindings/TaskChoicesAsk.js';
import type { OfflineStatus } from './bindings/OfflineStatus.js';
import type { PagePreview } from './bindings/PagePreview.js';
import type { PhotoChecks } from './bindings/PhotoChecks.js';
import type { PhotoToPrepare } from './bindings/PhotoToPrepare.js';
import type { PreparationsSaved } from './bindings/PreparationsSaved.js';
import type { PageChange } from './bindings/PageChange.js';
import type { PageRegions } from './bindings/PageRegions.js';
import type { PageHalf } from './bindings/PageHalf.js';
import type { DrawnRegion } from './bindings/DrawnRegion.js';
import type { RegionDraft } from './bindings/RegionDraft.js';
import type { PieceAudio } from './bindings/PieceAudio.js';
import type { PieceAsLeft } from './bindings/PieceAsLeft.js';
import type { PieceCorrected } from './bindings/PieceCorrected.js';
import type { PieceView } from './bindings/PieceView.js';
import type { Preset } from './bindings/Preset.js';
import type { SearchProgress } from './bindings/SearchProgress.js';
import type { MeaningProgress } from './bindings/MeaningProgress.js';
import type { LookProgress } from './bindings/LookProgress.js';
import type { ProjectFileProgress } from './bindings/ProjectFileProgress.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { ProgressEvent } from './bindings/ProgressEvent.js';
import type { Release } from './bindings/Release.js';
import type { MoveProgress } from './bindings/MoveProgress.js';
import type { Settings } from './bindings/Settings.js';
import type { SpendingReport } from './bindings/SpendingReport.js';
import type { Task } from './bindings/Task.js';
import type { ShellLabels } from './bindings/ShellLabels.js';
import type { InterfaceError } from './bindings/InterfaceError.js';
import type { DiagnosticsEntry } from './bindings/DiagnosticsEntry.js';
import { localisePreset } from './i18n/index.js';
import { invoke, isTauri, listen, type Unlisten } from './tauriCore.js';
import { projectsApi } from './tauriProjects.js';
import { commandLineApi } from './tauriCommandLine.js';
import { questionsApi } from './tauriQuestions.js';
import { serversApi } from './tauriServers.js';
import { storageApi } from './tauriStorage.js';

export { invoke, isTauri, type Unlisten };

/** The published privacy policy, named wherever the app asks before sending files. */
export const PRIVACY_URL = 'https://kalamu.frederickmadore.com/privacy';

/** Listens while a component is on screen. Returns the cleanup for `onMount` or `$effect`, which
 *  also removes a listener registered only after the component has gone. */
export function listenWhileMounted(subscribe: () => Promise<Unlisten>): Unlisten {
	let unlisten: Unlisten | undefined;
	let gone = false;
	void subscribe().then((u) => {
		if (gone) u();
		else unlisten = u;
	});
	return () => {
		gone = true;
		unlisten?.();
	};
}

export const api = {
	...storageApi,
	...commandLineApi,
	...serversApi,
	...questionsApi,
	...projectsApi,
	appInfo: () => invoke<AppInfo>('app_info'),
	getSettings: () => invoke<Settings>('get_settings'),
	saveSettings: (settings: Settings) => invoke<void>('save_settings', { settings }),
	getCatalog: () => invoke<Catalog>('get_catalog'),
	refreshCatalog: () => invoke<Catalog>('refresh_catalog'),
	catalogRefused: () => invoke<boolean>('catalog_refused'),
	taskRules: () => invoke<TaskRules[]>('task_rules'),
	/** A release newer than this copy, named by the model list; never in a store's copy. */
	newerRelease: () => invoke<Release | null>('newer_release'),
	keyStatus: () => invoke<KeyStatus[]>('key_status'),
	setApiKey: (provider: string, key: string) => invoke<void>('set_api_key', { provider, key }),
	clearApiKey: (provider: string) => invoke<void>('clear_api_key', { provider }),
	testApiKey: (provider: string) => invoke<string[]>('test_api_key', { provider }),
	offlineStatus: () => invoke<OfflineStatus>('offline_status'),
	downloadModel: (id: string) => invoke<void>('download_model', { id }),
	cancelModelDownload: () => invoke<void>('cancel_model_download'),
	removeModel: (id: string) => invoke<void>('remove_model', { id }),
	// The defaults' names and descriptions in the interface language.
	listPresets: (task?: Task) =>
		invoke<Preset[]>('list_presets', { task: task ?? null }).then((p) => p.map(localisePreset)),
	listPipelines: () => invoke<Pipeline[]>('list_pipelines'),
	/** A job's set-up as a pipeline that is not saved, to read other files as it read its own. */
	jobPipeline: (id: string) => invoke<Pipeline>('job_pipeline', { id }),
	/** `replace` saves over the pipeline of that name; without it a name in use is refused. */
	savePipeline: (pipeline: Pipeline, replace: boolean) =>
		invoke<Pipeline>('save_pipeline', { pipeline, replace }),
	deletePipeline: (id: string) => invoke<void>('delete_pipeline', { id }),
	/** Writes the JSON and its Markdown, and gives where the Markdown went. */
	exportPipeline: (id: string, path: string) => invoke<string>('export_pipeline', { id, path }),
	importPipeline: (path: string) => invoke<Pipeline>('import_pipeline', { path }),
	listWorkflows: () => invoke<Workflow[]>('list_workflows'),
	saveWorkflow: (workflow: Workflow) => invoke<Workflow>('save_workflow', { workflow }),
	/** The workflow with one edit of its steps made (`null`: as it is), and what each step is
	 * then offered to read. */
	editWorkflow: (workflow: Workflow, edit: StepEdit | null) =>
		invoke<EditedWorkflow>('edit_workflow', { workflow, edit }),
	/** A prompt turned into a workflow step's pipeline on the model New job would offer (#498). */
	presetPipeline: (ask: PresetPipelineAsk) => invoke<Pipeline>('preset_pipeline', { ask }),
	/** One of the ready-made example workflows built on the models New job would offer (#498). */
	exampleWorkflow: (ask: ExampleWorkflowAsk) => invoke<Workflow>('example_workflow', { ask }),
	duplicateWorkflow: (id: string, name: string) =>
		invoke<Workflow>('duplicate_workflow', { id, name }),
	deleteWorkflow: (id: string) => invoke<void>('delete_workflow', { id }),
	exportWorkflow: (id: string, path: string) => invoke<string>('export_workflow', { id, path }),
	importWorkflow: (path: string) => invoke<Workflow>('import_workflow', { path }),
	startRun: (start: StartRun) => invoke<RunView>('start_run', { start }),
	listRuns: () => invoke<RunView[]>('list_runs'),
	getRun: (id: string) => invoke<RunView>('get_run', { id }),
	jobStep: (id: string) => invoke<JobStep | null>('job_step', { id }),
	approveStep: (id: string, step: number) => invoke<void>('approve_step', { id, step }),
	/** The providers the run's steps not yet started send to: asked consent for before a step
	 * is approved. */
	runProvidersAhead: (id: string) => invoke<string[]>('run_providers_ahead', { id }),
	cancelRun: (id: string) => invoke<void>('cancel_run', { id }),
	deleteRun: (id: string) => invoke<void>('delete_run', { id }),
	savePreset: (preset: Preset) => invoke<Preset>('save_preset', { preset }),
	deletePreset: (id: string) => invoke<void>('delete_preset', { id }),
	duplicatePreset: (id: string, name: string) => invoke<Preset>('duplicate_preset', { id, name }),
	exportPresets: (ids: string[], path: string) => invoke<void>('export_presets', { ids, path }),
	importPresets: (path: string) => invoke<Preset[]>('import_presets', { path }),
	expandPaths: (paths: string[], task: Task | null) =>
		invoke<Expanded>('expand_paths', { paths, task }),
	providersToConsent: (providers: string[]) =>
		invoke<string[]>('providers_to_consent', { providers }),
	consentProviders: (providers: string[]) => invoke<void>('consent_providers', { providers }),
	foldersToAsk: (paths: string[]) => invoke<string[]>('folders_to_ask', { paths }),
	keepAccess: (paths: string[]) => invoke<void>('keep_access', { paths }),
	inspectFiles: (paths: string[]) => invoke<InspectedFile[]>('inspect_files', { paths }),
	/** Images already inspected, made the pages of one document, in the natural order of their
	 * names; an empty name gives the document its folder's. */
	imageDocument: (name: string, sources: SourceFile[]) =>
		invoke<ImageDocument>('image_document', { name, sources }),
	/** The photographs among `sources`, in this order, checked against each other: the same
	 * page photographed twice, a blurred photograph, and one that lies on its side. `null` when a
	 * newer check or `stopPhotoChecks` stopped it. */
	checkPhotos: (sources: SourceFile[]) => invoke<PhotoChecks | null>('check_photos', { sources }),
	/** The files among `sources` with pages lying on their side (#607): a PDF's, or those of an
	 * image of several pages. `null` when a newer check or `stopPhotoChecks` stopped it. */
	checkSides: (sources: SourceFile[]) => invoke<InputWarning[] | null>('check_sides', { sources }),
	stopPhotoChecks: () => invoke<void>('stop_photo_checks'),
	/** Page `page` of an image or a document of images as photographed, with the preparation
	 * kept for it (#53). Local only. */
	pageToPrepare: (source: SourceFile, page: number) =>
		invoke<PhotoToPrepare>('page_to_prepare', { source, page }),
	/** Keeps each page's preparation for the next job (as photographed forgets it), every
	 * change checked before any is kept; the source's preparations as now kept and what each
	 * page had before, which saved again puts back. The photograph is never changed. */
	savePreparations: (source: SourceFile, changes: PageChange[]) =>
		invoke<PreparationsSaved>('save_preparations', { source, changes }),
	/** The input checks of a source, made again on its pages as prepared now (#53), after a
	 * preparation is kept or put back. Only the images' sizes are read. */
	sourceWarnings: (source: SourceFile) => invoke<InputWarning[]>('source_warnings', { source }),
	/** The `count` labels after `start` (#52): folios, numbers or Roman figures counted on;
	 * `null` when there is nothing to count on from. */
	labelsAfter: (start: string, count: number) =>
		invoke<string[] | null>('labels_after', { start, count }),
	/** A IIIF manifest or collection read from a library's address, its labels in `language`. */
	readLibraryAddress: (address: string, language: string) =>
		invoke<LibraryRead>('read_library_address', { address, language }),
	/** A thumbnail a manifest names, as a `data:` address: the window never asks a library. */
	libraryThumbnail: (url: string) => invoke<string>('library_thumbnail', { url }),
	/** The pages `pages` of the volume at `address` (by their place in the manifest; all when
	 * empty) fetched into the data folder and made one document; its progress comes as
	 * `library-progress`. Many pages need `confirmed`. */
	fetchLibraryPages: (
		address: string,
		pages: number[],
		name: string,
		language: string,
		confirmed: boolean
	) => invoke<LibraryFetched>('fetch_library_pages', { address, pages, name, language, confirmed }),
	stopLibraryFetch: () => invoke<void>('stop_library_fetch'),
	inspectLinks: (links: string[]) => invoke<InspectedFile[]>('inspect_links', { links }),
	estimateCost: (request: EstimateRequest) => invoke<Estimate>('estimate_cost', { request }),
	/** `project`: the project New job was opened from, which the shell checks is not kept on
	 * this computer when a set-up would send its files elsewhere. */
	createJob: (job: NewJob, project: string | null = null) =>
		invoke<Job>('create_job', { job, project }),
	/** The fingerprint of the prompt each set-up would freeze, nothing created. */
	promptFingerprints: (job: NewJob) => invoke<string[]>('prompt_fingerprints', { job }),
	/** The job *Analyse this interview* makes of what was chosen, as the engine makes it;
	 * nothing created. */
	interviewJob: (ask: InterviewAsk) => invoke<NewJob>('interview_job', { ask }),
	/** The job *Which of these speak of my question?* makes of what was chosen; nothing
	 * created. */
	screeningJob: (ask: ScreeningAsk) => invoke<NewJob>('screening_job', { ask }),
	/** Everything a form needs to pick models for a task and its files (#498). */
	taskChoices: (ask: TaskChoicesAsk) => invoke<TaskChoices>('task_choices', { ask }),
	/** Set-ups brought within the allowed catalogue and inputs, their requests and formats (#498). */
	resolveSetups: (ask: ResolvedSetupsAsk) => invoke<ResolvedSetups>('resolve_setups', { ask }),
	startJob: (id: string) => invoke<void>('start_job', { id }),
	/** The providers starting the job now would send to, the workflow steps it may start
	 * included: asked consent for before it is started, resumed or retried. */
	providersAhead: (id: string) => invoke<string[]>('providers_ahead', { id }),
	/** The ceiling a job stops at, in US dollars, or `null` for none; taken at its next start. */
	setJobCeiling: (id: string, ceilingUsd: number | null) =>
		invoke<void>('set_job_ceiling', { id, ceilingUsd }),
	/** The spending ledger by month, provider, model and project, for a year or every year. */
	spendingReport: (year: number | null) => invoke<SpendingReport>('spending_report', { year }),
	/** The ledger's lines of a year, or every year, as a workbook at `path` and CSV beside it;
	 *  the CSV's path when it went under another name. */
	exportSpending: (year: number | null, path: string) =>
		invoke<string[]>('export_spending', { year, path }),
	/** After a sample (#215): every page with one of its set-ups, the pages it read from the
	 * cache. The job is made, not started. */
	restEstimate: (job: string, setup: string) =>
		invoke<RestEstimate>('rest_estimate', { job, setup }),
	restOfSample: (job: string, setup: string, name: string) =>
		invoke<Job>('rest_of_sample', { job, setup, name }),
	/** From any finished job (#361): another model, or the same one asked otherwise, on its
	 * documents or some of them, its set-ups copied from the cache and its corrections frozen
	 * as the reference. Made, not started. The engine builds the request from what was chosen,
	 * as the command line's `compare with` does. */
	compareJob: (asked: CompareAsked) => invoke<Job>('compare_job', { asked }),
	/** The new set-up's price alone, and the earlier set-ups' pieces the cache holds. */
	compareEstimate: (asked: CompareAsked) => invoke<CompareEstimate>('compare_estimate', { asked }),
	/** The documents of a finished job with a page corrected or reviewed: a comparison's scope. */
	reviewedSources: (job: string) => invoke<ReviewedSource[]>('reviewed_sources', { job }),
	pauseJob: (id: string) => invoke<void>('pause_job', { id }),
	cancelJob: (id: string) => invoke<void>('cancel_job', { id }),
	retryFailed: (id: string) => invoke<void>('retry_failed', { id }),
	deleteJob: (id: string) => invoke<void>('delete_job', { id }),
	/** Deletes several jobs, all or none. */
	deleteJobs: (ids: string[]) => invoke<void>('delete_jobs', { ids }),
	renameJob: (id: string, name: string) => invoke<void>('rename_job', { id, name }),
	listJobs: () => invoke<JobSummary[]>('list_jobs'),
	/** One job's row of that list, read alone while the job runs. */
	jobSummary: (id: string) => invoke<JobSummary>('job_summary', { id }),
	/** The names of every job's sources, for finding a job by a file it read. */
	jobSources: () => invoke<JobSources[]>('job_sources'),
	getJob: (id: string) => invoke<Job>('get_job', { id }),
	/** The job's pieces held in batches, and each of `sources` counted under every set-up. */
	jobProgress: (id: string, sources: string[]) =>
		invoke<JobProgress>('job_progress', { id, sources }),
	jobTextOutputs: (id: string) => invoke<string[]>('job_text_outputs', { id }),
	/** Freezes a job's corrected text under a set-up: every source's, or one source's. */
	snapshotJob: (id: string, setup: string, source: string | null = null) =>
		invoke<SourceFile[]>('snapshot_job', { id, setup, source }),
	derivedState: (id: string) => invoke<DerivedState[]>('derived_state', { id }),
	/** A table of contents' document units for one source under one set-up (#50). */
	unitsView: (jobId: string, setupId: string, sourceId: string) =>
		invoke<UnitsView>('units_view', { jobId, setupId, sourceId }),
	seedUnits: (jobId: string, setupId: string, sourceId: string) =>
		invoke<SeedReport>('seed_units', { jobId, setupId, sourceId }),
	saveUnit: (edit: UnitEdit) => invoke<DocumentUnit>('save_unit', { edit }),
	deleteUnit: (id: string) => invoke<void>('delete_unit', { id }),
	joinUnits: (first: string, second: string) =>
		invoke<DocumentUnit>('join_units', { first, second }),
	splitUnit: (id: string, at: number) => invoke<DocumentUnit[]>('split_unit', { id, at }),
	/** The units' pages frozen as PDFs, as sources for a new job. */
	unitSources: (ids: string[]) => invoke<SourceFile[]>('unit_sources', { ids }),
	exportUnits: (ids: string[], folder: string) => invoke<string[]>('export_units', { ids, folder }),
	jobOutputs: (id: string) => invoke<JobOutputs>('job_outputs', { id }),
	openOutput: (id: string, path: string) => invoke<void>('open_output', { id, path }),
	/** Opens the original file of a page the job read. */
	openOriginal: (id: string, path: string) => invoke<void>('open_original', { id, path }),
	sourcePieces: (jobId: string, sourceId: string) =>
		invoke<PieceView[]>('source_pieces', { jobId, sourceId }),
	/** The start of one piece's text as the researcher left it, for the job page's latest result. */
	pieceAsLeft: (jobId: string, setupId: string, sourceId: string, index: number) =>
		invoke<PieceAsLeft | null>('piece_as_left', { jobId, setupId, sourceId, index }),
	/** One page of a scan, its bytes as they are: read with `readPage` (`pageShown.ts`). */
	piecePreview: (jobId: string, sourceId: string, index: number) =>
		invoke<ArrayBuffer | Uint8Array | number[]>('piece_preview', { jobId, sourceId, index }),
	/** Where the text of a piece sits on it, under one set-up, placed in the text shown. */
	pageRegions: (jobId: string, sourceId: string, setupId: string, index: number) =>
		invoke<PageRegions>('page_regions', { jobId, sourceId, setupId, index }),
	/** The text the `.txt` export writes for piece `index` under one set-up, or for the whole
	 * document when `index` is null: what the review's *Copy text* copies. */
	plainText: (jobId: string, setupId: string, sourceId: string, index: number | null) =>
		invoke<string>('plain_text', { jobId, setupId, sourceId, index }),
	/** The researcher's regions on a page with no text piece of its own (an analysis's or a
	 * table of contents' review), by the page's number and half. */
	drawnRegions: (jobId: string, sourceId: string, page: number, half: PageHalf | null) =>
		invoke<PageRegions>('drawn_regions', { jobId, sourceId, page, half }),
	/** Saves a region drawn over the scan, or the box given an engine's region, or a change
	 * to either; the region as kept. */
	saveRegion: (draft: RegionDraft) => invoke<DrawnRegion>('save_region', { draft }),
	/** Deletes a region drawn or adjusted; the region as it was, for Undo. */
	removeRegion: (id: string) => invoke<DrawnRegion>('remove_region', { id }),
	restoreRegion: (region: DrawnRegion) => invoke<DrawnRegion>('restore_region', { region }),
	/** A page drawn `width` pixels wide, as a small image, for the strip of thumbnails. */
	pieceThumbnail: (jobId: string, sourceId: string, index: number, width: number) =>
		invoke<PagePreview>('piece_thumbnail', { jobId, sourceId, index, width }),
	/** Where to hear a piece of a recording, as the set-up whose text is shown cut it. */
	pieceAudio: (jobId: string, setupId: string, sourceId: string, index: number, convert: boolean) =>
		invoke<PieceAudio>('piece_audio', { jobId, setupId, sourceId, index, convert }),
	/** A file `pieceAudio` named, as an address the player streams (Tauri's asset protocol). */
	fileUrl: async (path: string): Promise<string> => {
		const { convertFileSrc } = await import('@tauri-apps/api/core');
		return convertFileSrc(path);
	},
	sourceText: (jobId: string, sourceId: string) =>
		invoke<string>('source_text', { jobId, sourceId }),
	/** Stores a correction, and says what it changed of the piece as the review shows it. */
	saveCorrection: (correction: Correction) =>
		invoke<PieceCorrected>('save_correction', { correction }),
	/** Makes one change to a page's rows in a records analysis, in its corrected answers. */
	editRows: (jobId: string, setupId: string, sourceId: string, index: number, change: RowEdit) =>
		invoke<void>('edit_rows', { jobId, setupId, sourceId, index, change }),
	/** Stores several corrections, all or none. */
	saveCorrections: (corrections: Correction[]) => invoke<void>('save_corrections', { corrections }),
	/** Renames a listed name in every set-up that found it, or takes it out when `to` is null,
	 * all or none; gives back those set-ups' corrections as they stood, to put back. */
	renameListed: (
		jobId: string,
		sourceId: string,
		index: number,
		key: string,
		from: string,
		to: string | null
	) => invoke<Correction[]>('rename_listed', { jobId, sourceId, index, key, from, to }),
	/** Adds names or choices a model missed to a list answer (one per line or between
	 * semicolons) in every set-up that read the piece, all or none; gives back those set-ups'
	 * corrections as they stood, to put back, and what became of each item. */
	addListed: (jobId: string, sourceId: string, index: number, key: string, items: string[]) =>
		invoke<ListedAdded>('add_listed', { jobId, sourceId, index, key, items }),
	/** What asking a model to correct a passage of the review would cost; refused as asking. */
	passageEstimate: (ask: PassageAsk) => invoke<PassageEstimate>('passage_estimate', { ask }),
	/** Asks a model to correct a passage, through the engine: its proposal, applied by nothing. */
	askPassage: (ask: PassageAsk) => invoke<PassageProposal>('ask_passage', { ask }),
	cancelPassage: (id: string) => invoke<void>('cancel_passage', { id }),
	/** Writes a proposal, or its edit, into the piece's corrections; the correction as it stood. */
	acceptPassage: (id: string, text: string) => invoke<Correction>('accept_passage', { id, text }),
	discardPassage: (id: string) => invoke<void>('discard_passage', { id }),
	undoPassage: (id: string, before: Correction) => invoke<void>('undo_passage', { id, before }),
	/** What reading a region of a page again would cost; refused as asking would be. The engine
	 * cuts the region from the original to know whether it was read before. */
	regionReadingEstimate: (ask: RegionAsk) =>
		invoke<PassageEstimate>('region_reading_estimate', { ask }),
	/** Asks a model to read a region again, through the engine: its reading, applied by nothing. */
	askRegionReading: (ask: RegionAsk) => invoke<RegionReading>('ask_region_reading', { ask }),
	cancelRegionReading: (id: string) => invoke<void>('cancel_region_reading', { id }),
	/** Writes a reading, or its edit, where it goes (the region's text, or the page's text in place
	 * of the region's words); what it replaced, for Undo. */
	acceptRegionReading: (id: string, text: string) =>
		invoke<ReadingEffect>('accept_region_reading', { id, text }),
	discardRegionReading: (id: string) => invoke<void>('discard_region_reading', { id }),
	undoRegionReading: (id: string, before: ReadingEffect) =>
		invoke<void>('undo_region_reading', { id, before }),
	saveSpeakerNames: (jobId: string, names: SpeakerNames) =>
		invoke<void>('save_speaker_names', { jobId, names }),
	compareSource: (jobId: string, sourceId: string) =>
		invoke<ComparisonReport>('compare_source', { jobId, sourceId }),
	jobScores: (jobId: string) => invoke<JobScores>('job_scores', { jobId }),
	jobAgreement: (jobId: string) => invoke<JobAgreement>('job_agreement', { jobId }),
	diffTexts: (left: string, right: string) => invoke<DiffSpan[]>('diff_texts', { left, right }),
	/** An analysis that quotes the text as a REFI-QDA project (`.qdpx`) at `path`, for NVivo,
	 *  MAXQDA and ATLAS.ti. */
	exportQda: (jobId: string, setupId: string, path: string) =>
		invoke<QdaExported>('export_qda', { jobId, setupId, path }),
	listExportProfiles: () => invoke<ExportProfile[]>('list_export_profiles'),
	saveExportProfile: (profile: ExportProfile) =>
		invoke<ExportProfile>('save_export_profile', { profile }),
	duplicateExportProfile: (id: string, name: string) =>
		invoke<ExportProfile>('duplicate_export_profile', { id, name }),
	deleteExportProfile: (id: string) => invoke<void>('delete_export_profile', { id }),
	checkExportProfile: (profile: ExportProfile) =>
		invoke<ProfileError | null>('check_export_profile', { profile }),
	profileStarter: (starter: ProfileStarter) =>
		invoke<ProfileColumn[]>('profile_starter', { starter }),
	projectAnswerFields: (project: string) =>
		invoke<AnswerField[]>('project_answer_fields', { project }),
	shareExportProfile: (id: string, fixedTexts: boolean, path: string) =>
		invoke<void>('share_export_profile', { id, fixedTexts, path }),
	importExportProfile: (path: string) => invoke<ExportProfile>('import_export_profile', { path }),
	setShellLabels: (labels: ShellLabels) => invoke<void>('set_shell_labels', { labels }),
	hideWindow: () => invoke<void>('hide_window'),
	/** Whether changes are not saved, so closing the window or quitting asks first. */
	setDraftOpen: (open: boolean) => invoke<void>('set_draft_open', { open }),
	quitApp: () => invoke<void>('quit_app'),
	/** Writes a failure nobody expected to the log, cut down there to what the log may hold. */
	logInterfaceError: (error: InterfaceError) => invoke<void>('log_interface_error', { error }),
	/** What the diagnostics file would hold, cut down as it will be, listed before saving. */
	diagnosticsContents: () => invoke<DiagnosticsEntry[]>('diagnostics_contents'),
	/** Writes the diagnostics file at `path`; Kalamu sends nothing. */
	saveDiagnostics: (path: string) => invoke<DiagnosticsEntry[]>('save_diagnostics', { path })
};

export const on = {
	progress: (handler: (event: ProgressEvent) => void) => listen('progress', handler),
	/** Progress events were dropped on their way: everything they tell of is read again. */
	progressResync: (handler: () => void) => listen<null>('progress-resync', handler),
	/** The window closed or the app quit while jobs run or changes are not saved: whether jobs
	 * run, to ask about them once the changes are settled. */
	closeRequested: (handler: (work: AtWork) => void) => listen<AtWork>('close-requested', handler),
	/** Settings… in the application menu (macOS). */
	openSettings: (handler: () => void) => listen<null>('open-settings', handler),
	searchProgress: (handler: (event: SearchProgress) => void) => listen('search-progress', handler),
	/** How far a project's text is prepared for the search by meaning, after each batch. */
	meaningProgress: (handler: (event: MeaningProgress) => void) =>
		listen('meaning-progress', handler),
	/** The offline status changed outside a command: read it again. */
	offlineChanged: (handler: () => void) => listen<null>('offline-changed', handler),
	/** How many bytes of an offline model's download have come, twice a second while it runs. */
	offlineDownload: (handler: (event: DownloadProgress) => void) =>
		listen('offline-download', handler),
	/** Progress of the search by meaning was dropped on its way: its status is read again. */
	meaningResync: (handler: () => void) => listen<null>('meaning-resync', handler),
	/** The model list was refreshed at start-up: read it again, with the release it names. */
	catalogChanged: (handler: () => void) => listen<null>('catalog-changed', handler),
	/** A command `kalamu-cli` handed to the app changed its settings, keys or servers. */
	stateChanged: (handler: (what: StateChanged) => void) => listen('state-changed', handler),
	/** How far a project file is written or opened, in bytes of the files it carries. */
	projectFileProgress: (handler: (event: ProjectFileProgress) => void) =>
		listen('project-file-progress', handler),
	/** How far a search for a project's missing originals has looked. */
	originalsProgress: (handler: (event: LookProgress) => void) =>
		listen('originals-progress', handler),
	/** How far a look in a project's folders for what is new has got. */
	newFilesProgress: (handler: (event: LookProgress) => void) =>
		listen('new-files-progress', handler),
	/** How many pages of a library's volume are fetched, after each page. */
	libraryProgress: (handler: (event: FetchProgress) => void) => listen('library-progress', handler),
	/** How far Ollama on this computer has come downloading a model asked from Settings. */
	ollamaPull: (handler: (event: PullProgress) => void) => listen('ollama-pull', handler),
	/** The job database's check after launch has run: read its copies again. */
	databaseChecked: (handler: () => void) => listen<null>('database-checked', handler),
	/** How far a move of the data folder has copied, and how it ended. */
	storageMove: (handler: (event: MoveProgress) => void) => listen('storage-move', handler)
};

export async function revealInFolder(path: string): Promise<void> {
	if (!isTauri()) return;
	const { revealItemInDir } = await import('@tauri-apps/plugin-opener');
	await revealItemInDir(path);
}

export async function openUrl(url: string): Promise<void> {
	if (!isTauri()) {
		window.open(url, '_blank', 'noopener');
		return;
	}
	const { openUrl } = await import('@tauri-apps/plugin-opener');
	await openUrl(url);
}

/** Paths dropped onto the window. */
export async function onDrop(handler: (paths: string[]) => void): Promise<Unlisten> {
	if (!isTauri()) return () => {};
	const { getCurrentWebview } = await import('@tauri-apps/api/webview');
	return getCurrentWebview().onDragDropEvent((event) => {
		if (event.payload.type === 'drop') handler(event.payload.paths);
	});
}

/** Whether files are being dragged over the window: from when they enter it until they leave,
 *  are dropped, or the drag is given up. */
export async function onDragging(handler: (over: boolean) => void): Promise<Unlisten> {
	if (!isTauri()) return () => {};
	const { getCurrentWebview } = await import('@tauri-apps/api/webview');
	return getCurrentWebview().onDragDropEvent((event) => {
		handler(event.payload.type === 'enter' || event.payload.type === 'over');
	});
}

/** Zooms the whole interface by `scale` (1 is the usual size), as the webview's own zoom: the
 *  layouts then see a narrower window and step through their widths, the same in WebView2 and
 *  WebKit (`textSize.svelte.ts`). Nothing outside the desktop app. Needs the capability's
 *  `core:webview:allow-set-webview-zoom`. */
export async function zoomInterface(scale: number): Promise<void> {
	if (!isTauri()) return;
	const { getCurrentWebview } = await import('@tauri-apps/api/webview');
	await getCurrentWebview().setZoom(scale);
}

/** A system notification, when the window is not in front (or `always`). */
export async function notify(title: string, body: string, always = false): Promise<void> {
	if (!isTauri() || (!always && document.hasFocus())) return;
	const { isPermissionGranted, requestPermission, sendNotification } =
		await import('@tauri-apps/plugin-notification');
	let granted = await isPermissionGranted();
	if (!granted) granted = (await requestPermission()) === 'granted';
	if (granted) sendNotification({ title, body });
}
