<script lang="ts" module>
	import type { ModelTrial } from '#lib/bindings/ModelTrial.js';
	import type { OwnModel } from '#lib/bindings/OwnModel.js';

	/** Where a model's trial stands, in Settings › Ollama and other servers. */
	export type TrialState =
		| { stage: 'waiting' }
		| { stage: 'trying'; trial: string }
		| { stage: 'done'; result: ModelTrial }
		| { stage: 'stopped' }
		/** The trial could not be made at all (the server gone, the model no longer on it). */
		| { stage: 'failed'; error: string }
		/** Added before at this address: its stored trial holds, and it is not tried again. */
		| { stage: 'kept'; model: OwnModel };
</script>

<script lang="ts">
	// One model's trial as it goes: waiting its turn, trying (with a Stop, since a model can take
	// minutes to load), then its two results, *Reads pages* and *Fills an analysis's form*, each
	// yes or no with what follows from it, with *Says where its text sits* between them for a model
	// that does, and for a decision model *Answers quick decisions*; or why there was no answer,
	// with the server's own words.
	import ModelLoadLine from './ModelLoadLine.svelte';
	import { describeError } from '#lib/errors.js';
	import { formatDay, messages } from '#lib/i18n/index.js';
	import { trialReasons } from '#lib/servers.js';

	let {
		state,
		model,
		onstop
	}: {
		state: TrialState;
		/** The model's name on the server, for the sentence when it is left out. */
		model: string;
		onstop: (trial: string) => void;
	} = $props();

	const m = messages();
	const s = m.servers;
</script>

