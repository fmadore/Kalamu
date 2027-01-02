// Development mock for pre-export register checks (#678) over the sample records job
// (`Annuaire de Dakar, 1922` in `mockRecords.ts`), implementing every `*_register_*` command
// locally in the browser for Playwright tests and `npm run dev -- ?mock`.

import type { CheckFinding } from '../bindings/CheckFinding.js';
import type { CheckPreview } from '../bindings/CheckPreview.js';
import type { CheckRowRef } from '../bindings/CheckRowRef.js';
import type { FieldAnswer } from '../bindings/FieldAnswer.js';
import type { FindingDecision } from '../bindings/FindingDecision.js';
import type { FindingDecisionKind } from '../bindings/FindingDecisionKind.js';
import type { RegisterCheckReport } from '../bindings/RegisterCheckReport.js';
import type { RegisterCheckSet } from '../bindings/RegisterCheckSet.js';
import { columnsOf, pageContextOf, rowsOf } from '../records.js';
import { recordsJob, recordsPieces, recordsSource } from './mockRecords.js';

const starterSet: RegisterCheckSet = {
	id: 'checks-00000000-0000-0000-0000-000000000001',
	name: 'Directory checks',
	description: 'Required address and unique name across the directory.',
	version: 1,
	source_view: 'joined_entries',
	rules: [
		{
			kind: 'required',
			id: 'req_address',
			label: 'Address required',
			column: 'address'
		},
		{
			kind: 'unique_key',
			id: 'uniq_name',
			label: 'Unique name',
			key_columns: ['name'],
			group_by: [],
			case_sensitive: false
		}
	]
};

let savedSets: RegisterCheckSet[] = [structuredClone(starterSet)];
const attachedByKey = new Map<string, RegisterCheckSet>();
const decisionsByKey = new Map<string, Map<string, FindingDecision>>();

declare global {
	interface Window {
		__kalamuRegisterExceptions?: string;
	}
}

function keyOf(jobId: string, setupId?: string | null): string {
	return `${jobId}:${setupId ?? recordsJob.setups[0].id}`;
}

function cellLiteral(row: FieldAnswer[], key: string): string {
	const v = row.find((a) => a.key === key)?.value;
	if (typeof v === 'string') return v.trim();
	if (Array.isArray(v))
		return v
			.filter((x) => typeof x === 'string')
			.join('; ')
			.trim();
	return '';
}

function buildEntries(set: RegisterCheckSet) {
	const schema = recordsJob.setups[0].prompt.schema;
	const cols = columnsOf(schema);
	const unread: { ref: CheckRowRef; reason: string }[] = [];
	const pageRowsList: FieldAnswer[][][] = [];
	const continuesList: boolean[] = [];

	for (const piece of recordsPieces) {
		if (piece.status === 'failed') {
			unread.push({
				ref: {
					row_id: `${recordsSource.id}:${piece.index}:page`,
					source_id: recordsSource.id,
					file_name: recordsSource.file_name,
					piece_index: piece.index,
					piece: piece.piece,
					reading_version: 'failed'
				},
				reason: piece.error ?? 'Page failed'
			});
			pageRowsList.push([]);
			continuesList.push(false);
		} else {
			const answers = piece.corrected_fields ?? piece.ai_fields;
			pageRowsList.push(rowsOf(schema, answers));
			continuesList.push(pageContextOf(schema, answers)?.continues === true);
		}
	}

	// Build logical entries (joined vs original rows)
	type Entry = { fragments: CheckRowRef[]; values: Record<string, string> };
	const entries: Entry[] = [];
	let originalRows = 0;
	let inferredCells = 0;
	for (let p = 0; p < recordsPieces.length; p++) {
		for (const r of pageRowsList[p]) {
			originalRows++;
			for (const cell of r) {
				if (cell.inferred) inferredCells++;
			}
		}
	}

	const groups: [number, number][][] = [];
	for (let p = 0; p < recordsPieces.length; p++) {
		if (recordsPieces[p].status === 'failed') continue;
		for (let r = 0; r < pageRowsList[p].length; r++) {
			const prev =
				p > 0 && recordsPieces[p - 1].status !== 'failed' && pageRowsList[p - 1].length > 0
					? ([p - 1, pageRowsList[p - 1].length - 1] as [number, number])
					: null;
			const last = groups[groups.length - 1];
			const lastTail = last?.[last.length - 1];
			if (
				set.source_view === 'joined_entries' &&
				r === 0 &&
				continuesList[p] &&
				prev &&
				lastTail &&
				lastTail[0] === prev[0] &&
				lastTail[1] === prev[1]
			) {
				last.push([p, r]);
			} else {
				groups.push([[p, r]]);
			}
		}
	}

	for (const places of groups) {
		const fragments: CheckRowRef[] = places.map(([p, r]) => ({
			row_id: `${recordsSource.id}:${p}:${r}`,
			source_id: recordsSource.id,
			file_name: recordsSource.file_name,
			piece_index: p,
			piece: recordsPieces[p].piece,
			row_index: r,
			reading_version: recordsPieces[p].corrected_fields ? 'corr' : 'ai'
		}));
		const values: Record<string, string> = {};
		for (const col of cols) {
			const parts: string[] = [];
			for (const [p, r] of places) {
				const lit = cellLiteral(pageRowsList[p][r], col.key);
				if (lit && !parts.includes(lit)) parts.push(lit);
			}
			values[col.key] = parts.join(' ');
		}
		entries.push({ fragments, values });
	}

	const continued = groups.filter((g) => g.length > 1).length;
	return { entries, unread, originalRows, joinedEntries: groups.length, continued, inferredCells };
}

