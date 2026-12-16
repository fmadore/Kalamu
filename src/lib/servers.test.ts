import { readFileSync } from 'node:fs';
import { afterEach, describe, expect, it } from 'vitest';
import type { Catalog } from './bindings/Catalog.js';
import type { FoundServer } from './bindings/FoundServer.js';
import type { OwnServer } from './bindings/OwnServer.js';
import type { ProviderInfo } from './bindings/ProviderInfo.js';
import { staysHere } from './catalogText.js';
import { en, setLocale } from './i18n/index.js';
import { fr } from './i18n/fr/index.js';
import {
	IMAGE_SIDES,
	MOST_AT_ONCE,
	aboutWords,
	didSomething,
	embedsOnly,
	apartWords,
	changedModel,
	changedOnServer,
	consentMessage,
	draftOfSaved,
	forWork,
	foundWords,
	keptModel,
	limitsProblem,
	modelDraft,
	offeredFor,
	trialModel,
	priceOf,
	raiseContext,
	withRaise,
	sameAddress,
	serverDraft,
	serverSummary,
	sideProblem,
	sizeWords,
	trainedWords,
	typedHere,
	typedUnencrypted,
	unencrypted,
	MEMORY_GB,
	memoryProblem,
	whereWords
} from './servers.js';

const bundled = JSON.parse(readFileSync('crates/catalog/catalog.json', 'utf8')) as Catalog;

