import { beforeEach, describe, expect, it, vi } from 'vitest';

import type { FoundServer } from './bindings/FoundServer.js';
import type { OwnServer } from './bindings/OwnServer.js';
import { en } from './i18n/index.js';
import { trialReasons } from './servers.js';

// The app's answers: the servers saved, what each holds now, and a job's set-ups. Outside the
// desktop app the question is `window.confirm`; Settings is opened through `go`.
const app = vi.hoisted(() => ({
	servers: [] as OwnServer[],
	now: {} as Record<string, FoundServer | 'down'>,
	/** The searches for a server that would be waited for, for minutes. */
	waits: [] as unknown[],
	/** The servers asked what they hold. */
	reached: [] as string[],
	asked: [] as string[],
	answer: true,
	went: [] as unknown[]
}));
vi.mock('./tauri.js', () => ({
	isTauri: () => false,
	api: {
		listServers: async () => app.servers,
		findServer: async (address: string, ...rest: unknown[]) => {
			if (rest[4]) app.waits.push(rest[4]);
			app.reached.push(address);
			const found = app.now[address];
			if (!found || found === 'down') throw { id: 'server.unreachable' };
			return found;
		},
		getJob: async () => ({
			setups: [{ provider: 'own-1', model: 'gemma3:4b', merge: null }]
		})
	}
}));
vi.mock('./nav.svelte.js', () => ({
	go: (view: unknown) => app.went.push(view)
}));

const { changedModels, mayResumeChanged, mayUseChanged, usedBy } =
	await import('./changedModels.js');

function saved(id: string, name: string, address: string, digest?: string): OwnServer {
	return {
		id,
		name,
		address,
		dialect: 'ollama',
		key: false,
		at_once: 1,
		models: [
			{
				id: 'gemma3:4b',
				reads_pages: true,
				fills_forms: true,
				context: 16_384,
				max_output: 4_096,
				image_max_side: 2_048,
				think: null,
				...(digest ? { digest } : {})
			}
		]
	} as OwnServer;
}

function holding(address: string, digest: string | null): FoundServer {
	return {
		dialect: 'ollama',
		address,
		version: '0.40.21',
		host: 'localhost',
		this_computer: true,
		models: [{ id: 'gemma3:4b', ...(digest ? { digest } : {}) }]
	} as unknown as FoundServer;
}

beforeEach(() => {
	app.servers = [saved('own-1', 'Office Mac', 'http://localhost:11434', 'aa')];
	app.now = { 'http://localhost:11434': holding('http://localhost:11434', 'aa') };
	app.waits = [];
	app.reached = [];
	app.asked = [];
	app.answer = true;
	app.went = [];
	vi.stubGlobal('window', {
		confirm: (message: string) => {
			app.asked.push(message);
			return app.answer;
		}
	});
});

const used = [{ provider: 'own-1', model: 'gemma3:4b' }];

describe('a model changed on its server since its trial', () => {
	it('is found only when both digests are known and differ', async () => {
		expect(await changedModels(used)).toEqual([]);
		app.now['http://localhost:11434'] = holding('http://localhost:11434', 'bb');
		const changed = await changedModels(used);
		expect(changed.map((c) => [c.server.name, c.model])).toEqual([['Office Mac', 'gemma3:4b']]);
		// A server that gives no digest, or does not answer, says nothing.
		app.now['http://localhost:11434'] = holding('http://localhost:11434', null);
		expect(await changedModels(used)).toEqual([]);
		app.now['http://localhost:11434'] = 'down';
		expect(await changedModels(used)).toEqual([]);
		// A model the job does not use is not asked about.
		app.now['http://localhost:11434'] = holding('http://localhost:11434', 'bb');
		expect(await changedModels([{ provider: 'own-1', model: 'other' }])).toEqual([]);
		// A job waits for this question: a server that has to start does not hold it back.
		expect(app.waits).toEqual([]);
	});

	it('is asked only of a server that can tell, and that may be asked', async () => {
		// An OpenAI-style server gives no digest at the trial: nothing to compare, nothing asked.
		app.servers = [
			saved('own-1', 'Office Mac', 'http://localhost:11434', 'aa'),
			saved('own-2', 'RunPod', 'https://api.runpod.ai/v2/abc/openai/v1'),
			saved('own-3', 'Rented Ollama', 'https://ollama.example', 'aa')
		];
		const all = app.servers.map((s) => ({ provider: s.id, model: 'gemma3:4b' }));
		await changedModels(all);
		expect(app.reached).toEqual(['http://localhost:11434', 'https://ollama.example']);
		// A job's page opened to read it wakes no server that is paid for while it runs.
		app.reached = [];
		await changedModels(all, (server) => server.id !== 'own-3');
		expect(app.reached).toEqual(['http://localhost:11434']);
	});

	it('is said before a job starts, which goes on when the researcher agrees', async () => {
		expect(await mayUseChanged(used)).toBe(true);
		expect(app.asked).toEqual([]);
		app.now['http://localhost:11434'] = holding('http://localhost:11434', 'bb');
		expect(await mayUseChanged(used)).toBe(true);
		expect(app.asked[0]).toContain('“gemma3:4b” on “Office Mac” changed on the server');
		expect(app.went).toEqual([]);
	});

	it('opens Ollama and other servers when the researcher would try it first', async () => {
		app.now['http://localhost:11434'] = holding('http://localhost:11434', 'bb');
		app.answer = false;
		expect(await mayResumeChanged('job-1')).toBe(false);
		expect(app.went).toEqual([{ name: 'settings', tab: 'servers' }]);
	});

	it('counts the step that combines a job’s pages', () => {
		expect(
			usedBy([
				{ provider: 'a', model: 'm' },
				{ provider: 'b', model: 'n', merge: { provider: 'own-1', model: 'gemma3:4b' } }
			])
		).toEqual([
			{ provider: 'a', model: 'm' },
			{ provider: 'b', model: 'n' },
			{ provider: 'own-1', model: 'gemma3:4b' }
		]);
	});
});

describe('a trial’s reasons', () => {
	it('are worded, a code this version does not know left out', () => {
		expect(
			trialReasons(en, {
				reasons: [
					{ code: 'no_pictures', words: null },
					{ code: 'form_wrong', words: 'Bamako' },
					{ code: 'from_a_later_version', words: null }
				]
			})
		).toEqual([
			'Its server says this model reads no pictures.',
			'It did not fill the form right; it answered: “Bamako”'
		]);
		expect(trialReasons(en, {})).toEqual([]);
	});

	it('say what a model made for reading pages did not do', () => {
		expect(
			trialReasons(en, {
				reasons: [
					{ code: 'text_failed', words: 'no text' },
					{ code: 'page_failed', words: 'the connection was lost' }
				]
			})
		).toEqual([
			'It did not answer the text question (no text), but it reads pages.',
			'It could not read the trial’s page block by block, to say where its text sits: the connection was lost'
		]);
	});
});
