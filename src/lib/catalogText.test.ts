import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { Catalog } from './bindings/Catalog.js';
import type { ProviderInfo } from './bindings/ProviderInfo.js';
import { costsNothing } from './catalogText.js';

const bundled = JSON.parse(readFileSync('crates/catalog/catalog.json', 'utf8')) as Catalog;

function server(id: string, here: boolean): ProviderInfo {
	const host = here ? 'localhost' : '192.168.1.20';
	return {
		id,
		name: id,
		key_url: '',
		key_prefix: null,
		local: false,
		own: {
			address: `http://${host}:11434`,
			host,
			this_computer: here,
			another_computer: false,
			key: false,
			dialect: 'ollama',
			asked_in_passing: false
		}
	};
}

const catalog: Catalog = {
	...bundled,
	providers: [...bundled.providers, server('own-here', true), server('own-lab', false)]
};
const unpriced = {
	pricing: {
		input_per_mtok: null,
		output_per_mtok: null,
		per_minute: null,
		per_page: null,
		note: null
	}
};
const priced = { pricing: { ...unpriced.pricing, input_per_mtok: 0.1, output_per_mtok: 0.4 } };

describe('costsNothing', () => {
	it('is a model on this computer given no price, and no other', () => {
		expect(costsNothing(catalog, 'own-here', unpriced)).toBe(true);
		// A price typed for a server's model is kept, on this computer too.
		expect(costsNothing(catalog, 'own-here', priced)).toBe(false);
		// A server on the network may cost something, though no price is known.
		expect(costsNothing(catalog, 'own-lab', unpriced)).toBe(false);
		const cloud = bundled.models.find((m) => m.provider === 'gemini');
		expect(costsNothing(catalog, 'gemini', cloud)).toBe(false);
	});
});
