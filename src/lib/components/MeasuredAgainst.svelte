<script lang="ts">
	// What a comparison made from finished work is measured against (#361), in a sentence: the
	// earlier job's corrections, its name a link to its page while it exists, the day they were
	// frozen and how much they cover.
	import type { MeasuredAgainst } from '#lib/bindings/MeasuredAgainst.js';
	import type { Task } from '#lib/bindings/Task.js';
	import { messages, placeholders } from '#lib/i18n/index.js';
	import { describeAgainst } from '#lib/scores.js';
	import { go } from '#lib/nav.svelte.js';
	import { app } from '#lib/state.svelte.js';

	let { against, task }: { against: MeasuredAgainst; task: Task } = $props();
	const m = messages();
	const parts = $derived(placeholders(describeAgainst(against, task, m)));
	/** The earlier job still listed, so its page opens. */
	const listed = $derived(app.jobs.some((j) => j.id === against.job_id));
</script>

<span class="against">
	{#each parts as part, i (i)}{#if 'name' in part}{#if listed}<button
					class="link"
					onclick={() => go({ name: 'jobs', jobId: against.job_id })}
				>
					{against.job_name}
				</button>{:else}{against.job_name}{/if}{:else}{part.text}{/if}{/each}
</span>

<style>
	.link {
		display: inline;
		border: 0;
		background: none;
		padding: 0;
		font: inherit;
		color: var(--text-bright);
		text-decoration: underline;
		text-underline-offset: 0.18em;
		cursor: pointer;
	}
</style>
