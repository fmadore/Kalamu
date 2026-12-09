// After a sample (#215), on its job's page: every page with one of its set-ups, priced with the
// pages it read taken from the cache, and another model on the same pages; and from any finished
// job (#361), another model on its documents (`CompareDialog`). The engine makes
// both jobs from the sample, copying its set-ups as they ran; here the researcher agrees to what
// is sent, as New job asks, and the job made starts and opens.

import type { Catalog } from './bindings/Catalog.js';
import type { CompareRequest } from './bindings/CompareRequest.js';
import type { Job } from './bindings/Job.js';
import type { KeptProject } from './bindings/KeptProject.js';
import type { RestEstimate } from './bindings/RestEstimate.js';
import type { Setup } from './bindings/Setup.js';
import type { SetupRequest } from './bindings/SetupRequest.js';
import { mayStart } from './dialogs.js';
import { staysHere } from './catalogText.js';
import { describeError } from './errors.js';
import { messages } from './i18n/index.js';
import { inputOf, type Mode, rulesFor } from './newJob.js';
import { type Draft, newDraft } from './newJobModels.js';
import { launch } from './newJobStart.svelte.js';
import { app, canRun, go } from './state.svelte.js';
import { api } from './tauri.js';

/** A set-up as it was asked for: what the questions before sending read. */
export function requestOf(setup: Setup): SetupRequest {
	return {
		provider: setup.provider,
		model: setup.model,
		preset_id: setup.prompt.preset_id,
		label: setup.label,
		options: setup.options,
		merge: setup.merge ? { provider: setup.merge.provider, model: setup.merge.model } : undefined
	};
}

/** Whether a job is a sample: so many pages of each document. */
export function isSample(job: Job): boolean {
	return job.settings.sample_pages !== null;
}

/** Asks what sending to `setups` needs, then makes the job with `make` and starts it, its page
 * opened; false when the researcher declines. */
async function makeAndStart(
	job: Job,
	setups: SetupRequest[],
	make: () => Promise<Job>
): Promise<boolean> {
	const beside = job.output.destination.kind === 'beside_sources';
	if (!(await mayStart(setups, app.catalog, job.sources, beside))) return false;
	const made = await make();
	await launch(made.id, undefined);
	go({ name: 'jobs', jobId: made.id });
	return true;
}

/** The sample's next steps on its page: the rest with each set-up, and what it costs. */
export class SampleNext {
	readonly #job: Job;
	/** What every page with each set-up costs, by set-up; null when it cannot be said. */
	rests = $state<Record<string, RestEstimate | null>>({});
	busy = $state(false);
	error = $state<string | null>(null);
	/** The kept project the sample's documents belong to (#282): only engines on this computer
	 * are offered then, for the rest and for a comparison. */
	kept = $state<KeptProject | null>(null);

	constructor(job: Job) {
		this.#job = job;
	}

	/** Whether the rest may be offered with `setup`: always, but for a kept project's documents
	 * only when the set-up (and the step that combines, if any) stays on this computer. */
	offers(setup: Setup): boolean {
		if (!this.kept) return true;
		return [setup.provider, setup.merge?.provider]
			.filter((p): p is string => !!p)
			.every((p) => staysHere(app.catalog, p));
	}

	/** Asks the engine what the rest costs with each set-up, and whether the sample's documents
	 * belong to a kept project. */
	load(): void {
		api
			.jobKeptHere(this.#job.id)
			.then((kept) => (this.kept = kept))
			.catch(() => undefined);
		for (const setup of this.#job.setups) {
			api
				.restEstimate(this.#job.id, setup.id)
				.then((rest) => (this.rests[setup.id] = rest))
				.catch(() => (this.rests[setup.id] = null));
		}
	}

	/** Every page of the sample's documents with `setup`, started. */
	async runRest(setup: Setup): Promise<void> {
		const job = this.#job;
		this.busy = true;
		this.error = null;
		try {
			await makeAndStart(job, [requestOf(setup)], () =>
				api.restOfSample(job.id, setup.id, messages().jobs.sample.restName(job.name))
			);
		} catch (e) {
			this.error = describeError(e, messages());
		} finally {
			this.busy = false;
		}
	}
}

/** What every model compared with the sample must read: images when it read images. */
export function sampleInput(job: Job) {
	return inputOf(
		job.task as Mode,
		job.sources.map((source) => ({
			path: source.path,
			source,
			warnings: [],
			error: null,
			pieces: null
		}))
	);
}

/** The model first offered to compare with the sample: the first with a key (or on this
 * computer) that the sample does not use, asked what the sample asked; among `catalog`'s, the
 * engines on this computer alone for a kept project's documents. */
export function compareDraft(job: Job, catalog: Catalog = app.catalog!): Draft {
	const used = job.setups.map((s) => `${s.provider}/${s.model}`);
	const preset = job.setups.find((s) => s.prompt.preset_id)?.prompt.preset_id ?? null;
	return newDraft(catalog, rulesFor(app.rules, job.task), preset, canRun, used, sampleInput(job));
}

/** A comparison made from `job` as `request` asks, once the researcher agrees to what its new
 * set-up (`setup`, as New job would send it) sends, started and opened; false when they decline.
 * Throws what the engine refuses. */
export async function startComparison(
	job: Job,
	request: CompareRequest,
	setup: SetupRequest
): Promise<boolean> {
	return makeAndStart(job, [setup], () => api.compareJob(request));
}
