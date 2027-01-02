<script lang="ts">
	// The review of records (#171): the page on its lightbox beside the rows read on it, as a
	// table, with the strip of pages below; turning the page brings its rows. Every cell is a field
	// of its own: a change is saved when it is left (or on Enter), a row is added after another or
	// at the end and removed by its own button, each change made by the engine in the page's
	// corrected answers, the model's rows kept apart. A page not read says so, and holds no rows to
	// take for complete. Ctrl Enter marks the page reviewed, as in every review. A page read with the
	// page before (#54) says what that page gave, marks a first row that continues its last entry,
	// and shows a value inferred under its cell with the words it comes from, never in its place.
	import { tick } from 'svelte';
	import Icon from './Icon.svelte';
	import PageStrip from './PageStrip.svelte';
	import RegisterFindingList from './RegisterFindingList.svelte';
	import ReviewFrame from './ReviewFrame.svelte';
	import { growWithText } from '#lib/caret.js';
	import type { CheckRowRef } from '#lib/bindings/CheckRowRef.js';
	import type { Field } from '#lib/bindings/Field.js';
	import type { FindingDecisionKind } from '#lib/bindings/FindingDecisionKind.js';
	import type { RegisterCheckReport } from '#lib/bindings/RegisterCheckReport.js';
	import type { RowEdit } from '#lib/bindings/RowEdit.js';
	import { Action } from '#lib/action.svelte.js';
	import { failureText } from '#lib/errors.js';
	import { choiceLabel, messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { pieceCost, pieceName, pieceNumber } from '#lib/pieces.js';
	import { cellText, columnsOf, pageContextOf, rowsOf } from '#lib/records.js';
	import { ownRegions, placeOf } from '#lib/regions.svelte.js';
	import type { Review } from '#lib/review.svelte.js';
	import { registerChecksApi } from '#lib/tauriRegisterChecks.js';

	let {
		review,
		start
	}: {
		/** The analysis review's job and pieces, loaded once. */
		review: Review;
		/** The piece to open on, from 0: a page chosen in the list of what to check. */
		start?: number;
	} = $props();
	const m = messages();

	/** The set-up whose rows are shown, in a comparison; the first otherwise. */
	let chosen = $state<string | null>(null);
	const setups = $derived(review.setups);
	const setup = $derived(setups.find((s) => s.id === chosen) ?? setups[0]);
	const schema = $derived(setup?.prompt.schema);
	const columns = $derived(columnsOf(schema));
	const pageViews = $derived(review.views.filter((v) => v.setup_id === setup?.id));

	/** The page shown, as an index among the source's pages. */
	let page = $state(0);
	let started: number | undefined;
	$effect(() => {
		const at = pageViews.findIndex((v) => v.index === start);
		if (start !== undefined && at >= 0 && started !== start) {
			started = start;
			page = at;
		}
	});
	const shown = $derived(pageViews[page]);
	const done = $derived(shown?.status === 'done' || shown?.status === 'cached');
	const answers = $derived(shown?.corrected_fields ?? shown?.ai_fields ?? []);
	const rows = $derived(rowsOf(schema, answers));
	/** What the page before gave this page, when it was read with it (#54). */
	const context = $derived(pageContextOf(schema, answers));
	/** The page before's number, as the strip shows it. */
	const before = $derived(
		page > 0 && pageViews[page - 1] ? pieceNumber(pageViews[page - 1].piece, page - 1, m) : ''
	);
	const isText = $derived(review.source?.kind === 'text');

	$effect(() => review.showPage(page));
	/** The researcher's regions on the scan page shown (#84). */
	// svelte-ignore state_referenced_locally
	const regions = ownRegions(review.jobId, review.sourceId, () =>
		review.paged ? placeOf(shown?.piece) : null
	);

	function step(delta: number) {
		page = Math.min(Math.max(page + delta, 0), Math.max(pageViews.length - 1, 0));
	}

	let table = $state<HTMLElement | null>(null);
	let checkReport = $state.raw<RegisterCheckReport | null>(null);
	const checkAction = new Action();

	async function loadChecks() {
		if (!setup) {
			checkReport = null;
			return;
		}
		try {
			checkReport = await registerChecksApi.report(review.jobId, setup.id);
		} catch {
			checkReport = null;
		}
	}

	// Re-evaluate attached checks whenever the setup or corrected rows change.
	$effect(() => {
		void [review.jobId, setup?.id, shown?.corrected_fields, shown?.index];
		void loadChecks();
	});

	const pageFindings = $derived.by(() => {
		if (!checkReport || !shown) return [];
		return checkReport.findings.filter(
			(f) =>
				f.primary_rows.some(
					(r) => r.source_id === review.sourceId && r.piece_index === shown.index
				) ||
				f.related_rows.some((r) => r.source_id === review.sourceId && r.piece_index === shown.index)
		);
	});

	function openFindingPage(ref: CheckRowRef) {
		if (ref.source_id === review.sourceId) {
			const at = pageViews.findIndex((v) => v.index === ref.piece_index);
			if (at >= 0) {
				page = at;
				return;
			}
		}
		if (!setup) return;
		go({
			name: 'review',
			jobId: review.jobId,
			sourceId: ref.source_id,
			setupId: setup.id,
			index: ref.piece_index
		});
	}

	async function decideFinding(key: string, kind: FindingDecisionKind, note: string) {
		if (!setup) return;
		await checkAction.run(async () => {
			checkReport = await registerChecksApi.decide(review.jobId, setup.id, key, kind, note);
		});
	}

	async function reopenFinding(key: string) {
		if (!setup) return;
		await checkAction.run(async () => {
			checkReport = await registerChecksApi.reopen(review.jobId, setup.id, key);
		});
	}

	/** Sends one change of the page's rows to the engine, made on the rows the one before left;
	 * the pieces are read again. */
	function edit(change: RowEdit): Promise<boolean> {
		if (!setup || !shown) return Promise.resolve(false);
		return review.editRows(setup, shown.index, change);
	}

	/** A cell left changed: saved, unless it reads as it did. */
	function commit(row: number, column: Field, value: string) {
		if (value === cellText(rows[row] ?? [], column.key)) return;
		void edit({ kind: 'cell', row, key: column.key, value });
	}

	/** Enter saves a cell, as it does in a box of one line; the focus stays. Ctrl Enter saves it
	 * too, and goes on to the frame, which marks the page reviewed once the cell is kept. */
	function keepOnEnter(e: KeyboardEvent, row: number, column: Field) {
		if (e.key !== 'Enter' || e.isComposing) return;
		commit(row, column, (e.currentTarget as HTMLTextAreaElement).value);
		if (!e.ctrlKey && !e.metaKey) e.preventDefault();
	}

	/** Adds an empty row at `at`, its first cell then given the focus. */
	async function addRow(at: number) {
		if (!(await edit({ kind: 'add', at }))) return;
		await tick();
		table?.querySelector<HTMLElement>(`[data-row="${at}"] :is(textarea, select)`)?.focus();
	}

	/** Removes a row, the focus going to the row that takes its place, or the last. */
	async function removeRow(row: number) {
		if (!(await edit({ kind: 'remove', row }))) return;
		await tick();
		const next = Math.min(row, rows.length - 1);
		const target =
			next >= 0
				? table?.querySelector<HTMLElement>(`[data-row="${next}"] :is(textarea, select)`)
				: table?.querySelector<HTMLElement>('.add');
		target?.focus();
	}

	function toggleReviewed() {
		if (setup && shown && done) void review.mark(setup, shown.index, !shown.reviewed);
	}
</script>

{#snippet actions()}
	{#if setups.length > 1}
		<label class="inline">
			<span>{m.review.rowsBy}</span>
			<select value={setup?.id ?? ''} onchange={(e) => (chosen = e.currentTarget.value)}>
				{#each setups as s (s.id)}
					<option value={s.id}>{s.label}</option>
				{/each}
			</select>
		</label>
	{/if}
	{#if setup && shown?.corrected_fields}
		{const target = $derived(setup)}
		{const view = $derived(shown)}
		<button
			class="btn"
			onclick={() =>
				review.save({ setup: target, index: view.index, fields: null, reviewed: view.reviewed })}
		>
			{m.review.revert}
		</button>
	{/if}
{/snippet}

{#snippet tools()}
	{done ? m.review.rows(rows.length) : ''}
{/snippet}

{#snippet foot()}
	<span class="mono">{shown?.model_version ?? setup?.model ?? ''}{pieceCost(shown, m)}</span>
{/snippet}

{#snippet strip()}
	{#if pageViews.length > 1}
		<PageStrip
			jobId={review.jobId}
			sourceId={review.sourceId}
			paged={review.paged}
			tally
			current={shown?.index ?? -1}
			items={pageViews.map((v, i) => ({
				index: v.index,
				label: pieceName(v, m),
				number: pieceNumber(v.piece, i, m),
				done: v.reviewed
			}))}
			onselect={(index) => {
				const i = pageViews.findIndex((v) => v.index === index);
				if (i >= 0) page = i;
			}}
		/>
	{/if}
{/snippet}

<ReviewFrame
	jobId={review.jobId}
	sourceId={review.sourceId}
	jobName={review.job?.name ?? null}
	fileName={review.source?.file_name ?? ''}
	error={review.error}
	{actions}
	reviewed={shown && done ? shown.reviewed : null}
	onreviewed={toggleReviewed}
	onstep={pageViews.length > 1 ? step : undefined}
	source={isText ? 'text' : 'scan'}
	piece={shown && !isText ? pieceName(shown, m) : null}
	original={shown?.original_file ?? null}
	paging={{ at: page, count: pageViews.length }}
	preview={review.preview}
	regions={regions.place ? regions : undefined}
	text={review.text}
	witness={{ label: setup?.label ?? '', corrected: shown?.corrected_fields != null }}
	label={m.review.rowsTitle}
	{tools}
	{foot}
	{strip}
>
	{#if !shown || shown.status === 'pending' || shown.status === 'running' || shown.status === 'submitted'}
		<p class="muted">{m.review.notDone}</p>
	{:else if shown.status === 'failed'}
		<p class="error">{failureText(shown.error, shown.reason, m)}</p>
		<p class="muted">{m.review.rowsNotRead}</p>
	{:else}
		{#if shown.truncated}<p class="notice">{m.review.truncated}</p>{/if}
		{#if context}
			<p class="muted caption">
				{m.pageBefore.readWith[context.before]}
				{#if context.left_out}{m.pageBefore.leftOut(context.left_out)}{/if}
			</p>
		{/if}
		{#if pageFindings.length > 0}
			<section class="page-checks" aria-label={m.registerChecks.title}>
				<p class="caption">
					<strong>{m.registerChecks.finding.pageHeading(pageFindings.length)}</strong>
				</p>
				<RegisterFindingList
					findings={pageFindings}
					busy={checkAction.busy}
					onopenpage={openFindingPage}
					ondecide={decideFinding}
					onreopen={reopenFinding}
				/>
				{#if checkAction.error}<p class="chip danger">{checkAction.error}</p>{/if}
			</section>
		{/if}
		<div class="rows" bind:this={table}>
			{#if rows.length === 0}
				<p class="muted">{m.review.noRows}</p>
			{:else}
				<table class="data-table">
					<thead>
						<tr>
							<th scope="col" class="n">{m.review.rowNumber}</th>
							{#each columns as column (column.key)}
								<th scope="col">{column.label}</th>
							{/each}
							<th scope="col" class="act"><span class="sr-only">{m.review.rowActions}</span></th>
						</tr>
					</thead>
					<tbody>
						{#each rows as row, r (r)}
							{#if r === 0 && context?.continues}
								<tr class="continues">
									<td></td>
									<td colspan={columns.length}>
										<span class="caption">{m.pageBefore.continues(before)}</span>
										<button
											class="btn sm ghost"
											onclick={() => void edit({ kind: 'continues', value: false })}
										>
											{m.pageBefore.notContinued}
										</button>
									</td>
									<td></td>
								</tr>
							{/if}
							<tr data-row={r}>
								<td class="n mono">{r + 1}</td>
								{#each columns as column (column.key)}
									{const value = $derived(cellText(row, column.key))}
									{const inferred = $derived(row.find((a) => a.key === column.key)?.inferred)}
									<td>
										{#if column.kind.type === 'choice'}
											<select
												class="as-text cell"
												aria-label={m.review.cell(column.label, r + 1)}
												{value}
												onchange={(e) => commit(r, column, e.currentTarget.value)}
											>
												<option value="">{m.review.noChoice}</option>
												{#each column.kind.values as choice (choice)}
													<option value={choice}>{choiceLabel(column, choice)}</option>
												{/each}
											</select>
										{:else}
											<!-- A long value wraps in its cell, so it is read whole against the page. -->
											<textarea
												class="as-text cell own-direction"
												rows="1"
												dir="auto"
												aria-label={m.review.cell(column.label, r + 1)}
												{value}
												onkeydown={(e) => keepOnEnter(e, r, column)}
												onchange={(e) => commit(r, column, e.currentTarget.value)}
												{@attach (cell) => {
													// Another page's value in the same cell is measured again.
													void value;
													return growWithText(cell);
												}}></textarea>
										{/if}
										{#if inferred}
											<p class="inferred caption">
												<span>
													<strong>{m.pageBefore.inferred}{m.common.colon}</strong>
													<span dir="auto">{inferred.value}</span>,
													{inferred.from === 'page_before'
														? m.pageBefore.fromBefore(before, inferred.words)
														: m.pageBefore.fromHere(inferred.words)}
												</span>
												<button
													class="btn sm icon ghost"
													aria-label={m.pageBefore.dropInferred(column.label, r + 1)}
													title={m.pageBefore.dropInferred(column.label, r + 1)}
													onclick={() =>
														void edit({ kind: 'drop_inferred', row: r, key: column.key })}
												>
													<Icon name="close" size={12} />
												</button>
											</p>
										{/if}
									</td>
								{/each}
								<td class="act">
									<button
										class="btn sm icon ghost"
										aria-label={m.review.insertRow(r + 1)}
										title={m.review.insertRow(r + 1)}
										onclick={() => addRow(r + 1)}
									>
										<Icon name="plus" size={14} />
									</button>
									<button
										class="btn sm icon ghost"
										aria-label={m.review.removeRow(r + 1)}
										title={m.review.removeRow(r + 1)}
										onclick={() => removeRow(r)}
									>
										<Icon name="close" size={14} />
									</button>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			{/if}
			{#if context && context.before === 'read' && !context.continues && rows.length > 0}
				<button class="btn sm ghost" onclick={() => void edit({ kind: 'continues', value: true })}>
					{m.pageBefore.markContinued}
				</button>
			{/if}
			<button class="btn add" onclick={() => addRow(rows.length)}>
				<Icon name="plus" size={14} />{m.review.addRow}
			</button>
			<p class="muted caption">{m.review.rowsKept}</p>
		</div>
	{/if}
</ReviewFrame>

<style>
	.notice {
		margin-bottom: var(--space-3);
	}
	.page-checks {
		display: grid;
		gap: var(--space-2);
		margin-bottom: var(--space-3);
	}
	.rows {
		display: grid;
		gap: var(--space-3);
		justify-items: start;
	}
	.rows table {
		min-width: 100%;
		font-family: var(--font-text);
	}
	.n {
		width: 2.5rem;
		color: var(--text-muted);
		font-size: var(--type-xs);
	}
	.act {
		width: calc(var(--control-sm) * 2 + var(--space-1));
		white-space: nowrap;
	}
	.cell {
		/* Its text lines up with the column's heading, its edge standing outside it. */
		--edge: calc(var(--space-2) + 1px);
		width: calc(100% + 2 * var(--edge));
		min-width: 7rem;
		margin-inline: calc(-1 * var(--edge));
	}
	.btn.icon {
		width: var(--control-sm);
	}
	.add {
		border-style: dashed;
	}
	.continues td {
		color: var(--text-muted);
	}
	.continues button {
		margin-left: var(--space-2);
	}
	.inferred {
		display: flex;
		gap: var(--space-1);
		align-items: center;
		margin: var(--space-1) 0 0;
		color: var(--text-muted);
	}
</style>