function server(id: string, name: string, host: string, here: boolean): ProviderInfo {
	return {
		id,
		name,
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

const catalog: Catalog = {
	...bundled,
	providers: [
		...bundled.providers,
		server('own-0000000a', 'Desk', 'localhost', true),
		server('own-0000000b', 'Lab', '192.168.1.20', false)
	]
};

const found: FoundServer = {
	dialect: 'ollama',
	address: 'http://192.168.1.20:11434',
	version: '0.40.18',
	host: '192.168.1.20',
	this_computer: false,
	address_here: false,
	another_computer: false,
	models: []
};

const saved: OwnServer = {
	id: 'own-0000000b',
	name: 'Lab',
	address: 'http://192.168.1.20:11434',
	dialect: 'ollama',
	key: true,
	at_once: 2,
	models: [
		{
			id: 'gemma3:12b',
			reads_pages: true,
			fills_forms: true,
			transcribes_audio: false,
			context: 32768,
			max_output: 8192,
			input_per_mtok: 0.1,
			tried_at: '2026-11-26',
			think: null,
			image_max_side: 1600
		},
		{
			id: 'llama3.1:8b',
			reads_pages: false,
			fills_forms: true,
			transcribes_audio: false,
			context: 16384,
			max_output: 4096,
			think: false,
			image_max_side: 2048
		}
	],
	another_computer: false
};

afterEach(() => setLocale('en'));

describe('where a provider’s files go', () => {
	it('stays on this computer for an engine inside Kalamu and a server here, never otherwise', () => {
		expect(staysHere(catalog, 'tesseract')).toBe(true);
		expect(staysHere(catalog, 'own-0000000a')).toBe(true);
		expect(staysHere(catalog, 'own-0000000b')).toBe(false);
		expect(staysHere(catalog, 'anthropic')).toBe(false);
		expect(staysHere(catalog, 'unknown')).toBe(false);
		expect(staysHere(null, 'tesseract')).toBe(false);
	});

	it('names what a server is and where it is', () => {
		expect(foundWords(en, found)).toBe('Ollama 0.40.18, on the network at 192.168.1.20.');
		expect(
			foundWords(en, {
				...found,
				dialect: 'open_ai',
				version: null,
				this_computer: true,
				address_here: true
			})
		).toBe('An OpenAI-style server, on this computer.');
		expect(serverSummary(en, catalog.providers.at(-2)!.own!)).toBe('Ollama on this computer');
		expect(serverSummary(fr, catalog.providers.at(-1)!.own!)).toContain('sur le réseau');
	});

	it('warns of plain http only for another computer', () => {
		expect(unencrypted(found)).toBe(true);
		expect(unencrypted({ ...found, address: 'https://uni.example/v1' })).toBe(false);
		expect(unencrypted({ address: 'http://localhost:11434', address_here: true })).toBe(false);
	});

	it('offers the box only for an address on this computer by its host, whatever its port', () => {
		expect(typedHere('http://localhost:11435')).toBe(true);
		expect(typedHere(' http://127.0.0.1:11434/ ')).toBe(true);
		expect(typedHere('http://[::1]:11434')).toBe(true);
		expect(typedHere('http://192.168.1.20:11434')).toBe(false);
		expect(typedHere('https://uni.example/v1')).toBe(false);
		expect(typedHere('localhost:11434')).toBe(false);
	});

	it('says a server through a tunnel is on another computer, never at its localhost host', () => {
		const tunnel = { this_computer: false, host: 'localhost', another_computer: true };
		expect(whereWords(en, tunnel)).toBe(en.servers.anotherComputerWhere);
		expect(whereWords(en, { ...tunnel, another_computer: false })).toContain('network');
		expect(serverSummary(en, { ...tunnel, dialect: 'ollama' })).toBe('Ollama on another computer');
	});

	it('warns of plain http as the address is typed, before anything is sent', () => {
		expect(typedUnencrypted('http://192.168.1.20:11434')).toBe(true);
		expect(typedUnencrypted(' HTTP://Uni.example/v1 ')).toBe(true);
		expect(typedUnencrypted('http://user@llm.example:8080/v1')).toBe(true);
		expect(typedUnencrypted('https://uni.example/v1')).toBe(false);
		expect(typedUnencrypted('http://localhost:11434')).toBe(false);
		expect(typedUnencrypted('http://LOCALHOST.:11434')).toBe(false);
		expect(typedUnencrypted('http://127.0.0.1:8080')).toBe(false);
		expect(typedUnencrypted('http://[::1]:8080')).toBe(false);
		expect(typedUnencrypted('http://')).toBe(false);
		expect(typedUnencrypted('')).toBe(false);
	});

	it('takes an address for the same one as the shell does for a saved key', () => {
		expect(sameAddress('https://LLM.uni.example/v1/', 'https://llm.uni.example/v1')).toBe(true);
		expect(sameAddress('https://llm.uni.example/v1', 'https://elsewhere.example/v1')).toBe(false);
	});
});

describe('the consent asked', () => {
	it('keeps the providers’ sentence as it was when no server is among them', () => {
		const { title, message } = consentMessage(['anthropic'], catalog, en, 'POLICY');
		expect(title).toBe(en.consent.title);
		expect(message).toBe(en.consent.ask('Anthropic Claude', 'POLICY'));
	});

	it('says a server on the network is run by someone under their own rules, named and placed', () => {
		const { title, message } = consentMessage(['own-0000000b'], catalog, en, 'POLICY');
		expect(title).toBe(en.consent.titleServer);
		expect(message).toContain('the server “Lab” at 192.168.1.20');
		expect(message).toContain('their own rules');
		expect(message).not.toContain('under your own account and API key');
	});

	it('reads right for a mix of providers and servers', () => {
		setLocale('en');
		const { title, message } = consentMessage(['anthropic', 'own-0000000b'], catalog, en, 'P');
		expect(title).toBe(en.consent.titleBoth);
		expect(message).toContain('Anthropic Claude, and to the server “Lab” at 192.168.1.20');
		expect(message).toContain('under your own account and API key');
		const french = consentMessage(['own-0000000b'], catalog, fr, 'P').message;
		expect(french).toContain('vos fichiers au serveur «\u00a0Lab\u00a0» à l’adresse 192.168.1.20');
	});
});

describe('a server saved', () => {
	it('keeps a model’s stored trial only for the server changed, at the same address and dialect', () => {
		expect(keptModel(saved, found, 'gemma3:12b')?.reads_pages).toBe(true);
		expect(keptModel(saved, found, 'qwen3-vl:8b')).toBeUndefined();
		expect(keptModel(null, found, 'gemma3:12b')).toBeUndefined();
		expect(
			keptModel(saved, { ...found, address: 'http://192.168.1.21:11434' }, 'gemma3:12b')
		).toBeUndefined();
		expect(keptModel(saved, { ...found, dialect: 'open_ai' }, 'gemma3:12b')).toBeUndefined();
	});

	it('tries again a model whose digest on the server is not its trial’s', () => {
		const withDigest: OwnServer = {
			...saved,
			models: saved.models.map((o) => ({ ...o, digest: `sha256:${o.id}` }))
		};
		const model = (id: string, digest: string | null): FoundServer['models'][number] => ({
			id,
			vision: null,
			audio: null,
			trained_context: null,
			elsewhere: null,
			size_bytes: null,
			digest,
			think: null,
			think_values: [],
			embeds: false,
			vector_length: null,
			parameter_size: null,
			quantisation: null,
			apart: null,
			context: 32768,
			max_output: 8192,
			image_max_side: 2048,
			added: true,
			loaded: null
		});
		const now = (digest: string | null): FoundServer => ({
			...found,
			models: [model('gemma3:12b', digest), model('llama3.1:8b', 'sha256:llama3.1:8b')]
		});
		// The same model: kept.
		expect(keptModel(withDigest, now('sha256:gemma3:12b'), 'gemma3:12b')).toBeDefined();
		expect(changedModel(withDigest, now('sha256:gemma3:12b'), 'gemma3:12b')).toBeUndefined();
		// Another model under the name: not kept, and said to have changed since its trial.
		expect(keptModel(withDigest, now('sha256:other'), 'gemma3:12b')).toBeUndefined();
		expect(changedModel(withDigest, now('sha256:other'), 'gemma3:12b')?.tried_at).toBe(
			'2026-11-26'
		);
		expect(keptModel(withDigest, now('sha256:other'), 'llama3.1:8b')).toBeDefined();
		// A digest unknown on either side says nothing of a change.
		expect(keptModel(withDigest, now(null), 'gemma3:12b')).toBeDefined();
		expect(keptModel(saved, now('sha256:other'), 'gemma3:12b')).toBeDefined();
		expect(changedOnServer({ digest: 'a' }, { digest: 'b' })).toBe(true);
		expect(changedOnServer({ digest: 'a' }, { digest: 'a' })).toBe(false);
		expect(changedOnServer({}, { digest: 'b' })).toBe(false);
		expect(changedOnServer({ digest: 'a' }, undefined)).toBe(false);
		// Elsewhere, the stored trials do not hold at all.
		expect(
			changedModel(
				withDigest,
				{ ...now('sha256:other'), address: 'http://192.168.1.21:11434' },
				'gemma3:12b'
			)
		).toBeUndefined();
	});

	it('finds what saving would refuse in a model’s limits as typed', () => {
		expect(limitsProblem({ context: 32768, max_output: 8192 })).toBeNull();
		expect(limitsProblem({ context: 400, max_output: 8192 })).toBe('context_too_small');
		expect(limitsProblem({ context: 8192, max_output: 8192 })).toBe('context_too_small');
		expect(limitsProblem({ context: 8192.4, max_output: 8192 })).toBe('context_too_small');
		expect(limitsProblem({ context: 32768, max_output: 0 })).toBe('no_answer_room');
		expect(limitsProblem({ context: 32768, max_output: null as unknown as number })).toBe(
			'no_answer_room'
		);
		expect(limitsProblem({ context: 32768, max_output: '' as unknown as number })).toBe(
			'no_answer_room'
		);
		expect(limitsProblem({ context: null as unknown as number, max_output: 8192 })).toBe(
			'context_too_small'
		);
		expect(limitsProblem(undefined)).toBeNull();
	});

	it('finds a picture’s largest side out of what the shell takes, and saves it as typed', () => {
		const { least, most, suggested } = IMAGE_SIDES;
		for (const ok of [least, suggested, most, '1600'])
			expect(sideProblem({ image_side: ok })).toBe(false);
		for (const bad of [0, least - 1, most + 1, '', 'x'])
			expect(sideProblem({ image_side: bad })).toBe(true);
		expect(sideProblem(undefined)).toBe(false);
		const choices = { context: 16384, max_output: 4096, input_price: '', output_price: null };
		expect(modelDraft('gemma3:12b', { ...choices, image_side: '1600' }).image_max_side).toBe(1600);
		expect(modelDraft('gemma3:12b', { ...choices, image_side: '' }).image_max_side).toBeNull();
	});

	it('says what a model was trained to read, where the server says', () => {
		expect(trainedWords(en, 131072)).toBe('Trained to read up to 131,072 tokens.');
		expect(trainedWords(fr, 131072)).toBe('Entraîné à lire jusqu’à 131\u202f072\u00a0jetons.');
		expect(trainedWords(en, null)).toBeNull();
	});

	it('says where a model of the researcher’s server can be let read more, and only there', () => {
		const withModel: Catalog = {
			...catalog,
			models: [
				...catalog.models,
				{ ...catalog.models[0], provider: 'own-0000000b', id: 'gemma3:270m', name: 'gemma3:270m' }
			]
		};
		expect(raiseContext(en, withModel, 'own-0000000b', 'gemma3:270m')).toBe(
			'To let gemma3:270m read more, raise its “Reads up to” in Settings › Ollama and other servers: Edit “Lab”, Connect, then More choices.'
		);
		expect(raiseContext(en, withModel, 'anthropic', 'claude-x')).toBeNull();
		expect(raiseContext(en, null, 'own-0000000b', 'gemma3:270m')).toBeNull();
		expect(withRaise('Too long.', null)).toBe('Too long.');
		expect(withRaise('Too long.', 'Raise it.')).toBe('Too long. Raise it.');
	});

	it('says what a model is offered for from its trial', () => {
		expect(offeredFor(en, { reads_pages: true, fills_forms: false })).toBe('text extraction');
		expect(offeredFor(en, { reads_pages: false, fills_forms: true })).toBe(
			'analyses, corrections and translations'
		);
		expect(offeredFor(en, { reads_pages: true, fills_forms: true })).toContain(
			'tables of contents'
		);
		expect(offeredFor(en, { reads_pages: false, fills_forms: false })).toBe('');
		// An embedding model, offered for the search by meaning only (#373).
		expect(offeredFor(en, { reads_pages: false, fills_forms: false, embeds: 768 })).toBe(
			'the search by meaning'
		);
		expect(offeredFor(fr, { reads_pages: false, fills_forms: false, embeds: 768 })).toBe(
			'la recherche par le sens'
		);
		// A speech model on an OpenAI-style server, offered for audio transcription (#283 / #466).
		expect(
			offeredFor(en, { reads_pages: false, fills_forms: false, transcribes_audio: true })
		).toBe('audio transcription');
		expect(
			offeredFor(fr, { reads_pages: false, fills_forms: false, transcribes_audio: true })
		).toBe('la transcription audio');
	});

	it('tries an embedding model for the search by meaning and saves it from its vector', () => {
		const gemma = {
			id: 'embeddinggemma:latest',
			vision: null,
			audio: null,
			trained_context: 2048,
			elsewhere: null,
			size_bytes: 621_875_917,
			digest: 'sha256:85462619ee72',
			think: null,
			think_values: [],
			parameter_size: '307.58M',
			quantisation: 'BF16',
			apart: null,
			embeds: true,
			vector_length: 768,
			context: 2048,
			max_output: 512,
			image_max_side: 2048,
			added: false,
			loaded: null
		};
		expect(forWork(gemma)).toBe(true);
		expect(embedsOnly(gemma)).toBe(true);
		expect(trialModel(gemma)).toEqual({
			id: 'embeddinggemma:latest',
			vision: null,
			audio: undefined,
			digest: 'sha256:85462619ee72',
			think: null,
			think_values: [],
			embeds: true,
			vector_length: 768,
			context: 2048
		});
		expect(aboutWords(en, gemma)).toBe(
			'622 MB · 307.58M parameters · BF16 · An embedding model: it turns texts into 768 numbers, the server says. Tried for the search by meaning only.'
		);
		const trial = {
			reads_pages: false,
			fills_forms: false,
			transcribes_audio: false,
			embeds: 768,
			failure: null,
			words: null,
			tried_at: '2026-12-10'
		};
		expect(didSomething(trial)).toBe(true);
		expect(didSomething({ ...trial, embeds: null })).toBe(false);
		expect(didSomething({ ...trial, embeds: null, transcribes_audio: true })).toBe(true);
	});

	it('says what the server gives about a model, leaving out what it does not say', () => {
		const gemma = {
			size_bytes: 3_350_272_403,
			parameter_size: '3.9B',
			quantisation: 'Q4_K_M',
			vision: true
		};
		expect(aboutWords(en, gemma)).toBe(
			'3.4 GB · 3.9B parameters · Q4_K_M · reads images, the server says'
		);
		expect(
			aboutWords(en, { size_bytes: null, parameter_size: null, quantisation: null, vision: null })
		).toBe('the server does not say whether it reads images');
		expect(aboutWords(en, { ...gemma, loaded: true })).toBe(
			'loaded · 3.4 GB · 3.9B parameters · Q4_K_M · reads images, the server says'
		);
		expect(aboutWords(fr, { ...gemma, loaded: false })).toBe(
			'non chargé · 3,4 Go · 3.9B paramètres · Q4_K_M · lit les images, selon le serveur'
		);
		expect(sizeWords(fr, gemma)).toBe('3,4 Go · 3.9B paramètres · Q4_K_M');
		expect(sizeWords(en, { size_bytes: null, parameter_size: null, quantisation: null })).toBe('');
	});

	it('shows apart, never to tick, a model the server says writes no answer', () => {
		expect(forWork({ elsewhere: null, apart: null })).toBe(true);
		expect(forWork({ elsewhere: null, apart: 'embeddings' })).toBe(false);
		expect(forWork({ elsewhere: 'https://ollama.com:443', apart: null })).toBe(false);
		expect(apartWords(en, 'embeddings')).toContain('embedding model');
		expect(apartWords(en, 'speech')).toContain('speech model');
		expect(apartWords(fr, 'other')).toContain('selon le serveur');
	});

	it('reads a price typed, empty or not a number being none', () => {
		expect(priceOf('')).toBeNull();
		expect(priceOf(null)).toBeNull();
		expect(priceOf('0,25')).toBe(0.25);
		expect(priceOf(3)).toBe(3);
		expect(priceOf('abc')).toBeNull();
	});

	it('drafts a server with its requests at once kept from 1 to the most the catalogue allows', () => {
		const draft = serverDraft({
			editing: null,
			name: '  Lab ',
			found,
			asksKey: false,
			atOnce: 20,
			models: []
		});
		expect(draft).toMatchObject({
			id: null,
			name: 'Lab',
			at_once: MOST_AT_ONCE,
			dialect: 'ollama'
		});
		expect(draft.address).toBe(found.address);
	});

	it('drafts a server said to lead to another computer with its memory, and drops the memory without the box', () => {
		const base = { editing: null, name: 'Mac mini', found, asksKey: false, atOnce: 1, models: [] };
		expect(serverDraft({ ...base, anotherComputer: true, memoryGb: 64 })).toMatchObject({
			another_computer: true,
			memory_gb: 64
		});
		const unticked = serverDraft({ ...base, anotherComputer: false, memoryGb: 64 });
		expect(unticked.another_computer).toBe(false);
		expect(unticked.memory_gb).toBeUndefined();
		// Saved again as it is: where it leads and its memory kept.
		const kept = draftOfSaved({ ...saved, another_computer: true, memory_gb: 128 });
		expect(kept).toMatchObject({ another_computer: true, memory_gb: 128 });
	});

	it('takes a memory only from the least to the most the catalogue allows, empty included', () => {
		expect(memoryProblem(null)).toBe(false);
		expect(memoryProblem(MEMORY_GB.least)).toBe(false);
		expect(memoryProblem(MEMORY_GB.most)).toBe(false);
		expect(memoryProblem(0)).toBe(true);
		expect(memoryProblem(-8)).toBe(true);
		expect(memoryProblem(12.5)).toBe(true);
		expect(memoryProblem(MEMORY_GB.most + 1)).toBe(true);
	});

	it('saves a server again as it is, leaving out a model that now does nothing', () => {
		const draft = draftOfSaved(saved, ['llama3.1:8b']);
		expect(draft).toMatchObject({ id: saved.id, asks_key: true, at_once: 2 });
		expect(draft.models).toEqual([
			{
				id: 'gemma3:12b',
				context: 32768,
				max_output: 8192,
				input_per_mtok: 0.1,
				output_per_mtok: null,
				image_max_side: 1600
			}
		]);
	});
});
