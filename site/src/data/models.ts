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
