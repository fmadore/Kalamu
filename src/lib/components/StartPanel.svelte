<script lang="ts">
	import Missing from './Missing.svelte';
	import TermLink from './TermLink.svelte';
	// New job's summary, in view while the form scrolls: what the job will cost, at the pace
	// chosen, model by model; what still stops it; the one action, Start; and saving the form as
	// a pipeline.
	import type { EstimateRow } from '#lib/bindings/EstimateRow.js';
	import { formatUsd, messages } from '#lib/i18n/index.js';
	import { paceSentence } from '#lib/modelLoad.js';
	import { ownOf } from '#lib/catalogText.js';
	import { shortcut } from '#lib/platform.js';
	import { app } from '#lib/state.svelte.js';

	let {
		estimates,
		cost,
		total,
		video,
		lengthUnknown = false,
		error,
		blocker,
		unblock = null,
		ready,
		starting,
		canSave,
		naming = $bindable(),
		ceiling = $bindable(),
		analysisAfter = false,
		withPageNotice = false,
		onstart,
		onsave
	}: {
		/** The estimate for each model of the job, a merging model on a row of its own. */
		estimates: EstimateRow[];
		/** A row's cost at the pace chosen; null when it cannot be known. */
		cost: (row: EstimateRow) => number | null;
		/** The whole job's cost at the pace chosen; null when it cannot be known. */
		total: number | null;
		/** Videos are added, whose cost is known only once they are read. */
		video: boolean;
		/** A recording or video is added whose length could not be read, so it has no price. */
		lengthUnknown?: boolean;
		error: string | null;
		/** Why Start is unavailable, when the form cannot say it where the user is looking. */
		blocker: string | null;
		/** Where what stops Start is put right, when it is elsewhere (Settings › Offline models
		 * for a model not downloaded): its button's label and what it opens. */
		unblock?: { label: string; open: () => void } | null;
		ready: boolean;
		starting: boolean;
		/** The form has set-ups to save as a pipeline. */
		canSave: boolean;
		/** The name being typed for a new pipeline, while saving one. */
		naming: string | null;
		/** Stop at…, in US dollars as typed: empty for no ceiling. */
		ceiling: string;
		/** An analysis follows: each of the two jobs takes the default ceiling instead. */
		analysisAfter?: boolean;
		/** Text correction is sending each page's image alongside its text (#262). */
		withPageNotice?: boolean;
		onstart: () => void;
		/** Saves the form as a pipeline under the name typed. */
		onsave: () => void;
	} = $props();
	const m = messages();
</script>

