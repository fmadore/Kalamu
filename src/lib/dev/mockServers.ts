// Servers of the researcher's own in the browser preview, as the shell keeps them
// (`commands/servers.rs`): a list in memory, an Ollama found at any address (five models: one
// that reads pictures, one that reads only text, one run at ollama.com, one with a long name
// whose server says nothing of pictures, and an embedding model, tried for the search by meaning
// only), each model tried after a moment unless stopped, saved only once tried, and merged into
// the catalogue as providers and models the way `Catalog::with_servers` does; an embedding model
// saved is offered by the search by meaning (`mockMeaning.ts`). Development builds only.
//
// Consent to a server on the network, and the jobs New job makes with a server's model, are
// kept in `mockServerJobs.ts`: a server whose address changes is asked about again, and one
// that a running job uses cannot be moved, lose that job's model or be removed.
//
// Addresses: `nowhere` in the host answers nothing, `locked` asks for a key (and refuses
// `wrong`), `web` is not a server Kalamu knows. `?trial-slow`: a trial takes long enough to be
// stopped. `?model-changed`: each model already added has another digest on the server than at
// its trial, until it is tried again. `?trial-neither`: a model already added, tried again, now
// neither reads the picture nor fills the form, and the trial says why.

import { emit } from '@tauri-apps/api/event';
import { pulledHere, suggestedBytes } from './mockOllama.js';
import { IMAGE_SIDES, MEMORY_GB } from '../servers.js';
import type { Catalog } from '../bindings/Catalog.js';
import type { EmbeddingModel } from '../bindings/EmbeddingModel.js';
import type { FoundServer } from '../bindings/FoundServer.js';
import type { FoundServerModel } from '../bindings/FoundServerModel.js';
import type { ModelInfo } from '../bindings/ModelInfo.js';
import type { ModelTrial } from '../bindings/ModelTrial.js';
import type { OwnModel } from '../bindings/OwnModel.js';
import type { OwnServer } from '../bindings/OwnServer.js';
import type { ProviderInfo } from '../bindings/ProviderInfo.js';
import type { ServerDraft } from '../bindings/ServerDraft.js';
import type { TaskRules } from '../bindings/TaskRules.js';
import type { Task } from '../bindings/Task.js';
import type { TrialModel } from '../bindings/TrialModel.js';
import type { TrialServer } from '../bindings/TrialServer.js';
import { loadOf } from './mockLoads.js';
import { modelsInUse, serverJobCommand, withdraw } from './mockServerJobs.js';

declare global {
	interface Window {
		/** The hosts asked what they hold with nobody having asked for it, for the browser tests. */
		__kalamuServersAsked?: string[];
	}
}

/** Refuses with the shell's error `id` and the values its sentence names. */
const refuse = (id: string, params?: Record<string, string>): never => {
	throw params ? { id, params } : { id };
};

const servers: OwnServer[] = [];
// `?server-embeds`: a server on the network already saved with an embedding model, for the
// search by meaning's specs, which open on a project rather than in Settings (#373).
if (typeof location !== 'undefined' && new URLSearchParams(location.search).has('server-embeds'))
	servers.push({
		id: 'own-0000beef',
		name: 'Lab Ollama',
		address: 'http://192.168.1.20:11434',
		dialect: 'ollama',
		key: false,
		at_once: 1,
		models: [
			{
				id: 'embeddinggemma:latest',
				reads_pages: false,
				places_text: false,
				fills_forms: false,
				transcribes_audio: false,
				context: 2_048,
				max_output: 0,
				image_max_side: 2_048,
				embeds: 768,
				think: null
			}
		],
		another_computer: false
	});
/** Trials made, by address and model. */
const trials = new Map<
	string,
	{
		reads_pages: boolean;
		places_text: boolean;
		fills_forms: boolean;
		transcribes_audio: boolean;
		tried_at: string;
		digest?: string;
		think: boolean | null;
		embeds?: number;
		think_values?: string[];
	}
>();
/** Trials under way, by the interface's id, to stop. */
const running = new Map<string, () => void>();

const trialKey = (address: string, model: string) => JSON.stringify([address, model]);

