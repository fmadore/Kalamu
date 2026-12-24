<script lang="ts">
	// One choice of prompt in New job: the task's prompts as cards, each its name and what it
	// does, a group of radio buttons as the tasks of the first step are a group; past a handful,
	// a list with the chosen prompt's description under it. Then what an analysis fills in, and
	// the way to the prompt in Prompts, the form kept meanwhile.
	import type { Preset } from '#lib/bindings/Preset.js';
	import type { Task } from '#lib/bindings/Task.js';
	import { messages } from '#lib/i18n/index.js';
	import { fieldsFilled, shownAsCards } from '#lib/promptStep.js';
	import { go } from '#lib/nav.svelte.js';

	let {
		presets,
		value,
		onchoose,
		name,
		labelledby,
		label,
		task,
		list = false,
		linked = true
	}: {
		presets: Preset[];
		/** The prompt chosen. */
		value: string | null;
		onchoose: (presetId: string) => void;
		/** Names the radio buttons' group and the ids inside, unique on the page. */
		name: string;
		/** The id of the element that names the choice; else `label`. */
		labelledby?: string;
		label?: string;
		task: Task;
		/** A list whatever the number of prompts, as each set-up's own in a comparison. */
		list?: boolean;
		/** The way to the prompt in Prompts, the form kept meanwhile: New job's, not a dialog's. */
		linked?: boolean;
	} = $props();

	const m = messages();
	const chosen = $derived(presets.find((p) => p.id === value));
	const cards = $derived(!list && shownAsCards(presets));
	const filled = $derived(
		fieldsFilled(task, chosen, { title: m.review.entryTitle, pages: m.review.entryPages })
	);
</script>

<div class="prompt-choice">
	<!-- Nothing drawn while the task's prompts are read. -->
	{#if cards && presets.length > 0}
		<div class="cards" role="radiogroup" aria-labelledby={labelledby} aria-label={label}>
			{#each presets as p (p.id)}
				<label class={['card', { selected: p.id === value }]}>
					<input
						type="radio"
						{name}
						value={p.id}
						checked={p.id === value}
						onchange={() => onchoose(p.id)}
					/>
					<span class="text">
						<span class="name">{p.name}</span>
						{#if p.description}<span class="desc">{p.description}</span>{/if}
					</span>
				</label>
			{/each}
		</div>
	{:else if !cards}
		<select
			class="list"
			aria-labelledby={labelledby}
			aria-label={label}
			aria-describedby={chosen?.description ? `${name}-desc` : undefined}
			value={value ?? ''}
			onchange={(e) => onchoose(e.currentTarget.value)}
		>
			{#each presets as p (p.id)}
				<option value={p.id}>{p.name}</option>
			{/each}
		</select>
		{#if chosen?.description}
			<p class="chosen-desc" id="{name}-desc">{chosen.description}</p>
		{/if}
	{/if}
	{#if filled.length > 0}
		<p class="finds">
			<span class="label">{task === 'contents' ? m.newJob.entryHas : m.newJob.finds}</span>
			{filled.join(' · ')}
		</p>
	{/if}
	{#if chosen && linked}
		{const id = $derived(chosen.id)}
		<p class="open">
			<button class="link" onclick={() => go({ name: 'prompts', presetId: id })}>
				{m.newJob.promptStep.open}
			</button>
			<span class="muted">{m.newJob.promptStep.kept}</span>
		</p>
	{/if}
</div>

<style>
	.prompt-choice {
		display: grid;
		gap: var(--space-2);
		min-width: 0;
	}
	/* As the tasks of the first step: two by two, joined by their lines; one column when narrow.
	   Each outer corner gets its own concentric radius (`--r`) rather than clipping via
	   `overflow: hidden`, so `.selected`'s inset ring curves cleanly around every corner. */
	.cards {
		--r: calc(var(--radius-card) - 1px);
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
	}
	.card {
		display: flex;
		gap: var(--space-3);
		align-items: start;
		padding: var(--space-3) var(--space-4);
		border-top: 1px solid var(--line);
		cursor: pointer;
		transition: background-color 120ms ease-out;
	}
	.card:nth-child(even) {
		border-inline-start: 1px solid var(--line);
	}
	.card:nth-child(-n + 2) {
		border-top: 0;
	}
	/* An odd one out at the end takes the whole row. */
	.card:last-child:nth-child(odd) {
		grid-column: 1 / -1;
		border-bottom-left-radius: var(--r);
	}
	.card:first-child {
		border-top-left-radius: var(--r);
	}
	.card:nth-child(2),
	.card:only-child {
		border-top-right-radius: var(--r);
	}
	.card:nth-last-child(2):nth-child(odd) {
		border-bottom-left-radius: var(--r);
	}
	.card:last-child {
		border-bottom-right-radius: var(--r);
	}
	.card:hover {
		background: var(--surface-1);
	}
	.card.selected {
		background: var(--surface-2);
		box-shadow: inset 0 0 0 1.5px var(--ink);
	}
	.card input {
		flex: none;
		margin: 0.3em 0 0;
	}
	.text {
		display: grid;
		gap: var(--space-1);
		min-width: 0;
	}
	.name {
		font-size: var(--type-md);
		font-weight: 500;
		color: var(--text-bright);
	}
	.selected .name {
		font-weight: 600;
	}
	.desc,
	.chosen-desc {
		font-size: var(--type-xs);
		line-height: 1.45;
		color: var(--text-muted);
		max-width: 70ch;
	}
	.list {
		max-width: 32rem;
		width: 100%;
	}
	.chosen-desc {
		margin: 0;
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	.finds,
	.open {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1) var(--space-2);
		align-items: baseline;
		margin: 0;
		font-size: var(--type-xs);
	}
	.link {
		border: 0;
		background: none;
		padding: 0;
		color: var(--text-bright);
		text-decoration: underline;
		text-underline-offset: 0.18em;
		cursor: pointer;
		font-size: var(--type-sm);
		font-weight: 500;
	}
	/* Contrast themes drop the ring of the card chosen: an edge in the theme's highlight. */
	@media (forced-colors: active) {
		.card.selected {
			outline: 2px solid Highlight;
			outline-offset: -2px;
		}
	}
	@media (max-width: 760px) {
		.cards {
			grid-template-columns: 1fr;
		}
		.card:nth-child(n) {
			border-inline-start: 0;
			border-top: 1px solid var(--line);
			border-radius: 0;
		}
		.card:first-child {
			border-top: 0;
			border-top-left-radius: var(--r);
			border-top-right-radius: var(--r);
		}
		.card:last-child {
			border-bottom-left-radius: var(--r);
			border-bottom-right-radius: var(--r);
		}
	}
</style>
