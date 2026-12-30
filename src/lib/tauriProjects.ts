// The bridge's commands for projects: their documents, collections, tags and descriptions, the
// references filled, the dictionary and pseudonyms, the project search and the search by
// meaning, the review queue, a project saved as one file with its originals found again, and
// what is new in its folders.
// Spread into `api` in `tauri.ts`, which callers import.

import type { AnswerAsk } from './bindings/AnswerAsk.js';
import type { AnswerEstimate } from './bindings/AnswerEstimate.js';
import type { AttachChoice } from './bindings/AttachChoice.js';
import type { Collection } from './bindings/Collection.js';
import type { Decide } from './bindings/Decide.js';
import type { Decided } from './bindings/Decided.js';
import type { DictionaryView } from './bindings/DictionaryView.js';
import type { DocumentDetail } from './bindings/DocumentDetail.js';
import type { DocumentSources } from './bindings/DocumentSources.js';
import type { EmbeddingSpace } from './bindings/EmbeddingSpace.js';
import type { Entry } from './bindings/Entry.js';
import type { Evidence } from './bindings/Evidence.js';
import type { Fill } from './bindings/Fill.js';
import type { Filled } from './bindings/Filled.js';
import type { FoundOriginal } from './bindings/FoundOriginal.js';
import type { Handoff } from './bindings/Handoff.js';
import type { HandoffAgreed } from './bindings/HandoffAgreed.js';
import type { HandoffApproval } from './bindings/HandoffApproval.js';
import type { HandoffAsk } from './bindings/HandoffAsk.js';
import type { HandoffPreview } from './bindings/HandoffPreview.js';
import type { HandoffSummary } from './bindings/HandoffSummary.js';
import type { Item } from './bindings/Item.js';
import type { Job } from './bindings/Job.js';
import type { KeptProject } from './bindings/KeptProject.js';
import type { MapView } from './bindings/MapView.js';
import type { MeaningRequest } from './bindings/MeaningRequest.js';
import type { MeaningStatus } from './bindings/MeaningStatus.js';
import type { MeaningView } from './bindings/MeaningView.js';
import type { Neighbour } from './bindings/Neighbour.js';
import type { FolderAsk } from './bindings/FolderAsk.js';
import type { NewCount } from './bindings/NewCount.js';
import type { NewFile } from './bindings/NewFile.js';
import type { NewFiles } from './bindings/NewFiles.js';
import type { OriginalsSearch } from './bindings/OriginalsSearch.js';
import type { Pace } from './bindings/Pace.js';
import type { Project } from './bindings/Project.js';
import type { ProjectAnswer } from './bindings/ProjectAnswer.js';
import type { ProjectFileCheck } from './bindings/ProjectFileCheck.js';
import type { ProjectFileOpened } from './bindings/ProjectFileOpened.js';
import type { ProjectFilePlan } from './bindings/ProjectFilePlan.js';
import type { ProjectFileSaved } from './bindings/ProjectFileSaved.js';
import type { ProjectSummary } from './bindings/ProjectSummary.js';
import type { ProjectView } from './bindings/ProjectView.js';
import type { ProposalPlan } from './bindings/ProposalPlan.js';
import type { ProposalsView } from './bindings/ProposalsView.js';
import type { PseudonymisedDocument } from './bindings/PseudonymisedDocument.js';
import type { ModelScores } from './bindings/ModelScores.js';
import type { QueueItemKey } from './bindings/QueueItemKey.js';
import type { QueueSelection } from './bindings/QueueSelection.js';
import type { QueueView } from './bindings/QueueView.js';
import type { ReferencesRead } from './bindings/ReferencesRead.js';
import type { ResultKey } from './bindings/ResultKey.js';
import type { SampleSpec } from './bindings/SampleSpec.js';
import type { SearchRequest } from './bindings/SearchRequest.js';
import type { SearchView } from './bindings/SearchView.js';
import type { SelectionComparison } from './bindings/SelectionComparison.js';
import type { SetupRequest } from './bindings/SetupRequest.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { SourceMatch } from './bindings/SourceMatch.js';
import type { SpaceChoice } from './bindings/SpaceChoice.js';
import type { TagRenamed } from './bindings/TagRenamed.js';
import type { Task } from './bindings/Task.js';
import type { Draft } from './described.js';
import { invoke } from './tauriCore.js';

