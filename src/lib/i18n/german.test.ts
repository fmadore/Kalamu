// German interface checks (#698): typography, plural agreement, decision tags, search hints,
// default fields/prompts and locale helpers in German.

import { afterEach, describe, expect, it } from 'vitest';

import type { AnalysisSchema } from '../bindings/AnalysisSchema.js';
import type { Field } from '../bindings/Field.js';
import type { Preset } from '../bindings/Preset.js';
import shippedFieldsJson from './defaultFields.json';
import { de } from './de/index.js';
import {
	SHIPPED_PROMPTS,
	choiceLabel,
	fieldLabel,
	localiseFields,
	localisePreset,
	promptTranslation,
	setLocale,
	translatedCopy
} from './index.js';

const shippedFields = shippedFieldsJson as unknown as Record<string, Field[]>;

function collectStrings(value: unknown, path = ''): [string, string][] {
	if (typeof value === 'string') return [[path, value]];
	if (Array.isArray(value)) {
		return value.flatMap((v, i) => collectStrings(v, `${path}[${i}]`));
	}
	if (typeof value === 'object' && value !== null) {
		return Object.entries(value).flatMap(([k, v]) => collectStrings(v, path ? `${path}.${k}` : k));
	}
	return [];
}

afterEach(() => setLocale('en'));

describe('German catalog typography and conventions', () => {
	it('names itself Deutsch with tag de and keeps ./ until a German guide exists', () => {
		expect(de.locale).toEqual({ name: 'Deutsch', tag: 'de' });
		expect(de.shell.guidePage).toBe('./');
	});

	it('uses German quotation marks and avoids French guillemets or spaces before : ; ? !', () => {
		expect(de.common.colon).toBe(':');
		expect(de.common.quoted('Brief')).toBe('„Brief“');
		const strings = collectStrings(de).filter(
			// Language names and prompts may quote verbatim markers; exclude raw prompt texts.
			([path]) => !path.endsWith('.prompt.instructions') && !path.endsWith('.prompt.merge')
		);
		const guillemets = strings.filter(([, s]) => /[«»]/.test(s)).map(([p]) => p);
		expect(guillemets).toEqual([]);
		const frenchSpaces = strings.filter(([, s]) => /[\u00a0\u202f][:;?!]/.test(s)).map(([p]) => p);
		expect(frenchSpaces).toEqual([]);
	});

	it('mentions ODER in the project search hints', () => {
		expect(de.search.quotesHint).toContain('ODER');
		expect(de.search.orHint).toContain('ODER');
	});

	it('uses singular for 1 and plural for 0 and 2+ in counts', () => {
		expect(de.handoff.counts(1, 1, 0, 0)).toBe(
			'1 Dokument: 1 behalten, 0 zurückgestellt, 0 unentschieden'
		);
		expect(de.handoff.counts(0, 0, 0, 0)).toBe(
			'0 Dokumente: 0 behalten, 0 zurückgestellt, 0 unentschieden'
		);
		expect(de.handoff.countsByHand(4, 2, 1, 1, 1, 1)).toBe(
			'4 Dokumente: 2 behalten (1 manuell), 1 zurückgestellt (1 manuell), 1 unentschieden'
		);
		expect([0, 1, 2].map((n) => de.bibliography.found(n))).toEqual([
			'0 Literaturangaben',
			'1 Literaturangabe',
			'2 Literaturangaben'
		]);
		expect([0, 1, 2].map((n) => de.bibliography.job.counted(n, n))).toEqual([
			'0 Literaturangaben gelesen in 0 Dokumenten',
			'1 Literaturangabe gelesen in 1 Dokument',
			'2 Literaturangaben gelesen in 2 Dokumenten'
		]);
		expect([1, 2].map((n) => de.search.matches(n, n))).toEqual([
			'1 Treffer in 1 Dokument',
			'2 Treffer in 2 Dokumenten'
		]);
	});
});

describe('German default fields and prompts', () => {
	it('localises default fields and choices without mutating stored English values', () => {
		setLocale('de');
		const schema: AnalysisSchema = {
			fields: structuredClone(shippedFields['analysis.tone'] ?? [])
		};
		const shown = localiseFields('analysis.tone', schema);
		expect(shown.fields.map((f) => f.label)).toEqual([
			'Hauptthema',
			'Tonalität',
			'Fakten oder Meinungen'
		]);
		expect(choiceLabel(shown.fields[1], 'Mixed')).toBe('Gemischt');
		expect(fieldLabel('Places', 'places')).toBe('Orte');
		expect(fieldLabel('People', 'people')).toBe('Personen');
		expect(
			localisePreset({
				id: 'analysis.entities',
				name: 'People, places and organisations',
				description: '',
				builtin: true,
				modified: false
			}).name
		).toBe('Personen, Orte und Organisationen');
	});

	it('reads and copies unmodified default prompts in German', () => {
		setLocale('de');
		const tone: Preset = {
			id: 'analysis.tone',
			task: 'analysis',
			name: 'Tone of the document',
			description: 'Shipped description',
			...structuredClone(SHIPPED_PROMPTS['analysis.tone']),
			builtin: true,
			modified: false,
			schema: { fields: structuredClone(shippedFields['analysis.tone'] ?? []) }
		};
		const translated = promptTranslation(tone);
		expect(translated?.instructions).toBeTruthy();
		expect(translated?.request).toBeTruthy();
		const copy = translatedCopy(tone, 'Tonalität des Dokuments (Kopie)');
		expect(copy?.builtin).toBe(false);
		expect(copy?.instructions).toBe(de.presets['analysis.tone'].prompt?.instructions);
		expect(copy?.schema?.fields.map((f) => f.label)).toEqual([
			'Hauptthema',
			'Tonalität',
			'Fakten oder Meinungen'
		]);
	});
});
