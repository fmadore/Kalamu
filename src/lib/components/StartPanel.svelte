<script lang="ts">
	import Icon from './Icon.svelte';
	import Missing from './Missing.svelte';
	import TermLink from './TermLink.svelte';
	// New job's summary, in view while the form scrolls: input count, actual destination, output,
	// what the job will cost at the pace chosen (model by model), spending limit, what still
	// stops it inline, the one action (Start), and saving the form as a pipeline.
	import type { EstimateRow } from '#lib/bindings/EstimateRow.js';
	import { ownOf } from '#lib/catalogText.js';
	import { currencyLabel, formatUsd, messages } from '#lib/i18n/index.js';
	import { paceSentence } from '#lib/modelLoad.js';
	import type { DestinationSummary } from '#lib/newJobSummary.js';
	import { shortcut } from '#lib/platform.js';

	import { app } from '#lib/state.svelte.js';

	let {
		estimates,
		cost,
		total,
		video,
		lengthUnknown = false,
		inputSummary,
		destination,
		outputSummary,
		paceLabel = null,
		hasSources,
		error,
		blocker,
		unblock = null,
		ready,
		reading,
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
		/** Compact count of the input files or videos (and sample if set). */
		inputSummary?: string;
		/** Actual destination of the current job's data, from the active catalogue and set-ups. */
		destination?: DestinationSummary;
		/** Compact output formats and destination line. */
		outputSummary?: { text: string; folderPath: string | null };
		/** Shown when batching (economy pace) is active. */
		paceLabel?: string | null;
		/** Whether at least one file or link has been added. */
		hasSources?: boolean;
		error: string | null;
		/** Why Start is unavailable, explained inline where Start is. */
		blocker: string | null;
		/** Where what stops Start is put right, when it is elsewhere (Settings). */
		unblock?: { label: string; open: () => void } | null;
		ready: boolean;
		/** Files just added are being read: Start waits for them, and says so. */
		reading: boolean;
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

	const sourcesPresent = $derived(hasSources ?? (estimates.length > 0 || video));
	const allFree = $derived(
		destination?.allFreeHere === true ||
			(estimates.length > 0 && estimates.every((row) => row.nothing_to_pay))
	);
	const showFacts = $derived(
		inputSummary !== undefined || destination !== undefined || outputSummary !== undefined
	);
</script>

<aside class="summary" aria-labelledby="estimate-label">
	{#if showFacts}
		<dl class="facts">
			{#if inputSummary !== undefined}
				<div class="fact">
					<dt>
						{m.newJob.summary.inputLabel}<span class="fact-colon" aria-hidden="true">
							{m.common.colon}
						</span>
					</dt>
					<dd class="num">{inputSummary}</dd>
				</div>
			{/if}
			{#if destination}
				<div class="fact">
					<dt>
						{m.newJob.summary.destinationLabel}<span class="fact-colon" aria-hidden="true">
							{m.common.colon}
						</span>
					</dt>
					<dd class="dest">
						<span class="dest-line">
							{#if destination.keptNote}
								<Icon name="lock" size={14} />
							{:else if destination.kind === 'local'}
								<Icon name="laptop" size={14} />
							{:else if destination.kind === 'external' || destination.kind === 'mixed'}
								<Icon name="cloud" size={14} />
							{/if}
							<span>{destination.text}</span>
						</span>
						{#if destination.keptNote}
							<span class="kept-note">{destination.keptNote}</span>
						{/if}
					</dd>
				</div>
			{/if}
			{#if outputSummary}
				<div class="fact">
					<dt>
						{m.newJob.summary.outputLabel}<span class="fact-colon" aria-hidden="true">
							{m.common.colon}
						</span>
					</dt>
					<dd title={outputSummary.folderPath ?? undefined}>{outputSummary.text}</dd>
				</div>
			{/if}
			{#if paceLabel}
				<div class="fact">
					<dt>
						{m.newJob.summary.paceLabel}<span class="fact-colon" aria-hidden="true">
							{m.common.colon}
						</span>
					</dt>
					<dd>{paceLabel}</dd>
				</div>
			{/if}
		</dl>
	{/if}

	<div class="estimate">
		<span id="estimate-label" class="label">{m.newJob.estimate}<TermLink term="tokens" /></span>
		{#if !sourcesPresent}
			<p class="hint pre-input">
				{video
					? m.newJob.estimateVideo
					: allFree
						? m.newJob.summary.freeHere
						: m.newJob.summary.addFilesForCost}
			</p>
		{:else if allFree && !video}
			<strong class="total total-free">{m.newJob.summary.freeHere}</strong>
			{#if estimates.length > 0}
				<ul class="rows">
					{#each estimates as row, i (`${i}/${row.provider}/${row.model}/${row.merge}`)}
						<li>
							<span class="model-name mono">
								{row.merge ? m.newJob.mergeRow(row.model) : row.model}
							</span>
							<span class="cost cost-text">{m.newJob.estimateHere}</span>
							{#if row.pace}<span class="pace">{paceSentence(m, row.pace)}</span>{/if}
						</li>
					{/each}
				</ul>
			{/if}
		{:else}
			<strong class="total mono">
				{#if estimates.length > 0 && total !== null}{formatUsd(total)}{:else}<Missing />{/if}
			</strong>
			{#if video}
				<p class="hint">{m.newJob.estimateVideo}</p>
			{:else if estimates.length > 0}
				<ul class="rows">
					{#each estimates as row, i (`${i}/${row.provider}/${row.model}/${row.merge}`)}
						{const rowPrice = $derived(row.nothing_to_pay ? null : cost(row))}
						<li>
							<span class="model-name mono">
								{row.merge ? m.newJob.mergeRow(row.model) : row.model}
							</span>
							<span class={['cost', { mono: rowPrice !== null, 'cost-text': rowPrice === null }]}>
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
				<p class="hint">
					{lengthUnknown ? m.newJob.estimateLengthNote : m.newJob.estimateNote}
				</p>
			{/if}
		{/if}
	</div>

	{#if error}
		<p class="chip danger wrap-chip" role="alert">{error}</p>
	{/if}

	<div class="go">
		{#if analysisAfter}
			<p class="hint">{m.spending.ceilingAnalysis}</p>
		{:else if !allFree}
			<label class="field ceiling">
				<span>{m.spending.ceiling(currencyLabel())}</span>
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
			<p class="hint disclosure-notice" role="status">{m.newJob.withPageDisclosure}</p>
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
			{starting ? m.newJob.starting : reading ? m.newJob.inspecting : m.newJob.start}<span
				class="kbd"
			>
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
		max-width: 60ch;
	}
	.summary {
		position: sticky;
		top: 0;
		align-self: start;
		display: grid;
		/* Never wider than its column: a long line inside wraps rather than widening the page. */
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-4);
		min-height: calc(100vh - 3.5rem);
		align-content: start;
		padding: var(--space-4) var(--space-5);
		border-left: 1px solid var(--line);
		background: var(--surface-1);
	}
	.facts {
		display: grid;
		gap: var(--space-2);
		margin: 0;
		padding-bottom: var(--space-3);
		border-bottom: 1px solid var(--line);
	}
	.fact {
		display: grid;
		gap: 2px;
		min-width: 0;
	}
	.fact dt {
		font-size: 0.75rem;
		font-weight: 500;
		color: var(--text-muted);
	}
	.fact-colon {
		display: none;
	}
	.fact dd {
		margin: 0;
		font-size: var(--type-xs);
		color: var(--text-body);
		overflow-wrap: anywhere;
	}
	.dest {
		display: grid;
		gap: 2px;
	}
	.dest-line {
		display: inline-flex;
		align-items: baseline;
		gap: var(--space-1);
		color: var(--text-bright);
		font-weight: 500;
	}
	.dest-line :global(.icon) {
		align-self: center;
		color: var(--text-secondary);
	}
	.kept-note {
		font-size: 0.75rem;
		color: var(--text-secondary);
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
	.total-free {
		font-size: var(--type-lg);
		letter-spacing: -0.01em;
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
		overflow-wrap: anywhere;
	}
	.unblock {
		justify-self: start;
		white-space: normal;
		text-align: left;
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
		flex-wrap: wrap;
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
			gap: var(--space-2) var(--space-4);
			padding: var(--space-3) var(--space-4);
			border-left: 0;
			border-top: 1px solid var(--line);
			box-shadow: 0 -10px 24px -18px rgba(23, 22, 18, 0.35);
		}
		.facts {
			grid-column: 1 / -1;
			display: flex;
			flex-wrap: wrap;
			gap: var(--space-1) var(--space-4);
			padding-bottom: var(--space-2);
		}
		.fact {
			display: inline-flex;
			flex-wrap: wrap;
			align-items: baseline;
			gap: var(--space-1);
		}
		.fact-colon {
			display: inline;
		}
		.summary .rows,
		.summary .hint:not(.pre-input):not(.disclosure-notice),
		.summary .ceiling small {
			display: none;
		}
		.total {
			font-size: var(--type-xl);
		}
		.total-free {
			font-size: var(--type-md);
		}
	}
	/* Keep the input, destination and price together beside the two rows of actions. */
	@media (min-width: 521px) and (max-width: 1100px) and (min-height: 461px) and (max-height: 720px) {
		.summary {
			grid-template-columns: minmax(0, 1fr) auto;
			gap: 2px var(--space-3);
			padding: var(--space-2) var(--space-4);
		}
		.facts,
		.estimate {
			grid-column: 1;
			padding: 0;
			border: 0;
			gap: 0 var(--space-2);
		}
		.facts {
			align-self: end;
		}
		.fact dt {
			position: absolute;
			width: 1px;
			height: 1px;
			overflow: hidden;
			clip-path: inset(50%);
		}
		.fact dd {
			font-size: 0.75rem;
			line-height: 1.35;
		}
		.estimate {
			align-self: start;
			display: flex;
			flex-wrap: wrap;
			align-items: baseline;
		}
		.summary .go {
			grid-column: 2;
			grid-row: 1 / span 2;
			grid-template-columns: auto auto;
			align-items: center;
			gap: var(--space-1) var(--space-2);
		}
		.go > :not(.ceiling):not(.primary) {
			grid-column: 1/-1;
		}
		.go .lg {
			min-height: var(--control-md);
			padding: 0 var(--space-3);
		}
		.ceiling {
			display: flex;
			align-items: center;
			gap: var(--space-1);
		}
		.ceiling input {
			max-width: 4rem;
		}
		.blocker {
			max-width: 19rem;
		}
	}
	/* Smallest zoomed viewport (427 × 373 at 150 %): flow naturally at the bottom of the form so
	   a sticky bar never covers half the viewport and every control fits without sideways scroll. */
	@media (max-width: 520px), (max-width: 1100px) and (max-height: 460px) {
		.summary {
			position: static;
			display: grid;
			grid-template-columns: minmax(0, 1fr);
			gap: var(--space-3);
			padding: var(--space-3) var(--space-4);
			box-shadow: none;
		}
		.summary .go {
			display: grid;
			grid-template-columns: minmax(0, 1fr);
		}
		.go .btn {
			white-space: normal;
			max-width: 100%;
		}
	}
</style>
