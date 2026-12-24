<script lang="ts">
	// What to check across a project, a collection or a selection: the pages and answers that need
	// the researcher, led by actionable reasons and counts with failures kept apart from answers.
	// The engine gathers them from what is stored, so opening, filtering and stepping through call
	// no model. The coverage counts every result read, whatever the filters show. Opening an item
	// opens its review at its page, with the next and previous items a click away; processing and
	// stale items also jump straight to their job for recovery. An item can be kept aside with a
	// note; a random sample of the pages nothing flags is drawn on request and listed apart; the
	// whole list, sample included, is exported as a review manifest. Results set aside from a
	// scope are kept with the project, as its sample is.
	import { tick } from 'svelte';
	import Icon from './Icon.svelte';
	import QueueRow from './QueueRow.svelte';
	import QueueSample from './QueueSample.svelte';
	import type { CollectionView } from '#lib/bindings/CollectionView.js';
	import type { QueueItem } from '#lib/bindings/QueueItem.js';
	import type { QueueSelection } from '#lib/bindings/QueueSelection.js';
	import type { QueueView } from '#lib/bindings/QueueView.js';
	import type { ResultKey } from '#lib/bindings/ResultKey.js';
	import type { Signal } from '#lib/bindings/Signal.js';
	import { Action } from '#lib/action.svelte.js';
	import { askForFolders, pickJsonSave, tableExported } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import {
		DEFAULT_FILTER,
		REASONS,
		grouped,
		itemKey,
		keyOf,
		returnOrder,
		reviewOf,
		sampleItems,
		shownItems,
		type QueueFilter
	} from '#lib/queue.js';
	import { go } from '#lib/nav.svelte.js';
	import { app } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { api } from '#lib/tauri.js';

	let {
		projectId,
		projectName = '',
		collections,
		selection = []
	}: {
		projectId: string;
		projectName?: string;
		collections: CollectionView[];
		selection?: string[];
	} = $props();
	const m = messages();
	const q = m.queue;
	/** Rows drawn at first in each group; the rest on request, so a large collection stays quick. */
	const PAGE = 200;

	// Coming back from a review keeps the list as it was set.
	// svelte-ignore state_referenced_locally
	const kept = app.queue?.projectId === projectId ? app.queue : null;
	// A selection from the table opens the list on it.
	// svelte-ignore state_referenced_locally
	const fromTable = selection.length > 0;
	// svelte-ignore state_referenced_locally
	const chosen: string[] = fromTable ? selection : (kept?.selection ?? []);
	let scope = $state(fromTable ? 'selection' : (kept?.scope ?? ''));
	let filter = $state<QueueFilter>(
		kept ? { ...kept.filter, reasons: [...kept.filter.reasons] } : { ...DEFAULT_FILTER }
	);
	// Replaced whole by each reading, never changed in place.
	let view = $state.raw<QueueView | null>(null);
	/** What went wrong reading the queue, said above it. Only its error is used: a reading
	 * overtaken by a newer one neither says its failure nor ends the newer one's wait. */
	const action = new Action();
	let loading = $state(false);
	const initialLimit = kept && kept.at >= PAGE ? Math.ceil((kept.at + 1) / PAGE) * PAGE : PAGE;
	let limit = $state({ processing: initialLimit, answers: initialLimit });
	let queueEl = $state<HTMLElement | null>(null);
	let filterEl = $state<HTMLElement | null>(null);

	const items = $derived(view?.queue.items ?? []);
	const counts = $derived(view?.queue.counts);
	/** Items carrying each reason, counted by Rust whatever is shown. */
	const tally = $derived(counts?.reasons);
	const shown = $derived(shownItems(items, filter));
	const groups = $derived(grouped(shown));
	const drawn = $derived(sampleItems(items));
	/** The order the review steps through: what is not read first, as listed. */
	const trail = $derived([...groups.processing, ...groups.answers, ...groups.kept, ...drawn]);
	/** Whether the filter differs from the default (flagged, open items only). */
	const customFilter = $derived(
		filter.resolved !== DEFAULT_FILTER.resolved ||
			filter.reasons.length !== DEFAULT_FILTER.reasons.length ||
			DEFAULT_FILTER.reasons.some((r) => !filter.reasons.includes(r))
	);
	/** Results currently set aside under "Results read" for this scope. */
	const excludedCount = $derived(view?.choices.filter((c) => !c.included).length ?? 0);
	const unreviewedCount = $derived(tally?.not_reviewed ?? 0);

	function selectionOf(s: string): QueueSelection {
		if (s === 'selection') return { kind: 'documents', ids: chosen };
		if (s) return { kind: 'collection', id: s };
		return { kind: 'project' };
	}

	/** Raised by each reading, so a slower answer for an earlier scope is dropped. */
	let ticket = 0;

	/** The item opened last, given the focus back once the list is read again (Back to the
	 * list): where the keyboard was, not the top of the page. Reviewed, it may have left the
	 * list: the focus then goes to the next one still listed (`returnOrder`). */
	let returning: string[] = kept ? returnOrder(kept.items, kept.at) : [];

	async function load() {
		const mine = ++ticket;
		loading = true;
		action.error = null;
		try {
			const read = await api.reviewQueue(projectId, selectionOf(scope));
			if (mine === ticket) view = read;
			if (mine === ticket && returning.length > 0) {
				const keys = returning;
				returning = [];
				await tick();
				const row = keys
					.map((key) =>
						document.querySelector<HTMLElement>(`.queue [data-item="${CSS.escape(key)}"]`)
					)
					.find((el) => el !== null);
				// In the middle of the window, as a list scrolled to it would be.
				row?.focus({ preventScroll: true });
				row?.scrollIntoView({ block: 'center' });
			}
		} catch (e) {
			if (mine === ticket) action.fail(e);
		} finally {
			if (mine === ticket) loading = false;
		}
	}

	async function keep(item: QueueItem, note: string | null) {
		try {
			await api.keepAside(projectId, keyOf(item), item.revision, note);
			await load();
		} catch (e) {
			action.fail(e);
		}
	}

	async function draw(size: number, seed: number | null) {
		try {
			await api.setReviewSample(projectId, selectionOf(scope), size, seed);
			await load();
		} catch (e) {
			action.fail(e);
		}
	}

	async function removeSample() {
		try {
			await api.setReviewSample(projectId, selectionOf(scope), null);
			await load();
		} catch (e) {
			action.fail(e);
		}
	}

	async function exportList() {
		const path = await pickJsonSave(q.fileName(projectName || q.title));
		if (!path) return;
		try {
			// The CSV goes beside the JSON: in the Mac App Store's build, its folder is asked for.
			if (!(await askForFolders([path]))) return;
			const renamed = await api.exportReviewManifest(projectId, selectionOf(scope), path);
			toast(tableExported(q.exported, renamed));
		} catch (e) {
			action.fail(e);
		}
	}

	async function setAside(key: ResultKey, included: boolean) {
		try {
			await api.setResultAside(projectId, selectionOf(scope), key, !included);
			await load();
		} catch (e) {
			action.fail(e);
		}
	}

	function toggleReason(reason: Signal['kind']) {
		filter.reasons = filter.reasons.includes(reason)
			? filter.reasons.filter((r) => r !== reason)
			: [...filter.reasons, reason];
	}

	async function focusRecovered(preferItem: boolean) {
		await tick();
		const target = preferItem
			? (queueEl?.querySelector<HTMLElement>('.item') ??
				filterEl?.querySelector<HTMLElement>('input'))
			: filterEl?.querySelector<HTMLElement>('input');
		target?.focus();
	}

	function resetFilters(fromEmpty = false) {
		filter = { reasons: [...DEFAULT_FILTER.reasons], resolved: DEFAULT_FILTER.resolved };
		void focusRecovered(fromEmpty);
	}

	function showUnreviewed() {
		if (!filter.reasons.includes('not_reviewed')) {
			filter.reasons = [...filter.reasons, 'not_reviewed'];
		}
		void focusRecovered(true);
	}

	function includeReviewed() {
		filter.resolved = true;
		void focusRecovered(true);
	}

	function remember(item: QueueItem) {
		app.queue = {
			projectId,
			scope,
			selection: chosen,
			filter: { ...filter, reasons: [...filter.reasons] },
			items: trail,
			at: trail.findIndex((i) => itemKey(i) === itemKey(item))
		};
	}

	function open(item: QueueItem) {
		remember(item);
		go(reviewOf(item));
	}

	function openJob(item: QueueItem) {
		remember(item);
		go({ name: 'jobs', jobId: item.job_id });
	}

	$effect(() => {
		void scope;
		void load();
	});