export const projectsApi = {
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
	deleteProject: (id: string) => invoke<void>('delete_project', { id }),
	projectView: (id: string) => invoke<ProjectView>('project_view', { id }),
	createCollection: (project: string, name: string) =>
		invoke<Collection>('create_collection', { project, name }),
	renameCollection: (project: string, id: string, name: string) =>
		invoke<void>('rename_collection', { project, id, name }),
	deleteCollection: (project: string, id: string) =>
		invoke<void>('delete_collection', { project, id }),
	/** `given` is what the researcher chose or dropped: the project looks in the folders among it
	 *  from then on for what is new. */
	addDocuments: (
		project: string,
		sources: SourceFile[],
		collection: string | null,
		given: string[] = []
	) => invoke<string[]>('add_documents', { project, sources, collection, given }),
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
	/** Keep, Set aside or neither given by hand to documents, in `language`'s words: one
	 * decision tag left on each, whatever language the others were given in. */
	decideDocuments: (project: string, ids: string[], decision: Decide, language: string) =>
		invoke<Decided>('decide_documents', { project, ids, decision, language }),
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
	/** A document's reference forgotten, its description left as it is; whether it had one. */
	forgetReference: (project: string, document: string) =>
		invoke<boolean>('forget_reference', { project, document }),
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
	/** Starts preparing the project's images, audio and video locally (#475). */
	prepareMeaningMedia: (project: string) => invoke<void>('prepare_meaning_media', { project }),
	pauseMeaning: (project: string) => invoke<void>('pause_meaning', { project }),
	cancelMeaning: (project: string) => invoke<void>('cancel_meaning', { project }),
	removeMeaningSpace: (project: string, space: EmbeddingSpace) =>
		invoke<void>('remove_meaning_space', { project, space }),
	meaningSearch: (project: string, request: MeaningRequest) =>
		invoke<MeaningView>('meaning_search', { project, request }),
	meaningMap: (project: string) => invoke<MapView>('meaning_map', { project }),
	meaningNeighbours: (project: string, document: string) =>
		invoke<Neighbour[]>('meaning_neighbours', { project, document }),
	/** What an answer from the passages a search found would send and cost; sends nothing. */
	meaningAnswerEstimate: (project: string, ask: AnswerAsk) =>
		invoke<AnswerEstimate>('meaning_answer_estimate', { project, ask }),
	/** Sends the question and the passages a search found to the model chosen (#323). */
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
	dictionaryPlan: (
		project: string,
		collection: string | null,
		namespace: string,
		setup: SetupRequest
	) => invoke<ProposalPlan>('dictionary_plan', { project, collection, namespace, setup }),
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
	/** A row's translation into a language (#167), or taken away with `null`. */
	dictionarySetTranslation: (
		project: string,
		namespace: string,
		item: Item,
		language: string,
		translation: string | null
	) =>
		invoke<void>('dictionary_set_translation', { project, namespace, item, language, translation }),
	/** The glossary a project's translations into a language make, one term a line. */
	dictionaryGlossary: (project: string, language: string) =>
		invoke<string>('dictionary_glossary', { project, language }),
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
	/** Replaces a word still in the copy with what replaces the name it is part of. */
	pseudonymReplaceToo: (project: string, entry: string, word: string) =>
		invoke<void>('pseudonym_replace_too', { project, entry, word }),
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
	/** Which model, prompt and options read the project's documents with the fewest errors, for
	 * every document or those of a collection, with a tag, or both. No model is called. */
	models: (project: string, collection: string | null, tag: string | null) =>
		invoke<ModelScores>('project_models', { project, collection, tag }),
	/** Writes that table as a workbook at `path` and as CSV beside it. */
	exportModels: (project: string, collection: string | null, tag: string | null, path: string) =>
		invoke<string[]>('export_project_models', { project, collection, tag, path }),
	/** The documents kept, as a saved pipeline would be given them now, and what becomes of the
	 * others (#671): nothing is made or sent. `language` is the interface's. */
	handoffPreview: (pipeline: string, ask: HandoffAsk, language: string) =>
		invoke<HandoffPreview>('handoff_preview', { pipeline, ask, language }),
	/** Makes the job of the selection shown, not started, and records what went into it; when it
	 * changed since, makes nothing and gives it as it stands. */
	approveHandoff: (pipeline: string, ask: HandoffAsk, agreed: HandoffAgreed, language: string) =>
		invoke<HandoffApproval>('approve_handoff', { pipeline, ask, agreed, language }),
	/** The selections of a project that went on, the last one first. */
	handoffs: (project: string) => invoke<HandoffSummary[]>('handoffs', { project }),
	/** One of them, with each of its documents. */
	handoff: (id: string) => invoke<Handoff>('handoff', { id }),
	/** The selection a job was made from, if it was made from one. */
	handoffOfJob: (job: string) => invoke<HandoffSummary | null>('handoff_of_job', { job }),
	/** Writes what went on at `path` as JSON, with a workbook and a CSV beside it; the files
	 * written under another name than the JSON's. */
	exportHandoff: (id: string, path: string) => invoke<string[]>('export_handoff', { id, path }),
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
	/** How many files came into each of the project's folders since the last look; null when a
	 *  newer look stopped this one before its end. */
	countNewFiles: (project: string) => invoke<NewCount[] | null>('count_new_files', { project }),
	/** Those files, with the ones left out when asked; its progress comes as
	 *  `new-files-progress`. Nothing is added. */
	findNewFiles: (project: string, leftOut: boolean) =>
		invoke<NewFiles>('find_new_files', { project, leftOut }),
	/** Stops the look under way: what it found so far comes back. */
	stopLookingForNewFiles: () => invoke<void>('stop_looking_for_new_files'),
	/** Leaves files out of the project: they are not said to be new again. */
	leaveNewFilesOut: (project: string, files: NewFile[]) =>
		invoke<void>('leave_new_files_out', { project, files }),
	/** Has the project look in a folder from then on, or no more. */
	askOfProjectFolder: (project: string, folder: string, ask: FolderAsk) =>
		invoke<void>('ask_of_project_folder', { project, folder, ask })
};
