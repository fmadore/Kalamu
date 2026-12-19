import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { Catalog } from './bindings/Catalog.js';
import type { ModelInfo } from './bindings/ModelInfo.js';
import type { ProjectSummary } from './bindings/ProjectSummary.js';
import type { ProviderInfo } from './bindings/ProviderInfo.js';
import { catalogFor, isKept, onThisComputer } from './keptHere.js';

const bundled = JSON.parse(readFileSync('crates/catalog/catalog.json', 'utf8')) as Catalog;

function server(id: string, host: string, here: boolean): ProviderInfo {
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
			dialect: 'ollama'
		}
	};
}

const anyModel = bundled.models[0];
const modelOf = (provider: string): ModelInfo => ({ ...anyModel, id: `${provider}-m`, provider });

const catalog: Catalog = {
	...bundled,
	providers: [
		...bundled.providers,
		server('own-here', 'localhost', true),
		server('own-lab', '192.168.1.20', false)
	],
	models: [...bundled.models, modelOf('own-here'), modelOf('own-lab')]
};

function summary(id: string, kept: boolean): ProjectSummary {
	return {
		project: {
			id,
			name: id,
			description: '',
			archived: false,
			source_defaults: {},
			kept_here: kept ? 1_700_000_000_000 : undefined,
			created_at: 0,
			updated_at: 0
		},
		documents: 0,
		collections: 0,
		jobs: 0
	};
}

describe('a project kept on this computer', () => {
	it('is told from the list of projects', () => {
		const projects = [summary('a', true), summary('b', false)];
		expect(isKept(projects, 'a')).toBe(true);
		expect(isKept(projects, 'b')).toBe(false);
		expect(isKept(projects, 'c')).toBe(false);
		expect(isKept(projects, undefined)).toBe(false);
	});

	it('is offered only the engines on this computer and their models', () => {
		const here = onThisComputer(catalog);
		const providers = here.providers.map((p) => p.id);
		expect(providers).toContain('tesseract');
		expect(providers).toContain('own-here');
		expect(providers).not.toContain('own-lab');
		expect(providers).not.toContain('gemini');
		expect(providers).not.toContain('anthropic');
		expect(here.models.every((m) => providers.includes(m.provider))).toBe(true);
		expect(here.models.some((m) => m.provider === 'own-here')).toBe(true);
		expect(here.models.some((m) => m.provider === 'gemini')).toBe(false);
	});

	it('leaves an open project’s choices as they were', () => {
		expect(catalogFor(catalog, false)).toBe(catalog);
		expect(catalogFor(catalog, true).providers.length).toBeLessThan(catalog.providers.length);
	});
});
