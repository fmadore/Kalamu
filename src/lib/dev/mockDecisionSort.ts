// *Sort and decide* for the browser preview: the sample quick decision's files sorted at the
// thresholds of one question or several by the same rule Rust applies
// (`engine::decisions::sort_files`, written again here for the preview only), the job's files as
// documents of a project under `?decisionProject`
// (outside any project otherwise), Keep and Set aside given by hand and applied, each kept as
// tags. `?decisionModels` gives the answers from two exact models. Development builds only: the
// app asks Rust (`decision_sort`, `apply_decisions`, `decide_documents`).

import type { Calibration } from '../bindings/Calibration.js';
import type { CalibrationAsked } from '../bindings/CalibrationAsked.js';
import type { Criterion } from '../bindings/Criterion.js';
import type { DecisionTable } from '../bindings/DecisionTable.js';
import type { DecisionView } from '../bindings/DecisionView.js';
import type { Group } from '../bindings/Group.js';
import type { GroupCounts } from '../bindings/GroupCounts.js';
import type { Placed } from '../bindings/Placed.js';
import type { Said } from '../bindings/Said.js';
import type { SortAsked } from '../bindings/SortAsked.js';
import type { SortApplied } from '../bindings/SortApplied.js';
import type { Together } from '../bindings/Together.js';
import type { WhyCheck } from '../bindings/WhyCheck.js';
import { decideTags, decisionOfTags } from './mockDecided.js';

export const DECISION_PROJECT = '00000000-0000-0000-0000-0000000000dp';

const params = () =>
	typeof location !== 'undefined' ? new URLSearchParams(location.search) : new URLSearchParams();

/** Whether the job's files are a project's documents in this preview. */
export const inProject = () => params().has('decisionProject') || params().has('projectDecision');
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
		__kalamuDecisionsApplied?: {
			asked: SortAsked;
			overwrite: boolean;
			clear: boolean;
			sample?: number;
		};
	}
}

/** What an answer is measured by: a yes or no's yes or its no, a choice's option, a scale's mean. */
function value(said: Said | null | undefined, by: Criterion): number | null {
	if (!said) return null;
	// No switch here: the commands' test reads each quoted case of a mock as a command.
	if (said.type === 'yes_no') return by.option === 'no' ? 1 - said.yes : said.yes;
	if (said.type === 'scale') return said.mean;
	return said.options.find((o) => o.option === by.option)?.probability ?? 0;
}

const groupAt = (v: number, by: Criterion): Group =>
	v >= by.keep_at ? 'kept' : v < by.set_aside_below ? 'set_aside' : 'check';

/** Where one question puts a file. */
function placed(said: Said | null | undefined, complete: boolean, by: Criterion): Placed {
	const v = value(said, by);
	if (v === null) return { value: null, group: 'check', why: 'no_answer' };
	const group = groupAt(v, by);
	// A page already said yes to stands, whatever the others would say.
	const stands = said?.type === 'yes_no' && group === (by.option === 'no' ? 'set_aside' : 'kept');
	if (!complete && !stands) return { value: v, group: 'check', why: 'unread' };
	return group === 'check' ? { value: v, group, why: 'uncertain' } : { value: v, group };
}

const SERIOUS: WhyCheck[] = ['uncertain', 'unread', 'no_answer'];

/** Where several questions put a file together, and why when that is to check. */
function takenTogether(by: Placed[], together: Together): { group: Group; why?: WhyCheck } {
	const [alone, agreed]: Group[] =
		together === 'any' ? ['kept', 'set_aside'] : ['set_aside', 'kept'];
	if (by.some((p) => p.group === alone)) return { group: alone };
	if (by.every((p) => p.group === agreed)) return { group: agreed };
	const why = SERIOUS.findLast((w) => by.some((p) => p.why === w));
	return { group: 'check', ...(why ? { why } : {}) };
}

/** Where a value stands between its question's own thresholds, for one order of them all. */
function standing(v: number, by: Criterion, high: number, low: number): number {
	const group = groupAt(v, by);
	const [from, start, end] =
		group === 'set_aside'
			? [0, low, by.set_aside_below]
			: group === 'check'
				? [1, by.set_aside_below, by.keep_at]
				: [2, by.keep_at, high];
	return from + (end > start ? Math.min(1, Math.max(0, (v - start) / (end - start))) : 1);
}

