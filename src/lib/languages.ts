// Which languages New job offers, in what order, and how a typed search finds them. Kept out of
// the components so it can be tested on its own.

import type { Catalog } from './bindings/Catalog.js';
import type { LanguageInfo } from './bindings/LanguageInfo.js';
import type { ModelInfo } from './bindings/ModelInfo.js';
import { languageName, listNames, messages, readerOrder } from './i18n/index.js';

/** Mistral OCR reads any language and takes none; a missing flag means the model takes one. */
export function takesLanguage(model: ModelInfo | undefined): boolean {
	return model?.takes_language !== false;
}

/**
 * The languages every chosen model can use. Models that read any language leave the whole
 * catalogue, but for what only a model naming it reads (Hebrew in older print); a model with
 * its own list (Whisper) narrows it.
 */
export function offeredLanguages(
	catalog: Catalog,
	models: (ModelInfo | undefined)[]
): LanguageInfo[] {
	const lists = models.flatMap((m) =>
		m && takesLanguage(m) && Array.isArray(m.languages) ? [m.languages] : []
	);
	if (lists.length === 0) return catalog.languages.filter((l) => !l.named_only);
	const [first, ...rest] = lists;
	const codes = first.filter((code) => rest.every((list) => list.includes(code)));
	return codes.map(
		(code) => catalog.languages.find((l) => l.code === code) ?? { code, name: code }
	);
}

/** A language's name in the interface language, or the catalogue's when the system has none. */
export function languageLabel(catalog: Catalog, code: string): string {
	return languageName(code, catalog.languages.find((l) => l.code === code)?.name);
}

/** The chosen models that cannot use a language, by name. */
export function modelsWithout(code: string, models: (ModelInfo | undefined)[]): string[] {
	return models.flatMap((m) =>
		m && takesLanguage(m) && Array.isArray(m.languages) && !m.languages.includes(code)
			? [m.name]
			: []
	);
}

/** The models of `offered` that name a language among theirs: what to choose for one the chosen
 * models cannot use. A model said to read any language is not named, for it may not. */
export function modelsNaming(code: string, offered: ModelInfo[]): string[] {
	return names(offered.filter((m) => Array.isArray(m.languages) && m.languages.includes(code)));
}

/** The chosen models whose API takes fewer of the chosen languages than were chosen, by name. */
export function modelsTakingOne(count: number, models: (ModelInfo | undefined)[]): string[] {
	return names(
		models.filter(
			(m) => m && takesLanguage(m) && count > 1 && (m.language_hints ?? 'several') !== 'several'
		)
	);
}

/** The chosen models that cannot detect the language (Tesseract), by name: a language must be
 * chosen for them. */
export function modelsNotDetecting(models: (ModelInfo | undefined)[]): string[] {
	return names(models.filter((m) => m && takesLanguage(m) && m.detects_language === false));
}

/**
 * Why the languages keep Start off, or null when they do not: a translation without the language
 * it translates into; a model that cannot detect the language (Tesseract) without the languages
 * of the documents, or with some whose data is not downloaded (`missing`, as codes). `chosen` is
 * empty while the language is detected. Said under Start, as the language step says it.
 */
export function languageBlocker(
	catalog: Catalog,
	models: (ModelInfo | undefined)[],
	{ needed, chosen, missing }: { needed: boolean; chosen: string[]; missing: string[] }
): string | null {
	const m = messages();
	if (needed && chosen.length === 0) return m.error['job.no_language'];
	const notDetecting = modelsNotDetecting(models);
	if (notDetecting.length === 0) return null;
	if (chosen.length === 0) return m.newJob.languageNotDetected(listNames(notDetecting));
	if (missing.length > 0) {
		return m.newJob.languageDataMissing(
			listNames(missing.map((code) => languageLabel(catalog, code)))
		);
	}
	return null;
}

/** The chosen models that use a chosen language only without speakers or timestamps. */
export function modelsWithoutTimes(models: (ModelInfo | undefined)[]): string[] {
	return names(models.filter((m) => m?.language_hints === 'one_without_timestamps'));
}

/**
 * The chosen models that cannot be told a language, for want of a two-letter code or another
 * the catalogue says their API takes.
 */
export function modelsNeedingTwoLetters(code: string, models: (ModelInfo | undefined)[]): string[] {
	if (code.length === 2) return [];
	return names(models.filter((m) => m?.two_letter_codes && !m.language_codes?.includes(code)));
}

function names(models: (ModelInfo | undefined)[]): string[] {
	return [...new Set(models.flatMap((m) => (m ? [m.name] : [])))];
}

/** Lower case without accents, so "moore" finds "Mooré" and "e" finds "É". */
export function searchKey(text: string): string {
	return text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
}

/**
 * Languages sorted by their name in the interface language, filtered by a typed search that
 * matches that name, the English name or the code.
 */
export function findLanguages(
	languages: LanguageInfo[],
	query: string,
	name: (l: LanguageInfo) => string
): LanguageInfo[] {
	const q = searchKey(query.trim());
	const collator = readerOrder({ sensitivity: 'base' });
	return languages
		.filter(
			(l) =>
				q === '' ||
				searchKey(name(l)).includes(q) ||
				searchKey(l.name).includes(q) ||
				l.code.toLowerCase() === q
		)
		.sort((a, b) => collator.compare(name(a), name(b)));
}
