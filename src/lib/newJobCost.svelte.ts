// What New job's form costs: the engine's estimate followed as the form changes, the pace it
// can go at, and the whole job's price at each.

import type { Estimate } from './bindings/Estimate.js';
import type { EstimateRow } from './bindings/EstimateRow.js';
import type { Pace } from './bindings/Pace.js';
import { formatUsd, messages } from './i18n/index.js';
import type { JobChoices } from './newJobChoices.svelte.js';
import { followEstimate, tooLongOf } from './newJobEstimate.svelte.js';
import type { JobFiles } from './newJobFiles.svelte.js';

export class JobCost {
	readonly #choices: JobChoices;
	readonly #m = messages();
	estimate = $state<Estimate | null>(null);
	/** The estimate for each model of the job. */
	readonly rows = $derived(this.estimate?.rows ?? []);
	/** A text too long for a model chosen, which the engine would refuse: Start stays off. */
	readonly tooLong = $derived.by(() => tooLongOf(this.estimate, this.#choices.catalog, this.#m));
	/** Economy mode is offered when one of the chosen models goes through a batch service. */
	readonly economyOffered = $derived.by(
		() => this.#choices.mode !== 'youtube' && this.rows.some((r) => r.estimate.economy_usd !== null)
	);
	/** The pace the job goes at: the one chosen, when it is offered. */
	readonly pace = $derived.by<Pace>(() => (this.economyOffered ? this.#choices.pace : 'fast'));
	readonly total = $derived.by(() => this.totalFor(this.pace));
	/** The pace in a few words, with what economy mode would save. */
	readonly paceSummary = $derived.by(() => {
		if (this.pace === 'economy') return this.#m.newJob.batchEconomyShort;
		const economy = this.totalFor('economy');
		const fast = this.totalFor('fast');
		if (economy !== null && (fast === null || economy < fast)) {
			return `${this.#m.newJob.batchFastShort} · ${this.#m.newJob.batchSaveHint(formatUsd(economy))}`;
		}
		return this.#m.newJob.batchFastShort;
	});

	/** Made while a component is set up: the estimate is followed until it ends. */
	constructor(choices: JobChoices, files: JobFiles) {
		this.#choices = choices;
		followEstimate(
			() => ({
				task: choices.task,
				sources: $state.snapshot(files.sources),
				setups: $state.snapshot(choices.requests),
				sample_pages: choices.sample && choices.paged ? choices.samplePages : null,
				sample_spread: choices.sample && choices.paged && choices.sampleSpread
			}),
			(e) => (this.estimate = e)
		);
	}

	/** The whole job at a pace, as the engine sums it; none while a price or a video's length
	 * is unknown. */
	totalFor = (at: Pace): number | null =>
		(at === 'economy' ? this.estimate?.total_economy_usd : this.estimate?.total_usd) ?? null;

	/** A model's cost at the job's pace; one without a batch service costs the same either way. */
	rowCost = (row: EstimateRow): number | null =>
		this.pace === 'economy' ? (row.estimate.economy_usd ?? row.estimate.usd) : row.estimate.usd;
}
