// The bridge's commands for the researcher's own servers (Settings › Ollama and other servers): found,
// each model tried, saved and removed; and Ollama on this computer with its suggested models.
// Spread into `api` in `tauri.ts`, which callers import.

import type { FoundServer } from './bindings/FoundServer.js';
import type { ModelTrial } from './bindings/ModelTrial.js';
import type { OllamaHere } from './bindings/OllamaHere.js';
import type { OwnServer } from './bindings/OwnServer.js';
import type { PullEnd } from './bindings/PullEnd.js';
import type { ServerDraft } from './bindings/ServerDraft.js';
import type { OllamaSuggestions } from './bindings/OllamaSuggestions.js';
import type { TrialModel } from './bindings/TrialModel.js';
import type { TrialServer } from './bindings/TrialServer.js';
import { invoke } from './tauriCore.js';

export const serversApi = {
	/** The researcher's servers (Settings › Ollama and other servers), in the order they were added. */
	listServers: () => invoke<OwnServer[]>('list_servers'),
	/** Asks the server at `address` what it is and what models it has, with the key typed, or
	 *  the one saved for the server `id` when it is being changed; said on another computer when
	 *  `anotherComputer` (*This address leads to another computer*). `search` names a search the
	 *  researcher asked for: a server that starts only when it is asked is waited for, for a few
	 *  minutes, and `cancelServerTrial` stops it. Without one, no server is waited for. */
	findServer: (
		address: string,
		key: string | null,
		id: string | null,
		asksKey: boolean,
		anotherComputer: boolean,
		search: string | null = null
	) => invoke<FoundServer>('find_server', { address, key, id, asksKey, anotherComputer, search }),
	/** Tries a model on a server as the draft stands, saved or not; may take minutes while the
	 *  server loads it. `trial` names it for `cancelServerTrial`. */
	tryServerModel: (trial: string, server: TrialServer, model: TrialModel, key: string | null) =>
		invoke<ModelTrial>('try_server_model', { trial, server, model, key }),
	/** Stops a trial, or a search named `trial`. */
	cancelServerTrial: (trial: string) => invoke<void>('cancel_server_trial', { trial }),
	/** Saves a server, each model doing what its trial showed; the catalogue changes with it
	 *  (`catalogChanged`). A key typed is kept in the system's keychain. */
	saveServer: (server: ServerDraft, key: string | null) =>
		invoke<OwnServer>('save_server', { server, key }),
	/** Removes a server, its key and the consent given to it; its jobs and results stay. */
	removeServer: (id: string) => invoke<void>('remove_server', { id }),
	/** Ollama answering at its usual address on this computer and not added yet, asked once and
	 *  briefly; none otherwise (#374). */
	ollamaHere: () => invoke<OllamaHere | null>('ollama_here'),
	/** The models Kalamu suggests downloading, less `models`, those the server lists now (#374):
	 *  for a server on another computer, chosen for `memoryGb` when it is typed (#502). */
	ollamaSuggestions: (models: string[], anotherComputer: boolean, memoryGb: number | null) =>
		invoke<OllamaSuggestions>('ollama_suggestions', { models, anotherComputer, memoryGb }),
	/** Asks Ollama at `address`, this computer's only (an SSH tunnel's end included), to download
	 *  the suggested `model`; progress comes as `ollamaPull` events. Ends once Ollama has it, or
	 *  stopped. */
	pullOllamaModel: (address: string, model: string, anotherComputer: boolean) =>
		invoke<PullEnd>('pull_ollama_model', { address, model, anotherComputer }),
	/** Stops the download under way; Ollama keeps what came down. */
	stopOllamaPull: () => invoke<void>('stop_ollama_pull')
};
