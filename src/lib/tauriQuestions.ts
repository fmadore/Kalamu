// The bridge's commands for a quick decision's question sets (Prompts › Question sets): the saved
// sets, an edit made by the editor's rules in Rust, and sets shared in a file. Spread into `api`
// in `tauri.ts`, which callers import.

import type { EditedQuestions } from './bindings/EditedQuestions.js';
import type { QuestionEdit } from './bindings/QuestionEdit.js';
import type { SavedQuestions } from './bindings/SavedQuestions.js';
import { invoke } from './tauriCore.js';

export const questionsApi = {
	/** The saved sets, by name. */
	listQuestionSets: () => invoke<SavedQuestions[]>('list_question_sets'),
	getQuestionSet: (id: string) => invoke<SavedQuestions>('get_question_set', { id }),
	/** The set with one edit made (none: as it is), the keys saving would give it and what keeps
	 * it from being saved. Nothing is saved. */
	editQuestionSet: (saved: SavedQuestions, edit: QuestionEdit | null) =>
		invoke<EditedQuestions>('edit_question_set', { saved, edit }),
	/** Saved under its id, or as a new set; refused when it cannot be asked or has no name. */
	saveQuestionSet: (saved: SavedQuestions) =>
		invoke<SavedQuestions>('save_question_set', { saved }),
	renameQuestionSet: (id: string, name: string) =>
		invoke<SavedQuestions>('rename_question_set', { id, name }),
	duplicateQuestionSet: (id: string, name: string) =>
		invoke<SavedQuestions>('duplicate_question_set', { id, name }),
	deleteQuestionSet: (id: string) => invoke<void>('delete_question_set', { id }),
	/** Writes the sets to a file another Kalamu imports. */
	exportQuestionSets: (ids: string[], path: string) =>
		invoke<void>('export_question_sets', { ids, path }),
	/** Adds the sets of a shared file, each under a name not yet taken. */
	importQuestionSets: (path: string) => invoke<SavedQuestions[]>('import_question_sets', { path })
};
