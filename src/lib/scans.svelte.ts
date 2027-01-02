// The scans or PDFs paired with a job's imported PAGE/ALTO XML extractions (#699), as its job
// page and review show them: read once, then updated when the researcher pairs another or takes
// it away. Scans stay where they lie and are never sent during import or pairing.

import { SvelteMap } from 'svelte/reactivity';
import { Action } from './action.svelte.js';
import type { ScanLook } from './bindings/ScanLook.js';
import { messages } from './i18n/index.js';
import { ocrXmlApi } from './tauriOcrXml.js';
import { toast } from './toast.svelte.js';

export class Scans {
	ready = $state(false);
	readonly action = new Action();
	readonly #of = new SvelteMap<string, ScanLook>();
	readonly #jobId: string;
	readonly #onchange?: (sourceId: string) => void | Promise<void>;

	constructor(jobId: string, onchange?: (sourceId: string) => void | Promise<void>) {
		this.#jobId = jobId;
		this.#onchange = onchange;
	}

	load(): Promise<boolean> {
		return this.action.run(async () => {
			const paired = await ocrXmlApi.scans(this.#jobId);
			this.#of.clear();
			for (const { source_id, scan } of paired) this.#of.set(source_id, scan);
			this.ready = true;
		});
	}

	of(sourceId: string): ScanLook | null {
		return this.#of.get(sourceId) ?? null;
	}

	/** Pairs scan/PDF path(s) with an imported XML extraction, replacing any earlier scan. */
	pair(sourceId: string, paths: string[]): Promise<boolean> {
		if (paths.length === 0) return Promise.resolve(false);
		return this.action.run(async () => {
			const scan = await ocrXmlApi.pair(this.#jobId, sourceId, paths);
			if (!scan) return;
			this.#of.set(sourceId, scan);
			await this.#onchange?.(sourceId);
			toast(messages().ocrXml.paired(scan.file_name));
		});
	}

	unpair(sourceId: string): Promise<boolean> {
		return this.action.run(async () => {
			await ocrXmlApi.pair(this.#jobId, sourceId, null);
			this.#of.delete(sourceId);
			await this.#onchange?.(sourceId);
			toast(messages().ocrXml.unpaired);
		});
	}
}
