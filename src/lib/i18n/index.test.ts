import { afterEach, describe, expect, it } from 'vitest';

import { en } from './en/index.js';
import { fr } from './fr/index.js';
import { de } from './de/index.js';
import {
	currency,
	currencyLabel,
	currencyOptionLabel,
	exchangeRate,
	formatUsd,
	locale,
	placeholders,
	readerOrder,
	resolveLocale,
	setCurrency,
	setLocale
} from './index.js';
import type { ModelInfo } from '../bindings/ModelInfo.js';
import { CREDIT_URLS, licencesOf } from '../credits.js';

/** Every key of a catalog, as dotted paths, with what each holds: text, a list or a function
 * of so many arguments. The type check catches a missing key; this also catches a list or a
 * function that changed shape. */
function shape(value: unknown, path = ''): string[] {
	if (typeof value === 'function') return [`${path} fn/${value.length}`];
	if (Array.isArray(value)) return [`${path} list`];
	if (typeof value === 'object' && value !== null) {
		return Object.entries(value).flatMap(([k, v]) => shape(v, path ? `${path}.${k}` : k));
	}
	return [`${path} ${typeof value}`];
}

/** Keys whose entries differ by design: English has no default prompts to translate, and each
 * language names its own languages the system lacks. */
const OWN = ['presets', 'languageNames'];
const shared = (catalog: object) =>
	shape(catalog).filter((key) => !OWN.some((own) => key.startsWith(`${own}.`)));

describe('the catalogs', () => {
	it('have the same keys, lists and functions in English, French and German', () => {
		expect(shared(fr)).toEqual(shared(en));
		expect(shared(de)).toEqual(shared(en));
	});

	it('leave no translated message empty where the English has text', () => {
		const blank = (catalog: object) =>
			Object.entries(flat(catalog))
				.filter(([, v]) => v === '')
				.map(([k]) => k);
		expect(blank(fr)).toEqual(blank(en));
		expect(blank(de)).toEqual(blank(en));
	});
});

function flat(value: unknown, path = ''): Record<string, unknown> {
	if (typeof value === 'object' && value !== null && !Array.isArray(value)) {
		return Object.assign(
			{},
			...Object.entries(value).map(([k, v]) => flat(v, path ? `${path}.${k}` : k))
		);
	}
	return { [path]: value };
}

describe('resolveLocale', () => {
	it('takes the language chosen in Settings', () => {
		expect(resolveLocale('fr', ['en-US'])).toBe('fr');
		expect(resolveLocale('de', ['en-US'])).toBe('de');
		expect(resolveLocale('en', ['fr-FR'])).toBe('en');
	});

	it('takes the first of the system’s languages Kalamu has, else English', () => {
		expect(resolveLocale('system', ['fr-CA', 'en-US'])).toBe('fr');
		expect(resolveLocale('system', ['es-ES', 'fr-FR'])).toBe('fr');
		expect(resolveLocale('system', ['de-DE', 'fr-FR'])).toBe('de');
		expect(resolveLocale('system', ['de-AT'])).toBe('de');
		expect(resolveLocale('system', ['en_GB', 'fr'])).toBe('en');
		expect(resolveLocale('system', ['es-ES'])).toBe('en');
		expect(resolveLocale('system', [])).toBe('en');
		expect(resolveLocale('xx', ['FR'])).toBe('fr');
		expect(resolveLocale('xx', ['DE'])).toBe('de');
	});
});

describe('placeholders', () => {
	it('cuts a message into its text and the names to set apart', () => {
		expect(placeholders('Kalamu uses {ffmpeg} and {opus}.')).toEqual([
			{ text: 'Kalamu uses ' },
			{ name: 'ffmpeg' },
			{ text: ' and ' },
			{ name: 'opus' },
			{ text: '.' }
		]);
		expect(placeholders('{a}{b}')).toEqual([{ name: 'a' }, { name: 'b' }]);
		expect(placeholders('No names.')).toEqual([{ text: 'No names.' }]);
	});

	it('finds a link and a name for every credit the message names', () => {
		for (const catalog of [en, fr, de]) {
			for (const part of placeholders(catalog.settings.credits)) {
				if (!('name' in part)) continue;
				expect(CREDIT_URLS).toHaveProperty(part.name);
				expect(catalog.settings.creditNames).toHaveProperty(part.name);
			}
		}
	});

	it('names a licence for every download but a language of Tesseract', () => {
		expect(licencesOf('ocr', undefined)).toEqual([]);
		for (const engine of ['diarisation', 'embedding'] as const) {
			expect(licencesOf(engine, undefined).every((l) => l.page.startsWith('https://'))).toBe(true);
			expect(licencesOf(engine, undefined)).not.toEqual([]);
		}
		const own = { name: 'CC BY-SA 4.0', page: 'https://example.org' };
		expect(licencesOf('ocr', { licence: own } as ModelInfo)).toEqual([own]);
	});
});

