// A quick decision's question sets for the browser preview (`?mock&view=prompts`, then Question
// sets): one saved set, kept in memory. The edits and the check mirror Rust's
// (`kalamu_prompts::QuestionEdit`, `QuestionSet::validate`) closely enough to show the editor's
// behaviour and its messages; a file of question sets is the one picked whatever is chosen.
// Development builds only.

import type { ChoiceOption } from '../bindings/ChoiceOption.js';
import type { EditedQuestions } from '../bindings/EditedQuestions.js';
import type { KindName } from '../bindings/KindName.js';
import type { Question } from '../bindings/Question.js';
import type { QuestionEdit } from '../bindings/QuestionEdit.js';
import type { QuestionKind } from '../bindings/QuestionKind.js';
import type { QuestionProblem } from '../bindings/QuestionProblem.js';
import type { SavedQuestions } from '../bindings/SavedQuestions.js';
import { freeName } from './freeName.js';
import { say } from './mockNames.js';

const FILE = 'C:\\Users\\you\\Documents\\Sorting pages.json';

/** The set and its questions, as its answers name them too (`mockDecisions.ts`). */
export const SORTING_PAGES = say('Sorting pages', 'Tri des pages');
export const HANDWRITTEN = say('Is this page handwritten?', 'Cette page est-elle manuscrite ?');
export const KIND_OF_DOCUMENT = say(
	'What kind of document is this page?',
	'Quel genre de document est cette page ?'
);
export const LETTER = say('letter', 'lettre');
export const REPORT = say('report', 'rapport');
export const PRINTED_FORM = say('printed form', 'formulaire');

const SAMPLE: SavedQuestions = {
	id: 'questions-00000000-0000-0000-0000-0000000000q1',
	name: SORTING_PAGES,
	description: say('A first look at a box of scans', 'Un premier regard sur un carton numérisé'),
	questions: [
		{
			key: 'handwritten',
			instructions: HANDWRITTEN,
			kind: {
				type: 'yes_no',
				yes: say(
					'Most of the text is written by hand',
					'La plus grande partie est écrite à la main'
				)
			}
		},
		{
			key: 'kind',
			instructions: KIND_OF_DOCUMENT,
			kind: {
				type: 'choice',
				options: [
					{ id: LETTER, description: '' },
					{ id: REPORT, description: '' },
					{
						id: PRINTED_FORM,
						description: say('A form printed, then filled in', 'Imprimé, puis rempli')
					}
				]
			}
		}
	]
};

let sets: SavedQuestions[] = [structuredClone(SAMPLE)];

/** As Rust's `key_from`: accents set aside, lower case, other characters one `_`. */
function keyFrom(text: string, taken: string[]): string {
	const base =
		text
			.normalize('NFD')
			.replace(/\p{M}/gu, '')
			.toLowerCase()
			.replace(/[^a-z0-9]+/g, '_')
			.replace(/^_+|_+$/g, '')
			.slice(0, 64) || 'question';
	let key = base;
	for (let n = 2; taken.includes(key); n++) key = `${base}_${n}`;
	return key;
}

function keysOf(questions: Question[]): string[] {
	const taken = questions.map((q) => q.key.trim()).filter(Boolean);
	return questions.map((q) => {
		if (q.key.trim()) return q.key.trim();
		const key = keyFrom(q.instructions.trim(), taken);
		taken.push(key);
		return key;
	});
}

function problemOf(set: SavedQuestions): QuestionProblem | null {
	const at = (reason: QuestionProblem['reason'], question?: number, option?: number) => ({
		reason,
		sentence: reason,
		...(question === undefined ? {} : { question }),
		...(option === undefined ? {} : { option })
	});
	if (!set.name.trim()) return at('unnamed');
	if (set.questions.length === 0) return at('no_question');
	const keys = keysOf(set.questions);
	for (const [i, q] of set.questions.entries()) {
		if (!/^[A-Za-z0-9_-]{1,64}$/.test(keys[i])) return at('bad_key', i);
		if (keys.indexOf(keys[i]) < i) return at('duplicate_key', i);
		if (!q.instructions.trim()) return at('no_instructions', i);
		if (q.kind.type === 'choice') {
			const ids = q.kind.options.map((o) => o.id.trim());
			if (ids.length < 2 || ids.length > 255) return at('option_count', i);
			for (const [o, id] of ids.entries()) {
				if (!id || id.length > 128) return at('bad_option', i, o);
				if (ids.indexOf(id) < o) return at('duplicate_option', i, o);
			}
		}
		if (q.kind.type === 'scale') {
			if (q.kind.levels.length < 2 || q.kind.levels.length > 10) return at('level_count', i);
			const empty = q.kind.levels.findIndex((l) => !l.trim());
			if (empty >= 0) return at('empty_level', i, empty);
		}
	}
	return null;
}

