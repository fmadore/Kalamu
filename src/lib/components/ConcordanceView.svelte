<script lang="ts">
	// A word in context (#479): every place it stands, one line each with the words around it,
	// opening the review there; how often it occurs over time and by document; the words that
	// keep it company. Counted in Rust; nothing is sent.
	import { onMount, tick } from 'svelte';
	import Icon from './Icon.svelte';
	import ScopePicks from './ScopePicks.svelte';
	import TextCoverageNote from './TextCoverageNote.svelte';
	import YearBars from './YearBars.svelte';
	import type { CollectionView } from '#lib/bindings/CollectionView.js';
	import type { Concordance } from '#lib/bindings/Concordance.js';
	import type { ConcordanceLine } from '#lib/bindings/ConcordanceLine.js';
	import type { ConcordanceRequest } from '#lib/bindings/ConcordanceRequest.js';
	import type { LineOrder } from '#lib/bindings/LineOrder.js';
	import type { TagView } from '#lib/bindings/TagView.js';
	import type { TimeStep } from '#lib/bindings/TimeStep.js';
	import { Action } from '#lib/action.svelte.js';
	import { askForFolders, pickTableSave, tableExported } from '#lib/dialogs.js';
	import { describeError } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import {
		blankConcordance,
		handToTimeline,
		keptFor,
		period,
		placeOf
	} from '#lib/reading.svelte.js';
	import { readingApi } from '#lib/tauriReading.js';
	import { toast } from '#lib/toast.svelte.js';

	let {
		projectId,
		collections,
		tags,
		ontimeline
	}: {
		projectId: string;
		collections: CollectionView[];
		tags: TagView[];
		ontimeline: () => void;
	} = $props();
	const m = messages();
	const t = m.concordance;
	const ORDERS: LineOrder[] = ['document', 'before', 'after', 'found'];
	const STEPS: TimeStep[] = ['year', 'decade'];

	// svelte-ignore state_referenced_locally
	const kept = keptFor(projectId);
	const cloneRequest = (r: ConcordanceRequest): ConcordanceRequest => ({
		...r,
		scope: { ...r.scope }
	});
	let request = $state<ConcordanceRequest>(
		kept.concordance?.request ? cloneRequest(kept.concordance.request) : blankConcordance()
	);
	let nearOn = $state(request.near !== null);
	let nearWords = $state<number | null>(request.near ?? 5);
	const clampNear = (v: number | null) => Math.min(50, Math.max(0, Math.round(v ?? 5)));
	let found = $state.raw<Concordance | null>(kept.concordance?.found ?? null);
	/** What was asked for `found`: what an export writes, whatever is typed since. */
	let asked = $state.raw<ConcordanceRequest | null>(kept.concordance?.request ?? null);
	let error = $state<string | null>(null);
	let busy = $state(false);
	let step = $state<TimeStep>('year');
	let root = $state<HTMLDivElement | null>(null);
	const exporting = new Action();
	let ticket = 0;

	const number = (n: number, decimals = 0) =>
		n.toLocaleString(m.locale.tag, { maximumFractionDigits: decimals });
	const rate = (n: number) => number(n, n < 10 ? 2 : 1);
	const ready = $derived(/[\p{L}\p{N}]/u.test(request.query));

	async function run() {
		if (!ready) return;
		const mine = ++ticket;
		const sent = $state.snapshot(request);
		busy = true;
		error = null;
		try {
			const answer = await readingApi.concordance(projectId, sent);
			if (mine !== ticket) return;
			found = answer;
			asked = sent;
			kept.concordance = { request: sent, found: answer };
		} catch (e) {
			if (mine !== ticket || (e as { id?: string })?.id === 'search.stopped') return;
			error = describeError(e, m);
		} finally {
			if (mine === ticket) busy = false;
		}
	}
	/** An option changed lists again what was listed. */
	const again = () => found && void run();

	const chart = $derived(found && (step === 'year' ? found.by_year : found.by_decade));
	const bars = $derived(
		(chart?.bars ?? []).map((b) => ({
			start: b.start,
			value: b.count.rate,
			label: t.bar(period(b.start, step, m), b.count.count, rate(b.count.rate), b.count.documents)
		}))
	);

	function open(line: ConcordanceLine, at: number) {
		kept.opened = `line:${at}`;
		go({
			name: 'review',
			jobId: line.job_id,
			sourceId: line.source_id,
			find: {
				query: line.words,
				setupId: line.setup_id,
				index: line.index,
				nth: line.nth,
				field: null,
				entry: null
			}
		});
	}

	async function save(counts: boolean) {
		const what = asked;
		if (!what) return;
		const word = what.query.trim();
		const path = await pickTableSave(counts ? t.countsFile(word) : t.linesFile(word));
		if (!path) return;
		await exporting.run(async () => {
			if (!(await askForFolders([path]))) return;
			toast(
				tableExported(t.exported, await readingApi.exportConcordance(projectId, what, counts, path))
			);
		});
	}

	function toTimeline() {
		if (!found || !asked) return;
		handToTimeline(
			projectId,
			asked.query.trim(),
			found.documents.map((d) => d.document_id)
		);
		ontimeline();
	}

	onMount(() => {
		const opened = kept.opened;
		kept.opened = undefined;
		if (opened)
			void tick().then(() =>
				root
					?.querySelector<HTMLElement>(`[data-return-target="${CSS.escape(opened)}"]`)
					?.focus({ preventScroll: true })
			);
	});
