<script lang="ts">
	// The saved workflows, and every run with where it stands, newest first. Files chosen in a
	// project wait here until a workflow is picked to run on them.
	import { onMount } from 'svelte';
	import Icon from './Icon.svelte';
	import TermLink from './TermLink.svelte';
	import WorkflowDiagram from './WorkflowDiagram.svelte';
	import type { RunView } from '#lib/bindings/RunView.js';
	import type { SourceFile } from '#lib/bindings/SourceFile.js';
	import type { Workflow } from '#lib/bindings/Workflow.js';
	import { Action } from '#lib/action.svelte.js';
	import { formatDateTime, messages, shownName } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { app, type FromProject } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { pickPresetFile } from '#lib/dialogs.js';
	import { api } from '#lib/tauri.js';
	import { EXAMPLE_TASKS, EXAMPLES, exampleFits, startsOn, tone } from '#lib/workflows.js';

	let {
		paths,
		sources,
		project
	}: { paths?: string[]; sources?: SourceFile[]; project?: FromProject } = $props();

	const m = messages();
	const w = m.workflows;
	let workflows = $state<Workflow[]>([]);
	let runs = $state<RunView[]>([]);
	let loaded = $state(false);
	/** What went wrong reading or importing, said above the lists until another failure replaces
	 * it: neither clears it, so a reading that failed stays said after an import. */
	const action = new Action();

	async function load() {
		try {
			[workflows, runs] = await Promise.all([api.listWorkflows(), api.listRuns()]);
		} catch (e) {
			action.fail(e);
		} finally {
			loaded = true;
		}
	}

	async function importOne() {
		const path = await pickPresetFile();
		if (!path) return;
		try {
			const workflow = await api.importWorkflow(path);
			toast(w.imported(workflow.name));
			await load();
		} catch (e) {
			action.fail(e);
		}
	}

	const open = (id: string) => go({ name: 'workflows', workflowId: id, paths, sources, project });
	/** Text already read, sent here from a job or a document: what a workflow starts on. */
	const kinds = $derived(sources?.length ? [...new Set(sources.map((s) => s.kind))] : null);
	const fits = (workflow: Workflow) => !kinds || startsOn(workflow, kinds, app.rules);
	const examples = $derived(
		EXAMPLES.filter((kind) => !kinds || exampleFits(kind, kinds, app.rules))
	);

	/** Runs that are waiting for the researcher or still in progress come first, before examples;
	 * finished and stopped runs stay preserved below as history. */
	const isActive = (entry: RunView) => entry.status === 'needs_you' || entry.status === 'running';
	const activeRuns = $derived([
		...runs.filter((r) => r.status === 'needs_you'),
		...runs.filter((r) => r.status === 'running')
	]);
	const historyRuns = $derived(runs.filter((r) => !isActive(r)));

	type RunSummary = { chipLabel: string; chipTone: string; detail: string };

	/** Plain status and next-step detail derived strictly from the run's real step and job states. */
	function runSummary(entry: RunView): RunSummary {
		const { run, status, steps } = entry;
		const total = run.steps.length;
		const stepName = (i: number) => shownName(run.steps[i]?.name ?? '');
		const nextNames = (i: number) =>
			run.steps
				.filter((s) => s.input.kind === 'step' && s.input.step === i)
				.map((s) => shownName(s.name))
				.join(', ');
		const withTruncated = (text: string, count: number) =>
			count > 0 ? `${text} · ${m.jobs.truncated(count)}` : text;

		if (total === 0) {
			return { chipLabel: w.runStatus[status], chipTone: tone(status), detail: '' };
		}

		if (status === 'needs_you') {
			const reviewIdx = steps.findIndex((s) => s.state === 'review');
			const attentionIdx = steps.findIndex((s) => s.state === 'attention');
			const idx =
				reviewIdx >= 0
					? reviewIdx
					: attentionIdx >= 0
						? attentionIdx
						: steps.findIndex((s) => s.needs_you);
			const step = idx >= 0 ? steps[idx] : undefined;
			if (step?.state === 'review') {
				const base = w.runDetail.review(idx + 1, total, stepName(idx), nextNames(idx));
				return {
					chipLabel: w.stepState.review,
					chipTone: tone('review'),
					detail: withTruncated(base, step.job?.pieces_truncated ?? 0)
				};
			}
			if (step?.state === 'attention') {
				return {
					chipLabel: w.stepState.attention,
					chipTone: tone('attention'),
					detail: w.runDetail.attention(idx + 1, total, stepName(idx), nextNames(idx))
				};
			}
			if (step?.state === 'paused') {
				const jobStatus = step.job?.status;
				const chipLabel =
					jobStatus === 'interrupted'
						? m.status.interrupted
						: jobStatus === 'paused'
							? m.status.paused
							: w.stepState.paused;
				return {
					chipLabel,
					chipTone: tone('paused'),
					detail: w.runDetail.paused(idx + 1, total, stepName(idx))
				};
			}
			return { chipLabel: w.runStatus.needs_you, chipTone: tone('needs_you'), detail: '' };
		}

		if (status === 'running') {
			const runningIdx = steps.findIndex((s) => s.state === 'running');
			const waitingCount = steps.filter((s) => s.state === 'waiting').length;
			const alsoNeedsYou = steps.some((s) => s.needs_you);
			if (runningIdx >= 0) {
				const job = steps[runningIdx].job;
				const progress =
					job && job.pieces_total > 0
						? m.jobs.progress(job.pieces_finished, job.pieces_total)
						: null;
				const parts = [w.runDetail.running(runningIdx + 1, total, stepName(runningIdx), progress)];
				if (waitingCount > 0) parts.push(w.runDetail.stepsWaiting(waitingCount));
				if (alsoNeedsYou) parts.push(w.runStatus.needs_you);
				return {
					chipLabel: w.runStatus.running,
					chipTone: tone('running'),
					detail: parts.join(' · ')
				};
			}
			const waitIdx = steps.findIndex((s) => s.state === 'waiting');
			return {
				chipLabel: w.stepState.waiting,
				chipTone: tone('waiting'),
				detail: waitIdx >= 0 ? w.runDetail.waiting(waitIdx + 1, total, stepName(waitIdx)) : ''
			};
		}

		if (status === 'finished') {
			const withErrors = steps.some((s) => s.state === 'done_with_errors');
			const truncated = steps.reduce((sum, s) => sum + (s.job?.pieces_truncated ?? 0), 0);
			const base = withErrors ? w.runDetail.finishedWithErrors(total) : w.runDetail.finished(total);
			return {
				chipLabel: withErrors ? w.stepState.done_with_errors : w.runStatus.finished,
				chipTone: withErrors ? 'warn' : tone('finished'),
				detail: withTruncated(base, truncated)
			};
		}

		const doneCount = steps.filter(
			(s) => s.state === 'done' || s.state === 'done_with_errors'
		).length;
		const failedIdx = steps.findIndex((s) => s.state === 'failed' || s.state === 'blocked');
		const detail = run.cancelled
			? w.runDetail.stoppedCancelled(doneCount, total)
			: failedIdx >= 0
				? w.runDetail.stoppedStep(
						failedIdx + 1,
						total,
						stepName(failedIdx),
						w.stepState[steps[failedIdx].state]
					)
				: doneCount > 0
					? w.runDetail.stoppedCancelled(doneCount, total)
					: '';
		return { chipLabel: w.runStatus.stopped, chipTone: tone('stopped'), detail };
	}

	onMount(() => void load());
	// A run moving on (a step started, finished or approved) is read again.
	$effect(() => {
		void app.runs;
		if (loaded) {
			void api
				.listRuns()
				.then((r) => (runs = r))
				.catch((e: unknown) => action.fail(e));
		}
	});
