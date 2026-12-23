// The downloads of Settings › Offline models: one at a time, asked for first when the model needs
// more memory than this computer has, followed while it runs, and what each engine's list puts
// first meanwhile. Made as the page is, whose life its listeners and timers share.

import { onMount } from 'svelte';
import { describeError } from './errors.js';
import { messages } from './i18n/index.js';
import { allOf, keptIds, memoryGb, withDownload } from './offlineList.js';
import { app, refreshOffline } from './state.svelte.js';
import { api, listenWhileMounted, on } from './tauri.js';
import { sayFailure, toast } from './toast.svelte.js';

/** The status read again; what kept it from being read is said in the failure toast. */
export const reread = () => refreshOffline().catch(sayFailure);

const say = (e: unknown) => toast(describeError(e, messages()), { kind: 'error' });

// A download that says nothing (one `kalamu-cli` started through the app, or one waiting
// for its server) is still followed, by the status read again every few seconds.
const SILENT_FOR = 3000;

export class OfflineDownloads {
	/** The model whose Download was just clicked, until the shell says it is downloading or the
	 *  download ends: its row says so at once and no second download can be started meanwhile. */
	starting = $state<string | null>(null);
	/** Pending confirmation before downloading a red ("unlikely") model larger than system RAM. */
	large = $state<{ id: string; name: string; needGb: number } | null>(null);
	/** The ids listed first in each engine, read again only while nothing downloads, so that a
	 *  row does not move under the pointer as its download starts; it moves up once it ends. */
	first = $state<Set<string>>(new Set());
	readonly busy = $derived(
		this.starting !== null || (!!app.offline && allOf(app.offline).some((s) => s.downloading))
	);

	/** Whether `first` was read once: while a download runs it is not read again. */
	#settled = false;
	/** When a download last said how far it had come. */
	#said = 0;

	constructor() {
		$effect(() => {
			const offline = app.offline;
			if (!offline || (this.busy && this.#settled)) return;
			this.#settled = true;
			this.first = keptIds(offline);
		});
		// A download says how far it has come twice a second (`offline-download`): the one figure
		// is put in the status held, in place of the whole status read again, which lists every
		// engine's folder on the disk.
		onMount(() =>
			listenWhileMounted(() =>
				on.offlineDownload((progress) => {
					this.#said = Date.now();
					if (app.offline) app.offline = withDownload(app.offline, progress);
				})
			)
		);
		$effect(() => {
			if (!this.busy) return;
			const quiet = setInterval(() => {
				if (Date.now() - this.#said >= SILENT_FOR) void reread();
			}, SILENT_FOR);
			return () => clearInterval(quiet);
		});
	}

	/** Asks first when a model is rated red (`unlikely`) for this computer's memory. */
	request(id: string, name: string) {
		if (this.busy) return;
		const fit = app.offline?.model_usability?.[id];
		if (fit?.level === 'unlikely' && memoryGb(app.offline?.hardware) > 0) {
			this.large = { id, name, needGb: fit.recommended_memory_gb };
			return;
		}
		void this.start(id);
	}

	async start(id: string) {
		if (this.busy) return;
		this.large = null;
		this.starting = id;
		const started = api.downloadModel(id);
		await reread();
		try {
			await started;
		} catch (e) {
			if (!(typeof e === 'object' && e && 'id' in e && e.id === 'offline.cancelled')) say(e);
		} finally {
			this.starting = null;
			await reread();
		}
	}

	cancel() {
		void api.cancelModelDownload().catch(say);
	}

	async remove(id: string) {
		try {
			await api.removeModel(id);
		} catch (e) {
			say(e);
		} finally {
			await reread();
		}
	}
}
