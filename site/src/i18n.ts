// The interface's own words, read from the app's catalogs (src/lib/i18n), so that a label shown
// here is the label a researcher meets in Kalamu.

import { en } from '../../src/lib/i18n/en/index.ts';
import { fr } from '../../src/lib/i18n/fr/index.ts';
import type { Language } from './paths.ts';

export type AppWords = typeof en;

const catalogs: Record<Language, AppWords> = { en, fr: fr as AppWords };

export function appWords(language: Language): AppWords {
	return catalogs[language];
}
