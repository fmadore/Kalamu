// HTML's entities as the characters they name, in the tables a model writes: by the rule the
// exported files follow (`crates/core/src/entities.rs`).

/** Some words, or an entity (`&amp;`) with the character it names; words name none. */
export interface Lettered {
	text: string;
	stands: string | null;
}

const NAMED: Record<string, string> = {
	amp: '&',
	lt: '<',
	gt: '>',
	quot: '"',
	apos: "'",
	nbsp: ' '
};

/** The character an entity's number names, when it names one. */
function numbered(code: number): string | null {
	const none = code > 0x10ffff || (code >= 0xd800 && code <= 0xdfff);
	return none ? null : String.fromCodePoint(code);
}

/** `words` cut at their entities. */
export function lettered(words: string): Lettered[] {
	const out: Lettered[] = [];
	let from = 0;
	const entity = /&(?:([a-z]+)|#(\d{1,7})|#[xX]([\da-fA-F]{1,6}));/g;
	for (const found of words.matchAll(entity)) {
		const [whole, name, number, hex] = found;
		const stands = name
			? (NAMED[name] ?? null)
			: numbered(number ? Number(number) : parseInt(hex, 16));
		if (stands === null) continue;
		if (found.index > from) out.push({ text: words.slice(from, found.index), stands: null });
		out.push({ text: whole, stands });
		from = found.index + whole.length;
	}
	if (from < words.length) out.push({ text: words.slice(from), stands: null });
	return out;
}

/** `words` with their entities as the characters they name. */
export function decoded(words: string): string {
	return lettered(words)
		.map(({ text, stands }) => stands ?? text)
		.join('');
}
