// Ollama on this computer in the browser preview, as the shell answers for it (#374,
// `commands/ollama_here.rs`, `commands/ollama_pull.rs`): found at its usual address only with
// `?ollama-here`, and then only until a server at that address is added; a suggested model
// downloaded in about three seconds (`?pull-slow`: about thirty, time to stop it), its
// progress sent as the shell sends it. Development builds only.

import { emit } from '@tauri-apps/api/event';
import type { OllamaHere } from '../bindings/OllamaHere.js';
import type { PullEnd } from '../bindings/PullEnd.js';
import type { PullProgress } from '../bindings/PullProgress.js';
import type { OllamaSuggestions } from '../bindings/OllamaSuggestions.js';
import type { SuggestedModel } from '../bindings/SuggestedModel.js';
import type { OwnServer } from '../bindings/OwnServer.js';

const HERE = 'http://localhost:11434';

/** As `crates/catalog/ollama_suggested.json` lists them. */
const SUGGESTED: SuggestedModel[] = [
	{
		id: 'gemma4:e2b',
		tasks: ['read_pages', 'analyse'],
		download_bytes: 4_587_156_505,
		for_memory_gb: 8,
		thinks: false
	},
	{
		id: 'gemma4:12b',
		tasks: ['read_pages', 'analyse'],
		download_bytes: 8_021_618_941,
		for_memory_gb: 16,
		thinks: false
	},
	{
		id: 'gemma4:26b',
		tasks: ['read_pages', 'analyse'],
		download_bytes: 18_731_025_629,
		for_memory_gb: 32,
		thinks: false
	},
	{
		id: 'qwen4:35b-a3b',
		tasks: ['read_pages', 'analyse'],
		download_bytes: 36_981_025_364,
		for_memory_gb: 64,
		thinks: false
	},
	{
		id: 'mistral-5-nano:95b-a7b',
		tasks: ['analyse'],
		download_bytes: 53_016_193_764,
		for_memory_gb: 96,
		thinks: true
	},
	{
		id: 'qwen3:4b',
		tasks: ['analyse'],
		download_bytes: 2_497_293_931,
		for_memory_gb: 8,
		thinks: true
	},
	{
		id: 'embeddinggemma-2:270m',
		tasks: ['search_by_meaning'],
		download_bytes: 303_957_280,
		for_memory_gb: 8,
		thinks: false
	},
	{
		id: 'nemotron-3.5-decision:8b',
		tasks: ['quick_decision'],
		download_bytes: 8_860_081_141,
		for_memory_gb: 16,
		thinks: false
	}
];

/** A suggested model's download size, which Ollama then lists as its size; none for another. */
export const suggestedBytes = (id: string): number | null =>
	SUGGESTED.find((x) => sameModel(x.id, id))?.download_bytes ?? null;

/** The models downloaded here, which Ollama then lists (`mockServers.ts`). */
const pulled = new Set<string>();
export const pulledHere = (): string[] => [...pulled];

/** The download under way's stop. */
let stop: (() => void) | null = null;

const sameModel = (a: string, b: string) => {
	const full = (id: string) => (id.includes(':') ? id : `${id}:latest`).toLowerCase();
	return full(a) === full(b);
};

const has = (flag: string) =>
	typeof location !== 'undefined' && new URLSearchParams(location.search).has(flag);

/** Whether an address's host is this computer, whatever its port. */
function onThisComputer(address: string): boolean {
	try {
		const host = new URL(address).hostname.replace(/^\[|\]$/g, '');
		return host === 'localhost' || host.startsWith('127.') || host === '::1';
	} catch {
		return false;
	}
}

/** Whether an address is Ollama's usual one on this computer, however it names this computer. */
function isHere(address: string): boolean {
	try {
		const url = new URL(address);
		const host = url.hostname.replace(/^\[|\]$/g, '');
		const local = host === 'localhost' || host.startsWith('127.') || host === '::1';
		return local && url.port === '11434' && url.protocol === 'http:' && url.pathname === '/';
	} catch {
		return false;
	}
}

function pull(address: string, model: string): Promise<PullEnd> {
	const suggested = SUGGESTED.find((x) => sameModel(x.id, model));
	if (!suggested) return Promise.reject({ id: 'ollama.pull_not_suggested', params: { model } });
	// As the shell: refused for an address that is not this computer's (a tunnel's end is).
	if (!onThisComputer(address)) {
		const host = (() => {
			try {
				return new URL(address).host;
			} catch {
				return address;
			}
		})();
		return Promise.reject({ id: 'ollama.pull_not_here', params: { host } });
	}
	if (stop) return Promise.reject({ id: 'ollama.pull_busy', params: {} });
	const total = suggested.download_bytes ?? 1_000_000_000;
	const steps = has('pull-slow') ? 300 : 30;
	const tell = (p: Omit<PullProgress, 'model'>) =>
		void emit('ollama-pull', { model: suggested.id, ...p });
	return new Promise((resolve) => {
		let step = 0;
		tell({ stage: 'starting', total: 0, completed: 0 });
		const timer = setInterval(() => {
			step += 1;
			if (step <= steps) {
				tell({ stage: 'downloading', total, completed: Math.round((total * step) / steps) });
				return;
			}
			clearInterval(timer);
			stop = null;
			tell({ stage: 'checking', total, completed: total });
			tell({ stage: 'done', total, completed: total });
			pulled.add(suggested.id);
			resolve('done');
		}, 100);
		stop = () => {
			clearInterval(timer);
			stop = null;
			resolve('stopped');
		};
	});
}

/** The commands of Ollama on this computer; `undefined` for any other. `servers` gives the
 *  servers added, as Settings › Ollama and other servers keeps them. */
export function ollamaCommand(
	cmd: string,
	a: Record<string, unknown>,
	servers: () => OwnServer[]
): unknown {
	switch (cmd) {
		case 'ollama_here': {
			if (!has('ollama-here')) return null;
			if (servers().some((s) => isHere(s.address))) return null;
			const found: OllamaHere = { address: HERE, version: '0.40.21' };
			return found;
		}
		case 'ollama_suggestions': {
			// As the shell (`kalamu_catalog::ollama_suggestions`): a server on another computer is
			// chosen for the memory typed, what fits first; this computer's memory is never read.
			const present = (a.models as string[] | undefined) ?? [];
			const another = a.anotherComputer === true;
			const typed = typeof a.memoryGb === 'number' ? a.memoryGb : null;
			const memory = another && typed !== null && typed >= 1 && typed <= 4096 ? typed : null;
			const rank = (fits: boolean | null) => (fits === true ? 0 : fits === null ? 1 : 2);
			const models = SUGGESTED.filter(
				(x) => !pulled.has(x.id) && !present.some((p) => sameModel(p, x.id))
			)
				.map((model) => ({
					model,
					fits:
						memory === null || model.for_memory_gb === null ? null : model.for_memory_gb <= memory
				}))
				.sort((x, y) => rank(x.fits) - rank(y.fits));
			const answer: OllamaSuggestions = { another_computer: another, memory_gb: memory, models };
			return answer;
		}
		case 'pull_ollama_model':
			return pull(String(a.address ?? ''), String(a.model ?? ''));
		case 'stop_ollama_pull':
			stop?.();
			return null;
		default:
			return undefined;
	}
}