</script>

<div class="queue" bind:this={queueEl}>
	<div class="head">
		<h2>{q.title}</h2>
		<div class="head-controls">
			<label class="pick">
				<span>{q.scope}</span>
				<select bind:value={scope}>
					<option value="">{q.wholeProject}</option>
					{#each collections as c (c.collection.id)}
						<option value={c.collection.id}>{c.collection.name}</option>
					{/each}
					{#if chosen.length > 0}
						<option value="selection">{q.selection(chosen.length)}</option>
					{/if}
				</select>
			</label>
			{#if view && view.queue.items.length > 0}
				<button type="button" class="btn sm" onclick={exportList}>
					<Icon name="download" size={14} />{q.export}
				</button>
			{/if}
		</div>
	</div>
	<p class="muted lede">{q.lede}</p>
	{#if action.error}<p class="chip danger banner" role="alert">{action.error}</p>{/if}

	{#if view}
		<fieldset class="reasons-filter" bind:this={filterEl}>
			<legend class="sr-only">{q.show}</legend>
			<div class="reason-controls">
				{#each REASONS as r (r)}
					{const n = $derived(tally?.[r] ?? 0)}
					{const active = $derived(filter.reasons.includes(r))}
					<label
						class={[
							'reason-toggle',
							{
								active,
								'has-items': n > 0,
								zero: n === 0,
								failed: r === 'failed',
								truncated: r === 'truncated',
								stale: r === 'stale',
								disagrees: r === 'disagrees',
								'not-read': r === 'not_read',
								'not-reviewed': r === 'not_reviewed'
							}
						]}
					>
						<input type="checkbox" checked={active} onchange={() => toggleReason(r)} />
						<span class="swatch" aria-hidden="true"></span>
						<span>{q.reason[r]}</span>
						<span class="count num">{n}</span>
					</label>
				{/each}
				<label class="toggle resolved-toggle">
					<input type="checkbox" bind:checked={filter.resolved} />
					<span>{q.showResolved}</span>
				</label>
				{#if customFilter && (shown.length > 0 || counts?.results === 0)}
					<button type="button" class="btn ghost sm" onclick={() => resetFilters(false)}>
						{q.resetFilters}
					</button>
				{/if}
			</div>
		</fieldset>

		<div class="summary-strip">
			{#if counts}
				<p class="coverage num" title={q.coverageHint}>
					<span>{q.coverage.documents(counts.documents_read, counts.documents)}</span>
					<span>{q.coverage.pieces(counts.processed, counts.pieces)}</span>
					{#if counts.failed + counts.not_read > 0}
						<span>{q.coverage.unprocessed(counts.failed + counts.not_read)}</span>
					{/if}
					<span>{q.coverage.reviewed(counts.reviewed, counts.processed)}</span>
					<span>{q.coverage.flagged(counts.flagged, counts.unresolved)}</span>
				</p>
			{/if}

			{#if view.choices.length > 0 || view.preferred > 0}
				<details class="results">
					<summary>
						<span>{q.results}</span>
						{#if excludedCount > 0}
							<span class="chip warn">{q.resultsExcluded(excludedCount)}</span>
						{/if}
					</summary>
					<p class="hint">{q.resultsHint}</p>
					{#if view.preferred > 0}<p class="hint num">{q.preferred(view.preferred)}</p>{/if}
					<ul>
						{#each view.choices as c (`${c.key.job_id}/${c.key.setup_id}`)}
							<li>
								<label>
									<input
										type="checkbox"
										checked={c.included}
										onchange={(e) => setAside(c.key, e.currentTarget.checked)}
									/>
									<span>{q.resultChoice(c.setup_label, c.job_name, c.documents)}</span>
									<span class="muted">{m.task[c.task]}</span>
								</label>
							</li>
						{/each}
					</ul>
				</details>
			{/if}
		</div>

		{#if counts && counts.results === 0}
			<div class="empty-state">
				<p class="muted">{q.empty}</p>
				{#if scope !== ''}
					<button type="button" class="btn sm" onclick={() => (scope = '')}>
						{q.showWholeProject}
					</button>
				{/if}
			</div>
		{:else if shown.length === 0}
			<div class="empty-state">
				<p class="muted">
					{#if !customFilter && counts && counts.flagged > 0 && counts.unresolved === 0}
						{q.allFlaggedResolved}
					{:else if !customFilter && counts && counts.flagged === 0}
						{q.nothingFlagged}
					{:else}
						{q.none}
					{/if}
				</p>
				<div class="empty-actions">
					{#if unreviewedCount > 0 && !filter.reasons.includes('not_reviewed')}
						<button type="button" class="btn sm" onclick={showUnreviewed}>
							{q.showUnreviewed(unreviewedCount)}
						</button>
					{/if}
					{#if counts && counts.flagged > 0 && counts.unresolved === 0 && !filter.resolved}
						<button type="button" class="btn ghost sm" onclick={includeReviewed}>
							{q.showResolved}
						</button>
					{/if}
					{#if customFilter}
						<button type="button" class="btn sm" onclick={() => resetFilters(true)}>
							{q.resetFilters}
						</button>
					{/if}
				</div>
			</div>
		{/if}

		{#if groups.processing.length > 0}
			<section>
				<h3>{q.processing} <span class="num muted">{groups.processing.length}</span></h3>
				<p class="hint">{q.processingHint}</p>
				<ul class="items">
					{#each groups.processing.slice(0, limit.processing) as item (itemKey(item))}
						<QueueRow {item} onopen={open} onkeep={keep} onopenjob={openJob} />
					{/each}
				</ul>
				{#if groups.processing.length > limit.processing}
					<button type="button" class="btn ghost sm" onclick={() => (limit.processing += PAGE)}>
						{q.more(Math.min(PAGE, groups.processing.length - limit.processing))}
					</button>
				{/if}
			</section>
		{/if}

		{#if groups.answers.length > 0}
			<section>
				<h3>{q.answers} <span class="num muted">{groups.answers.length}</span></h3>
				<ul class="items">
					{#each groups.answers.slice(0, limit.answers) as item (itemKey(item))}
						<QueueRow {item} onopen={open} onkeep={keep} onopenjob={openJob} />
					{/each}
				</ul>
				{#if groups.answers.length > limit.answers}
					<button type="button" class="btn ghost sm" onclick={() => (limit.answers += PAGE)}>
						{q.more(Math.min(PAGE, groups.answers.length - limit.answers))}
					</button>
				{/if}
			</section>
		{/if}

		{#if groups.kept.length > 0}
			<section>
				<h3>{q.keep.section} <span class="num muted">{groups.kept.length}</span></h3>
				<p class="hint">{q.keep.sectionHint}</p>
				<ul class="items">
					{#each groups.kept as item (itemKey(item))}
						<QueueRow {item} onopen={open} onkeep={keep} onopenjob={openJob} />
					{/each}
				</ul>
			</section>
		{/if}

		{#if counts && counts.results > 0}
			{#key scope}
				<QueueSample
					sample={view.queue.sample}
					items={drawn}
					onopen={open}
					onkeep={keep}
					ondraw={draw}
					onremove={removeSample}
				/>
			{/key}
		{/if}
	{:else if loading}
		<p class="muted">{q.loading}</p>
	{/if}
</div>

<style>
	.queue {
		display: grid;
		gap: var(--space-2);
		min-width: 0;
		container-type: inline-size;
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-2) var(--space-3);
	}
	.head-controls {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
		min-width: 0;
	}
	h2 {
		margin: 0;
	}
	h3 {
		margin: var(--space-3) 0 var(--space-1);
		font-size: var(--type-sm);
		font-weight: 600;
	}
	.lede {
		margin: 0;
		max-width: 48rem;
		font-size: var(--type-xs);
	}
	.pick {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--type-sm);
		color: var(--text-secondary);
		min-width: 0;
		max-width: 100%;
	}
	.pick select {
		min-height: var(--control-sm);
		font-size: var(--type-xs);
		max-width: 100%;
		min-width: 0;
	}
	.reasons-filter {
		margin: var(--space-1) 0 0;
		padding: 0;
		border: 0;
		min-width: 0;
	}
	.reason-controls {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1) var(--space-2);
	}
	.reason-toggle {
		display: inline-flex;
		align-items: center;
		gap: 0.375rem;
		min-height: var(--control-sm);
		padding: 0 var(--space-2);
		border: 1px solid var(--line);
		border-radius: var(--radius-tag);
		background: var(--surface-0);
		color: var(--text-secondary);
		font-size: var(--type-xs);
		font-weight: 500;
		cursor: pointer;
		transition:
			background-color 120ms ease-out,
			border-color 120ms ease-out;
	}
	.reason-toggle:hover {
		border-color: var(--line-hover);
		color: var(--text-bright);
	}
	.reason-toggle input {
		margin: 0;
		flex: none;
	}
	.reason-toggle.zero {
		border-color: transparent;
		background: transparent;
		color: var(--text-muted);
		font-weight: 400;
	}
	.reason-toggle.zero:hover {
		border-color: var(--line);
		color: var(--text-secondary);
	}
	.reason-toggle .count {
		color: var(--text-muted);
	}
	.reason-toggle.active.has-items.failed {
		background: var(--danger-wash);
		border-color: var(--danger-border);
		color: var(--danger-text);
	}
	.reason-toggle.active.has-items.failed .count {
		color: var(--danger-text);
	}
	.reason-toggle.active.has-items.truncated,
	.reason-toggle.active.has-items.stale {
		background: var(--warn-wash);
		border-color: var(--warn-border);
		color: var(--warn-text);
	}
	.reason-toggle.active.has-items.truncated .count,
	.reason-toggle.active.has-items.stale .count {
		color: var(--warn-text);
	}
	.reason-toggle.active.has-items.disagrees {
		background: color-mix(in srgb, var(--marker) 28%, var(--surface-0));
		border-color: color-mix(in srgb, var(--marker) 70%, var(--line-strong));
		color: var(--text-bright);
	}
	:global([data-theme='dark']) .reason-toggle.active.has-items.disagrees {
		background: color-mix(in srgb, var(--marker) 16%, var(--surface-0));
		border-color: color-mix(in srgb, var(--marker) 45%, var(--line-strong));
	}
	.reason-toggle.active.has-items.disagrees .count {
		color: var(--text-bright);
	}
	.reason-toggle.active.has-items.not-read,
	.reason-toggle.active.has-items.not-reviewed {
		background: var(--chrome);
		border-color: var(--line-strong);
		color: var(--text-bright);
	}
	:global([data-theme='dark']) .reason-toggle.active.has-items.not-read,
	:global([data-theme='dark']) .reason-toggle.active.has-items.not-reviewed {
		background: var(--surface-2);
	}
	.reason-toggle.active.has-items.not-read .count,
	.reason-toggle.active.has-items.not-reviewed .count {
		color: var(--text-secondary);
	}
	.swatch {
		width: 6px;
		height: 6px;
		border-radius: 3px;
		flex: none;
	}
	.failed .swatch {
		background: var(--danger);
	}
	.truncated .swatch,
	.stale .swatch {
		background: var(--warn);
	}
	.disagrees .swatch {
		width: 7px;
		height: 7px;
		border-radius: 2px;
		background: var(--marker);
		box-shadow: inset 0 0 0 1px rgba(23, 22, 18, 0.22);
	}
	.not-read .swatch,
	.not-reviewed .swatch {
		background: transparent;
		border: 1.5px solid var(--text-muted);
	}
	.reason-toggle.zero .swatch {
		background: transparent;
		border: 1px solid var(--line-hover);
		box-shadow: none;
	}
	.resolved-toggle {
		min-height: var(--control-sm);
		padding: 0 var(--space-1);
		color: var(--text-secondary);
		font-size: var(--type-xs);
		cursor: pointer;
	}
	.summary-strip {
		display: grid;
		gap: var(--space-1);
		padding-top: var(--space-1);
		border-top: 1px solid var(--line-soft);
	}
	.coverage {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1) var(--space-3);
		margin: 0;
		color: var(--text-secondary);
		font-size: var(--type-xs);
	}
	.hint {
		margin: 0 0 var(--space-2);
		max-width: 48rem;
		color: var(--text-muted);
		font-size: var(--type-xs);
	}
	.results {
		font-size: var(--type-xs);
	}
	.results summary {
		cursor: pointer;
		color: var(--text-secondary);
	}
	.results summary .chip {
		margin-left: var(--space-2);
	}
	.results ul {
		display: grid;
		gap: var(--space-1);
		margin: var(--space-1) 0 0;
		padding: 0;
		list-style: none;
	}
	.results label,
	.toggle {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
	}
	.empty-state {
		display: grid;
		justify-items: start;
		gap: var(--space-2);
		padding: var(--space-2) 0;
	}
	.empty-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	.items {
		display: grid;
		margin: 0;
		padding: 0;
		list-style: none;
		border-top: 1px solid var(--line);
	}
	@media (forced-colors: active) {
		.reason-toggle {
			border-color: ButtonBorder;
		}
		.reason-toggle.active.has-items {
			border-color: Highlight;
		}
		.swatch {
			forced-color-adjust: none;
			background: CanvasText;
		}
		.disagrees .swatch {
			background: Highlight;
			border: 1px solid CanvasText;
		}
		.not-read .swatch,
		.not-reviewed .swatch,
		.reason-toggle.zero .swatch {
			background: transparent;
			border-color: CanvasText;
		}
	}
</style>
