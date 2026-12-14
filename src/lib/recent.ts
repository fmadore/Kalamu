// A map that keeps only the entries used most recently: past its size, the one used longest ago
// goes. For what a long session would otherwise keep for good, such as pages' thumbnails.

export class Recent<K, V> {
	readonly #most: number;
	// A Map iterates in the order its keys were set: an entry read is set again, so the first
	// key is always the one used longest ago.
	readonly #entries = new Map<K, V>();

	constructor(most: number) {
		this.#most = Math.max(1, Math.floor(most));
	}

	get size(): number {
		return this.#entries.size;
	}

	/** The value kept for `key`, now the most recently used; undefined when none is. */
	get(key: K): V | undefined {
		if (!this.#entries.has(key)) return undefined;
		const value = this.#entries.get(key) as V;
		this.#entries.delete(key);
		this.#entries.set(key, value);
		return value;
	}

	/** Keeps `value` for `key`, the most recently used; the one used longest ago goes past the
	 * size. */
	set(key: K, value: V): void {
		this.#entries.delete(key);
		this.#entries.set(key, value);
		while (this.#entries.size > this.#most) {
			const oldest = this.#entries.keys().next();
			if (oldest.done) break;
			this.#entries.delete(oldest.value);
		}
	}
}
