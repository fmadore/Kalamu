// Keep and Set aside for the browser preview, as Rust gives and reads them
// (`kalamu_projects::decided`, its words `crates/shell/src/decided.rs`'s): one decision tag left on a
// document, whatever language the others were given in. Development builds only: the app asks
// Rust (`decide_documents`).

import type { Decide } from '../bindings/Decide.js';
import type { TagDecision } from '../bindings/TagDecision.js';

/** Keep and Set aside in each interface language, as `DECISION_TAGS` holds them. */
const WORDS: Record<string, [string, string]> = {
	en: ['Kept', 'Set aside'],
	fr: ['Gardé', 'Écarté'],
	de: ['Behalten', 'Zurückgestellt']
};

const key = (tag: string) => tag.trim().split(/\s+/).join(' ').toLowerCase();
const KEEP = new Set(Object.values(WORDS).map(([k]) => key(k)));
const ASIDE = new Set(Object.values(WORDS).map(([, a]) => key(a)));

/** The decision `tags` carry. */
export function decisionOfTags(tags: string[]): TagDecision | null {
	const kept = tags.some((t) => KEEP.has(key(t)));
	const aside = tags.some((t) => ASIDE.has(key(t)));
	if (kept && aside) return 'both';
	return kept ? 'keep' : aside ? 'set_aside' : null;
}

/** A document's tags after `decision`, given in `language`'s words, and what changed. */
export function decideTags(
	tags: string[],
	decision: Decide,
	language: string,
	spelled: (word: string) => string
): { tags: string[]; given: string | null; off: string[] } {
	const [keep, aside] = WORDS[language] ?? WORDS.en;
	const given = decision === 'clear' ? null : spelled(decision === 'keep' ? keep : aside);
	const off = tags.filter(
		(t) => (KEEP.has(key(t)) || ASIDE.has(key(t))) && (!given || key(t) !== key(given))
	);
	let left = tags.filter((t) => !off.includes(t));
	if (given && !left.some((t) => key(t) === key(given)))
		left = [...left, given].sort((x, y) => x.localeCompare(y));
	return { tags: left, given, off };
}
