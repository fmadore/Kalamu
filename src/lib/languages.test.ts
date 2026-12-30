import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { Catalog } from './bindings/Catalog.js';
import type { LanguageInfo } from './bindings/LanguageInfo.js';
import { setLocale } from './i18n/index.js';
import {
	findLanguages,
	languageBlocker,
	languageLabel,
	modelsNaming,
	modelsNeedingTwoLetters,
	modelsTakingOne,
	modelsWithout,
	modelsWithoutTimes,
	offeredLanguages,
	takesLanguage
} from './languages.js';

const catalog = JSON.parse(readFileSync('crates/catalog/catalog.json', 'utf8')) as Catalog;
const model = (id: string) => catalog.models.find((m) => m.id === id);

describe('languages offered in New job', () => {
	it('lists every language for models that read any, and narrows to what Whisper knows', () => {
		const any = offeredLanguages(catalog, [model('gemini-helium')]).map((l) => l.code);
		// But for the older Hebrew print, which only Tesseract has data for.
		expect(catalog.languages.map((l) => l.code).filter((code) => !any.includes(code))).toEqual([
			'he-x-oldprint'
		]);
		const tesseract = offeredLanguages(catalog, [model('tesseract-5'), model('gemini-helium')]);
		expect(tesseract.map((l) => l.code)).toEqual(expect.arrayContaining(['he', 'he-x-oldprint']));
		setLocale('fr');
		expect(languageLabel(catalog, 'he-x-oldprint')).toBe('hébreu (imprimés anciens)');
		setLocale('en');
		const whisper = offeredLanguages(catalog, [model('gemini-helium'), model('whisper-base')]);
		expect(whisper.length).toBeLessThan(catalog.languages.length);
		expect(whisper.map((l) => l.code)).toContain('fr');
	});

	it('names the models that cannot use a language, and leaves out those that take none', () => {
		const hausa = modelsWithout('ha', [model('whisper-base'), model('claude-sonnet-5-5')]);
		expect(hausa.length <= 1).toBe(true);
		expect(takesLanguage(model('mistral-ocr-4-1'))).toBe(false);
		expect(modelsWithout('xx', [model('mistral-ocr-4-1')])).toEqual([]);
	});

	it('names the models that do know a language the chosen one does not', () => {
		const speech = catalog.models.filter((m) => m.tasks.includes('audio_transcription'));
		expect(modelsWithout('dyu', [model('whisper-large-v3-turbo')])).toHaveLength(1);
		// Not the online models said to read any language: they may not know this one.
		expect(modelsNaming('dyu', speech)).toEqual(['Omnilingual ASR 1B']);
		expect(modelsNaming('tlh', speech)).toEqual([]);
	});

	it('names the transcription models that take one language, or only two-letter codes', () => {
		const chosen = [
			model('gpt-transcribe'),
			model('voxtral-mini-transcribe-3-0'),
			model('whisper-base')
		];
		expect(modelsTakingOne(1, chosen)).toEqual([]);
		expect(modelsTakingOne(2, chosen)).toEqual([
			model('voxtral-mini-transcribe-3-0')?.name,
			model('whisper-base')?.name
		]);
		// Voxtral 3 takes a language with timestamps and speakers too.
		expect(modelsWithoutTimes(chosen)).toEqual([]);
		expect(modelsNeedingTwoLetters('fr', chosen)).toEqual([]);
		expect(modelsNeedingTwoLetters('mos', chosen)).toEqual([
			model('gpt-transcribe')?.name,
			model('voxtral-mini-transcribe-3-0')?.name
		]);
		// A longer code the catalogue lists is passed on; Voxtral lists none.
		expect(modelsNeedingTwoLetters('yue', chosen)).toEqual([
			model('voxtral-mini-transcribe-3-0')?.name
		]);
		expect(modelsTakingOne(3, [model('gemini-3.5-transcribe')])).toEqual([]);
	});

	it('sorts by name and finds a language by name without accents, English name or code', () => {
		const langs: LanguageInfo[] = [
			{ code: 'mos', name: 'Mooré' },
			{ code: 'fr', name: 'French' },
			{ code: 'ar', name: 'Arabic' }
		];
		const fr = (l: LanguageInfo) => ({ mos: 'mooré', fr: 'français', ar: 'arabe' })[l.code] ?? '';
		setLocale('fr');
		expect(findLanguages(langs, '', fr).map((l) => l.code)).toEqual(['ar', 'fr', 'mos']);
		expect(findLanguages(langs, 'moore', fr).map((l) => l.code)).toEqual(['mos']);
		expect(findLanguages(langs, 'French', fr).map((l) => l.code)).toEqual(['fr']);
		expect(findLanguages(langs, 'AR', fr).map((l) => l.code)).toEqual(['ar']);
		setLocale('en');
	});

	it('says why Start waits on the languages, naming the model that cannot detect them', () => {
		setLocale('en');
		const tesseract = [model('tesseract-5')];
		const none = { needed: false, chosen: [], missing: [] };
		// Detected, by a model that can: nothing to say.
		expect(languageBlocker(catalog, [model('gemini-3.8-flash')], none)).toBeNull();
		// Tesseract with no language chosen, then with one whose data is not downloaded.
		expect(languageBlocker(catalog, tesseract, none)).toBe(
			'Tesseract 5 does not detect the language: choose the languages of the documents.'
		);
		expect(
			languageBlocker(catalog, tesseract, { needed: false, chosen: ['ar'], missing: ['ar'] })
		).toBe(
			'Language data not yet on this computer: Arabic. Download it once in Settings, then start.'
		);
		expect(
			languageBlocker(catalog, tesseract, { needed: false, chosen: ['fr'], missing: [] })
		).toBeNull();
		// A translation without the language it translates into.
		expect(languageBlocker(catalog, [model('gemini-3.8-flash')], { ...none, needed: true })).toBe(
			'Choose the language to translate into.'
		);
		// In French, with its no-break space before the colon.
		setLocale('fr');
		expect(languageBlocker(catalog, tesseract, none)).toMatch(
			/^Tesseract 5 ne détecte pas la langue\s: choisissez les langues des documents\.$/
		);
		setLocale('en');
	});
});