/** The address as the shell keeps it, roughly: trimmed, `http(s)://`, no last slash. */
function checked(address: string): string {
	const typed = address.trim();
	if (!typed) refuse('server.address_empty');
	if (!/^https?:\/\//i.test(typed)) refuse('server.address_scheme');
	let url: URL;
	try {
		url = new URL(typed);
	} catch {
		return refuse('server.address_unreadable');
	}
	if (url.username || url.password) refuse('server.address_credentials');
	if (url.search || url.hash) refuse('server.address_query');
	return url.href.replace(/\/+$/, '');
}

const hostOf = (address: string) => new URL(address).hostname.replace(/^\[|\]$/g, '');
const thisComputer = (host: string) =>
	host === 'localhost' || host.startsWith('127.') || host === '::1';
/** As `kalamu_core::address::on_this_network`, for the addresses the samples use. */
const thisNetwork = (host: string) =>
	thisComputer(host) || /^(10|192\.168)\./.test(host) || /^[^.]+$|\.(lan|local)$/.test(host);

function found(
	address: string,
	key: string | null,
	editing: string | null,
	anotherComputer = false
): FoundServer {
	const host = hostOf(address);
	const shown = new URL(address).host;
	if (host.includes('nowhere')) refuse('server.nothing_answers', { host: shown });
	if (host.includes('web')) refuse('server.not_a_server', { host: shown });
	if (host.includes('locked') && !key) refuse('server.key_needed', { host: shown });
	if (host.includes('locked') && key === 'wrong') refuse('server.key_refused', { host: shown });
	const model = (id: string, rest: Partial<FoundServerModel>): FoundServerModel => ({
		id,
		vision: false,
		audio: false,
		trained_context: 131_072,
		elsewhere: null,
		size_bytes: null,
		digest: `sha256:${id.length.toString(16).padStart(8, '0')}`,
		think: null,
		think_values: [],
		parameter_size: null,
		quantisation: null,
		apart: null,
		embeds: false,
		decides: false,
		vector_length: null,
		// As the shell suggests them: the trained context capped at 16,384, a quarter of it.
		context: 16_384,
		max_output: 4_096,
		image_max_side: 2_048,
		added: false,
		loaded: null,
		...rest
	});
	const models = [
		model('gemma3:12b', {
			vision: true,
			size_bytes: 8_149_190_253,
			parameter_size: '12.2B',
			quantisation: 'Q4_K_M'
		}),
		model('llama3.1:8b', {
			size_bytes: 4_920_753_328,
			parameter_size: '8.0B',
			quantisation: 'Q4_K_M'
		}),
		model('gpt-oss:120b-cloud', { elsewhere: 'https://ollama.com:443', trained_context: null }),
		// A long name from Hugging Face, of which the server says nothing about pictures.
		model('hf.co/bartowski/Qwen2.5-VL-7B-Instruct-GGUF:Q4_K_M', {
			vision: null,
			size_bytes: 4_683_074_016
		}),
		// Writes no answer but turns texts into vectors: tried for the search by meaning only.
		model('embeddinggemma:latest', {
			size_bytes: 621_875_917,
			parameter_size: '307.58M',
			quantisation: 'BF16',
			trained_context: 2_048,
			context: 2_048,
			max_output: 512,
			embeds: true,
			vector_length: 768
		})
	];
	// A host with `soma`: a model made to read pages in blocks, which says where each one sits
	// and fills no form (#84).
	if (host.includes('soma')) models.push(model('soma-1x-lite:Q8_0', { vision: true }));
	// What Kalamu asked Ollama on this computer to download (#374, `mockOllama.ts`). Every Gemma
	// and Qwen 4 reads pictures, as Ollama lists them; `qwen3:4b` does not.
	if (thisComputer(host))
		for (const id of pulledHere())
			if (!models.some((m) => m.id === id))
				models.push(
					model(id, { vision: /^(gemma|qwen4)/.test(id), size_bytes: suggestedBytes(id) })
				);
	const server = editing
		? servers.find((s) => s.id === editing)
		: servers.find((s) => s.address === address);
	// `?model-changed`: another model was put under each name already added (`ollama cp`), so
	// the server gives another digest than the one kept at its trial until it is tried again.
	const changed = new URLSearchParams(location.search).has('model-changed');
	for (const m of models) {
		const added = server?.models.find((o) => o.id === m.id);
		if (added)
			Object.assign(m, {
				added: true,
				context: added.context,
				max_output: added.max_output,
				image_max_side: added.image_max_side,
				...(changed ? { digest: `${m.digest}-new` } : {})
			});
	}
	return {
		dialect: 'ollama',
		address,
		version: '0.40.18',
		host,
		// As the shell's one rule: the address, and the researcher's word (#502).
		this_computer: thisComputer(host) && !anotherComputer,
		address_here: thisComputer(host),
		another_computer: anotherComputer,
		models
	};
}

/** The hosts with `asleep` that a search has started, and until when they answer at once: such a
 *  server stops again when it has been asked nothing for a while. */
const awake = new Map<string, number>();

/** A server that starts only when it is asked (a host with `asleep`, #606): its first answer
 *  comes after 62 seconds to the researcher who waits for it, and never in passing. */
function start(search: string | null, host: string, answer: () => FoundServer) {
	if (!search) return refuse('server.not_ready', { host });
	return new Promise<FoundServer>((resolve, reject) => {
		const timer = setTimeout(() => {
			running.delete(search);
			awake.set(host, Date.now() + 5 * 60_000);
			resolve(answer());
		}, 62_000);
		running.set(search, () => {
			clearTimeout(timer);
			reject({ id: 'server.search_stopped' });
		});
	});
}

function tryModel(trial: string, server: TrialServer, model: TrialModel): Promise<ModelTrial> {
	const address = checked(server.address);
	const slow = new URLSearchParams(location.search).has('trial-slow');
	// Tried again with `?trial-neither`: the model there now does neither.
	const neither =
		new URLSearchParams(location.search).has('trial-neither') &&
		servers.some((s) => s.address === address && s.models.some((o) => o.id === model.id));
	return new Promise((resolve, reject) => {
		const timer = setTimeout(
			() => {
				running.delete(trial);
				const tried_at = new Date().toISOString().slice(0, 10);
				// The text-only model fills the form; the one that reads pictures does both; an
				// embedding model gives a vector of the length its server said, and does nothing else.
				const embeds = model.embeds ? (model.vector_length ?? 768) : undefined;
				const transcribes_audio =
					!model.embeds && !neither && server.dialect === 'open_ai' && model.audio === true;
				// A decision model answers the quick decision's trial, and pictures where it reads them.
				const decides = model.decides === true && !neither;
				const decidesOnly = decides && !model.embeds;
				const places_text = model.id.startsWith('soma') && !neither;
				const result = {
					reads_pages:
						!decidesOnly &&
						!model.embeds &&
						!transcribes_audio &&
						!neither &&
						model.vision !== false,
					places_text,
					fills_forms:
						!decidesOnly && !model.embeds && !transcribes_audio && !neither && !places_text,
					transcribes_audio,
					decides,
					decides_pictures: decides && model.vision === true,
					tried_at,
					think: model.think,
					think_values: [...(model.think_values ?? [])],
					...(embeds ? { embeds } : {})
				};
				trials.set(trialKey(address, model.id), {
					...result,
					...(model.digest ? { digest: model.digest } : {})
				});
				resolve({
					reads_pages: result.reads_pages,
					// Asked only of a model that filled no form as it was asked to.
					...(places_text ? { places_text } : {}),
					fills_forms: result.fills_forms,
					transcribes_audio: result.transcribes_audio,
					embeds: embeds ?? null,
					decides: result.decides,
					decides_pictures: result.decides_pictures,
					tried_at,
					// What the server said of a model that read the page, once loaded (#375).
					...(result.reads_pages ? { load: loadOf(model.id) } : {}),
					failure: null,
					words: null,
					// An embedding model is tried for a vector alone, and given no reasons (#373).
					reasons:
						neither && !model.embeds
							? [
									{ code: 'no_pictures', words: null },
									{ code: 'form_wrong', words: 'Bamako, 1957' }
								]
							: places_text
								? [{ code: 'form_wrong', words: '...1957...' }]
								: []
				});
			},
			slow ? 8000 : 1200
		);
		running.set(trial, () => {
			clearTimeout(timer);
			reject({ id: 'server.trial_stopped', params: { model: model.id } });
		});
	});
}

function save(draft: ServerDraft, key: string | null): OwnServer {
	const address = checked(draft.address);
	const name = draft.name.trim();
	const earlier = draft.id ? servers.find((s) => s.id === draft.id) : undefined;
	if (draft.id && !earlier) refuse('server.not_found', { id: draft.id });
	if (!name) refuse('server.no_name', { server: draft.id ?? '' });
	if (servers.some((s) => s.id !== draft.id && s.name.toLowerCase() === name.toLowerCase()))
		refuse('server.same_name', { name });
	const keyStays = earlier?.key === true && earlier.address === address;
	if (draft.asks_key && !key && !keyStays) refuse('server.key_missing', { server: name });
	// A running job keeps its server's address, way of speaking and models, as the shell has it.
	const inUse = earlier ? modelsInUse(earlier.id) : [];
	if (
		earlier &&
		inUse.length > 0 &&
		(earlier.address !== address ||
			earlier.another_computer !== (draft.another_computer ?? false) ||
			earlier.dialect !== draft.dialect ||
			inUse.some((model) => !draft.models.some((m) => m.id === model)))
	)
		refuse('server.in_use', { server: earlier.name });
	const models: OwnModel[] = draft.models.map((m) => {
		const stored =
			earlier?.address === address ? earlier.models.find((o) => o.id === m.id) : undefined;
		const trial = trials.get(trialKey(address, m.id)) ?? stored;
		if (!trial) return refuse('server.not_tried', { model: m.id });
		const embedsOnly =
			trial.embeds !== undefined &&
			!trial.reads_pages &&
			!trial.fills_forms &&
			!trial.transcribes_audio;
		const audioOnly =
			trial.transcribes_audio &&
			!trial.reads_pages &&
			!trial.fills_forms &&
			trial.embeds === undefined;
		if (!trial.reads_pages && !trial.fills_forms && !trial.transcribes_audio && !embedsOnly)
			refuse('server.did_nothing', { model: m.id });
		// The list's own checks, as the shell makes them on saving; a model that only embeds or
		// transcribes audio writes no text-generation answer.
		if (!embedsOnly && !audioOnly && m.max_output <= 0)
			refuse('server.no_answer_room', { server: name, model: m.id });
		if (!embedsOnly && !audioOnly && m.context <= m.max_output)
			refuse('server.context_too_small', { server: name, model: m.id });
		const side = m.image_max_side ?? IMAGE_SIDES.suggested;
		if (side < IMAGE_SIDES.least || side > IMAGE_SIDES.most)
			refuse('server.picture_side', {
				server: name,
				model: m.id,
				least: String(IMAGE_SIDES.least),
				most: String(IMAGE_SIDES.most)
			});
		return {
			id: m.id,
			reads_pages: trial.reads_pages,
			places_text: trial.places_text,
			fills_forms: trial.fills_forms,
			transcribes_audio: trial.transcribes_audio,
			context: m.context,
			max_output: m.max_output,
			image_max_side: side,
			...(m.input_per_mtok != null ? { input_per_mtok: m.input_per_mtok } : {}),
			...(m.output_per_mtok != null ? { output_per_mtok: m.output_per_mtok } : {}),
			...(trial.tried_at ? { tried_at: trial.tried_at } : {}),
			...(trial.digest ? { digest: trial.digest } : {}),
			...(trial.embeds !== undefined ? { embeds: trial.embeds } : {}),
			...(trial.think_values ? { think_values: trial.think_values } : {}),
			think: trial.think
		};
	});
	const server: OwnServer = {
		id:
			earlier?.id ??
			`own-${Math.floor(Math.random() * 0xffffffff)
				.toString(16)
				.padStart(8, '0')}`,
		name,
		address,
		dialect: draft.dialect,
		key: draft.asks_key,
		at_once: draft.at_once,
		models,
		another_computer: draft.another_computer ?? false,
		// Kept only for a server on another computer, as the shell keeps it.
		...(draft.another_computer && draft.memory_gb != null ? { memory_gb: draft.memory_gb } : {})
	};
	const memory = server.memory_gb;
	if (memory !== undefined && (memory < MEMORY_GB.least || memory > MEMORY_GB.most))
		refuse('server.memory', {
			server: name,
			least: String(MEMORY_GB.least),
			most: String(MEMORY_GB.most)
		});
	if (earlier) servers.splice(servers.indexOf(earlier), 1, server);
	else servers.push(server);
	// Moved, or said to lead elsewhere or no longer: asked consent for again.
	if (
		earlier &&
		(earlier.address !== address || earlier.another_computer !== server.another_computer)
	)
		withdraw(server.id);
	return server;
}

/** The commands of Settings › Ollama and other servers; `undefined` for any other. */
export function serverCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'list_servers':
			return structuredClone(servers);
		case 'find_server': {
			const address = checked(String(a.address ?? ''));
			const id = (a.id as string | null) ?? null;
			// As the shell: no key unless the server asks for one; the saved key only at the
			// address it was saved for.
			const saved = servers.find((s) => s.id === id);
			const key = a.asksKey
				? ((a.key as string | null) ?? (saved?.key && saved.address === address ? 'saved' : null))
				: null;
			// Asked for and left empty: refused before anything is sent (#388).
			if (a.asksKey && !key?.trim()) refuse('server.key_empty');
			const answer = () => found(address, key, id, a.anotherComputer === true);
			const host = new URL(address).host;
			if (!a.search) window.__kalamuServersAsked = [...(window.__kalamuServersAsked ?? []), host];
			if (host.includes('asleep') && Date.now() > (awake.get(host) ?? 0))
				return start((a.search as string | null) ?? null, host, answer);
			return answer();
		}
		case 'try_server_model':
			return tryModel(String(a.trial), a.server as TrialServer, a.model as TrialModel);
		case 'cancel_server_trial':
			running.get(String(a.trial))?.();
			running.delete(String(a.trial));
			return null;
		case 'save_server': {
			const saved = save(a.server as ServerDraft, (a.key as string | null) ?? null);
			// As the shell does once the engine is handed the server.
			void emit('catalog-changed', null);
			return saved;
		}
		case 'remove_server': {
			const at = servers.findIndex((s) => s.id === a.id);
			if (at < 0) refuse('server.not_found', { id: String(a.id) });
			if (modelsInUse(servers[at].id).length > 0)
				refuse('server.in_use', { server: servers[at].name });
			withdraw(servers[at].id);
			servers.splice(at, 1);
			void emit('catalog-changed', null);
			return null;
		}
		default:
			return serverJobCommand(cmd, a, (id) => servers.find((s) => s.id === id));
	}
}

