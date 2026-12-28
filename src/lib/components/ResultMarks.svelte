<script lang="ts">
	// What has been read from a document, in its row of the project's table: for each task its icon,
	// how many results there are, a check once pages were reviewed and a filled star once one is
	// preferred. Each mark says what it counts on pointing. The whole is a button that opens the
	// document, named by the sentence, which it also shows when the keyboard reaches it.
	import Icon from './Icon.svelte';
	import type { DocumentRow } from '#lib/bindings/DocumentRow.js';
	import type { InputKind } from '#lib/bindings/InputKind.js';
	import { messages } from '#lib/i18n/index.js';
	import { shownReading } from '#lib/shownTask.js';

	let {
		tasks,
		kind,
		onopen
	}: {
		tasks: DocumentRow['tasks'];
		/** What the document is. */
		kind: InputKind;
		onopen: () => void;
	} = $props();
	const m = messages();
</script>

{#each tasks as t (t.task)}
	{const shown = $derived(shownReading(t.task, kind))}
	{const said = $derived(m.projects.taskResults(m.task[shown], t.results, t.reviewed, t.preferred))}
	<button
		class={['result', { reviewed: t.reviewed > 0 }]}
		title={said}
		aria-label={said}
		data-said={said}
		onclick={onopen}
	>
		<span class="mark" aria-hidden="true" title={m.task[shown]}>
			<Icon name={shown} size={13} />
		</span>
		<span class="num" aria-hidden="true" title={m.projects.resultCount(t.results)}>
			{t.results}
		</span>
		{#if t.reviewed > 0}<span
				class="mark"
				aria-hidden="true"
				title={m.projects.reviewedMark(t.reviewed)}
			>
				<Icon name="check" size={12} />
			</span>{/if}
		{#if t.preferred}<span
				class="mark preferred"
				aria-hidden="true"
				title={m.projects.preferredMark}
			>
				<Icon name="star" size={12} filled />
			</span>{/if}
	</button>
{/each}

<style>
	.result {
		position: relative;
		display: inline-flex;
		align-items: center;
		gap: 2px;
		margin-right: var(--space-2);
		padding: 1px 3px;
		border: 0;
		border-radius: var(--radius-tag);
		background: none;
		color: var(--text-secondary);
		font: inherit;
		cursor: pointer;
	}
	.result:hover {
		background: var(--wash);
	}
	/* Reached from the keyboard, the marks say in words what they count, under them. */
	.result:focus-visible::after {
		content: attr(data-said);
		position: absolute;
		top: calc(100% + 4px);
		right: 0;
		z-index: 2;
		width: max-content;
		max-width: 20rem;
		padding: var(--space-1) var(--space-2);
		border-radius: var(--radius-tag);
		background: var(--surface-2);
		box-shadow: var(--shadow-flyout);
		color: var(--text-bright);
		font-size: var(--type-xs);
		white-space: normal;
		text-align: left;
	}
	.result.reviewed {
		color: var(--ok-text);
	}
	.result .mark {
		display: inline-grid;
	}
	.result .preferred {
		color: var(--text-bright);
	}
</style>