describe('the reader order', () => {
	afterEach(() => setLocale('en'));

	it('puts accented names beside their plain letters in French', () => {
		setLocale('fr');
		expect(locale()).toBe('fr');
		const names = ['Zoé', 'Émile', 'eric', 'Ousmane', 'Éric', 'Abdou', 'Œuvre'];
		expect([...names].sort(readerOrder().compare)).toEqual([
			'Abdou',
			'Émile',
			'eric',
			'Éric',
			'Œuvre',
			'Ousmane',
			'Zoé'
		]);
		// Setting capitals and accents aside makes them the same name.
		expect(readerOrder({ sensitivity: 'base' }).compare('Éric', 'eric')).toBe(0);
		expect(readerOrder().compare('Éric', 'eric')).not.toBe(0);
	});

	it('reads the numbers in names as numbers only when asked', () => {
		const parts = ['part 10', 'part 2', 'Part 1'];
		expect([...parts].sort(readerOrder({ numeric: true, sensitivity: 'base' }).compare)).toEqual([
			'Part 1',
			'part 2',
			'part 10'
		]);
		expect([...parts].sort(readerOrder().compare)).toEqual(['Part 1', 'part 10', 'part 2']);
	});

	it('follows the interface language unless a language is given', () => {
		setLocale('fr');
		expect(readerOrder().resolvedOptions().locale).toBe('fr');
		expect(readerOrder({}, 'en').resolvedOptions().locale).toBe('en');
		setLocale('en');
		expect(readerOrder().resolvedOptions().locale).toBe('en');
		expect(readerOrder({ numeric: true })).toBe(readerOrder({ numeric: true }));
	});
});

describe('display currency', () => {
	afterEach(() => {
		setLocale('en');
		setCurrency('USD');
	});

	it('converts USD amounts using the catalogue exchange rate and formats for the locale', () => {
		expect(currency()).toBe('USD');
		expect(exchangeRate()).toBe(1);
		expect(formatUsd(10)).toBe('$10.00');
		expect(formatUsd(0.05)).toBe('$0.050');

		expect(setCurrency('eur', { EUR: 0.9 })).toBe('EUR');
		expect(currency()).toBe('EUR');
		expect(exchangeRate()).toBe(0.9);
		expect(formatUsd(10)).toBe('€9.00');
		expect(formatUsd(0.05)).toBe('€0.045');

		setLocale('fr');
		expect(currencyLabel()).toBe('EUR');
		expect(formatUsd(10)).toContain('€');
		expect(currencyOptionLabel('EUR')).toContain('EUR');
	});

	it('falls back to USD when the currency is unknown or has no valid rate', () => {
		expect(setCurrency('EUR', null)).toBe('USD');
		expect(setCurrency('EUR', { EUR: 0 })).toBe('USD');
		expect(setCurrency('EUR', { EUR: -1 })).toBe('USD');
		expect(setCurrency('JPY', { JPY: 150 })).toBe('USD');
		expect(currency()).toBe('USD');
		expect(exchangeRate()).toBe(1);
	});

	it('uses $US in French for USD and ISO codes everywhere else', () => {
		expect(currencyLabel('USD')).toBe('USD');
		expect(currencyLabel('EUR')).toBe('EUR');
		setLocale('fr');
		expect(currencyLabel('USD')).toBe('$US');
		expect(currencyLabel('EUR')).toBe('EUR');
		setLocale('de');
		expect(currencyLabel('USD')).toBe('USD');
		expect(currencyLabel('EUR')).toBe('EUR');
	});
});
