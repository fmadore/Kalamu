<script lang="ts">
	// The tasks of a new job as one joined choice, two by two in New job's order: reading pages,
	// working on texts, spoken sources; an odd one out at the end takes the whole row. Each is
	// named and explained in a line. When files or videos are already added, compatible tasks are
	// marked without hiding any task or switching automatically.
	import { messages } from '#lib/i18n/index.js';
	import { type Mode, MODES } from '#lib/newJob.js';

	let {
		mode,
		suggested = [],
		forVideos = false,
		onpick
	}: {
		/** The task chosen. */
		mode: Mode;
		/** Tasks compatible with the files or videos already added. */
		suggested?: Mode[];
		/** Whether the current input consists of YouTube links. */
		forVideos?: boolean;
		/** A task was picked, the one already chosen included. */
		onpick: (mode: Mode) => void;
	} = $props();
	const m = messages();
	const suggestedSet = $derived(new Set(suggested));
	const hasSuggestions = $derived(suggested.length > 0);
</script>

{#if hasSuggestions}
	<p class="suggested-note">{m.newJob.taskCompatibleNote(suggested.length, forVideos)}</p>
{/if}

<div class="tasks">
	{#each MODES as t (t)}
		{const fits = $derived(suggestedSet.has(t))}
		<button
			class={['task', { selected: mode === t, other: hasSuggestions && !fits && mode !== t }]}
			aria-pressed={mode === t}
			onclick={() => onpick(t)}
		>
			<span class="task-name">
				<span class="radio" aria-hidden="true"></span>
				<span class="named">
					<span>{m.task[t]}</span>
					{#if fits}
						<span class="chip fit">
							{forVideos ? m.newJob.taskFitsVideos : m.newJob.taskFits}
						</span>
					{/if}
				</span>
			</span>
			<span class="task-hint">{m.task[`${t}Hint`]}</span>
		</button>
	{/each}
</div>

<style>
	.suggested-note {
		margin-top: var(--space-2);
		font-size: var(--type-xs);
		color: var(--text-secondary);
	}
	.tasks {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		margin-top: var(--space-2);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
	}
	.task {
		display: grid;
		align-content: start;
		gap: var(--space-1);
		min-width: 0;
		padding: var(--space-2) var(--space-3) var(--space-3);
		border: 0;
		background: transparent;
		color: var(--text-body);
		text-align: left;
		cursor: pointer;
		transition: background-color 120ms ease-out;
	}
	.task:nth-child(even) {
		border-left: 1px solid var(--line);
	}
	.task:nth-child(n + 3) {
		border-top: 1px solid var(--line);
	}
	.task:nth-child(1) {
		border-radius: var(--radius-card) 0 0 0;
	}
	.task:nth-child(2) {
		border-radius: 0 var(--radius-card) 0 0;
	}
	.task:nth-last-child(2):nth-child(odd) {
		border-radius: 0 0 0 var(--radius-card);
	}
	.task:last-child:nth-child(even) {
		border-radius: 0 0 var(--radius-card) 0;
	}
	.task:last-child:nth-child(odd) {
		grid-column: 1 / -1;
		border-radius: 0 0 var(--radius-card) var(--radius-card);
	}
	.task:hover {
		background: var(--surface-1);
	}
	.task.selected {
		background: var(--surface-2);
		box-shadow: inset 0 0 0 1.5px var(--ink);
	}
	/* The circle beside the name, however many lines the name takes. */
	.task-name {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr);
		column-gap: var(--space-2);
		font-size: var(--type-md);
		font-weight: 500;
		color: var(--text-bright);
		overflow-wrap: anywhere;
	}
	.named {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1) var(--space-2);
	}
	.task.other .task-name {
		color: var(--text-secondary);
	}
	.selected .task-name {
		font-weight: 600;
	}
	.fit {
		font-size: 0.75rem;
		font-weight: 500;
		padding: 0.0625rem 0.375rem;
	}
	.radio {
		width: 0.875rem;
		height: 0.875rem;
		margin-top: calc((1lh - 0.875rem) / 2);
		border-radius: 50%;
		border: 1.5px solid var(--control-line);
		flex: none;
	}
	.selected .radio {
		border: 4px solid var(--ink);
	}
	.task-hint {
		padding-left: 1.375rem;
		font-size: var(--type-xs);
		line-height: 1.45;
		color: var(--text-muted);
	}
	@media (max-width: 760px) {
		.tasks {
			grid-template-columns: 1fr;
		}
		.task:nth-child(n) {
			border-left: 0;
			border-top: 1px solid var(--line);
			border-radius: 0;
		}
		.task:first-child {
			border-top: 0;
			border-radius: var(--radius-card) var(--radius-card) 0 0;
		}
		.task:last-child {
			border-radius: 0 0 var(--radius-card) var(--radius-card);
		}
	}
	@media (forced-colors: active) {
		.fit {
			border: 1px solid CanvasText;
		}
	}
</style>