function makePreview(set: RegisterCheckSet): CheckPreview {
	const schema = recordsJob.setups[0].prompt.schema;
	const cols = columnsOf(schema);
	const built = buildEntries(set);
	const referenced = new Map<string, string[]>();
	for (const rule of set.rules) {
		const names: string[] =
			rule.kind === 'required' || rule.kind === 'allowed_values'
				? [rule.column]
				: rule.kind === 'unique_key'
					? [...rule.key_columns, ...rule.group_by]
					: rule.kind === 'sequence'
						? [rule.column, ...rule.group_by, ...rule.reset_on]
						: [rule.amount_column, rule.total_column, ...rule.group_by];
		for (const n of names) {
			if (!n.trim()) continue;
			referenced.set(n, [...(referenced.get(n) ?? []), rule.id || rule.label]);
		}
	}
	const unmatched: string[] = [];
	const mappings = [...referenced.entries()].map(([column, rule_ids]) => {
		const found = cols.find(
			(c) =>
				c.key.toLowerCase() === column.toLowerCase() ||
				c.label.toLowerCase() === column.toLowerCase()
		);
		if (!found) unmatched.push(column);
		return {
			column,
			matched_key: found?.key,
			matched_label: found?.label,
			rule_ids
		};
	});
	return {
		check_set_id: set.id,
		check_set_name: set.name,
		check_set_version: set.version,
		source_view: set.source_view,
		page_before_available: true,
		columns: mappings,
		unmatched_columns: unmatched,
		original_rows: built.originalRows,
		joined_entries: built.joinedEntries,
		continued_entries: built.continued,
		unread_pages: built.unread.length,
		inferred_cells: built.inferredCells
	};
}

function stableKey(parts: unknown): string {
	const raw = JSON.stringify(parts);
	let h = 2166136261;
	for (let i = 0; i < raw.length; i++) {
		h ^= raw.charCodeAt(i);
		h = Math.imul(h, 16777619);
	}
	return (h >>> 0).toString(16).padStart(8, '0') + raw.length.toString(16).padStart(4, '0');
}

