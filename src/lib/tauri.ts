// The one bridge to the Rust side, as in Live Translation: typed commands and events, and a
// graceful failure outside the desktop app (a plain `npm run dev` in a browser). Every type
// comes from `src/lib/bindings`, generated from the Rust definitions by `cargo test`.

import type { AnswerField } from './bindings/AnswerField.js';
import type { AppError } from './bindings/AppError.js';
import type { AppInfo } from './bindings/AppInfo.js';
import type { Catalog } from './bindings/Catalog.js';
import type { FoundServer } from './bindings/FoundServer.js';
import type { FetchProgress } from './bindings/FetchProgress.js';
import type { LibraryFetched } from './bindings/LibraryFetched.js';
import type { LibraryRead } from './bindings/LibraryRead.js';
import type { ModelTrial } from './bindings/ModelTrial.js';
import type { OllamaHere } from './bindings/OllamaHere.js';
import type { PullEnd } from './bindings/PullEnd.js';
import type { PullProgress } from './bindings/PullProgress.js';
import type { SuggestedModel } from './bindings/SuggestedModel.js';
import type { OwnServer } from './bindings/OwnServer.js';
import type { ServerDraft } from './bindings/ServerDraft.js';
import type { TrialModel } from './bindings/TrialModel.js';
import type { TrialServer } from './bindings/TrialServer.js';
import type { ComparisonReport } from './bindings/ComparisonReport.js';
import type { AttachChoice } from './bindings/AttachChoice.js';
import type { Collection } from './bindings/Collection.js';
import type { Correction } from './bindings/Correction.js';
import type { DictionaryView } from './bindings/DictionaryView.js';
import type { Pace } from './bindings/Pace.js';
import type { PassageAsk } from './bindings/PassageAsk.js';
import type { PassageEstimate } from './bindings/PassageEstimate.js';
import type { PassageProposal } from './bindings/PassageProposal.js';
import type { ReadingEffect } from './bindings/ReadingEffect.js';
import type { RegionAsk } from './bindings/RegionAsk.js';
import type { RegionReading } from './bindings/RegionReading.js';
import type { ProposalPlan } from './bindings/ProposalPlan.js';
import type { ProposalsView } from './bindings/ProposalsView.js';
import type { PseudonymisedDocument } from './bindings/PseudonymisedDocument.js';
import type { QueueItemKey } from './bindings/QueueItemKey.js';
import type { QueueSelection } from './bindings/QueueSelection.js';
import type { QueueView } from './bindings/QueueView.js';
import type { ResultKey } from './bindings/ResultKey.js';
import type { SampleSpec } from './bindings/SampleSpec.js';
import type { SetupRequest } from './bindings/SetupRequest.js';
import type { DocumentDetail } from './bindings/DocumentDetail.js';
import type { DocumentSources } from './bindings/DocumentSources.js';
import type { Entry } from './bindings/Entry.js';
import type { Evidence } from './bindings/Evidence.js';
import type { Item } from './bindings/Item.js';
import type { SpeakerNames } from './bindings/SpeakerNames.js';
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
import type { DerivedState } from './bindings/DerivedState.js';
import type { DocumentUnit } from './bindings/DocumentUnit.js';
import type { SeedReport } from './bindings/SeedReport.js';
import type { UnitEdit } from './bindings/UnitEdit.js';
import type { UnitsView } from './bindings/UnitsView.js';
import type { DiffSpan } from './bindings/DiffSpan.js';
import type { EstimateRequest } from './bindings/EstimateRequest.js';
import type { Estimate } from './bindings/Estimate.js';
import type { RestEstimate } from './bindings/RestEstimate.js';
import type { CompareEstimate } from './bindings/CompareEstimate.js';
import type { CompareRequest } from './bindings/CompareRequest.js';
import type { ReviewedSource } from './bindings/ReviewedSource.js';
import type { SelectionComparison } from './bindings/SelectionComparison.js';
import type { Expanded } from './bindings/Expanded.js';
import type { RowEdit } from './bindings/RowEdit.js';
import type { InspectedFile } from './bindings/InspectedFile.js';
import type { ImageDocument } from './bindings/ImageDocument.js';
import type { InputWarning } from './bindings/InputWarning.js';
import type { Job } from './bindings/Job.js';
import type { KeptProject } from './bindings/KeptProject.js';
import type { JobScores } from './bindings/JobScores.js';
import type { JobAgreement } from './bindings/JobAgreement.js';
import type { JobProgress } from './bindings/JobProgress.js';
import type { JobSummary } from './bindings/JobSummary.js';
import type { JobSources } from './bindings/JobSources.js';
import type { KeyStatus } from './bindings/KeyStatus.js';
import type { ListedAdded } from './bindings/ListedAdded.js';
import type { NewJob } from './bindings/NewJob.js';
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
import type { PieceView } from './bindings/PieceView.js';
import type { Preset } from './bindings/Preset.js';
import type { Project } from './bindings/Project.js';
import type { SearchRequest } from './bindings/SearchRequest.js';
import type { SearchProgress } from './bindings/SearchProgress.js';
import type { Draft } from './described.js';
import type { SearchView } from './bindings/SearchView.js';
import type { EmbeddingSpace } from './bindings/EmbeddingSpace.js';
import type { MapView } from './bindings/MapView.js';
import type { MeaningProgress } from './bindings/MeaningProgress.js';
import type { MeaningRequest } from './bindings/MeaningRequest.js';
import type { MeaningStatus } from './bindings/MeaningStatus.js';
import type { MeaningView } from './bindings/MeaningView.js';
import type { AnswerAsk } from './bindings/AnswerAsk.js';
import type { AnswerEstimate } from './bindings/AnswerEstimate.js';
import type { ProjectAnswer } from './bindings/ProjectAnswer.js';
import type { Neighbour } from './bindings/Neighbour.js';
import type { SpaceChoice } from './bindings/SpaceChoice.js';
import type { ProjectSummary } from './bindings/ProjectSummary.js';
import type { FoundOriginal } from './bindings/FoundOriginal.js';
import type { OriginalsProgress } from './bindings/OriginalsProgress.js';
import type { OriginalsSearch } from './bindings/OriginalsSearch.js';
import type { ProjectFileCheck } from './bindings/ProjectFileCheck.js';
import type { ProjectFileOpened } from './bindings/ProjectFileOpened.js';
import type { ProjectFilePlan } from './bindings/ProjectFilePlan.js';
import type { ProjectFileProgress } from './bindings/ProjectFileProgress.js';
import type { ProjectFileSaved } from './bindings/ProjectFileSaved.js';
import type { ProjectView } from './bindings/ProjectView.js';
import type { Fill } from './bindings/Fill.js';
import type { Filled } from './bindings/Filled.js';
import type { ReferencesRead } from './bindings/ReferencesRead.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { SourceMatch } from './bindings/SourceMatch.js';
import type { ProgressEvent } from './bindings/ProgressEvent.js';
import type { PrunedResults } from './bindings/PrunedResults.js';
import type { UnusedResults } from './bindings/UnusedResults.js';
import type { Release } from './bindings/Release.js';
import type { DatabaseCopies } from './bindings/DatabaseCopies.js';
import type { BringIn } from './bindings/BringIn.js';
import type { SecondPlaceCheck } from './bindings/SecondPlaceCheck.js';
import type { MoveCheck } from './bindings/MoveCheck.js';
import type { MoveProgress } from './bindings/MoveProgress.js';
import type { ShownFolder } from './bindings/ShownFolder.js';
import type { StorageReport } from './bindings/StorageReport.js';
import type { Settings } from './bindings/Settings.js';
import type { SpendingReport } from './bindings/SpendingReport.js';
import type { TagRenamed } from './bindings/TagRenamed.js';
import type { Task } from './bindings/Task.js';
import type { ShellLabels } from './bindings/ShellLabels.js';
import type { InterfaceError } from './bindings/InterfaceError.js';
import type { DiagnosticsEntry } from './bindings/DiagnosticsEntry.js';
import { localisePreset } from './i18n/index.js';

