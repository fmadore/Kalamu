<script lang="ts">
	// What a comparison made from finished work is measured against (#361), in a sentence: the
	// earlier job's corrections, its name a link to its page while it exists, the day they were
	// frozen and how much they cover. When several jobs gave the reference, each is on a line of
	// its own under the sentence that counts them together.
	import type { MeasuredAgainst } from '#lib/bindings/MeasuredAgainst.js';
	import type { Task } from '#lib/bindings/Task.js';
	import { messages, placeholders } from '#lib/i18n/index.js';
	import { describeAgainst, type AgainstLine } from '#lib/scores.js';
	import { go } from '#lib/nav.svelte.js';
	import { app } from '#lib/state.svelte.js';

	let { against, task }: { against: MeasuredAgainst; task: Task } = $props();
	const m = messages();
	const [first, ...each] = $derived(describeAgainst(against, task, m));
	/** The jobs still listed, so that their pages open. */
	const listed = $derived(new Set(app.jobs.map((j) => j.id)));
</script>

{#snippet sentence({ text, job }: AgainstLine)}
	{#each placeholders(text) as part, i (i)}{#if 'text' in part}{part.text}{:else if job}{#if listed.has(job.job_id)}<button
					class="link"
					onclick={() => go({ name: 'jobs', jobId: job.job_id })}
				>
					{job.job_name}
				</button>{:else}{job.job_name}{/if}{/if}{/each}
{/snippet}

<p>{@render sentence(first)}</p>
{#if each.length > 0}
	<ul>
		{#each each as line, i (i)}
			<li>{@render sentence(line)}</li>
		{/each}
	</ul>
{/if}

<style>
	p {
		margin: 0;
	}
	ul {
		margin: var(--space-1) 0 0;
		padding-left: var(--space-4);
	}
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