</script>

<div class="view" bind:this={root}>
	<p class="lede muted">{t.lede}</p>
	<form
		class="query"
		role="search"
		onsubmit={(e) => {
			e.preventDefault();
			void run();
		}}
	>
		<label class="table-search">
			<Icon name="search" size={14} />
			<input
				type="search"
				dir="auto"
				data-find
				bind:value={request.query}
				placeholder={t.placeholder}
				aria-label={t.query}
			/>
		</label>
		<button type="submit" class="btn primary sm" disabled={!ready || busy}>{t.go}</button>
	</form>
	<p class="hint muted">{t.hint}</p>
	<details class="options">
		<summary>{t.options}</summary>
		<div class="picks">
			<ScopePicks bind:scope={request.scope} {collections} {tags} onchange={again} />
		</div>
		<div class="picks">
			<label>
				<input type="checkbox" bind:checked={request.any_accent} onchange={again} />
				{t.anyAccent}
			</label>
			<label>
				<input type="checkbox" bind:checked={request.case} onchange={again} />
				{t.case}
			</label>
			<label>
				<input type="checkbox" bind:checked={request.old_spelling} onchange={again} />
				{t.oldSpelling}
			</label>
		</div>
		<div class="picks">
			<label>
				<input
					type="checkbox"
					checked={nearOn}
					onchange={(e) => {
						nearOn = e.currentTarget.checked;
						if (nearOn) {
							nearWords = clampNear(nearWords);
							request.near = nearWords;
						} else {
							request.near = null;
						}
						again();
					}}
				/>
				{t.near}
			</label>
			{#if nearOn}
				<label>
					<input
						class="num small"
						type="number"
						min="0"
						max="50"
						bind:value={nearWords}
						oninput={() => {
							if (nearWords !== null && !Number.isNaN(nearWords)) {
								request.near = clampNear(nearWords);
							}
						}}
						onchange={() => {
							nearWords = clampNear(nearWords);
							request.near = nearWords;
							again();
						}}
					/>
					{t.nearWords}
				</label>
			{/if}
			<label>
				{t.context}
				<input
					class="num small"
					type="number"
					min="1"
					max="30"
					bind:value={request.context}
					onchange={() => {
						request.context = Math.min(30, Math.max(1, Math.round(request.context || 8)));
						again();
					}}
				/>
			</label>
		</div>
	</details>
	{#if error}<p class="chip danger" role="alert">{error}</p>{/if}
	{#if busy}<p class="muted" role="status">{t.reading}</p>{/if}

	{#if found}
		<div class={['results', { stale: busy }]}>
			<div class="summary" aria-live="polite">
				<p class="total num">
					{found.total === 0
						? t.none
						: t.total(found.total, found.documents.length, number(found.words))}
				</p>
				{#if found.total === 0}<p class="muted">{t.noneHint}</p>{/if}
				<TextCoverageNote {projectId} coverage={found.coverage} />
			</div>
			{#if found.total > 0}
				<div class="actions">
					<button
						type="button"
						class="btn sm"
						disabled={exporting.busy}
						onclick={() => save(false)}
					>
						{t.exportLines}
					</button>
					<button type="button" class="btn sm" disabled={exporting.busy} onclick={() => save(true)}>
						{t.exportCounts}
					</button>
					<button type="button" class="btn sm" onclick={toTimeline}>{m.timeline.show}</button>
				</div>
				{#if exporting.error}<p class="chip danger" role="alert">{exporting.error}</p>{/if}

				<section aria-label={t.overTime}>
					<div class="titled">
						<h3>{t.overTime}</h3>
						<label class="step">
							<span class="muted">{t.step}</span>
							<select bind:value={step}>
								{#each STEPS as s (s)}<option value={s}>{t.steps[s]}</option>{/each}
							</select>
						</label>
					</div>
					{#if bars.length > 0}
						<p class="muted note">{t.overTimeNote}</p>
						<YearBars
							label={t.overTime}
							{bars}
							first={bars[0].start}
							last={bars[bars.length - 1].start}
							step={step === 'decade' ? 10 : 1}
							format={(n) => number(n, 3)}
						/>
					{:else}
						<p class="muted note">{t.noDates}</p>
					{/if}
					{#if chart && bars.length > 0 && chart.outside.documents > 0}
						<p class="muted note num">
							{t.outside(chart.outside.count, chart.outside.documents)}
						</p>
					{/if}
				</section>

				<section aria-label={t.lines}>
					<div class="titled">
						<h3>{t.lines}</h3>
						<label class="step">
							<span class="muted">{t.order}</span>
							<select bind:value={request.order} onchange={again}>
								{#each ORDERS as o (o)}<option value={o}>{t.orders[o]}</option>{/each}
							</select>
						</label>
					</div>
					{#if found.lines.length < found.total}
						<p class="muted note num">{t.listed(found.lines.length, found.total)}</p>
					{/if}
					<ol class="lines">
						{#each found.lines as line, i (i)}
							{const place = $derived(placeOf(line, m))}
							<li>
								<button
									type="button"
									class="hit"
									data-return-target={`line:${i}`}
									onclick={() => open(line, i)}
									title={t.open(line.title, place)}
								>
									<span class="where">
										<span class="title">{line.title}</span>
										<span class="muted num">{line.date ? `${line.date}, ` : ''}{place}</span>
									</span>
									<span class="kwic" dir="auto">
										<span class="before"><bdi>{line.before}</bdi></span>
										<mark>{line.words}</mark>
										<span class="after">{line.after}</span>
									</span>
								</button>
							</li>
						{/each}
					</ol>
				</section>

				<div class="two">
					<section aria-label={t.byDocument}>
						<h3>{t.byDocument}</h3>
						<div class="scroll">
							<table>
								<thead>
									<tr>
										<th scope="col">{t.columns.document}</th>
										<th scope="col">{t.columns.date}</th>
										<th scope="col" class="n">{t.columns.count}</th>
										<th scope="col" class="n">{t.columns.words}</th>
										<th scope="col" class="n">{t.columns.rate}</th>
									</tr>
								</thead>
								<tbody>
									{#each found.documents as d (d.document_id)}
										<tr>
											<td>
												<button
													type="button"
													class="link"
													onclick={() =>
														go({ name: 'projects', projectId, documentId: d.document_id })}
												>
													{d.title}
												</button>
											</td>
											<td>{d.date ?? ''}</td>
											<td class="n num">{number(d.count)}</td>
											<td class="n num">{number(d.words)}</td>
											<td class="n num">{rate(d.rate)}</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					</section>
					{#if found.company.length > 0}
						<section aria-label={t.company}>
							<h3>{t.company}</h3>
							<p class="muted note">{t.companyNote}</p>
							<ul class="company">
								{#each found.company as c (c.word)}
									<li title={t.companyCount(c.near, c.times === null ? null : number(c.times, 1))}>
										<bdi>{c.word}</bdi> <span class="muted num">{c.near}</span>
									</li>
								{/each}
							</ul>
						</section>
					{/if}
				</div>
			{/if}
		</div>
	{/if}
</div>

<style>
	.view,
	.results,
	section {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
		min-width: 0;
	}
	.results {
		gap: var(--space-5);
	}
	/* The last answer stays while a newer one is read. */
	.results.stale {
		opacity: 0.55;
	}
	.lede,
	.hint {
		max-width: 44rem;
		font-size: var(--type-sm);
	}
	.hint,
	.note {
		max-width: 44rem;
		font-size: var(--type-xs);
	}
	.query {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-3);
	}
	.table-search {
		flex: 1 1 14rem;
		min-width: 0;
		max-width: 28rem;
	}
	.table-search input {
		width: 100%;
		min-width: 0;
		min-height: var(--control-md);
		padding: var(--space-1) var(--space-3);
		border: 1px solid var(--control-line);
		border-radius: var(--radius-control);
		background: var(--surface-2);
		color: var(--text-bright);
		font-size: var(--type-sm);
	}
	.options {
		font-size: var(--type-sm);
	}
	.options summary {
		width: fit-content;
		cursor: pointer;
	}
	.picks {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-4);
		padding-top: var(--space-3);
	}
	.picks > label,
	.step {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--type-sm);
	}
	.small {
		width: 4.5rem;
	}
	.summary {
		display: grid;
		gap: var(--space-1);
	}
	.total {
		color: var(--text-bright);
		font-weight: 500;
	}
	.actions,
	.titled {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-4);
	}
	h3 {
		font-size: var(--type-lg);
	}
	.lines {
		display: grid;
		gap: 1px;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.hit {
		display: grid;
		grid-template-columns: minmax(7rem, 13rem) minmax(0, 1fr);
		gap: var(--space-3);
		align-items: baseline;
		width: 100%;
		padding: var(--space-1) var(--space-2);
		border: 0;
		border-radius: var(--radius-control);
		background: none;
		color: var(--text-secondary);
		font-size: var(--type-sm);
		text-align: start;
		cursor: pointer;
	}
	.hit:hover,
	.hit:focus-visible {
		background: var(--wash);
		color: var(--text-bright);
	}
	.where {
		display: flex;
		gap: var(--space-2);
		min-width: 0;
		font-size: var(--type-xs);
		white-space: nowrap;
	}
	.title {
		overflow: hidden;
		text-overflow: ellipsis;
	}
	/* The words found stand one under another, what is before them cut on its far side. */
	.kwic {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
		gap: 0.35em;
		min-width: 0;
		white-space: nowrap;
	}
	.before,
	.after {
		overflow: hidden;
	}
	.before {
		display: flex;
		justify-content: flex-end;
	}
	.after {
		text-overflow: ellipsis;
	}
	mark {
		padding: 0 0.1em;
		border-radius: 2px;
		background: var(--found);
		color: var(--text-bright);
		font-weight: 600;
	}
	.two {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr));
		gap: var(--space-5);
		align-items: start;
	}
	.scroll {
		max-height: 24rem;
		overflow: auto;
	}
	table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--type-sm);
	}
	th,
	td {
		padding: var(--space-1) var(--space-2);
		border-bottom: 1px solid var(--line-soft);
		text-align: start;
	}
	th {
		color: var(--text-muted);
		font-size: var(--type-xs);
		font-weight: 500;
	}
	.n {
		text-align: end;
	}
	.link {
		padding: 0;
		border: 0;
		background: none;
		color: var(--text-bright);
		font: inherit;
		text-align: start;
		cursor: pointer;
	}
	.link:hover {
		text-decoration: underline;
		text-underline-offset: 0.18em;
	}
	.company {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1) var(--space-3);
		margin: 0;
		padding: 0;
		list-style: none;
		font-size: var(--type-sm);
	}
	@media (max-width: 640px) {
		.hit {
			grid-template-columns: minmax(0, 1fr);
			gap: 0;
		}
	}
</style>