/** Whether the server `provider` is on this computer. */
export function serverHere(provider: string): boolean {
	const server = servers.find((s) => s.id === provider);
	return server !== undefined && thisComputer(hostOf(server.address)) && !server.another_computer;
}

/** `catalog` with the servers added, as `Catalog::with_servers` adds them: each server a
 *  provider, each model offered for what its trial showed, one page a call. */
export function withServers(catalog: Catalog): Catalog {
	const template = catalog.models.find((m) => m.tasks.includes('text_extraction'));
	if (!template || servers.length === 0) return catalog;
	const providers: ProviderInfo[] = servers.map((s) => {
		const host = hostOf(s.address);
		return {
			id: s.id,
			name: s.name,
			key_url: '',
			key_prefix: null,
			local: false,
			own: {
				address: s.address,
				host,
				this_computer: thisComputer(host) && !s.another_computer,
				another_computer: thisComputer(host) && s.another_computer,
				key: s.key,
				dialect: s.dialect,
				asked_in_passing: s.models.some((m) => m.digest) && thisNetwork(host)
			}
		};
	});
	const models: ModelInfo[] = servers.flatMap((s) =>
		s.models
			.filter((m) => m.reads_pages || m.fills_forms || m.transcribes_audio)
			.map((m) => {
				const audioOnly = m.transcribes_audio && !m.reads_pages && !m.fills_forms;
				// Asked for its pages in blocks with its own prompt, which places their text.
				const inBlocks = m.reads_pages && m.places_text === true && !m.fills_forms;
				const model: ModelInfo = {
					...template,
					provider: s.id,
					id: m.id,
					name: m.id,
					description: '',
					tasks: [
						...(m.reads_pages ? (['text_extraction'] as const) : []),
						...(m.fills_forms ? (['analysis'] as const) : []),
						...(m.transcribes_audio ? (['audio_transcription'] as const) : [])
					],
					tier: 'balanced',
					inputs: [
						...(m.fills_forms ? ['text/plain'] : []),
						...(m.reads_pages ? ['image/png', 'image/jpeg'] : []),
						...(m.transcribes_audio
							? ['audio/ogg', 'audio/mpeg', 'audio/wav', 'audio/mp4', 'audio/flac', 'audio/webm']
							: [])
					],
					accepts_prompt: !audioOnly && !inBlocks,
					takes_language: !inBlocks,
					layout: inBlocks,
					page_blocks: inBlocks,
					timestamps: m.transcribes_audio,
					vocabulary: m.transcribes_audio,
					two_letter_codes: m.transcribes_audio,
					recommended_for: [],
					provider_default_for: [],
					costly: false,
					pricing: {
						input_per_mtok: m.input_per_mtok ?? null,
						output_per_mtok: m.output_per_mtok ?? null,
						per_minute: null,
						per_page: null,
						note: null
					},
					limits: {
						max_request_mb: null,
						max_pages: audioOnly ? null : 1,
						max_audio_minutes: m.transcribes_audio ? 20 : null,
						max_output_tokens: audioOnly ? undefined : m.max_output,
						max_input_tokens: audioOnly ? undefined : m.context - m.max_output
					}
				};
				delete model.summary;
				delete model.reasoning;
				delete model.page_thinking;
				delete model.translations;
				delete model.successor;
				return model;
			})
	);
	return {
		...catalog,
		providers: [...catalog.providers, ...providers],
		models: [...catalog.models, ...models]
	};
}

