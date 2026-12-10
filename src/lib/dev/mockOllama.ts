// Ollama on this computer in the browser preview, as the shell answers for it (#374,
// `commands/ollama_here.rs`): found at its usual address only with `?ollama-here`, and then
// only until a server at that address is added. Development builds only.

import type { OllamaHere } from '../bindings/OllamaHere.js';
import type { OwnServer } from '../bindings/OwnServer.js';

const HERE = 'http://localhost:11434';

const has = (flag: string) =>
	typeof location !== 'undefined' && new URLSearchParams(location.search).has(flag);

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

/** The commands of Ollama on this computer; `undefined` for any other. `servers` gives the
 *  servers added, as Settings › Other servers keeps them. */
export function ollamaCommand(
	cmd: string,
	_a: Record<string, unknown>,
	servers: () => OwnServer[]
): unknown {
	switch (cmd) {
		case 'ollama_here': {
			if (!has('ollama-here')) return null;
			if (servers().some((s) => isHere(s.address))) return null;
			const found: OllamaHere = { address: HERE, version: '0.40.21' };
			return found;
		}
		default:
			return undefined;
	}
}
