// What New job does with a quick decision's questions and formats, apart from the form's state.
// The request itself is built from them in Rust (`Catalog::request`), as for every task.

import type { ExportFormat } from './bindings/ExportFormat.js';
import type { SavedQuestions } from './bindings/SavedQuestions.js';
import type { Settings } from './bindings/Settings.js';
import type { Task } from './bindings/Task.js';
import type { TaskRules } from './bindings/TaskRules.js';
import type { Draft } from './newJobModels.js';

/** A plain copy: the form's drafts are reactive state, which cannot be cloned as it is. */
const plain = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;

/** Every set-up asks `saved`'s questions, kept with its name for the job's record. */
export function asking(drafts: Draft[], saved: SavedQuestions): Draft[] {
	const questions = plain(saved.questions);
	return drafts.map((d) => ({ ...d, questions: { questions }, questionSet: saved.name }));
}

/** A set-up added to compare with asks what the first one asks. */
export function askingAsFirst(next: Draft, first: Draft | undefined): Draft {
	if (!first?.questions) return next;
	return { ...next, questions: plain(first.questions), questionSet: first.questionSet };
}

/** The formats a task starts with: a table of contents reads best as a document and a
 * spreadsheet for Excel; a quick decision's answers are a table, written in each of its formats;
 * the others take Settings' usual formats that the task writes. */
export function startingFormats(task: Task, rule: TaskRules, settings: Settings): ExportFormat[] {
	if (task === 'contents') return ['markdown', 'xlsx'];
	if (task === 'quick_decision') return [...rule.formats];
	const usual = task === 'audio_transcription' ? settings.audio_formats : settings.text_formats;
	return usual.filter((f) => rule.formats.includes(f));
}