function sorted(table: DecisionTable, asked: SortAsked): DecisionView {
	const setup = table.setups[0];
	const refused = (detail: string) => ({ id: 'decisions.sort', detail });
	const questions = asked.criteria.map((by) => {
		if (by.set_aside_below > by.keep_at) throw refused(`the thresholds of ${by.question} cross`);
		const question = setup.questions.find((q) => q.key === by.question);
		if (!question) throw refused(`no question ${by.question}`);
		return question;
	});
	const named = asked.criteria.map((by) => `${by.question}=${by.option ?? ''}`);
	if (named.length === 0 || new Set(named).size < named.length) throw refused('a question twice');
	const alone = asked.criteria.map((): GroupCounts => ({ kept: 0, check: 0, set_aside: 0 }));
	const counts: GroupCounts = { kept: 0, check: 0, set_aside: 0 };
	const order = new Map<string, number>();
	const files = setup.sources.map((s) => {
		const complete = s.read.pieces.every((p) => p.standing === 'read');
		const answers = asked.criteria.map((by) => s.read.answers.find((a) => a.key === by.question));
		const by = asked.criteria.map((c, i) => placed(answers[i]?.said, complete, c));
		by.forEach((p, i) => alone[i][p.group]++);
		const { group, why } = takenTogether(by, asked.together);
		counts[group]++;
		const standings = by.flatMap((p, i) => {
			const kind = questions[i].kind;
			const [low, high] = kind.type === 'scale' ? [1, kind.levels.length] : [0, 1];
			return p.value === null ? [] : [standing(p.value, asked.criteria[i], high, low)];
		});
		const one = by.length === 1 ? (by[0].value ?? -1) : null;
		const settles = asked.together === 'any' ? Math.max(...standings) : Math.min(...standings);
		order.set(s.source_id, why === 'no_answer' ? -1 : (one ?? settles));
		const piece = answers.find((a) => a?.piece)?.piece;
		return {
			source_id: s.source_id,
			file_name: s.file_name,
			path: `C:\\Archives\\Box 1932\\${s.file_name}`,
			kind: s.file_name.endsWith('.pdf') ? ('pdf' as const) : ('image' as const),
			group,
			...(why ? { why } : {}),
			by,
			complete,
			piece: piece?.kind === 'page' ? piece.number - 1 : 0
		};
	});
	files.sort((a, b) => (order.get(b.source_id) ?? -1) - (order.get(a.source_id) ?? -1));
	const project = inProject();
	return {
		sort: {
			job_id: table.job_id,
			setup_id: setup.setup_id,
			criteria: asked.criteria.map((by, i) => ({
				question: questions[i],
				// A yes or no named by its yes is one with nothing named.
				...(by.option && !(questions[i].kind.type === 'yes_no' && by.option === 'yes')
					? { option: by.option }
					: {}),
				keep_at: by.keep_at,
				set_aside_below: by.set_aside_below,
				counts: alone[i]
			})),
			together: asked.together,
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

/** A sample's counts, for the preview: the suggestion, for one question, is between the lowest
 * file kept and the highest set aside, where the decisions split cleanly; Rust's rule covers the
 * rest. */
function calibrated(view: DecisionView, asked: CalibrationAsked): Calibration {
	const from = view.sort.files.flatMap((f, i) =>
		f.complete && f.by.every((p) => p.value !== null) && view.decisions[i].documents.length > 0
			? [{ f, v: f.by[0].value ?? 0, d: view.decisions[i] }]
			: []
	);
	const sample = from.slice(0, asked.size);
	const decided = sample
		.filter((s) => s.d.by_hand)
		.map((s) => ({ v: s.v, group: s.f.group, keep: s.d.decision === 'keep' }));
	const judged = (there: { keep: boolean }[], keep: boolean) => {
		const right = there.filter((s) => s.keep === keep).length;
		const wrong = there.length - right;
		return {
			right,
			wrong,
			wrong_at_most: there.length > 0 ? (wrong + 2) / (there.length + 2) : null
		};
	};
	const above = (at: number) =>
		judged(
			decided.filter((s) => s.v >= at),
			true
		);
	const below = (at: number) =>
		judged(
			decided.filter((s) => s.v < at),
			false
		);
	const measured = (keepAt: number, under: number) => ({
		decided: decided.length,
		sampled: sample.length,
		kept: above(keepAt),
		set_aside: below(under),
		check: decided.filter((s) => s.v < keepAt && s.v >= under).length
	});
	const low = Math.max(...decided.filter((s) => !s.keep).map((s) => s.v));
	const high = Math.min(...decided.filter((s) => s.keep).map((s) => s.v));
	const middle = Math.round((low + high) * 50) / 100;
	const drawn = {
		files: sample
			.map((s) => s.f)
			.sort((a, b) => a.file_name.localeCompare(b.file_name))
			.map((f) => f.source_id),
		drawn_from: from.length,
		measured: {
			decided: decided.length,
			sampled: sample.length,
			kept: judged(
				decided.filter((s) => s.group === 'kept'),
				true
			),
			set_aside: judged(
				decided.filter((s) => s.group === 'set_aside'),
				false
			),
			check: decided.filter((s) => s.group === 'check').length
		}
	};
	if (view.sort.criteria.length > 1) return { ...drawn, steps: [] };
	const levels = view.sort.criteria[0].question.kind.type === 'scale';
	return {
		...drawn,
		steps: Array.from({ length: levels ? 9 : 21 }, (_, i) => (levels ? 1 + i / 4 : i / 20)).map(
			(at) => ({ at, above: above(at), below: below(at) })
		),
		...(Number.isFinite(low) && Number.isFinite(high) && low < high
			? {
					suggested: {
						keep_at: middle,
						set_aside_below: middle,
						measured: measured(middle, middle)
					}
				}
			: {})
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
		case 'decision_calibration':
			return calibrated(sorted(table(), a.asked as SortAsked), a.calibrate as CalibrationAsked);
		case 'apply_decisions': {
			const asked = a.asked as SortAsked;
			const choices = a.choices as {
				overwrite_by_hand: boolean;
				clear_check: boolean;
				sample?: number;
			};
			if (!inProject()) throw { id: 'decisions.no_project' };
			window.__kalamuDecisionsApplied = {
				asked,
				overwrite: choices.overwrite_by_hand,
				clear: choices.clear_check,
				sample: choices.sample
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
					if (f.group !== 'check' || choices.clear_check) done.left_by_hand++;
					continue;
				}
				if (f.group === 'check') {
					if (choices.clear_check) {
						give(id, 'clear', String(a.language));
						done.cleared++;
					}
					continue;
				}
				if (byHand.delete(id)) done.overwritten++;
				give(id, f.group === 'kept' ? 'keep' : 'set_aside', String(a.language));
				done[f.group === 'kept' ? 'kept' : 'set_aside']++;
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