<aside class="summary" aria-labelledby="estimate-label">
	<div class="estimate">
		<span id="estimate-label" class="label">{m.newJob.estimate}<TermLink term="tokens" /></span>
		<strong class="total mono">
			{#if estimates.length > 0 && total !== null}{formatUsd(total)}{:else}<Missing />{/if}
		</strong>
		{#if video}
			<p class="hint">{m.newJob.estimateVideo}</p>
		{:else if estimates.length > 0}
			<ul class="rows">
				{#each estimates as row, i (`${i}/${row.provider}/${row.model}/${row.merge}`)}
					{@const rowPrice = row.nothing_to_pay ? null : cost(row)}
					<li>
						<span class="model-name mono">
							{row.merge ? m.newJob.mergeRow(row.model) : row.model}
						</span>
						<span class="cost" class:mono={rowPrice !== null} class:cost-text={rowPrice === null}>
							<!-- Nothing to pay on this computer, as the engine decides it (#412). -->
							{row.nothing_to_pay
								? m.newJob.estimateHere
								: rowPrice !== null
									? formatUsd(rowPrice)
									: lengthUnknown
										? m.newJob.estimateLength
										: ownOf(app.catalog, row.provider)
											? m.newJob.estimateNotPriced
											: m.newJob.estimateUnknown}
						</span>
						<!-- How long a page took on the server, from the pages it read there (#375). -->
						{#if row.pace}<span class="pace">{paceSentence(m, row.pace)}</span>{/if}
					</li>
				{/each}
			</ul>
			<p class="hint">{lengthUnknown ? m.newJob.estimateLengthNote : m.newJob.estimateNote}</p>
		{/if}
	</div>

	{#if error}
		<p class="chip danger wrap-chip" role="alert">{error}</p>
	{/if}

	<div class="go">
		{#if analysisAfter}
			<p class="hint">{m.spending.ceilingAnalysis}</p>
		{:else}
			<label class="field ceiling">
				<span>{m.spending.ceiling}</span>
				<input
					type="text"
					inputmode="decimal"
					bind:value={ceiling}
					aria-describedby="ceiling-hint"
				/>
				<small id="ceiling-hint">{m.spending.ceilingHint}</small>
			</label>
		{/if}
		{#if withPageNotice}
			<p class="hint" role="status">{m.newJob.withPageDisclosure}</p>
		{/if}
		{#if blocker && !starting}
			<p class="blocker" id="start-blocker">{blocker}</p>
			{#if unblock}
				<button class="btn sm unblock" onclick={unblock.open}>{unblock.label}</button>
			{/if}
		{/if}
		<button
			class="btn primary lg"
			disabled={!ready || starting}
			aria-describedby={blocker && !starting ? 'start-blocker' : undefined}
			onclick={onstart}
		>
			{starting ? m.newJob.starting : m.newJob.start}<span class="kbd">
				{shortcut(m.newJob.startShortcut)}
			</span>
		</button>
		{#if naming === null}
			<button class="btn" disabled={!canSave} onclick={() => (naming = '')}>
				{m.newJob.pipelineSave}
			</button>
		{:else}
			<form
				class="naming"
				onsubmit={(e) => {
					e.preventDefault();
					onsave();
				}}
			>
				<!-- svelte-ignore a11y_autofocus -->
				<input
					type="text"
					bind:value={naming}
					placeholder={m.newJob.pipelineName}
					aria-label={m.newJob.pipelineName}
					autofocus
				/>
				<div class="naming-actions">
					<button class="btn" type="submit" disabled={!naming.trim()}>{m.common.save}</button>
					<button class="btn ghost" type="button" onclick={() => (naming = null)}>
						{m.common.cancel}
					</button>
				</div>
			</form>
		{/if}
	</div>
</aside>

<style>
	.hint {
		font-size: var(--type-xs);
		color: var(--text-muted);
		max-width: 60ch;
	}
	.summary {
		position: sticky;
		top: 0;
		align-self: start;
		display: grid;
		/* Never wider than its column: a long line inside wraps rather than widening the page. */
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-5);
		min-height: calc(100vh - 3.5rem);
		align-content: start;
		padding: var(--space-5);
		border-left: 1px solid var(--line);
		background: var(--surface-1);
	}
	.estimate {
		display: grid;
		gap: var(--space-2);
	}
	.total {
		font-size: 1.875rem;
		font-weight: 500;
		letter-spacing: -0.02em;
		color: var(--text-bright);
	}
	.rows {
		list-style: none;
		margin: 0;
		padding: 0;
		border-top: 1px solid var(--line);
	}
	.rows li {
		display: flex;
		flex-wrap: wrap;
		justify-content: space-between;
		align-items: baseline;
		gap: var(--space-1) var(--space-3);
		padding: var(--space-2) 0;
		border-bottom: 1px solid var(--line);
		font-size: var(--type-xs);
	}
	/* A model's name stays readable beside a short price; a sentence ("nothing to pay, on this
	   computer") and a pace line take full width beneath it rather than crushing the name. */
	.model-name {
		flex: 1 1 7rem;
		min-width: 0;
		overflow-wrap: anywhere;
	}
	.cost {
		flex: none;
		margin-inline-start: auto;
	}
	.cost-text {
		flex: 1 0 100%;
		margin-inline-start: 0;
		color: var(--text-secondary);
	}
	.pace {
		flex: 1 0 100%;
		color: var(--text-muted);
	}
	.wrap-chip {
		white-space: normal;
	}
	.go {
		display: grid;
		gap: var(--space-2);
	}
	/* What still stops Start, said where Start is, in the footer too. */
	.blocker {
		margin: 0;
		font-size: var(--type-xs);
		color: var(--warn-text);
	}
	.unblock {
		justify-self: start;
	}
	.ceiling input {
		max-width: 10rem;
	}
	.naming {
		display: grid;
		gap: var(--space-2);
	}
	.naming-actions {
		display: flex;
		gap: var(--space-2);
	}
	@media (max-width: 1100px) {
		.summary {
			position: sticky;
			bottom: 0;
			top: auto;
			min-height: 0;
			grid-template-columns: minmax(0, 1fr) auto;
			align-items: center;
			padding: var(--space-3) var(--space-5);
			border-left: 0;
			border-top: 1px solid var(--line);
			box-shadow: 0 -10px 24px -18px rgba(23, 22, 18, 0.35);
		}
		.summary .rows,
		.summary .hint,
		.summary .ceiling small {
			display: none;
		}
		.total {
			font-size: var(--type-xl);
		}
	}
	/* Narrow and short as well (640 × 560, #388: the footer took a third of the window): the
	   cost on one line, and the ceiling, Start and Save as a pipeline in a row beside it,
	   wrapping as the width asks. Nothing is hidden that the wider footer shows: the cost, a
	   failure and what stops Start keep their place, each on a line of its own. */
	@media (max-width: 1100px) and (max-height: 720px) {
		.summary {
			display: flex;
			flex-wrap: wrap;
			align-items: center;
			gap: var(--space-2) var(--space-4);
			padding: var(--space-2) var(--space-4);
		}
		.estimate {
			display: flex;
			flex-wrap: wrap;
			align-items: baseline;
			gap: var(--space-1) var(--space-3);
			margin-inline-end: auto;
		}
		.summary .go {
			display: flex;
			flex-wrap: wrap;
			align-items: center;
			gap: var(--space-2) var(--space-3);
		}
		.summary > .wrap-chip,
		.blocker {
			flex: 1 0 100%;
		}
		.ceiling {
			display: flex;
			align-items: center;
			gap: var(--space-2);
		}
		.ceiling input {
			max-width: 6rem;
		}
		.go .lg {
			min-height: var(--control-md);
			padding-block: 0;
		}
	}
</style>