/** The servers' embedding models, as `Catalog::with_servers` lists them for the search by
 *  meaning: at the length their trial gave; on this computer, nothing is sent. */
export function serverEmbeddingModels(): EmbeddingModel[] {
	return servers.flatMap((s) =>
		s.models
			.filter((m) => m.embeds !== undefined)
			.map((m) => ({
				id: m.id,
				provider: s.id,
				name: m.id,
				dimensions: [m.embeds ?? 768],
				max_chars: Math.max(100, Math.floor(m.context / 2)),
				input_price: null,
				local: thisComputer(hostOf(s.address)),
				multilingual: false
			}))
	);
}

/** Whether `provider` is a server that asks for no key: always usable, as the shell says. */
export const keyless = (provider: string): boolean =>
	servers.some((s) => s.id === provider && !s.key);

/** The tasks a server's model is offered for, as the engine's rules read its entry: reading
 *  pages, text extraction; filling a form, analyses, corrections and translations; both, tables
 *  of contents too. */
function tasksOf(m: OwnModel): Task[] {
	return [
		...(m.reads_pages ? (['text_extraction'] as const) : []),
		...(m.fills_forms ? (['analysis', 'text_correction', 'translation'] as const) : []),
		...(m.reads_pages && m.fills_forms ? (['contents'] as const) : []),
		...(m.transcribes_audio ? (['audio_transcription'] as const) : [])
	];
}

