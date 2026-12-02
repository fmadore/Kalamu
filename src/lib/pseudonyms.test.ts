import { describe, expect, it } from 'vitest';
import type { DictionaryRow } from './bindings/DictionaryRow.js';
import { en } from './i18n/en.js';
import { fr } from './i18n/fr.js';
import { anyReplacement, suggestionKind, toggled } from './pseudonyms.js';

function row(replacement: string | null): DictionaryRow {
	return {
		key: 'form:Awa',
		entry: null,
		namespace: 'people',
		label: 'Awa',
		forms: [{ form: 'Awa', documents: 1 }],
		documents: 1,
		listed: 1,
		read: 1,
		reviewed: false,
		unseen: false,
		apart: [],
		similar: [],
		replacement
	};
}

describe('pseudonyms', () => {
	it('are shown at once only when a row has a replacement', () => {
		expect(anyReplacement([])).toBe(false);
		expect(anyReplacement([row(null)])).toBe(false);
		expect(anyReplacement([row(null), row('Person 1')])).toBe(true);
	});

	it('suggest a default field’s kind in the interface’s language, another field’s own name', () => {
		expect(suggestionKind('people', 'People', en.pseudonyms.kind)).toBe('Person');
		expect(suggestionKind('places', 'Lieux', fr.pseudonyms.kind)).toBe('Lieu');
		expect(suggestionKind('ships', 'Ships', en.pseudonyms.kind)).toBe('Ships');
	});

	it('leave a name as written, then replace it again', () => {
		expect(toggled([], 3)).toEqual([3]);
		expect(toggled([5], 1)).toEqual([1, 5]);
		expect(toggled([1, 5], 5)).toEqual([1]);
	});

	it('never call a copy anonymous, in either language', () => {
		for (const words of [en.pseudonyms, fr.pseudonyms]) {
			const text = JSON.stringify(
				Object.values(words).map((v: unknown) =>
					typeof v === 'function' ? (v as (...a: unknown[]) => unknown)('A', 'B') : v
				)
			);
			expect(text).not.toMatch(/\banonymi[sz]ed\b|\banonymisée?\b/i);
		}
		expect(en.pseudonyms.notice).toContain('not anonymous');
		expect(fr.pseudonyms.notice).toContain('n’est pas anonyme');
	});
});
