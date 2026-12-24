// French sets a space that never breaks before `: ; ? !` and inside « ». The copy is written with
// ordinary spaces; this puts the right ones in, in every sentence of a page's words.

export function french<T>(value: T): T {
	if (typeof value === 'string') {
		return value
			.replace(/ (?=[:;?!»%$€](?:\W|$))/g, '\u00a0')
			.replace(/« /g, '«\u00a0')
			.replace(/(\d) (?=\d{3}\b)/g, '$1\u202f') as T;
	}
	if (typeof value === 'function') {
		const call = value as (...given: unknown[]) => unknown;
		return ((...given: unknown[]) => french(call(...given))) as T;
	}
	if (Array.isArray(value)) return value.map(french) as T;
	if (value && typeof value === 'object') {
		return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, french(v)])) as T;
	}
	return value;
}
