<script lang="ts">
	// Sends a result's text, as the researcher corrected it, into a new round: an analysis, the
	// works it cites, a correction, a translation, or a saved workflow. The text is frozen first
	// (snapshots, #47), so nothing is read again and a later correction does not change what the
	// new round read. A transcript, which cites none, can also be analysed as an interview at once,
	// from a small dialog (`InterviewDialog`).
	import Icon from './Icon.svelte';
	import InterviewDialog from './InterviewDialog.svelte';
	import { Action } from '#lib/action.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { type FromProject } from '#lib/state.svelte.js';
	import { api } from '#lib/tauri.js';
	import type { Task } from '#lib/bindings/Task.js';
	import type { Mode } from '#lib/newJob.js';

	let {
		jobId,
		setupId,
		sourceId = null,
		project,
		task,
		small = false,
		onerror
	}: {
		jobId: string;
		setupId: string;
		/** One document's text only; every source of the job when absent. */
		sourceId?: string | null;
		/** The project it is sent from, whose documents the new jobs are tied to. */
		project?: FromProject;
		/** The task of the result whose text is sent: a transcription is offered the interview. */
		task?: Task;
		small?: boolean;
		onerror: (message: string) => void;
	} = $props();

	const m = messages();
	const u = m.useText;
	let menu = $state<HTMLDetailsElement | null>(null);
	/** Freezing the text; what went wrong goes to the screen that shows the errors. */
	const action = new Action({ report: (message) => onerror(message) });

	type Choice = 'interview' | 'analyse' | 'references' | 'correct' | 'translate' | 'workflow';
	const choices: Choice[] = $derived(
		task === 'audio_transcription'
			? ['interview', 'analyse', 'correct', 'translate', 'workflow']
			: ['analyse', 'references', 'correct', 'translate', 'workflow']
	);
	/** The interview's dialog, while it is open. */
	let interviewing = $state(false);
	/** The task each choice opens New job on, and the icon it shows. */
	const TASKS: Record<Exclude<Choice, 'workflow'>, Mode> = {
		interview: 'analysis',
		analyse: 'analysis',
		references: 'references',
		correct: 'text_correction',
		translate: 'translation'
	};

	async function choose(choice: Choice) {
		if (menu) menu.open = false;
		if (choice === 'interview') {
			interviewing = true;
			return;
		}
		await action.run(
			() => api.snapshotJob(jobId, setupId, sourceId),
			(sources) => {
				if (choice === 'workflow') go({ name: 'workflows', sources, project });
				else go({ name: 'new', task: TASKS[choice], sources, project });
			}
		);
	}
</script>

<details class="use-text" bind:this={menu}>
	<summary class={['btn', { sm: small }]} aria-disabled={action.busy} title={u.hint}>
		{small ? u.short : u.button}<Icon name="chevron" size={12} />
	</summary>
	<ul class="menu" role="list">
		{#each choices as choice (choice)}
			<li>
				<button class="item" onclick={() => choose(choice)} disabled={action.busy}>
					<Icon name={choice === 'workflow' ? 'workflow' : TASKS[choice]} size={16} />
					<span>
						<span class="label">{u[choice]}</span>
						<span class="sub">{u[`${choice}Hint`]}</span>
					</span>
				</button>
			</li>
		{/each}
	</ul>
</details>

{#if interviewing}
	<InterviewDialog {jobId} {setupId} {sourceId} {project} onclose={() => (interviewing = false)} />
{/if}

<style>
	.use-text {
		position: relative;
		display: inline-block;
	}
	summary {
		list-style: none;
		display: inline-flex;
		align-items: center;
		gap: var(--space-1);
		cursor: pointer;
	}
	summary::-webkit-details-marker {
		display: none;
	}
	.use-text[open] summary :global(svg) {
		transform: rotate(90deg);
	}
	.menu {
		position: absolute;
		right: 0;
		top: calc(100% + 4px);
		z-index: 30;
		width: 20rem;
		margin: 0;
		padding: var(--space-1);
		list-style: none;
		background: var(--surface-2);
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-card);
		box-shadow: var(--shadow-flyout);
		/* Opened from a table cell that keeps its buttons on one line: the hints still wrap. */
		white-space: normal;
	}
	.item {
		display: flex;
		align-items: flex-start;
		gap: var(--space-2);
		width: 100%;
		padding: var(--space-2);
		border: 0;
		border-radius: var(--radius-control);
		background: none;
		color: var(--text-body);
		text-align: left;
		cursor: pointer;
	}
	.item:hover:not(:disabled) {
		background: var(--wash);
	}
	/* The keyboard's place, told apart from the pointer's: the app's focus ring, inside the row. */
	.item:focus-visible {
		outline: var(--focus-width) solid var(--focus);
		outline-offset: calc(-1 * var(--focus-width));
	}
	.item :global(svg) {
		flex: none;
		margin-top: 2px;
	}
	.label {
		display: block;
		color: var(--text-bright);
		font-size: var(--type-sm);
		font-weight: 500;
	}
	.sub {
		display: block;
		color: var(--text-muted);
		font-size: var(--type-xs);
		line-height: 1.4;
	}
</style>
