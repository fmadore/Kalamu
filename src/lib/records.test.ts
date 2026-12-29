import { describe, expect, it } from 'vitest';
import type { AnalysisSchema } from './bindings/AnalysisSchema.js';
import type { Field } from './bindings/Field.js';
import type { EstimateRow } from './bindings/EstimateRow.js';
import type { TaskRules } from './bindings/TaskRules.js';
import {
	allRecords,
	analysisFormats,
	BIBLIOGRAPHY_FORMATS,
	cellText,
	columnsOf,
	groupOf,
	isBibliography,
	pageBeforeCost,
	pageContextOf,
	readingRule,
	REFERENCE_FORMATS,
	rowsOf,
	suitedFormats,
	withoutReferences
} from './records.js';

const text = (key: string): Field => ({
	key,
	label: key,
	instructions: '',
	kind: { type: 'text' },
	reason: false
});

const register: AnalysisSchema = {
	fields: [
		{
			key: 'entries',
			label: 'Entries',
			instructions: '',
			kind: { type: 'entries', fields: [text('name'), text('date')] },
			reason: false
		}
	]
};

const summary: AnalysisSchema = { fields: [text('summary')] };

/** One row per work cited: some of its columns are the parts of a reference. */
const bibliography: AnalysisSchema = {
	fields: [
		{
			...register.fields[0],
			key: 'references',
			kind: { type: 'entries', fields: [{ ...text('printed'), part: 'printed' }, text('mine')] }
		}
	]
};

describe('records', () => {
	it('are an analysis whose only field is a repeating group', () => {
		expect(groupOf(register)?.key).toBe('entries');
		expect(columnsOf(register).map((c) => c.key)).toEqual(['name', 'date']);
		expect(groupOf(summary)).toBeNull();
		expect(groupOf({ fields: [...register.fields, text('street')] })).toBeNull();
		expect(columnsOf(undefined)).toEqual([]);
	});

	it('are what a job reads only when every set-up chose them', () => {
		expect(allRecords([register])).toBe(true);
		expect(allRecords([register, register])).toBe(true);
		expect(allRecords([register, summary])).toBe(false);
		expect(allRecords([register, undefined])).toBe(false);
		expect(allRecords([])).toBe(false);
	});

	it('are a bibliography when a column is a part of a reference', () => {
		expect(isBibliography(bibliography)).toBe(true);
		expect(isBibliography(register)).toBe(false);
		expect(isBibliography(summary)).toBe(false);
		expect(isBibliography(undefined)).toBe(false);
	});

	it('are written as the files their readers open, a bibliography’s its own', () => {
		expect(suitedFormats([summary])).toEqual([]);
		expect(suitedFormats([register])).toEqual(['xlsx']);
		expect(suitedFormats([bibliography, register])).toEqual(BIBLIOGRAPHY_FORMATS);
		expect(suitedFormats([bibliography, summary])).toEqual([]);
		expect(analysisFormats(register, ['docx'])).toEqual(['docx', 'xlsx']);
		expect(analysisFormats(bibliography, ['docx'])).toEqual(BIBLIOGRAPHY_FORMATS);
		expect(analysisFormats(summary, ['docx'])).toEqual(['docx']);
		expect(withoutReferences(['docx', ...REFERENCE_FORMATS, 'xlsx'])).toEqual(['docx', 'xlsx']);
	});

	it('read a page’s rows and their cells, an empty page holding none', () => {
		const rows = rowsOf(register, [
			{
				key: 'entries',
				value: [
					[
						{ key: 'name', value: 'Diallo' },
						{ key: 'date', value: '〃' }
					]
				]
			}
		]);
		expect(rows).toHaveLength(1);
		expect(cellText(rows[0], 'date')).toBe('〃');
		expect(cellText([{ key: 'people', value: ['Awa', 'Moussa'] }], 'people')).toBe('Awa; Moussa');
		expect(cellText(rows[0], 'missing')).toBe('');
		expect(rowsOf(register, [{ key: 'entries', value: [] }])).toEqual([]);
		expect(rowsOf(summary, [{ key: 'summary', value: 'x' }])).toEqual([]);
	});

	it('take what a task offers page by page only when every set-up reads rows', () => {
		const rule = {
			task: 'analysis',
			samples: false,
			splits_spreads: false,
			page_documents: false,
			by_page: { samples: true, splits_spreads: true, page_documents: true }
		} as TaskRules;
		expect(readingRule(rule, [register]).page_documents).toBe(true);
		expect(readingRule(rule, [register]).samples).toBe(true);
		expect(readingRule(rule, [register, summary]).page_documents).toBe(false);
		expect(readingRule(rule, []).page_documents).toBe(false);
		expect(readingRule({ ...rule, by_page: undefined }, [register]).page_documents).toBe(false);
	});

	// #54: a page read with the page before keeps what that page gave beside its rows.
	it('find what a page read with the page before was given, and nothing for a page read alone', () => {
		const answers = [
			{
				key: 'entries',
				value: [[{ key: 'name', value: 'and of Anne' }]],
				context: { before: 'read' as const, continues: true }
			}
		];
		expect(pageContextOf(register, answers)).toEqual({ before: 'read', continues: true });
		expect(pageContextOf(register, [{ key: 'entries', value: [] }])).toBeNull();
		expect(pageContextOf(summary, answers)).toBeNull();
	});

	it('add up what the page before costs over the set-ups that read with it', () => {
		const row = (page_before?: EstimateRow['page_before']): EstimateRow => ({
			provider: 'gemini',
			model: 'gemini-4-hydrogen',
			pages: 4,
			estimate: { usd: 0.2, economy_usd: null },
			merge: false,
			nothing_to_pay: false,
			...(page_before ? { page_before } : {})
		});
		expect(pageBeforeCost([row()])).toBeNull();
		const both = pageBeforeCost([
			row({ tokens_per_page: 360, usd: 0.01 }),
			row({ tokens_per_page: 360, usd: 0.02 }),
			row()
		]);
		expect(both?.tokens).toBe(360);
		expect(both?.usd).toBeCloseTo(0.03);
		expect(
			pageBeforeCost([
				row({ tokens_per_page: 360, usd: 0.01 }),
				row({ tokens_per_page: 360, usd: null })
			])
		).toEqual({ tokens: 360, usd: null });
		// On this computer, the tokens are said without a price of $0.000.
		const here = { ...row({ tokens_per_page: 360, usd: 0 }), nothing_to_pay: true };
		expect(pageBeforeCost([here])).toEqual({ tokens: 360, usd: null });
		expect(pageBeforeCost([here, row({ tokens_per_page: 360, usd: 0.02 })])?.usd).toBe(0.02);
	});
});