function evaluateMock(jobId: string, setupId: string, set: RegisterCheckSet): RegisterCheckReport {
	const built = buildEntries(set);
	const preview = makePreview(set);
	const decMap = decisionsByKey.get(keyOf(jobId, setupId)) ?? new Map<string, FindingDecision>();
	const findings: CheckFinding[] = [];

	const addFinding = (base: Omit<CheckFinding, 'status' | 'decision' | 'reading_version'>) => {
		const decision = decMap.get(base.key);
		findings.push({
			...base,
			reading_version: base.primary_rows.map((r) => r.reading_version).join('|'),
			status: decision ? decision.decision : 'open',
			decision
		});
	};

	for (const u of built.unread) {
		addFinding({
			key: stableKey(['unread', set.id, u.ref.row_id, u.reason]),
			rule_id: 'unread_page',
			rule_label: 'Unread page',
			rule_version: set.version,
			category: 'incomplete_input',
			kind: 'unread_page',
			source_view: set.source_view,
			observed: u.reason,
			primary_rows: [u.ref],
			related_rows: []
		});
	}

	for (const rule of set.rules) {
		if (rule.kind === 'required') {
			for (const entry of built.entries) {
				const val = entry.values[rule.column] ?? '';
				if (!val) {
					addFinding({
						key: stableKey([
							set.id,
							rule,
							set.source_view,
							'missing_required',
							entry.fragments.map((f) => f.row_id),
							val
						]),
						rule_id: rule.id || rule.label,
						rule_label: rule.label,
						rule_version: set.version,
						category: 'rule_broken',
						kind: 'missing_required',
						source_view: set.source_view,
						observed: '',
						expected: `Non-empty ${rule.column}`,
						primary_rows: entry.fragments,
						related_rows: []
					});
				}
			}
		} else if (rule.kind === 'unique_key') {
			const seen = new Map<string, CheckRowRef[]>();
			for (const entry of built.entries) {
				const vals = rule.key_columns.map((k) => entry.values[k] ?? '');
				if (vals.some((v) => !v)) {
					addFinding({
						key: stableKey([
							set.id,
							rule,
							set.source_view,
							'missing_key_cell',
							entry.fragments.map((f) => f.row_id)
						]),
						rule_id: rule.id || rule.label,
						rule_label: rule.label,
						rule_version: set.version,
						category: 'incomplete_input',
						kind: 'missing_key_cell',
						source_view: set.source_view,
						observed: 'Blank key cell',
						primary_rows: entry.fragments,
						related_rows: []
					});
					continue;
				}
				const norm = (rule.case_sensitive ? vals : vals.map((v) => v.toLowerCase())).join('\0');
				const prev = seen.get(norm);
				if (prev) {
					addFinding({
						key: stableKey([
							set.id,
							rule,
							set.source_view,
							'duplicate_key',
							entry.fragments.map((f) => f.row_id),
							prev.map((f) => f.row_id),
							vals
						]),
						rule_id: rule.id || rule.label,
						rule_label: rule.label,
						rule_version: set.version,
						category: 'rule_broken',
						kind: 'duplicate_key',
						source_view: set.source_view,
						observed: vals.join(' · '),
						expected: 'Unique value',
						primary_rows: entry.fragments,
						related_rows: prev
					});
				}
				seen.set(norm, [...(prev ?? []), ...entry.fragments]);
			}
		} else if (rule.kind === 'allowed_values') {
			for (const entry of built.entries) {
				const val = entry.values[rule.column] ?? '';
				if (!val) continue;
				const ok = rule.values.some((v) =>
					rule.case_sensitive ? v === val : v.toLowerCase() === val.toLowerCase()
				);
				if (!ok) {
					addFinding({
						key: stableKey([
							set.id,
							rule,
							set.source_view,
							'disallowed_value',
							entry.fragments.map((f) => f.row_id),
							val
						]),
						rule_id: rule.id || rule.label,
						rule_label: rule.label,
						rule_version: set.version,
						category: 'rule_broken',
						kind: 'disallowed_value',
						source_view: set.source_view,
						observed: val,
						expected: rule.values.join(', '),
						primary_rows: entry.fragments,
						related_rows: []
					});
				}
			}
		}
	}

	const open = findings.filter((f) => f.status === 'open');
	const flaggedPages = new Set(
		open.flatMap((f) => f.primary_rows.map((r) => `${r.source_id}:${r.piece_index}`))
	);

	return {
		job_id: jobId,
		setup_id: setupId,
		setup_label: recordsJob.setups[0].label,
		check_set: structuredClone(set),
		preview,
		counts: {
			total: findings.length,
			open: open.length,
			open_broken: open.filter((f) => f.category === 'rule_broken').length,
			open_incomplete: open.filter((f) => f.category === 'incomplete_input').length,
			acknowledged: findings.filter((f) => f.status === 'acknowledged').length,
			deferred: findings.filter((f) => f.status === 'deferred').length,
			pages_flagged: flaggedPages.size
		},
		findings
	};
}