</script>

{#snippet runRow(entry: RunView)}
	{const { run } = $derived(entry)}
	{const summary = $derived(runSummary(entry))}
	<li>
		<button class="entry" onclick={() => go({ name: 'workflows', runId: run.id })}>
			<span class="name">
				<span class="ellipsis">{shownName(run.name)}</span>
				<span class="chip {summary.chipTone}">{summary.chipLabel}</span>
			</span>
			{#if summary.detail}
				<span class={['detail', { urgent: entry.status === 'needs_you' }]}>{summary.detail}</span>
			{/if}
			<span class="meta num">
				{w.runOf(shownName(run.workflow_name), run.version)} · {w.files(run.sources.length)} ·
				{w.started(formatDateTime(run.created_at))}
			</span>
		</button>
	</li>
{/snippet}

<header class="masthead">
	<div>
		<h1>{w.title}<TermLink term="workflow" /></h1>
		<p class="lede">{w.lede}</p>
	</div>
	<div class="buttons">
		<button class="btn" onclick={importOne}><Icon name="download" />{w.import}</button>
		<button class="btn primary" onclick={() => open('new')}>
			<Icon name="plus" />{w.newWorkflow}
		</button>
	</div>
</header>

<div class="sheet workflows-sheet">
	{#if action.error}<p class="chip danger" role="alert">{action.error}</p>{/if}
	{#if project && paths?.length}
		<p class="chip">{w.files(paths.length)} · {w.fromProject(project.name)}</p>
	{/if}
	{#if sources?.length}
		<p class="notice">
			{w.onText(sources.map((s) => s.file_name).join(', '))}
			{#if project}{w.fromProject(project.name)}{/if}
		</p>
	{/if}

	<details class="concepts">
		<summary>
			<Icon name="chevron" size={14} />
			<span>{w.concepts.toggle}</span>
		</summary>
		<div class="concepts-body">
			<p class="concepts-lead">{w.concepts.lead}</p>
			<dl class="concepts-list">
				<div>
					<dt>{w.concepts.prompt}</dt>
					<dd>{w.concepts.promptText}</dd>
				</div>
				<div>
					<dt>{w.concepts.pipeline}</dt>
					<dd>{w.concepts.pipelineText}</dd>
				</div>
				<div>
					<dt>{w.concepts.workflow}</dt>
					<dd>{w.concepts.workflowText}</dd>
				</div>
			</dl>
		</div>
	</details>

	{#if activeRuns.length > 0}
		<section aria-labelledby="workflow-runs">
			<div class="section-head">
				<h2 id="workflow-runs">{w.runs}</h2>
				{#if historyRuns.length > 0}<span class="meta">{w.activeRuns}</span>{/if}
			</div>
			<ul class="list">
				{#each activeRuns as entry (entry.run.id)}
					{@render runRow(entry)}
				{/each}
			</ul>
		</section>
	{/if}

	<section aria-labelledby="saved-workflows">
		<h2 id="saved-workflows">{w.saved}</h2>
		{#if loaded && workflows.length === 0}
			<p class="muted">{w.empty}</p>
		{/if}
		{#if workflows.length > 0}
			<ul class="list">
				{#each workflows as workflow (workflow.id)}
					<li>
						<button class="entry" onclick={() => open(workflow.id)} disabled={!fits(workflow)}>
							<span class="name">
								<Icon name="workflow" size={16} />
								<span class="ellipsis">{shownName(workflow.name)}</span>
							</span>
							<span class="steps">
								{workflow.steps.map((s) => shownName(s.pipeline.name)).join(' → ')}
							</span>
							<span class="meta num">
								{w.steps(workflow.steps.length)} · {w.version(workflow.version)}
								{#if !fits(workflow)}· {w.notOnText}{/if}
							</span>
						</button>
					</li>
				{/each}
			</ul>
		{/if}
	</section>

	<section aria-labelledby="workflow-examples">
		<h2 id="workflow-examples">{w.examplesTitle}</h2>
		<p class="muted hint">{w.examplesHint}</p>
		<ul class="examples">
			{#each examples as kind (kind)}
				{const words = $derived(w.examples[kind])}
				<li class="card example">
					<h3>{words.name}</h3>
					<p class="about">{words.about}</p>
					<WorkflowDiagram
						compact
						steps={EXAMPLE_TASKS[kind].map((task, i) => ({
							task,
							name: words.steps[i],
							review: i === 0
						}))}
					/>
					<button
						class="btn sm"
						onclick={() =>
							go({ name: 'workflows', workflowId: 'new', example: kind, paths, sources, project })}
					>
						{w.useExample}
					</button>
				</li>
			{/each}
		</ul>
	</section>

	{#if activeRuns.length === 0}
		<section aria-labelledby="workflow-runs">
			<h2 id="workflow-runs">{w.runs}</h2>
			{#if loaded && runs.length === 0}
				<p class="muted">{w.noRuns}</p>
			{/if}
			{#if historyRuns.length > 0}
				<ul class="list">
					{#each historyRuns as entry (entry.run.id)}
						{@render runRow(entry)}
					{/each}
				</ul>
			{/if}
		</section>
	{:else if historyRuns.length > 0}
		<section aria-labelledby="workflow-history">
			<h2 id="workflow-history">{w.pastRuns}</h2>
			<ul class="list">
				{#each historyRuns as entry (entry.run.id)}
					{@render runRow(entry)}
				{/each}
			</ul>
		</section>
	{/if}
</div>

<style>
	.workflows-sheet {
		gap: var(--space-5);
	}
	.buttons {
		display: flex;
		gap: var(--space-2);
		flex-wrap: wrap;
	}
	section {
		display: grid;
		gap: var(--space-2);
	}
	.section-head {
		display: flex;
		align-items: baseline;
		flex-wrap: wrap;
		gap: var(--space-1) var(--space-3);
	}
	.concepts {
		border: 1px solid var(--line);
		border-radius: var(--radius-control);
		background: var(--surface-1);
		font-size: var(--type-sm);
	}
	.concepts summary {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-2) var(--space-3);
		border-radius: var(--radius-control);
		color: var(--text-secondary);
		font-weight: 500;
		cursor: pointer;
		list-style: none;
	}
	.concepts summary::-webkit-details-marker {
		display: none;
	}
	.concepts summary:hover {
		color: var(--text-bright);
		background: var(--wash);
	}
	.concepts summary :global(.icon) {
		flex: none;
		transition: transform 120ms ease-out;
	}
	.concepts[open] summary :global(.icon) {
		transform: rotate(90deg);
	}
	.concepts-body {
		display: grid;
		gap: var(--space-2);
		padding: var(--space-2) var(--space-3) var(--space-3);
		border-top: 1px solid var(--line-soft);
	}
	.concepts-lead {
		margin: 0;
		color: var(--text-muted);
		font-size: var(--type-xs);
	}
	.concepts-list {
		margin: 0;
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 15rem), 1fr));
		gap: var(--space-2) var(--space-4);
	}
	.concepts-list div {
		display: grid;
		align-content: start;
		gap: 0.125rem;
		min-width: 0;
	}
	.concepts-list dt {
		color: var(--text-bright);
		font-weight: 600;
		font-size: var(--type-xs);
	}
	.concepts-list dd {
		margin: 0;
		color: var(--text-secondary);
		font-size: var(--type-xs);
		line-height: 1.45;
	}
	.list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		border-top: 1px solid var(--line);
	}
	.entry {
		display: grid;
		gap: var(--space-1);
		width: 100%;
		padding: var(--space-2);
		border: 0;
		border-bottom: 1px solid var(--line-soft);
		background: none;
		text-align: left;
		cursor: pointer;
	}
	.entry:hover:not(:disabled) {
		background: var(--wash);
	}
	.entry:disabled {
		cursor: default;
		opacity: 0.55;
	}
	.name {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: var(--space-1) var(--space-2);
		color: var(--text-bright);
		font-weight: 600;
		min-width: 0;
	}
	.name .ellipsis {
		min-width: 0;
		max-width: 100%;
	}
	.detail {
		color: var(--text-secondary);
		font-size: var(--type-sm);
		overflow-wrap: anywhere;
	}
	.detail.urgent {
		color: var(--text-body);
	}
	.hint {
		margin: 0;
		font-size: var(--type-sm);
	}
	/* As many examples a row as fit, each at least wide enough for its diagram's steps. */
	.examples {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 26rem), 1fr));
		gap: var(--space-4) var(--space-5);
	}
	/* Room under the card's rule before its title. */
	.example {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		grid-template-rows: auto 1fr auto auto;
		gap: var(--space-2);
		padding-top: var(--space-3);
		align-content: start;
		justify-items: start;
		min-width: 0;
	}
	.example :global(.workflow-diagram) {
		justify-self: stretch;
	}
	.example h3 {
		font-size: var(--type-md);
	}
	.about {
		margin: 0;
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	.steps {
		color: var(--text-secondary);
		font-size: var(--type-sm);
	}
	.meta {
		color: var(--text-muted);
		font-size: var(--type-xs);
		overflow-wrap: anywhere;
	}
	@media (prefers-reduced-motion: reduce) {
		.concepts summary :global(.icon) {
			transition: none;
		}
	}
</style>
