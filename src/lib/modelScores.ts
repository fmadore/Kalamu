// What a project's table of models says (#588): which made fewer errors on the pages two of them
// read, or why nothing can be said yet; a model set beside another on the same pages; its name
// where several share one, and what it was asked with, in words. The figures are the engine's
// (`Engine::model_scores`). Pure, so it is tested without the app.

import type { AskedWith } from './bindings/AskedWith.js';
import type { ModelScore } from './bindings/ModelScore.js';
import type { OnSamePages } from './bindings/OnSamePages.js';
import type { SamePages } from './bindings/SamePages.js';
import type { TaskScores } from './bindings/TaskScores.js';
import { formatDate, presetName, type Messages } from './i18n/index.js';

/** What a table answers. */
export type Answer =
	/** On enough pages both read, one made fewer errors, or as many: the models ahead, each
	 * beside the one it shares most pages with. */
	| { kind: 'told'; pairs: SamePages[] }
	/** The two that share most pages, on too few of them. */
	| { kind: 'few'; pairs: [SamePages] }
	/** Several read pages that were checked, and no two the same. */
	| { kind: 'apart'; pairs: [] }
	/** One alone did. */
	| { kind: 'alone'; pairs: [] }
	/** None did. */
	| { kind: 'unchecked'; pairs: [] };

export function answerOf(of: TaskScores, enough: number): Answer {
	const told = of.same_pages.filter((pair) => pair.pages >= enough);
	if (told.length > 0) {
		const ahead = of.models
			.filter((model) => model.reads_best)
			.map((model) => told.find((pair) => isAhead(pair, model.id)));
		const pairs = [...new Set(ahead.filter((pair) => pair !== undefined))];
		// None is ahead of all it was set beside: the two that share most pages still say something.
		return { kind: 'told', pairs: pairs.length > 0 ? pairs : told.slice(0, 1) };
	}
	if (of.same_pages.length > 0) return { kind: 'few', pairs: [of.same_pages[0]] };
	const checked = of.models.filter((model) => model.checked > 0).length;
	return { kind: checked === 0 ? 'unchecked' : checked === 1 ? 'alone' : 'apart', pairs: [] };
}

function isAhead(pair: SamePages, id: string): boolean {
	return pair.fewer.id === id || (pair.even && pair.more.id === id);
}

/** How the model `id` read the pages the model `other` read too; null when they share none. */
export function besides(
	of: TaskScores,
	id: string,
	other: string
): { pages: number; own: OnSamePages; other: OnSamePages } | null {
	for (const { pages, fewer, more } of of.same_pages) {
		if (fewer.id === id && more.id === other) return { pages, own: fewer, other: more };
		if (more.id === id && fewer.id === other) return { pages, own: more, other: fewer };
	}
	return null;
}

/** The models that share checked pages with another, in the table's order. */
export function sharing(of: TaskScores): ModelScore[] {
	const ids = new Set(of.same_pages.flatMap((pair) => [pair.fewer.id, pair.more.id]));
	return of.models.filter((model) => ids.has(model.id));
}

/** A prompt's name, with the day its wording was first used where another wording of it is in the
 * table too; none for a model that takes no prompt. */
export function promptOf(model: ModelScore, m: Messages): string {
	const name = presetName(model.preset_id, model.prompt);
	const since = model.prompt_since;
	return name && since !== null ? `${name}, ${m.models.wordingOf(formatDate(since))}` : name;
}

/** What a model was asked with beside its prompt, each in a few words. */
export function askedWith(asked: AskedWith, m: Messages): string[] {
	const t = m.models.options;
	const thinking = m.newJob.reasoning;
	return [
		asked.reasoning && `${thinking.title}${m.common.colon} ${thinking.level(asked.reasoning)}`,
		asked.temperature !== null &&
			t.temperature(new Intl.NumberFormat(m.locale.tag).format(asked.temperature)),
		asked.line_breaks && m.newJob.lines[asked.line_breaks],
		asked.several_pages && t.severalPages,
		asked.with_page && t.withPage,
		asked.names_given && t.namesGiven,
		asked.speakers && t.speakers,
		asked.timestamps && t.timestamps
	].filter((words) => typeof words === 'string' && words !== '') as string[];
}

/**
 * Each model's name by its id in the table. Where several rows are the same model, each is told
 * from the others by what they do not all have: its prompt, or what it was asked with.
 */
export function namesOf(
	models: ModelScore[],
	nameOf: (provider: string, model: string) => string,
	m: Messages
): Map<string, string> {
	const rows = models.map((model) => ({
		id: model.id,
		name: nameOf(model.provider, model.model),
		asked: [promptOf(model, m), ...askedWith(model.asked_with, m)].filter(Boolean)
	}));
	return new Map(
		rows.map(({ id, name, asked }) => {
			const same = rows.filter((row) => row.name === name);
			const own = asked.filter((words) => !same.every((row) => row.asked.includes(words)));
			return [id, own.length > 0 ? `${name} (${own.join(', ')})` : name];
		})
	);
}
