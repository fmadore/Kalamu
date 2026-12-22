// *Sort and decide* for the browser preview: the sample quick decision's files sorted at two
// thresholds by the same rule Rust applies (`engine::decisions::sort_files`, written again here
// for the preview only), the job's files as documents of a project under `?decisionProject`
// (outside any project otherwise), Keep and Set aside given by hand and applied, each kept as
// tags. `?decisionModels` gives the answers from two exact models. Development builds only: the
// app asks Rust (`decision_sort`, `apply_decisions`, `decide_documents`).

import type { DecisionTable } from '../bindings/DecisionTable.js';
import type { DecisionView } from '../bindings/DecisionView.js';
import type { Group } from '../bindings/Group.js';
import type { Placed } from '../bindings/Placed.js';
import type { SortAsked } from '../bindings/SortAsked.js';
import type { SortApplied } from '../bindings/SortApplied.js';
import { decideTags, decisionOfTags } from './mockDecided.js';

export const DECISION_PROJECT = '00000000-0000-0000-0000-0000000000dp';

const params = () =>
	typeof location !== 'undefined' ? new URLSearchParams(location.search) : new URLSearchParams();

/** Whether the job's files are a project's documents in this preview. */
export const inProject = () => params().has('decisionProject');
/** The exact models the preview's answers came from. */
export const modelsOf = () =>
	params().has('decisionModels')
		? ['gemini-decision-2-001', 'gemini-decision-2-002']
		: ['gemini-decision-2-001'];

/** Each file's document's tags, by source, and which decisions were given by hand. */
const tags = new Map<string, string[]>();
const byHand = new Set<string>();

declare global {
	interface Window {
		/** What the preview last applied: the thresholds and the choices. */
		__kalamuDecisionsApplied?: { asked: SortAsked; overwrite: boolean; clear: boolean };
	}
}

function value(
	table: DecisionTable,
	i: number,
	asked: SortAsked
): { value: number | null; complete: boolean } {
	const source = table.setups[0].sources[i];
	const said = source.read.answers.find((a) => a.key === asked.question)?.said;
	const complete = source.read.pieces.every((p) => p.standing === 'read');
	if (!said) return { value: null, complete };
	// No switch here: the commands' test reads each quoted case of a mock as a command.
	if (said.type === 'yes_no') return { value: said.yes, complete };
	if (said.type === 'scale') return { value: said.mean, complete };
	return {
		value: said.options.find((o) => o.option === asked.option)?.probability ?? 0,
		complete
	};
}

function placed(v: number | null, complete: boolean, asked: SortAsked, yesNo: boolean): Placed {
	if (v === null) return { value: null, group: 'check', why: 'no_answer' };
	const group: Group =
		v >= asked.keep_at ? 'kept' : v < asked.set_aside_below ? 'set_aside' : 'check';
	if (!complete && !(yesNo && group === 'kept')) return { value: v, group: 'check', why: 'unread' };
	return group === 'check' ? { value: v, group, why: 'uncertain' } : { value: v, group };
}

function sorted(table: DecisionTable, asked: SortAsked): DecisionView {
	if (asked.set_aside_below > asked.keep_at)
		throw {
			id: 'decisions.sort',
			detail: `the threshold to set aside below (${asked.set_aside_below}) must be at or below the one to keep at (${asked.keep_at})`
		};
	const setup = table.setups[0];
	const question = setup.questions.find((q) => q.key === asked.question);
	if (!question) throw { id: 'decisions.sort', detail: `no question ${asked.question}` };
	const files = setup.sources.map((s, i) => {
		const { value: v, complete } = value(table, i, asked);
		const piece = s.read.answers.find((a) => a.key === asked.question)?.piece;
		return {
			source_id: s.source_id,
			file_name: s.file_name,
			path: `C:\\Archives\\Box 1932\\${s.file_name}`,
			kind: s.file_name.endsWith('.pdf') ? ('pdf' as const) : ('image' as const),
			placed: placed(v, complete, asked, question.kind.type === 'yes_no'),
			piece: piece?.kind === 'page' ? piece.number - 1 : 0
		};
	});
	files.sort((a, b) => (b.placed.value ?? -1) - (a.placed.value ?? -1));
	const counts = { kept: 0, check: 0, set_aside: 0 };
	for (const f of files) counts[f.placed.group]++;
	const project = inProject();
	return {
		sort: {
			job_id: table.job_id,
			setup_id: setup.setup_id,
			question,
			...(asked.option ? { option: asked.option } : {}),
			keep_at: asked.keep_at,
			set_aside_below: asked.set_aside_below,
			files,
			counts,
			models: modelsOf(),
			question_set: setup.question_set
		},
		decisions: files.map((f) => ({
			documents: project ? [{ project_id: DECISION_PROJECT, document_id: f.source_id }] : [],
			decision: project ? decisionOfTags(tags.get(f.source_id) ?? []) : null,
			by_hand: byHand.has(f.source_id)
		})),
		projects: project ? [{ id: DECISION_PROJECT, name: 'Box 1932' }] : []
	};
}

function give(id: string, decision: 'keep' | 'set_aside' | 'clear', language: string) {
	const after = decideTags(tags.get(id) ?? [], decision, language, (w) => w);
	tags.set(id, after.tags);
	return after;
}

export function decisionSortCommand(
	cmd: string,
	a: Record<string, unknown>,
	table: () => DecisionTable
): unknown {
	switch (cmd) {
		case 'decision_sort':
			return sorted(table(), a.asked as SortAsked);
		case 'apply_decisions': {
			const asked = a.asked as SortAsked;
			const choices = a.choices as { overwrite_by_hand: boolean; clear_check: boolean };
			if (!inProject()) throw { id: 'decisions.no_project' };
			window.__kalamuDecisionsApplied = {
				asked,
				overwrite: choices.overwrite_by_hand,
				clear: choices.clear_check
			};
			const view = sorted(table(), asked);
			const done: SortApplied = {
				project_id: DECISION_PROJECT,
				project_name: 'Box 1932',
				kept: 0,
				set_aside: 0,
				cleared: 0,
				left_by_hand: 0,
				overwritten: 0,
				memo: null
			};
			for (const f of view.sort.files) {
				const id = f.source_id;
				if (byHand.has(id) && !choices.overwrite_by_hand) {
					if (f.placed.group !== 'check' || choices.clear_check) done.left_by_hand++;
					continue;
				}
				if (f.placed.group === 'check') {
					if (choices.clear_check) {
						give(id, 'clear', String(a.language));
						done.cleared++;
					}
					continue;
				}
				if (byHand.delete(id)) done.overwritten++;
				give(id, f.placed.group === 'kept' ? 'keep' : 'set_aside', String(a.language));
				done[f.placed.group === 'kept' ? 'kept' : 'set_aside']++;
			}
			return [done];
		}
		case 'decide_documents': {
			if (a.project !== DECISION_PROJECT) return undefined;
			const ids = a.ids as string[];
			let given: string | null = null;
			const off: string[] = [];
			for (const id of ids) {
				const after = give(id, a.decision as 'keep' | 'set_aside' | 'clear', String(a.language));
				given = after.given;
				off.push(...after.off);
				if (a.decision === 'clear') byHand.delete(id);
				else byHand.add(id);
			}
			return { given, taken_off: off, changed: ids.length };
		}
		default:
			return undefined;
	}
}