export function registerChecksCommand(cmd: string, a: Record<string, unknown>): unknown {
	if (cmd === 'plugin:dialog|save') {
		const { defaultPath = '' } = (a.options ?? {}) as { defaultPath?: string };
		if (
			defaultPath.includes('register exceptions') ||
			defaultPath.includes('anomalies de registre')
		)
			return `C:\\Users\\you\\Documents\\${defaultPath}`;
		return undefined;
	}
	switch (cmd) {
		case 'list_register_check_sets':
			return structuredClone(savedSets);
		case 'save_register_check_set': {
			const incoming = structuredClone(a.checkSet as RegisterCheckSet);
			const existing = savedSets.find((s) => s.id && s.id === incoming.id);
			if (existing) {
				const same =
					existing.source_view === incoming.source_view &&
					JSON.stringify(existing.rules) === JSON.stringify(incoming.rules);
				incoming.version = same ? existing.version : existing.version + 1;
				savedSets = savedSets.map((s) => (s.id === incoming.id ? incoming : s));
			} else {
				incoming.id = `checks-${crypto.randomUUID()}`;
				incoming.version = 1;
				savedSets = [...savedSets, incoming];
			}
			return structuredClone(incoming);
		}
		case 'duplicate_register_check_set': {
			const src = savedSets.find((s) => s.id === a.id);
			if (!src) throw { id: 'prompt.invalid' };
			const copy = {
				...structuredClone(src),
				id: `checks-${crypto.randomUUID()}`,
				name: String(a.name),
				version: 1
			};
			savedSets = [...savedSets, copy];
			return structuredClone(copy);
		}
		case 'delete_register_check_set':
			savedSets = savedSets.filter((s) => s.id !== a.id);
			return null;
		case 'export_register_check_sets':
			return null;
		case 'import_register_check_sets':
			return [];
		case 'preview_register_checks':
			return makePreview(a.checkSet as RegisterCheckSet);
		case 'attach_register_checks': {
			const jobId = String(a.jobId);
			const setupId = String(a.setupId ?? recordsJob.setups[0].id);
			const set = structuredClone(a.checkSet as RegisterCheckSet);
			attachedByKey.set(keyOf(jobId, setupId), set);
			return evaluateMock(jobId, setupId, set);
		}
		case 'detach_register_checks': {
			attachedByKey.delete(keyOf(String(a.jobId), a.setupId as string | null));
			return null;
		}
		case 'register_check_report': {
			const jobId = String(a.jobId);
			const setupId = String(a.setupId ?? recordsJob.setups[0].id);
			const set = attachedByKey.get(keyOf(jobId, setupId));
			if (!set) return null;
			return evaluateMock(jobId, setupId, set);
		}
		case 'decide_register_finding': {
			const jobId = String(a.jobId);
			const setupId = String(a.setupId);
			const findingKey = String(a.findingKey);
			const decision = a.decision as FindingDecisionKind;
			const note = String(a.note ?? '').trim();
			if (decision === 'acknowledged' && !note) throw { id: 'register_checks.note_required' };
			const set = attachedByKey.get(keyOf(jobId, setupId));
			if (!set) throw { id: 'job.not_found' };
			const current = evaluateMock(jobId, setupId, set);
			const finding = current.findings.find((f) => f.key === findingKey);
			if (!finding) throw { id: 'job.not_found' };
			const map = decisionsByKey.get(keyOf(jobId, setupId)) ?? new Map<string, FindingDecision>();
			map.set(findingKey, {
				job_id: jobId,
				setup_id: setupId,
				finding_key: findingKey,
				check_set_id: set.id,
				rule_id: finding.rule_id,
				rule_version: finding.rule_version,
				row_ids: finding.primary_rows.map((r) => r.row_id),
				reading_version: finding.reading_version,
				decision,
				note,
				decided_at: Date.now()
			});
			decisionsByKey.set(keyOf(jobId, setupId), map);
			return evaluateMock(jobId, setupId, set);
		}
		case 'reopen_register_finding': {
			const jobId = String(a.jobId);
			const setupId = String(a.setupId);
			const findingKey = String(a.findingKey);
			decisionsByKey.get(keyOf(jobId, setupId))?.delete(findingKey);
			const set = attachedByKey.get(keyOf(jobId, setupId));
			if (!set) throw { id: 'job.not_found' };
			return evaluateMock(jobId, setupId, set);
		}
		case 'export_register_exceptions':
			window.__kalamuRegisterExceptions = String(a.path);
			return [];
		default:
			return undefined;
	}
}
