<script lang="ts">
	// *Continue with the reviewed selection* (#671): the documents of a project that were kept,
	// given to a saved pipeline. Every document is listed under what becomes of it, with the
	// researcher's decision told apart from what a model answered, and what the pipeline would
	// read of it; nothing goes on without a decision. What changed since the last selection, the
	// cost and the destination come before the start, and what went on before stays under it, as
	// it was then. All of it is Rust's (`handoff_preview`, `approve_handoff`), as the command
	// line shows it; a decision or a reading chosen here is the project's, as from its table.
	import { onMount, tick, untrack } from 'svelte';
	import HandoffGroup from './HandoffGroup.svelte';
	import HandoffsBefore from './HandoffsBefore.svelte';
	import HandoffStart from './HandoffStart.svelte';
	import Icon from './Icon.svelte';
	import type { Decide } from '#lib/bindings/Decide.js';
	import type { HandoffDocument } from '#lib/bindings/HandoffDocument.js';
	import type { HandoffReads } from '#lib/bindings/HandoffReads.js';
	import type { InputFrom } from '#lib/bindings/InputFrom.js';
	import type { ProjectView } from '#lib/bindings/ProjectView.js';
	import { Action } from '#lib/action.svelte.js';
	import { Continuing, taken } from '#lib/continuing.svelte.js';
	import {
		grouped,
		marksOf,
		pickedOf,
		pipelineWords,
		questionKey,
		questionWords,
		sinceWords,
		type Group
	} from '#lib/handoff.js';
	import { formatDate, messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { selectionPaths, taskFor } from '#lib/projects.js';
	import { app } from '#lib/state.svelte.js';
	import { api } from '#lib/tauri.js';

	let {
		view,
		collectionId,
		handoffId,
		opening = {},
		onchange
	}: {
		view: ProjectView;
		/** The collection the project's page was on: its documents are taken first. */
		collectionId?: string;
		/** A selection that went on, to open among those that did. */
		handoffId?: string;
		/** What a comparison table opens it with (#675): the pipeline that asks the same, and the
		 * documents alone it is to read. */
		opening?: { pipelineId?: string; documents?: string[] };
		/** Reads the project again, after a decision or a reading chosen here. */
		onchange: () => Promise<void>;
	} = $props();
	const m = messages();
	const t = m.handoff;
	/** Named under the start as many as are read at a glance. */
	const REMOVED_SHOWN = 10;

	const projectId = $derived(view.project.id);
	// The pane is made anew for each project.
	// svelte-ignore state_referenced_locally
	const c = new Continuing(view.project.id, collectionId, opening);
	const action = new Action();
	let el = $state<HTMLElement | null>(null);
	let notice = $state<HTMLElement | null>(null);
	/** The first answer is shown: what is opened under it stays where it is brought into view. */
	let settled = $state(false);
	/** The lists open: the one that waits for a choice, until the researcher closes it. */
	const open = $state<Record<Group, boolean>>({
		reads: false,
		not_chosen: true,
		cannot_read: false,
		read_before: false,
		undecided: false,
		set_aside: false
	});

	const rows = $derived(taken(view.documents, c.collection, c.documents));
	const held = $derived(new Set(view.documents.map((d) => d.document.id)));
	const kept = $derived(rows.filter((r) => r.decision === 'keep').length);
	const aside = $derived(rows.filter((r) => r.decision === 'set_aside').length);
	const preview = $derived(c.preview);
	const groups = $derived(grouped(preview?.documents ?? []));
	const marks = $derived(marksOf(preview?.since));
	/** The documents kept with no text yet, which New job can read. */
	const unread = $derived.by(() => {
		const ids = new Set(
			(preview?.documents ?? [])
				.filter((d) => d.outcome.kind === 'cannot_read' && d.outcome.why === 'no_text')
				.map((d) => d.document_id)
		);
		return view.documents.filter((r) => ids.has(r.document.id) && !r.missing);
	});

	/** The reading of the selection under way, which a decision given here waits for. */
	let reading: Promise<void> = Promise.resolve();

	onMount(async () => {
		await c.open();
		await tick();
		await reading;
		settled = true;
	});
	// Start is far below the lists: what it found changed is brought into view.
	$effect(() => notice?.scrollIntoView({ block: 'center' }));
	// Asked again at every choice, and whenever the project's documents are read again.
	$effect(() => {
		void c.asked;
		void c.pipelines;
		void view.documents;
		untrack(() => {
			reading = c.load();
		});
	});

	/** What a row of `group` changed: the project and the selection are read again, and the
	 * focus goes to the row now in its place, or to the list's name when it was the last. */
	async function change(group: Group, at: number, work: () => Promise<unknown>) {
		await action.run(async () => {
			await work();
			await onchange();
			await tick();
			await reading;
		});
		await tick();
		const list = el?.querySelector(`[data-group="${group}"]`);
		const row =
			list?.querySelector(`[data-row="${at}"]`) ?? list?.querySelector('tbody tr:last-child');
		(
			row?.querySelector<HTMLElement>('td:nth-child(n + 2) button') ??
			list?.querySelector<HTMLElement>('summary')
		)?.focus();
	}

	const decide = (d: HandoffDocument, decision: Decide, at: number) =>
		change('undecided', at, () =>
			api.decideDocuments(projectId, [d.document_id], decision, m.locale.tag)
		);

	function choose(d: HandoffDocument, r: InputFrom, at: number) {
		if (r.kind !== 'reading') return;
		void change('not_chosen', at, () =>
			api.setPreferred(projectId, d.document_id, r.task, r.job_id, r.setup_id)
		);
	}

	const readIntoText = () =>
		go({
			name: 'new',
			task: taskFor(unread),
			paths: selectionPaths(unread),
			project: { id: projectId, name: view.project.name }
		});
</script>

<div class="handoff" bind:this={el}>
	<h2>{t.title}</h2>
	<p class="muted lede">{t.lede}</p>

	{#if c.pipelines?.length === 0}
		<div class="empty">
			<p>{t.noPipeline}</p>
			<button
				type="button"
				class="btn"
				onclick={() => go({ name: 'new', project: { id: projectId, name: view.project.name } })}
			>
				<Icon name="plus" size={14} />{t.openNewJob}
			</button>
		</div>
	{:else if c.pipelines}
		<div class="choices">
			<label class="field">
				<span>{t.pipeline}</span>
				<select value={c.pipelineId} onchange={(e) => c.choosePipeline(e.currentTarget.value)}>
					<option value="" disabled>{t.choosePipeline}</option>
					{#each c.pipelines as p (p.id)}<option value={p.id}>{p.name}</option>{/each}
				</select>
			</label>
			{#if !c.documents}
				<label class="field">
					<span>{t.scope}</span>
					<select value={c.collection} onchange={(e) => c.chooseCollection(e.currentTarget.value)}>
						<option value="">{t.wholeProject}</option>
						{#each view.collections as x (x.collection.id)}
							<option value={x.collection.id}>{x.collection.name}</option>
						{/each}
					</select>
				</label>
			{/if}
			{#if preview && preview.offered.length > 1}
				<label class="field">
					<span>{t.reads}</span>
					<select
						value={preview.reads}
						onchange={(e) => (c.reads = e.currentTarget.value as HandoffReads)}
					>
						{#each preview.offered as r (r)}<option value={r}>{t.readsWhat[r]}</option>{/each}
					</select>
				</label>
			{/if}
			{#if preview && preview.questions.length > 0}
				<label class="field">
					<span>{t.question}</span>
					<select
						value={preview.question ? questionKey(preview.question) : ''}
						onchange={(e) =>
							(c.question = pickedOf(e.currentTarget.value, preview?.questions ?? []))}
					>
						<option value="">{t.noQuestion}</option>
						{#each preview.questions as q (questionKey(q))}
							<option value={questionKey(q)}>{questionWords(q, app.catalog, m)}</option>
						{/each}
					</select>
				</label>
			{/if}
		</div>
		{#if preview}<p class="muted with">{pipelineWords(preview.pipeline, app.catalog, m)}</p>{/if}
		{#if c.documents}
			<div class="notice slim quiet">
				<span>{t.onlyThese(c.documents.length)}</span>
				<button type="button" class="btn sm" onclick={() => c.takeAll()}>{t.everyDocument}</button>
			</div>
		{/if}
	{/if}

	{#if c.error}<p class="chip danger" role="alert">{c.error}</p>{/if}
	{#if action.error}<p class="chip danger" role="alert">{action.error}</p>{/if}
	{#if c.changed}<p class="notice" role="alert" bind:this={notice}>{t.changedNotice}</p>{/if}

	{#if preview}
		{const n = $derived(preview.counts)}
		<div class="shown" aria-busy={c.loading}>
			<p class="counts num" role="status">
				{t.countsByHand(
					n.documents,
					n.kept,
					n.kept_by_hand,
					n.set_aside,
					n.set_aside_by_hand,
					n.undecided
				)}
			</p>
			{#if n.kept === 0}<p>{t.noDecision}</p>{/if}
			{#if preview.since}
				{const since = $derived(preview.since)}
				<div class="since">
					<p>
						<span>{t.since(formatDate(since.approved_at))}{m.common.colon}</span>
						<span class="num">{sinceWords(since, m).join(' · ')}</span>
					</p>
					{#if since.pipeline_changed}<p>{t.pipelineChanged}</p>{/if}
					{#if since.removed.length > 0}
						<ul>
							{#each since.removed.slice(0, REMOVED_SHOWN) as r (r.document_id)}
								<li>
									<span dir="auto">{r.title}</span>{m.common.colon}
									{t.removedWhy[r.why]}
								</li>
							{/each}
							{#if since.removed.length > REMOVED_SHOWN}
								<li>{t.moreRemoved(since.removed.length - REMOVED_SHOWN)}</li>
							{/if}
						</ul>
					{/if}
				</div>
			{:else if n.kept > 0}
				<p class="hint">{t.nothingBefore}</p>
			{/if}

			<div class="groups">
				{#each groups as g (g.group)}
					<HandoffGroup
						{projectId}
						{...g}
						question={preview.question}
						{held}
						marks={preview.since ? marks : undefined}
						bind:open={open[g.group]}
						busy={action.busy || c.loading}
						ondecide={(d, decision, at) => void decide(d, decision, at)}
						onread={choose}
					>
						{#snippet above()}
							{#if g.group === 'cannot_read' && unread.length > 0}
								<div>
									<button type="button" class="btn sm" onclick={readIntoText}>
										{t.readIntoText(unread.length)}
									</button>
								</div>
							{/if}
						{/snippet}
					</HandoffGroup>
				{/each}
			</div>
			{#if n.read_before > 0 || c.again}
				<label class="check">
					<input type="checkbox" bind:checked={c.again} />{t.again}
				</label>
			{/if}
			{#if preview.sorts.length > 0}
				<details class="sorts">
					<summary>{t.sorts(preview.sorts.length)}</summary>
					<ul>
						{#each preview.sorts as s (s.memo_id)}
							<li>
								<strong dir="auto">{s.title}</strong>
								<span class="muted">{t.sortOn(formatDate(s.applied_at))}</span>
								<p class="own-direction">{s.text}</p>
							</li>
						{/each}
					</ul>
				</details>
			{/if}

			{#if c.pipeline}
				<HandoffStart {c} {preview} destination={c.pipeline.destination} />
			{/if}
		</div>
	{:else if c.loading}
		<p class="muted" role="status">{t.loading}</p>
	{:else if c.pipelines && !c.pipeline}
		<p class="counts num">
			{t.counts(rows.length, kept, aside, rows.length - kept - aside)}
		</p>
		{#if kept === 0}<p>{t.noDecision}</p>{/if}
	{/if}

	{#if c.before.length > 0}
		<HandoffsBefore
			{projectId}
			before={c.before}
			{held}
			jobs={view.jobs}
			opening={settled ? handoffId : undefined}
		/>
	{/if}
</div>

<style>
	.handoff,
	.shown {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-4);
	}
	.handoff {
		gap: var(--space-5);
	}
	.shown {
		gap: var(--space-5);
	}
	h2 {
		font-size: var(--type-lg);
	}
	p {
		margin: 0;
	}
	.lede {
		max-width: 75ch;
		margin-top: calc(-1 * var(--space-3));
	}
	.empty {
		display: grid;
		justify-items: start;
		gap: var(--space-3);
		max-width: 65ch;
	}
	.choices {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(16rem, 100%), 1fr));
		gap: var(--space-3) var(--space-4);
		align-items: start;
	}
	.choices select {
		width: 100%;
		min-width: 0;
	}
	.with {
		margin-top: calc(-1 * var(--space-3));
		font-size: var(--type-sm);
	}
	.counts {
		font-weight: 500;
		color: var(--text-bright);
	}
	.since {
		display: grid;
		gap: var(--space-1);
		font-size: var(--type-sm);
	}
	.since ul {
		margin: 0;
		padding-inline-start: var(--space-5);
		color: var(--text-secondary);
	}
	.groups {
		border-top: 1px solid var(--line);
	}
	.check {
		display: flex;
		align-items: center;
		gap: var(--space-2);
	}
	.sorts ul {
		display: grid;
		gap: var(--space-3);
		margin: var(--space-2) 0 0;
		padding: 0;
		list-style: none;
		font-size: var(--type-sm);
	}
</style>
