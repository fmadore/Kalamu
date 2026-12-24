// The models and their prices, from the list the app itself reads (crates/catalog/catalog.json):
// a price here is the one New job estimates with.

import catalog from '../../../crates/catalog/catalog.json';
import type { Language } from '../paths.ts';

export type Model = (typeof catalog.models)[number];

/** The day the prices were last checked against the providers' lists. */
export const CHECKED = new Date(`${catalog.updated}T00:00:00Z`);

export function model(id: string): Model {
	const found = catalog.models.find((m) => m.id === id);
	if (!found) throw new Error(`The catalogue has no model ${id}: choose another example.`);
	return found;
}

interface Said {
	description: string;
	summary: string;
	/** What an offline model is good at, as *Settings › Offline models* says it. */
	good_for?: string;
}

/** What the app says of a model, in its interface's language. */
export function said(m: object, language: Language): Said {
	return language === 'fr' ? (m as { translations: { fr: Said } }).translations.fr : (m as Said);
}

/** Whether a model runs on the researcher's computer: nothing is sent, nothing is paid. */
export const isLocal = (m: { provider: string }): boolean =>
	'local' in catalog.providers.find((p) => p.id === m.provider)!;

/** What a model weighs to download, as its summary ends. */
export const sizeOf = (m: object, language: Language): string | undefined =>
	/([\d.,]+\s[MG][Bo])\.$/.exec(said(m, language).summary)?.[1];

/** One sentence on what a model suits, with the size of one to download. */
export function suits(m: Model, language: Language): string {
	const { summary, good_for } = said(m, language);
	if (!good_for) return summary;
	const size = sizeOf(m, language);
	return `${good_for[0]!.toUpperCase()}${good_for.slice(1)}${size ? ` ${size}.` : ''}`;
}

export function dollars(amount: number, language: Language): string {
	const digits = amount >= 0.1 || amount === 0 ? 2 : amount >= 0.01 ? 3 : 4;
	const number = amount.toLocaleString(language === 'fr' ? 'fr-FR' : 'en-US', {
		minimumFractionDigits: 2,
		maximumFractionDigits: digits
	});
	return language === 'fr' ? `${number} $` : `$${number}`;
}

export function day(date: Date, language: Language): string {
	return date.toLocaleDateString(language === 'fr' ? 'fr-FR' : 'en-GB', {
		day: 'numeric',
		month: 'long',
		year: 'numeric',
		timeZone: 'UTC'
	});
}