/** As Rust's `converted`: the same list under another kind, what that kind held given back. */
function converted(kind: QuestionKind, to: KindName, held: QuestionKind[]): QuestionKind {
	if (kind.type === to) return kind;
	const before = held.find((k) => k.type === to);
	const listed = [kind, ...held.toReversed()].find((k) => k.type !== 'yes_no');
	held.splice(0, held.length, ...held.filter((k) => k.type !== to && k.type !== kind.type), kind);
	const texts =
		listed?.type === 'choice'
			? listed.options.map((o) => o.id)
			: listed?.type === 'scale'
				? [...listed.levels]
				: [];
	const padded = <T>(list: T[], empty: () => T) => {
		while (list.length < 2) list.push(empty());
		return list;
	};
	if (to === 'yes_no') return before ?? { type: 'yes_no' };
	if (to === 'scale') return { type: 'scale', levels: padded(texts.slice(0, 10), () => '') };
	const were = before?.type === 'choice' ? before.options : [];
	const described = (id: string, i: number) =>
		(were[i]?.id === id ? were[i] : were.find((o) => o.id === id)) ??
		(were[i] && !texts.includes(were[i].id) ? were[i] : undefined);
	const options = texts.map((id, i) => ({ id, description: described(id, i)?.description ?? '' }));
	if (listed?.type === 'scale')
		options.push(...were.slice(10).filter((o) => !texts.includes(o.id)));
	return {
		type: 'choice',
		options: padded(options.slice(0, 255), () => ({ id: '', description: '' }))
	};
}

function moved<T>(items: T[], from: number, to: number): void {
	const [item] = items.splice(from, 1);
	items.splice(to, 0, item);
}

function optionEdit(
	edit: QuestionEdit,
	qs: Question[],
	items: (q: Question) => (ChoiceOption | string)[]
): void {
	if (edit.edit === 'add_option') {
		const kind = qs[edit.question].kind;
		if (kind.type === 'choice') kind.options.push({ id: '', description: '' });
		if (kind.type === 'scale' && kind.levels.length < 10) kind.levels.push('');
	} else if (edit.edit === 'move_option') {
		moved(items(qs[edit.question]), edit.from, edit.to);
	} else if (edit.edit === 'remove_option') {
		items(qs[edit.question]).splice(edit.option, 1);
	}
}

function edited(
	set: SavedQuestions,
	edit: QuestionEdit | null,
	before: EditedQuestions['held']
): EditedQuestions {
	const saved = structuredClone(set);
	const qs = saved.questions;
	const held = qs.map((_, i) => structuredClone(before[i] ?? []));
	if (edit) {
		const items = (q: Question): (ChoiceOption | string)[] =>
			q.kind.type === 'choice' ? q.kind.options : q.kind.type === 'scale' ? q.kind.levels : [];
		// The options' edits, named with an underscore as commands are, go to `optionEdit`: written
		// apart so the test of the commands the mock answers does not read them as commands.
		if (edit.edit === 'add') {
			qs.push(edit.question);
			held.push([]);
		} else if (edit.edit === 'change') {
			Object.assign(qs[edit.question], {
				...(edit.instructions === undefined ? {} : { instructions: edit.instructions }),
				...(edit.key === undefined ? {} : { key: edit.key.trim() }),
				...(edit.kind === undefined ? {} : { kind: edit.kind })
			});
		} else if (edit.edit === 'kind') {
			qs[edit.question].kind = converted(qs[edit.question].kind, edit.kind, held[edit.question]);
		} else if (edit.edit === 'move') {
			moved(qs, edit.from, edit.to);
			moved(held, edit.from, edit.to);
		} else if (edit.edit === 'remove') {
			qs.splice(edit.question, 1);
			held.splice(edit.question, 1);
		} else {
			optionEdit(edit, qs, items);
		}
	}
	const problem = problemOf(saved);
	return { saved, keys: keysOf(saved.questions), held, ...(problem ? { problem } : {}) };
}

function stored(set: SavedQuestions): SavedQuestions {
	const problem = problemOf(set);
	if (problem)
		throw { id: problem.reason === 'unnamed' ? 'questions.unnamed' : 'questions.invalid' };
	const keys = keysOf(set.questions);
	const out: SavedQuestions = {
		...structuredClone(set),
		id: set.id || `questions-${crypto.randomUUID()}`,
		name: freeName(sets, set.id, set.name),
		questions: set.questions.map((q, i) => ({ ...structuredClone(q), key: keys[i] }))
	};
	sets = [...sets.filter((s) => s.id !== out.id), out].sort((a, b) => a.name.localeCompare(b.name));
	return out;
}

export function questionsCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'list_question_sets':
			return structuredClone(sets);
		case 'edit_question_set':
			return edited(
				a.saved as SavedQuestions,
				(a.edit ?? null) as QuestionEdit | null,
				a.held as EditedQuestions['held']
			);
		case 'save_question_set':
			return stored(a.saved as SavedQuestions);
		case 'duplicate_question_set': {
			const set = sets.find((s) => s.id === a.id);
			if (!set) throw { id: 'prompt.not_found' };
			return stored({ ...structuredClone(set), id: '', name: String(a.name) });
		}
		case 'delete_question_set':
			sets = sets.filter((s) => s.id !== a.id);
			return null;
		case 'export_question_sets':
			window.__kalamuQuestionsExported = { ids: a.ids as string[], path: String(a.path) };
			return null;
		case 'import_question_sets': {
			return [stored({ ...structuredClone(SAMPLE), id: '' })];
		}
		// The file a question set is exported to, or imported from.
		case 'plugin:dialog|save':
		case 'plugin:dialog|open':
			return JSON.stringify(a).includes('"Question sets"') ? FILE : undefined;
		default:
			return undefined;
	}
}