/** `rules` with the servers' models in them, as the shell's `task_rules` reads the merged
 *  catalogue: each for what its trial showed, a model that fills forms combining a table of
 *  contents' pages. */
export function withServerRules(rules: TaskRules[]): TaskRules[] {
	if (servers.length === 0) return rules;
	const ref = (provider: string, model: string) => ({
		provider,
		model,
		recommended: false,
		provider_default: false
	});
	return rules.map((rule) => {
		const models = servers.flatMap((s) =>
			s.models.filter((m) => tasksOf(m).includes(rule.task)).map((m) => ref(s.id, m.id))
		);
		const merges =
			rule.task === 'contents'
				? servers.flatMap((s) => s.models.filter((m) => m.fills_forms).map((m) => ref(s.id, m.id)))
				: [];
		return {
			...rule,
			models: [...rule.models, ...models],
			merge_models: [...rule.merge_models, ...merges]
		};
	});
}

/** A server's model, which has no batch service and costs only what the researcher set: on
 *  this computer, nothing without a price; on the network, not priced (#412). */
export function serverPrice(provider: string, model: string): number | null | undefined {
	const server = servers.find((s) => s.id === provider);
	if (!server) return undefined;
	const found = server.models.find((m) => m.id === model);
	if (found?.input_per_mtok == null || found.output_per_mtok == null) {
		return thisComputer(hostOf(server.address)) ? 0 : null;
	}
	// 120 pages of about 1,500 tokens read and 600 written, as the sample job counts them.
	return (120 * (1500 * found.input_per_mtok + 600 * found.output_per_mtok)) / 1e6;
}