/** The published privacy policy, named wherever the app asks before sending files. */
export const PRIVACY_URL = 'https://kalamu.frederickmadore.com/privacy';

export const isTauri = (): boolean =>
	typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export type Unlisten = () => void;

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

export async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
	if (!isTauri()) {
		throw { id: 'app.notDesktop', detail: cmd } satisfies AppError;
	}
	const { invoke } = await import('@tauri-apps/api/core');
	return invoke<T>(cmd, args);
}

async function listen<T>(event: string, handler: (payload: T) => void): Promise<Unlisten> {
	if (!isTauri()) return () => {};
	const { listen } = await import('@tauri-apps/api/event');
	return listen<T>(event, (e) => handler(e.payload));
}

export const api = {
	appInfo: () => invoke<AppInfo>('app_info'),
	getSettings: () => invoke<Settings>('get_settings'),
	saveSettings: (settings: Settings) => invoke<void>('save_settings', { settings }),
	getCatalog: () => invoke<Catalog>('get_catalog'),
	refreshCatalog: () => invoke<Catalog>('refresh_catalog'),
	catalogRefused: () => invoke<boolean>('catalog_refused'),
	taskRules: () => invoke<TaskRules[]>('task_rules'),
	/** A release newer than this copy, named by the model list; never in a store's copy. */
	newerRelease: () => invoke<Release | null>('newer_release'),
	/** Deletes the answers no job refers to any more; refused while a job runs. */
	clearUnusedResults: () => invoke<PrunedResults>('clear_unused_results'),
	unusedResults: () => invoke<UnusedResults>('unused_results'),
	/** The copies of the job database, where they are kept, and what this launch did to it. */
	databaseCopies: () => invoke<DatabaseCopies>('database_copies'),
	/** Opens a copy in place of the job database: Kalamu restarts, the database set aside. */
	openDatabaseCopy: (name: string) => invoke<void>('open_database_copy', { name }),
	/** `folder` checked as a second place for the copies: who syncs it, or why it is refused. */
	checkSecondPlace: (folder: string) => invoke<SecondPlaceCheck>('check_second_place', { folder }),
	/** Keeps a copy in `folder` from now, the newest sent at once; `null` for no longer. */
	setSecondPlace: (folder: string | null) => invoke<DatabaseCopies>('set_second_place', { folder }),
	/** Brings a copy from another folder into the copies folder, checked before it is listed. */
	bringInDatabaseCopy: (path: string) => invoke<BringIn>('bring_in_database_copy', { path }),
	/** The data folder, what each part takes, and where a move stands (measured off the window's
	 * thread). */
	storageReport: () => invoke<StorageReport>('storage_report'),
	/** Opens a folder of Kalamu's itself in File Explorer or the Finder. */
	showFolder: (which: ShownFolder) => invoke<void>('show_folder', { which }),
	/** Removes the copies of recordings converted for listening; the bytes freed. */
	clearListeningCopies: () => invoke<number>('clear_listening_copies'),
	/** What moving the data folder into `folder` would copy, or why it is refused. */
	checkDataMove: (folder: string) => invoke<MoveCheck>('check_data_move', { folder }),
	/** Starts the copy of a move; its progress arrives as `storage-move`. */
	moveDataFolder: (folder: string) => invoke<void>('move_data_folder', { folder }),
	/** Stops the copy under way, or forgets a move waiting for the restart. */
	cancelDataMove: () => invoke<void>('cancel_data_move'),
	/** Restarts Kalamu to finish a move whose copy waits; refused while a job runs. */
	restartToMove: () => invoke<void>('restart_to_move'),
	keyStatus: () => invoke<KeyStatus[]>('key_status'),
	setApiKey: (provider: string, key: string) => invoke<void>('set_api_key', { provider, key }),
	clearApiKey: (provider: string) => invoke<void>('clear_api_key', { provider }),
	testApiKey: (provider: string) => invoke<string[]>('test_api_key', { provider }),
	/** The researcher's servers (Settings › Other servers), in the order they were added. */
	listServers: () => invoke<OwnServer[]>('list_servers'),
	/** Asks the server at `address` what it is and what models it has, with the key typed, or
	 *  the one saved for the server `id` when it is being changed. */
	findServer: (address: string, key: string | null, id: string | null, asksKey: boolean) =>
		invoke<FoundServer>('find_server', { address, key, id, asksKey }),
	/** Tries a model on a server as the draft stands, saved or not; may take minutes while the
	 *  server loads it. `trial` names it for `cancelServerTrial`. */
	tryServerModel: (trial: string, server: TrialServer, model: TrialModel, key: string | null) =>
		invoke<ModelTrial>('try_server_model', { trial, server, model, key }),
	cancelServerTrial: (trial: string) => invoke<void>('cancel_server_trial', { trial }),
	/** Saves a server, each model doing what its trial showed; the catalogue changes with it
	 *  (`catalogChanged`). A key typed is kept in the system's keychain. */
	saveServer: (server: ServerDraft, key: string | null) =>
		invoke<OwnServer>('save_server', { server, key }),
	/** Removes a server, its key and the consent given to it; its jobs and results stay. */
	removeServer: (id: string) => invoke<void>('remove_server', { id }),
	/** Ollama answering at its usual address on this computer and not added yet, asked once and
	 *  briefly; none otherwise (#374). */
	ollamaHere: () => invoke<OllamaHere | null>('ollama_here'),
	/** The models Kalamu suggests downloading to Ollama on this computer, less `models`, those
	 *  it lists now (#374). */
	ollamaSuggestions: (models: string[]) =>
		invoke<SuggestedModel[]>('ollama_suggestions', { models }),
	/** Asks Ollama at `address`, on this computer only, to download the suggested `model`;
	 *  progress comes as `ollamaPull` events. Ends once Ollama has it, or stopped. */
	pullOllamaModel: (address: string, model: string) =>
		invoke<PullEnd>('pull_ollama_model', { address, model }),
	/** Stops the download under way; Ollama keeps what came down. */
	stopOllamaPull: () => invoke<void>('stop_ollama_pull'),
	offlineStatus: () => invoke<OfflineStatus>('offline_status'),
	downloadModel: (id: string) => invoke<void>('download_model', { id }),
	cancelModelDownload: () => invoke<void>('cancel_model_download'),
	removeModel: (id: string) => invoke<void>('remove_model', { id }),
	// The defaults' names and descriptions in the interface language.
	listPresets: (task?: Task) =>
		invoke<Preset[]>('list_presets', { task: task ?? null }).then((p) => p.map(localisePreset)),
	listPipelines: () => invoke<Pipeline[]>('list_pipelines'),
	savePipeline: (pipeline: Pipeline) => invoke<Pipeline>('save_pipeline', { pipeline }),
	deletePipeline: (id: string) => invoke<void>('delete_pipeline', { id }),
	/** Writes the JSON and its Markdown, and gives where the Markdown went. */
	exportPipeline: (id: string, path: string) => invoke<string>('export_pipeline', { id, path }),
	importPipeline: (path: string) => invoke<Pipeline>('import_pipeline', { path }),
	listWorkflows: () => invoke<Workflow[]>('list_workflows'),
	saveWorkflow: (workflow: Workflow) => invoke<Workflow>('save_workflow', { workflow }),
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
	expandPaths: (paths: string[], task: Task) => invoke<Expanded>('expand_paths', { paths, task }),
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
	 * page photographed twice, a blurred photograph. `null` when a newer check or
	 * `stopPhotoChecks` stopped it. */
	checkPhotos: (sources: SourceFile[]) => invoke<PhotoChecks | null>('check_photos', { sources }),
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
	startJob: (id: string) => invoke<void>('start_job', { id }),
	/** The providers starting the job now would send to, the workflow steps it may start
	 * included: asked consent for before it is started, resumed or retried. */
	providersAhead: (id: string) => invoke<string[]>('providers_ahead', { id }),
	/** The ceiling a job stops at, in US dollars, or `null` for none; taken at its next start. */
	setJobCeiling: (id: string, ceilingUsd: number | null) =>
		invoke<void>('set_job_ceiling', { id, ceilingUsd }),
	jobCeiling: (id: string) => invoke<number | null>('job_ceiling', { id }),
	/** The spending ledger by month, provider, model and project, for a year or every year. */
	spendingReport: (year: number | null) => invoke<SpendingReport>('spending_report', { year }),
	/** The ledger's lines of a year, or every year, as a workbook at `path` and CSV beside it;
	 *  the CSV's path when it went under another name. */
	exportSpending: (year: number | null, path: string) =>
		invoke<string[]>('export_spending', { year, path }),
	/** After a sample (#215): every page with one of its set-ups, the pages it read from the
	 * cache; and another model on its pages. Each job is made, not started. */
	restEstimate: (job: string, setup: string) =>
		invoke<RestEstimate>('rest_estimate', { job, setup }),
	restOfSample: (job: string, setup: string, name: string) =>
		invoke<Job>('rest_of_sample', { job, setup, name }),
	compareSample: (job: string, provider: string, model: string, name: string) =>
		invoke<Job>('compare_sample', { job, provider, model, name }),
	/** From any finished job (#361): another model, or the same one asked otherwise, on its
	 * documents or some of them, its set-ups copied from the cache and its corrections frozen
	 * as the reference. Made, not started. */
	compareJob: (request: CompareRequest) => invoke<Job>('compare_job', { request }),
	/** The new set-up's price alone, and the earlier set-ups' pieces the cache holds. */
	compareEstimate: (request: CompareRequest) =>
		invoke<CompareEstimate>('compare_estimate', { request }),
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
	jobOutputs: (id: string) => invoke<string[]>('job_outputs', { id }),
	openOutput: (id: string, path: string) => invoke<void>('open_output', { id, path }),
	/** Opens the original file of a page the job read. */
	openOriginal: (id: string, path: string) => invoke<void>('open_original', { id, path }),
	sourcePieces: (jobId: string, sourceId: string) =>
		invoke<PieceView[]>('source_pieces', { jobId, sourceId }),
	/** The start of one piece's text as the researcher left it, for the job page's latest result. */
	pieceAsLeft: (jobId: string, setupId: string, sourceId: string, index: number) =>
		invoke<PieceAsLeft | null>('piece_as_left', { jobId, setupId, sourceId, index }),
	piecePreview: (jobId: string, sourceId: string, index: number) =>
		invoke<PagePreview>('piece_preview', { jobId, sourceId, index }),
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
	pieceAudio: (jobId: string, sourceId: string, index: number, convert: boolean) =>
		invoke<PieceAudio>('piece_audio', { jobId, sourceId, index, convert }),
	/** A file `pieceAudio` named, as an address the player streams (Tauri's asset protocol). */
	fileUrl: async (path: string): Promise<string> => {
		const { convertFileSrc } = await import('@tauri-apps/api/core');
		return convertFileSrc(path);
	},
	sourceText: (jobId: string, sourceId: string) =>
		invoke<string>('source_text', { jobId, sourceId }),
	saveCorrection: (correction: Correction) => invoke<void>('save_correction', { correction }),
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
	exportSource: (jobId: string, setupId: string, sourceId: string) =>
		invoke<string[]>('export_source', { jobId, setupId, sourceId }),
	compareSource: (jobId: string, sourceId: string) =>
		invoke<ComparisonReport>('compare_source', { jobId, sourceId }),
	jobScores: (jobId: string) => invoke<JobScores>('job_scores', { jobId }),
	jobAgreement: (jobId: string) => invoke<JobAgreement>('job_agreement', { jobId }),
	diffTexts: (left: string, right: string) => invoke<DiffSpan[]>('diff_texts', { left, right }),
	listProjects: () => invoke<ProjectSummary[]>('list_projects'),
	createProject: (name: string, description: string) =>
		invoke<Project>('create_project', { name, description }),
	updateProject: (id: string, name: string, description: string) =>
		invoke<Project>('update_project', { id, name, description }),
	archiveProject: (id: string, archived: boolean) =>
		invoke<Project>('archive_project', { id, archived }),
	setProjectKeptHere: (id: string, kept: boolean) =>
		invoke<Project>('set_project_kept_here', { id, kept }),
	/** The kept project a job's work would touch (of one source, when named): its review's
	 *  requests and its sample's next step then offer only engines on this computer. */
	jobKeptHere: (jobId: string, sourceId: string | null = null) =>
		invoke<KeptProject | null>('job_kept_here', { jobId, sourceId }),
	/** The kept project files chosen for new work belong to, wherever they were chosen from:
	 *  New job and a workflow's start then offer only engines on this computer. */
	sourcesKeptHere: (sources: SourceFile[]) =>
		invoke<KeptProject | null>('sources_kept_here', { sources }),
	/** An analysis that quotes the text as a REFI-QDA project (`.qdpx`) at `path`, for NVivo,
	 *  MAXQDA and ATLAS.ti. */
	exportQda: (jobId: string, setupId: string, path: string) =>
		invoke<void>('export_qda', { jobId, setupId, path }),
	deleteProject: (id: string) => invoke<void>('delete_project', { id }),
	projectView: (id: string) => invoke<ProjectView>('project_view', { id }),
	createCollection: (project: string, name: string) =>
		invoke<Collection>('create_collection', { project, name }),
	renameCollection: (project: string, id: string, name: string) =>
		invoke<void>('rename_collection', { project, id, name }),
	deleteCollection: (project: string, id: string) =>
		invoke<void>('delete_collection', { project, id }),
	addDocuments: (project: string, sources: SourceFile[], collection: string | null) =>
		invoke<string[]>('add_documents', { project, sources, collection }),
	renameDocument: (project: string, id: string, title: string) =>
		invoke<void>('rename_document', { project, id, title }),
	deleteDocuments: (project: string, ids: string[]) =>
		invoke<void>('delete_documents', { project, ids }),
	addToCollection: (project: string, collection: string, ids: string[]) =>
		invoke<void>('add_to_collection', { project, collection, ids }),
	removeFromCollection: (project: string, collection: string, ids: string[]) =>
		invoke<void>('remove_from_collection', { project, collection, ids }),
	tagDocuments: (project: string, ids: string[], tag: string) =>
		invoke<void>('tag_documents', { project, ids, tag }),
	untagDocuments: (project: string, ids: string[], tag: string) =>
		invoke<void>('untag_documents', { project, ids, tag }),
	renameTag: (project: string, from: string, to: string) =>
		invoke<TagRenamed>('rename_tag', { project, from, to }),
	describeDocument: (project: string, id: string, description: Draft) =>
		invoke<void>('describe_document', { project, id, description }),
	setSourceDefaults: (id: string, defaults: Draft) =>
		invoke<Project>('set_source_defaults', { id, defaults }),
	/** Every part with where it came from, or with `profile` the columns of a saved profile.
	 *  This and the other table exports return the files beside the chosen one written under
	 *  another name, a file of the researcher's having theirs (`tableBeside`). */
	exportDescriptions: (
		project: string,
		collection: string | null,
		profile: string | null,
		path: string
	) => invoke<string[]>('export_descriptions', { project, collection, profile, path }),
	/** A bibliography file exported from Zotero (BibTeX, RIS or CSL JSON) read and matched to the
	 *  project's documents (#217), each match with what it would fill; nothing is written. */
	readReferences: (project: string, path: string) =>
		invoke<ReferencesRead>('read_references', { project, path }),
	/** The ticked matches' descriptions filled, a part a document already has kept; returns what
	 *  was written, for `unfillReferences`. */
	fillReferences: (project: string, fills: Fill[]) =>
		invoke<Filled[]>('fill_references', { project, fills }),
	/** What `fillReferences` wrote taken back where it is still as written; how many changed. */
	unfillReferences: (project: string, filled: Filled[]) =>
		invoke<number>('unfill_references', { project, filled }),
	/** One analysis's answers over the project's documents, with their tags, as a workbook at
	 *  `path` and as CSV beside it. */
	exportAnswers: (project: string, job: string, setup: string, path: string) =>
		invoke<string[]>('export_answers', { project, job, setup, path }),
	/** The text of each chosen document, frozen as sources an analysis reads, and those left
	 *  out. */
	documentSources: (project: string, documents: string[]) =>
		invoke<DocumentSources>('document_sources', { project, documents }),
	/** Whether the chosen documents can be compared with another model from the one job that
	 *  read their texts (#361), and if not, why. */
	selectionComparison: (project: string, documents: string[]) =>
		invoke<SelectionComparison>('selection_comparison', { project, documents }),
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
	projectSearch: (project: string, request: SearchRequest) =>
		invoke<SearchView>('project_search', { project, request }),
	rebuildSearchIndex: () => invoke<void>('rebuild_search_index'),
	prepareProjectSearch: (project: string) => invoke<void>('prepare_project_search', { project }),
	/** The search by meaning's set-up: the model, the estimate (nothing sent), runs and cost. */
	meaningStatus: (project: string) => invoke<MeaningStatus>('meaning_status', { project }),
	chooseMeaningModel: (project: string, provider: string, model: string) =>
		invoke<SpaceChoice>('choose_meaning_model', { project, provider, model }),
	consentMeaning: (project: string) => invoke<void>('consent_meaning', { project }),
	/** Starts preparing the project's text: the one call that sends it to a cloud model. */
	prepareMeaning: (project: string) => invoke<void>('prepare_meaning', { project }),
	pauseMeaning: (project: string) => invoke<void>('pause_meaning', { project }),
	cancelMeaning: (project: string) => invoke<void>('cancel_meaning', { project }),
	removeMeaningSpace: (project: string, space: EmbeddingSpace) =>
		invoke<void>('remove_meaning_space', { project, space }),
	meaningSearch: (project: string, request: MeaningRequest) =>
		invoke<MeaningView>('meaning_search', { project, request }),
	meaningMap: (project: string) => invoke<MapView>('meaning_map', { project }),
	meaningNeighbours: (project: string, document: string) =>
		invoke<Neighbour[]>('meaning_neighbours', { project, document }),
	/** What an answer from the passages the last search found would send and cost; sends nothing. */
	meaningAnswerEstimate: (project: string, ask: AnswerAsk) =>
		invoke<AnswerEstimate>('meaning_answer_estimate', { project, ask }),
	/** Sends the question and the passages the last search found to the model chosen (#323). */
	meaningAnswer: (project: string, ask: AnswerAsk) =>
		invoke<ProjectAnswer>('meaning_answer', { project, ask }),
	cancelMeaningAnswer: (id: string) => invoke<void>('cancel_meaning_answer', { id }),
	dictionaryView: (project: string, collection: string | null) =>
		invoke<DictionaryView>('dictionary_view', { project, collection }),
	dictionaryEvidence: (project: string, namespace: string, forms: string[]) =>
		invoke<Evidence[]>('dictionary_evidence', { project, namespace, forms }),
	dictionaryMerge: (project: string, namespace: string, items: Item[], label: string) =>
		invoke<Entry>('dictionary_merge', { project, namespace, items, label }),
	dictionarySplit: (project: string, entry: string, forms: string[]) =>
		invoke<void>('dictionary_split', { project, entry, forms }),
	dictionaryRelabel: (project: string, entry: string, label: string) =>
		invoke<Entry>('dictionary_relabel', { project, entry, label }),
	dictionarySetReviewed: (project: string, namespace: string, items: Item[], reviewed: boolean) =>
		invoke<void>('dictionary_set_reviewed', { project, namespace, items, reviewed }),
	dictionaryKeepApart: (project: string, namespace: string, a: Item, b: Item) =>
		invoke<void>('dictionary_keep_apart', { project, namespace, a, b }),
	dictionaryUndoApart: (project: string, a: string, b: string) =>
		invoke<void>('dictionary_undo_apart', { project, a, b }),
	exportDictionary: (project: string, path: string) =>
		invoke<string[]>('export_dictionary', { project, path }),
	dictionaryPlan: (project: string, collection: string | null, namespace: string) =>
		invoke<ProposalPlan>('dictionary_plan', { project, collection, namespace }),
	dictionaryPropose: (
		project: string,
		collection: string | null,
		namespace: string,
		name: string,
		setup: SetupRequest,
		pace: Pace
	) => invoke<Job>('dictionary_propose', { project, collection, namespace, name, setup, pace }),
	dictionaryProposals: (project: string) =>
		invoke<ProposalsView>('dictionary_proposals', { project }),
	dictionaryDismiss: (project: string, namespace: string, key: string, dismissed: boolean) =>
		invoke<void>('dictionary_dismiss', { project, namespace, key, dismissed }),
	dictionaryForgetRequest: (project: string, request: string) =>
		invoke<void>('dictionary_forget_request', { project, request }),
	/** Pseudonyms (#214): a row's replacement set, or taken away with `null`. */
	dictionarySetReplacement: (
		project: string,
		namespace: string,
		item: Item,
		replacement: string | null
	) => invoke<void>('dictionary_set_replacement', { project, namespace, item, replacement }),
	dictionarySuggestReplacement: (project: string, kind: string) =>
		invoke<string>('dictionary_suggest_replacement', { project, kind }),
	dictionaryReplacementCount: (project: string) =>
		invoke<number>('dictionary_replacement_count', { project }),
	exportReplacementTable: (project: string, path: string) =>
		invoke<string[]>('export_replacement_table', { project, path }),
	/** A document's pseudonymised copy, made each time, the names left as written kept. */
	pseudonymisedDocument: (project: string, document: string) =>
		invoke<PseudonymisedDocument>('pseudonymised_document', { project, document }),
	/** Leaves a name of the copy shown as written, or replaces it again; the choice is kept. */
	pseudonymLeaveAsWritten: (
		project: string,
		document: string,
		sha256: string,
		at: number,
		entry: string,
		written: string,
		leave: boolean
	) =>
		invoke<void>('pseudonym_leave_as_written', {
			project,
			document,
			sha256,
			at,
			entry,
			written,
			leave
		}),
	/** Writes the copy shown; refused when its text or the dictionary changed since. */
	exportPseudonymised: (
		project: string,
		document: string,
		sha256: string,
		madeWith: string,
		path: string
	) => invoke<void>('export_pseudonymised', { project, document, sha256, madeWith, path }),
	mergeDocuments: (project: string, from: string, into: string) =>
		invoke<void>('merge_documents', { project, from, into }),
	documentDetail: (project: string, id: string) =>
		invoke<DocumentDetail>('document_detail', { project, id }),
	setPreferred: (
		project: string,
		document: string,
		task: Task,
		job: string | null,
		setup: string | null
	) => invoke<void>('set_preferred', { project, document, task, job, setup }),
	attachPlan: (project: string, job: string) =>
		invoke<SourceMatch[]>('attach_plan', { project, job }),
	attachJob: (project: string, job: string, choices: AttachChoice[], collection: string | null) =>
		invoke<string[]>('attach_job', { project, job, choices, collection }),
	linkJob: (project: string, job: string, collection: string | null) =>
		invoke<string[]>('link_job', { project, job, collection }),
	/** Links several jobs to their documents, all or none. */
	linkJobs: (project: string, jobs: string[], collection: string | null) =>
		invoke<string[]>('link_jobs', { project, jobs, collection }),
	detachJob: (project: string, document: string, job: string, source: string) =>
		invoke<void>('detach_job', { project, document, job, source }),
	reviewQueue: (project: string, selection: QueueSelection) =>
		invoke<QueueView>('review_queue', { project, selection }),
	/** Sets a result aside from the list over `selection`, kept with the project; with `aside`
	 * false, brings it back. */
	setResultAside: (project: string, selection: QueueSelection, result: ResultKey, aside: boolean) =>
		invoke<void>('set_result_aside', { project, selection, result, aside }),
	/** Draws a new random sample of `size` pages nothing flags (with `seed`, or a new one);
	 * without a size, removes it. */
	setReviewSample: (
		project: string,
		selection: QueueSelection,
		size: number | null,
		seed: number | null = null
	) => invoke<SampleSpec | null>('set_review_sample', { project, selection, size, seed }),
	/** Keeps an item aside with a note, for the answer it holds; without a note, puts it back. */
	keepAside: (project: string, item: QueueItemKey, revision: string | null, note: string | null) =>
		invoke<void>('keep_aside', { project, item, revision, note }),
	exportReviewManifest: (project: string, selection: QueueSelection, path: string) =>
		invoke<string[]>('export_review_manifest', { project, selection, path }),
	/** What saving a project to one file would write, with and without its original files. */
	planProjectFile: (project: string) => invoke<ProjectFilePlan>('plan_project_file', { project }),
	/** Saves a project to one file at `path`; its progress comes as `project-file-progress`. */
	saveProjectFile: (project: string, path: string, withOriginals: boolean) =>
		invoke<ProjectFileSaved>('save_project_file', { project, path, withOriginals }),
	/** Opens a project file as a new project beside the others. */
	openProjectFile: (path: string) => invoke<ProjectFileOpened>('open_project_file', { path }),
	/** Checks a project file without opening it; its progress comes as `project-file-progress`. */
	checkProjectFile: (path: string) => invoke<ProjectFileCheck>('check_project_file', { path }),
	/** Looks in `folder` and its sub-folders for the project's missing originals, by their
	 * content; changes nothing. Its progress comes as `originals-progress`. */
	findOriginals: (project: string, folder: string) =>
		invoke<OriginalsSearch>('find_originals', { project, folder }),
	/** Stops the search for missing originals under way: what it found so far comes back. */
	stopFindingOriginals: () => invoke<void>('stop_finding_originals'),
	/** Points the project's documents, and the jobs that read them, at the files found; how
	 * many documents now use one. */
	relinkOriginals: (project: string, found: FoundOriginal[]) =>
		invoke<number>('relink_originals', { project, found }),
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
	/** The window closed or the app quit while jobs run or changes are not saved: whether jobs
	 * run, to ask about them once the changes are settled. */
	closeRequested: (handler: (jobs: boolean) => void) => listen<boolean>('close-requested', handler),
	/** Settings… in the application menu (macOS). */
	openSettings: (handler: () => void) => listen<null>('open-settings', handler),
	searchProgress: (handler: (event: SearchProgress) => void) => listen('search-progress', handler),
	/** How far a project's text is prepared for the search by meaning, after each batch. */
	meaningProgress: (handler: (event: MeaningProgress) => void) =>
		listen('meaning-progress', handler),
	/** The offline status changed outside a command: read it again. */
	offlineChanged: (handler: () => void) => listen<null>('offline-changed', handler),
	/** The model list was refreshed at start-up: read it again, with the release it names. */
	catalogChanged: (handler: () => void) => listen<null>('catalog-changed', handler),
	/** How far a project file is written or opened, in bytes of the files it carries. */
	projectFileProgress: (handler: (event: ProjectFileProgress) => void) =>
		listen('project-file-progress', handler),
	/** How far a search for a project's missing originals has looked. */
	originalsProgress: (handler: (event: OriginalsProgress) => void) =>
		listen('originals-progress', handler),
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
