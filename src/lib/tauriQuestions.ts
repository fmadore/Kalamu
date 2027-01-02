// The bridge's commands for a quick decision's question sets (Prompts › Question sets): the saved
// sets, an edit made by the editor's rules in Rust, and sets shared in a file. Spread into `api`
// in `tauri.ts`, which callers import. And a quick decision's answers on its job's page, its
// files sorted at a threshold and the decisions given.

import type { ApplyChoices } from './bindings/ApplyChoices.js';
import type { Calibration } from './bindings/Calibration.js';
import type { CalibrationAsked } from './bindings/CalibrationAsked.js';
import type { DecisionTable } from './bindings/DecisionTable.js';
import type { DecisionView } from './bindings/DecisionView.js';
import type { EditedQuestions } from './bindings/EditedQuestions.js';
import type { ExportFormat } from './bindings/ExportFormat.js';
import type { JobCopies } from './bindings/JobCopies.js';
import type { QuestionEdit } from './bindings/QuestionEdit.js';
import type { SampleAgreement } from './bindings/SampleAgreement.js';
import type { SavedQuestions } from './bindings/SavedQuestions.js';
import type { SortApplied } from './bindings/SortApplied.js';
import type { SortAsked } from './bindings/SortAsked.js';
import { invoke } from './tauriCore.js';

export const questionsApi = {
	/** The saved sets, by name. */
	listQuestionSets: () => invoke<SavedQuestions[]>('list_question_sets'),
	/** The set with one edit made (none: as it is), the keys saving would give it and what keeps
	 * it from being saved. Nothing is saved. */
	editQuestionSet: (
		saved: SavedQuestions,
		edit: QuestionEdit | null,
		held: EditedQuestions['held']
	) => invoke<EditedQuestions>('edit_question_set', { saved, edit, held }),
	/** Saved under its id, or as a new set; refused when it cannot be asked or has no name. */
	saveQuestionSet: (saved: SavedQuestions) =>
		invoke<SavedQuestions>('save_question_set', { saved }),
	duplicateQuestionSet: (id: string, name: string) =>
		invoke<SavedQuestions>('duplicate_question_set', { id, name }),
	deleteQuestionSet: (id: string) => invoke<void>('delete_question_set', { id }),
	/** Writes the sets to a file another Kalamu imports. */
	exportQuestionSets: (ids: string[], path: string) =>
		invoke<void>('export_question_sets', { ids, path }),
	/** Adds the sets of a shared file, each under a name not yet taken. */
	importQuestionSets: (path: string) => invoke<SavedQuestions[]>('import_question_sets', { path }),
	/** A quick decision's answers, file by file and page by page, every number the engine's. */
	decisionTable: (jobId: string) => invoke<DecisionTable>('decision_table', { jobId }),
	/** The job's files sorted by one question at two thresholds, each with its group (Rust's
	 * rule), the documents it is and their decision, read in every language's words. */
	decisionSort: (jobId: string, setupId: string | null, asked: SortAsked, language: string) =>
		invoke<DecisionView>('decision_sort', { jobId, setupId, asked, language }),
	/** The sort's thresholds checked on a sample of its files: which to decide by hand, how many
	 * of those decided each threshold gets right, and the thresholds suggested (for one question
	 * or several together). */
	decisionCalibration: (
		jobId: string,
		setupId: string | null,
		asked: SortAsked,
		calibrate: CalibrationAsked,
		language: string
	) => invoke<Calibration>('decision_calibration', { jobId, setupId, asked, calibrate, language }),
	/** Exports the blind calibration sample CSV (`file,decision,source_id`), either blank or with
	 * your hand decisions. Returns the number of rows written. */
	exportDecisionSample: (
		jobId: string,
		setupId: string | null,
		asked: SortAsked,
		sample: number,
		includeDecisions: boolean,
		path: string,
		language: string
	) =>
		invoke<number>('export_decision_sample', {
			jobId,
			setupId,
			asked,
			sample,
			includeDecisions,
			path,
			language
		}),
	/** Compares your hand decisions on the calibration sample against a colleague's CSV/TSV file
	 * for exact agreement, Cohen's kappa and disagreements. */
	compareDecisionSample: (
		jobId: string,
		setupId: string | null,
		asked: SortAsked,
		sample: number,
		path: string,
		language: string
	) =>
		invoke<SampleAgreement>('compare_decision_sample', {
			jobId,
			setupId,
			asked,
			sample,
			path,
			language
		}),
	/** Keep and Set aside given to the job's documents at those thresholds, recorded as a memo
	 * on the job in each project; nothing is sent. */
	applyDecisions: (
		jobId: string,
		setupId: string | null,
		asked: SortAsked,
		choices: ApplyChoices,
		language: string
	) => invoke<SortApplied[]>('apply_decisions', { jobId, setupId, asked, choices, language }),
	/** The job's results written again in one format into a folder: the files written; or, none
	 * written without `replace`, those already there under the same names. */
	exportJobTo: (jobId: string, format: ExportFormat, folder: string, replace: boolean) =>
		invoke<JobCopies>('export_job_to', { jobId, format, folder, replace })
};
