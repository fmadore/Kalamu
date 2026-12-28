// Records (#171): an analysis whose only field is a repeating group, one row per entry, read
// page by page. The engine decides that from the fields (`kalamu_core::records`) and does the
// reading and the corrections; the interface finds the group to show its rows, and offers what
// the engine says a task read page by page offers.

import type { AnalysisSchema } from './bindings/AnalysisSchema.js';
import type { EstimateRow } from './bindings/EstimateRow.js';
import type { ExportFormat } from './bindings/ExportFormat.js';
import type { Field } from './bindings/Field.js';
import type { FieldAnswer } from './bindings/FieldAnswer.js';
import type { PageContext } from './bindings/PageContext.js';
import type { TaskRules } from './bindings/TaskRules.js';
import lists from './coreLists.json';

/** The repeating group of a records analysis: its only field, when that is a group. */
export function groupOf(schema: AnalysisSchema | null | undefined): Field | null {
	const fields = schema?.fields ?? [];
	return fields.length === 1 && fields[0].kind.type === 'entries' ? fields[0] : null;
}

/** The group's columns, in order; none for an analysis that is not records. */
export function columnsOf(schema: AnalysisSchema | null | undefined): Field[] {
	const kind = groupOf(schema)?.kind;
	return kind?.type === 'entries' ? kind.fields : [];
}

/** Whether an analysis of these fields reads a bibliography (#664): one row per entry, some of
 * its columns the parts of a reference, as the engine tells it
 * (`kalamu_core::bibliography::is_bibliography`). */
export function isBibliography(schema: AnalysisSchema | null | undefined): boolean {
	return columnsOf(schema).some((c) => c.part !== undefined);
}

/** Written only from a bibliography, and the formats one starts with (written by `cargo test`). */
export const REFERENCE_FORMATS = lists.reference_formats as ExportFormat[];
export const BIBLIOGRAPHY_FORMATS = lists.bibliography_formats as ExportFormat[];

/** A task's formats before a prompt is known: those written only from a bibliography are offered
 * once one is chosen. */
export const withoutReferences = (formats: ExportFormat[]): ExportFormat[] =>
	formats.filter((f) => !REFERENCE_FORMATS.includes(f));

/** The formats these set-ups' rows are read in, beside the researcher's usual ones: a
 * spreadsheet, and for a bibliography the file reference managers read. */
export function suitedFormats(schemas: (AnalysisSchema | null | undefined)[]): ExportFormat[] {
	if (!allRecords(schemas)) return [];
	return schemas.some(isBibliography) ? BIBLIOGRAPHY_FORMATS : ['xlsx'];
}

/** The formats an analysis of these fields starts with, given the researcher's `usual` ones, as
 * the engine has it (`kalamu_core::records::starting_formats`): a bibliography has its own. */
export function analysisFormats(
	schema: AnalysisSchema | null | undefined,
	usual: ExportFormat[]
): ExportFormat[] {
	const suited = suitedFormats([schema]);
	return isBibliography(schema) ? [...suited] : [...new Set([...usual, ...suited])];
}

/** A page's rows in its answers, in reading order. An empty list of rows reads back as a list
 * of strings, which holds none. */
export function rowsOf(
	schema: AnalysisSchema | null | undefined,
	answers: FieldAnswer[]
): FieldAnswer[][] {
	const group = groupOf(schema);
	const value = answers.find((a) => a.key === group?.key)?.value;
	return Array.isArray(value) && value.length > 0 && Array.isArray(value[0])
		? (value as FieldAnswer[][])
		: [];
}

/** A cell as one line of text: a list's items joined by semicolons, as typed back. */
export function cellText(row: FieldAnswer[], key: string): string {
	const value = row.find((a) => a.key === key)?.value;
	if (value === undefined) return '';
	if (typeof value === 'string') return value;
	return (value as unknown[]).filter((v) => typeof v === 'string').join('; ');
}

/** Whether every set-up's analysis is records, so the job reads page by page and gives one row
 * per entry; none chosen yet is not. A comparison cannot mix records with an analysis read once
 * per document. */
export function allRecords(schemas: (AnalysisSchema | null | undefined)[]): boolean {
	return schemas.length > 0 && schemas.every((s) => groupOf(s) !== null);
}

/** The task's rules for these set-ups' fields: when every one is records, what the engine says
 * the task offers read page by page (samples, double pages split, images as one document). */
export function readingRule(
	rule: TaskRules,
	schemas: (AnalysisSchema | null | undefined)[]
): TaskRules {
	if (!rule.by_page || !allRecords(schemas)) return rule;
	return { ...rule, ...rule.by_page };
}

/** What reading each page with the page before adds to a job (#54), as the engine priced it:
 * the tokens a page sends and writes more, and their price over every set-up, `null` when a
 * model has none or there is nothing to pay; nothing when no set-up reads with the page before. */
export function pageBeforeCost(rows: EstimateRow[]): { tokens: number; usd: number | null } | null {
	const reading = rows.filter((r) => r.page_before);
	const added = reading.flatMap((r) => (r.page_before ? [r.page_before] : []));
	if (added.length === 0) return null;
	const priced = added.every((a) => a.usd !== null) && !reading.every((r) => r.nothing_to_pay);
	const usd = priced ? added.reduce((sum, a) => sum + (a.usd ?? 0), 0) : null;
	return { tokens: added[0].tokens_per_page, usd };
}

/** What a page read with the page before gave its reading, and whether its first row
 * continues the page before's last entry; none for a page read alone. */
export function pageContextOf(
	schema: AnalysisSchema | null | undefined,
	answers: FieldAnswer[]
): PageContext | null {
	const group = groupOf(schema);
	return answers.find((a) => a.key === group?.key)?.context ?? null;
}