{#snippet decision(pictures: boolean)}
	<!-- A decision model's result: a quick decision of known answers. -->
	<dl class="results">
		<div>
			<dt>{s.decides}</dt>
			<dd>
				<span class="chip ok">{s.yes}</span>
				<span class="muted">{pictures ? s.decidesPicturesYes : s.decidesYes}</span>
			</dd>
		</div>
	</dl>
{/snippet}

{#snippet results(does: {
	reads_pages: boolean;
	places_text?: boolean | null;
	fills_forms: boolean;
	transcribes_audio?: boolean;
	embeds?: number | null;
	decides?: boolean;
	decides_pictures?: boolean;
})}
	{#if does.decides && !does.reads_pages && !does.fills_forms && !does.transcribes_audio}
		<!-- A model that only decides: its one result. -->
		{@render decision(does.decides_pictures ?? false)}
	{:else if (does.embeds ?? null) !== null && !does.reads_pages && !does.fills_forms}
		<!-- An embedding model's one result: the vector it gave (#373). -->
		<dl class="results">
			<div>
				<dt>{s.embeds}</dt>
				<dd>
					<span class="chip ok">{s.yes}</span>
					<span class="muted">{s.embedsYes(does.embeds ?? 0)}</span>
				</dd>
			</div>
		</dl>
	{:else if does.transcribes_audio && !does.reads_pages && !does.fills_forms}
		<!-- A speech model's one result on an OpenAI-style server (#283 / #466). -->
		<dl class="results">
			<div>
				<dt>{s.transcribesAudio}</dt>
				<dd>
					<span class="chip ok">{s.yes}</span>
					<span class="muted">{s.transcribesAudioYes}</span>
				</dd>
			</div>
		</dl>
	{:else}
		{@render work(does)}
		{#if does.decides}{@render decision(does.decides_pictures ?? false)}{/if}
	{/if}
{/snippet}

{#snippet work(does: {
	reads_pages: boolean;
	places_text?: boolean | null;
	fills_forms: boolean;
	decides?: boolean;
})}
	<dl class="results">
		<div>
			<dt>{s.readsPages}</dt>
			<dd>
				<span class={['chip', { ok: does.reads_pages }]}>{does.reads_pages ? s.yes : s.no}</span>
				<span class="muted">{does.reads_pages ? s.readsPagesYes : s.readsPagesNo}</span>
			</dd>
		</div>
		{#if does.places_text}
			<!-- Only where it does: most models place no text, and lack nothing they were asked for. -->
			<div>
				<dt>{s.placesText}</dt>
				<dd>
					<span class="chip ok">{s.yes}</span>
					<span class="muted">{s.placesTextYes}</span>
				</dd>
			</div>
		{/if}
		<div>
			<dt>{s.fillsForms}</dt>
			<dd>
				<span class={['chip', { ok: does.fills_forms }]}>{does.fills_forms ? s.yes : s.no}</span>
				<span class="muted">{does.fills_forms ? s.fillsFormsYes : s.fillsFormsNo}</span>
			</dd>
		</div>
	</dl>
	{#if does.reads_pages && does.fills_forms}
		<p class="muted small">{s.both}</p>
	{:else if !does.reads_pages && !does.fills_forms && !does.decides}
		<p class="warning small">
			{s.neither}
			{describeError({ id: 'server.did_nothing', params: { model } }, m)}
		</p>
	{/if}
{/snippet}

<!-- Read out as the trial moves on. -->
<div class="trial" role="status">
	{#if state.stage === 'waiting'}
		<p class="muted small">{s.waiting}</p>
	{:else if state.stage === 'trying'}
		{const trial = $derived(state.trial)}
		<div class="trying">
			<span class="pulse" aria-hidden="true"></span>
			<p class="small">{s.trying}</p>
			<button type="button" class="btn sm" onclick={() => onstop(trial)}>{s.stop}</button>
		</div>
	{:else if state.stage === 'stopped'}
		<p class="muted small">{s.stopped}</p>
	{:else if state.stage === 'failed'}
		<p class="err small">{state.error}</p>
	{:else if state.stage === 'kept'}
		{@render results(state.model)}
		{#if state.model.tried_at}<p class="muted small">
				{s.kept(formatDay(state.model.tried_at))}
			</p>{/if}
	{:else if state.result.failure}
		<p class="err small">
			{s.noAnswer(describeError({ id: state.result.failure }, m))}
		</p>
		{#if state.result.words}
			<figure class="words">
				<figcaption class="muted small">{s.said}</figcaption>
				<blockquote class="own-direction" lang="">{state.result.words}</blockquote>
			</figure>
		{/if}
	{:else}
		{@render results(state.result)}
		<!-- Why it was not found to do something, as the trial saw it (#372). -->
		{#each trialReasons(m, state.result) as reason, i (i)}
			<p class="muted small reason">{reason}</p>
		{/each}
		<!-- How it runs on the server, as the server said after the trial (#375). -->
		{#if state.result.load}<ModelLoadLine load={state.result.load} />{/if}
	{/if}
</div>

<style>
	.trial {
		display: grid;
		gap: var(--space-2);
		min-width: 0;
	}
	.trial p {
		margin: 0;
	}
	.small {
		font-size: var(--type-sm);
	}
	.reason {
		overflow-wrap: anywhere;
	}
	.trying {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-3);
	}
	.trying p {
		flex: 1 1 16rem;
		color: var(--text-secondary);
	}
	/* A slow beat while the server loads the model: something is happening, without a figure
	   that would promise how long. */
	.pulse {
		width: 8px;
		height: 8px;
		border-radius: 4px;
		background: var(--text-secondary);
		animation: pulse 1.4s ease-in-out infinite;
		flex: none;
	}
	@keyframes pulse {
		50% {
			opacity: 0.25;
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.pulse {
			animation: none;
		}
	}
	/* Each result on its line: the question, yes or no, then what follows from it, each in a
	   column of its own so both rows line up however long either explanation is, in any
	   language; an explanation too long wraps in its column, never under the chip. */
	.results {
		display: grid;
		grid-template-columns: max-content max-content minmax(0, 1fr);
		align-items: baseline;
		gap: var(--space-1) var(--space-2);
		margin: 0;
		font-size: var(--type-sm);
	}
	.results > div,
	.results dd {
		display: contents;
	}
	.results dt {
		color: var(--text-secondary);
		font-weight: 500;
		margin-right: var(--space-1);
	}
	.chip {
		min-width: 2.5rem;
		justify-content: center;
	}
	.err {
		color: var(--danger);
	}
	.warning {
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--warn-border);
		background: var(--warn-wash);
		border-radius: var(--radius-control);
	}
	.words {
		display: grid;
		gap: var(--space-1);
		margin: 0;
	}
	blockquote {
		margin: 0;
		max-height: 8rem;
		overflow: auto;
		padding: var(--space-2) var(--space-3);
		border-left: 2px solid var(--line-strong);
		background: var(--surface-1);
		font-size: var(--type-sm);
		overflow-wrap: anywhere;
		white-space: pre-wrap;
	}
	/* Stacked where the window leaves the answers too little room beside the questions. */
	@media (max-width: 960px) {
		.results {
			grid-template-columns: max-content minmax(0, 1fr);
		}
		.results dt {
			grid-column: 1 / -1;
			margin-right: 0;
		}
	}
</style>
