// `?letters`: the bulletin's second page with words in letters of another alphabet, to see them
// named above the text. The first model writes the middle of "Bamako" in Cyrillic letters, which
// look the same, and an Arabic figure for a 2; the second only the figure.

import type { OtherLetters } from '../bindings/OtherLetters.js';

/** Whether the preview shows the page with these words. */
export const withLetters =
	typeof location !== 'undefined' && new URLSearchParams(location.search).has('letters');

const MIXED = 'Bамаkо';

/** The page as the first model reads it. */
export const LETTERS_PAGE = `La réunion tenue le ۲ mai à la mosquée de ${MIXED} a rassemblé plus de deux cents fidèles autour de l'imam.`;

/** The same page as the second model reads it. */
export const LETTERS_OTHERWISE = LETTERS_PAGE.replace(MIXED, 'Bamako');

/** The words of `text` that hold such letters, as the engine names them: none once the page is
 * marked reviewed. */
export function otherLettersOf(text: string | null | undefined, reviewed: boolean): OtherLetters[] {
	if (!withLetters || reviewed) return [];
	const known: OtherLetters[] = [
		{ alphabet: 'arabic', words: ['۲'], more: 0 },
		{ alphabet: 'cyrillic', words: [MIXED], more: 0 }
	];
	return known.filter(({ words }) => words.some((word) => text?.includes(word)));
}
