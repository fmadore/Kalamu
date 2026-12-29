<script lang="ts">
	// The review of a bibliography (#664): the page on its lightbox, or the text, beside the works
	// it cites, in the order printed, with the strip of pages below. A page shows the references
	// that begin on it and, at its top, the rest of one begun on the page before. What should be
	// read against the page says why, and the bar goes from one such to the next (F, and Shift F
	// back), then to the job's next document that has some. Each change is made by the engine in
	// the page's corrected answers (`ReferencesReview`); in a text, the words of the reference
	// pointed at or being read are marked where they stand. A page not read says so, and holds no
	// reference to take for complete. Ctrl Enter marks the page reviewed, as in every review: its
	// references then wait no longer to be checked.
	import { onMount } from 'svelte';
	import Icon from './Icon.svelte';
	import PageStrip from './PageStrip.svelte';
	import ReferenceAdd from './ReferenceAdd.svelte';
	import ReferenceCard from './ReferenceCard.svelte';
	import ReviewFrame from './ReviewFrame.svelte';
	import { onPage, placeIn, placeName, startOf } from '#lib/bibliography.js';
	import { failureText } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import { FIELDS } from '#lib/keys.js';
	import { guardDraft, leaveThen } from '#lib/nav.svelte.js';
	import { pieceCost, pieceName, pieceNumber } from '#lib/pieces.js';
	import { shifted } from '#lib/platform.js';
	import { columnsOf, pageContextOf } from '#lib/records.js';
	import { ReferencesReview } from '#lib/referencesReview.svelte.js';
	import { ownRegions, placeOf } from '#lib/regions.svelte.js';
	import type { Review } from '#lib/review.svelte.js';
	import { shortcutsHeld } from '#lib/state.svelte.js';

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
	const b = m.bibliography;

	let pane = $state<HTMLElement | null>(null);
	// svelte-ignore state_referenced_locally
	const refs = new ReferencesReview(review, () => pane);

	/** The set-up whose references are shown, in a comparison; the first otherwise. */
	let chosen = $state<string | null>(null);
	const setups = $derived(review.setups);
	const setup = $derived(setups.find((s) => s.id === chosen) ?? setups[0]);
	const schema = $derived(setup?.prompt.schema);
	const columns = $derived(columnsOf(schema));
	const pages = $derived(review.views.filter((v) => v.setup_id === setup?.id));

	// Read again whenever a page is: a change made here, a page marked reviewed, one put back.
	$effect(() => {
		void review.views;
		if (setup && pages.length > 0) void refs.read(setup.id);
	});

	let started: number | undefined;
	$effect(() => {
		if (start === undefined || started === start || !pages.some((v) => v.index === start)) return;
		started = start;
		refs.turnTo(start);
	});
	const at = $derived(
		Math.max(
			pages.findIndex((v) => v.index === refs.index),
			0
		)
	);
	const shown = $derived(pages[at]);
	const done = $derived(shown?.status === 'done' || shown?.status === 'cached');
	const here = $derived(onPage(refs.references, shown?.index ?? 0));
	const isText = $derived(review.source?.kind === 'text');
	/** Whether the page says other than what the model read, more than that it was checked. */
	const corrected = $derived(
		shown?.corrected_fields != null && !pageContextOf(schema, shown.corrected_fields)?.only_checked
	);
	const counts = $derived(refs.document?.counts);
	const others = $derived((review.job?.sources.length ?? 0) > 1);
	const span = $derived(isText && review.text ? placeIn(review.text, refs.marked) : null);

	$effect(() => review.showPage(shown?.index ?? 0));
	/** The researcher's regions on the scan page shown (#84). */
	// svelte-ignore state_referenced_locally
	const regions = ownRegions(review.jobId, review.sourceId, () =>
		review.paged ? placeOf(shown?.piece) : null
	);

	/** Turns to another page, what is typed for a reference to add asked about first. */
	function turnTo(index: number) {
		if (index === shown?.index) return;
		leaveThen(() => {
			refs.discard();
			refs.turnTo(index);
			pane?.scrollTo({ top: 0 });
		}, 'turn');
	}

	function step(delta: number) {
		const to = pages[Math.min(Math.max(at + delta, 0), pages.length - 1)];
		if (to) turnTo(to.index);
	}

	function toggleReviewed() {
		if (setup && shown && done) void review.mark(setup, shown.index, !shown.reviewed);
	}

	function onkeydown(e: KeyboardEvent) {
		if (shortcutsHeld() || e.ctrlKey || e.metaKey || e.altKey) return;
		if (e.key.toLowerCase() !== 'f' || (e.target as HTMLElement).closest(FIELDS)) return;
		e.preventDefault();
		void refs.step(e.shiftKey ? -1 : 1);
	}

	onMount(() => guardDraft({ dirty: () => refs.unsaved, discard: () => refs.discard() }));
</script>

<svelte:document {onkeydown} />

{#snippet actions()}
	{#if setups.length > 1}
		<label class="by">
			<span>{b.readBy}</span>
			<select value={setup?.id ?? ''} onchange={(e) => (chosen = e.currentTarget.value)}>
				{#each setups as s (s.id)}
					<option value={s.id}>{s.label}</option>
				{/each}
			</select>
		</label>
	{/if}
	{#if setup && shown && corrected}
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
	{#if counts}
		<span title={b.inDocument}>{b.found(counts.found)}</span>
		{#if counts.to_check > 0}
			<span class="to-check" title={b.inDocument}>{b.toCheck(counts.to_check)}</span>
			<button
				class="btn sm icon"
				aria-label={b.previousToCheck}
				title="{b.previousToCheck} ({shifted('F')})"
				onclick={() => void refs.step(-1)}
			>
				<Icon name="up" size={14} />
			</button>
			<button
				class="btn sm icon"
				aria-label={b.nextToCheck}
				title="{b.nextToCheck} (F)"
				onclick={() => void refs.step(1)}
			>
				<Icon name="down" size={14} />
			</button>
		{:else}
			<span title={b.inDocument}>{b.checkedAll}</span>
			{#if others}
				<button class="btn sm" title="{b.nextDocumentHint} (F)" onclick={() => void refs.step(1)}>
					{b.nextDocument}<Icon name="chevron" size={14} />
				</button>
			{/if}
		{/if}
	{/if}
{/snippet}

{#snippet foot()}
	<span class="mono">{shown?.model_version ?? setup?.model ?? ''}{pieceCost(shown, m)}</span>
{/snippet}

{#snippet strip()}
	{#if pages.length > 1}
		<PageStrip
			jobId={review.jobId}
			sourceId={review.sourceId}
			paged={review.paged}
			tally
			current={shown?.index ?? -1}
			items={pages.map((v, i) => ({
				index: v.index,
				label: pieceName(v, m),
				number: pieceNumber(v.piece, i, m),
				done: v.reviewed
			}))}
			onselect={turnTo}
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
	bind:textPane={pane}
	reviewed={shown && done ? shown.reviewed : null}
	onreviewed={toggleReviewed}
	onstep={pages.length > 1 ? step : undefined}
	source={isText ? 'text' : 'scan'}
	piece={shown && !isText ? pieceName(shown, m) : null}
	original={shown?.original_file ?? null}
	paging={{ at, count: pages.length }}
	preview={review.preview}
	regions={regions.place ? regions : undefined}
	text={review.text}
	{span}
	witness={{ label: setup?.label ?? '', corrected }}
	label={b.title}
	{tools}
	{foot}
	{strip}
>
	{#if !shown || shown.status === 'pending' || shown.status === 'running' || shown.status === 'submitted'}
		<p class="muted">{m.review.notDone}</p>
	{:else if shown.status === 'failed'}
		<p class="error">{failureText(shown.error, shown.reason, m)}</p>
		<p class="muted">{b.notRead}</p>
	{:else if refs.document}
		{#if shown.truncated}<p class="notice">{m.review.truncated}</p>{/if}
		{#if here.rest}
			{const { reference, rows } = $derived(here.rest)}
			{const place = $derived(placeName(reference.rows[0], m))}
			<div class="rest" data-rest>
				<p class="muted caption">{b.restOf(place, startOf(reference.rows[0].printed))}</p>
				{#each rows as row (row.number)}<p class="own-direction">{row.printed}</p>{/each}
				<div class="buttons">
					<button
						class="btn sm ghost"
						data-on="separate"
						onclick={() =>
							void refs.separate(
								reference.key,
								reference.rows.findIndex((r) => r === rows[0])
							)}
					>
						{b.separate}
					</button>
					<button class="btn sm ghost" onclick={() => void refs.goTo(reference.key, 'printed')}>
						{b.show(place)}
					</button>
				</div>
			</div>
		{/if}
		{#each here.begun as reference (reference.key)}
			<ReferenceCard {reference} {columns} {refs} />
		{:else}
			{#if !here.rest}<p class="muted">{b.none}</p>{/if}
		{/each}
		<div class="end" data-end>
			{#if refs.adding && refs.adding.after === null}
				<ReferenceAdd {refs} oncancel={() => void refs.cancelAdding()} />
			{:else}
				<button
					class="btn add"
					data-on="add"
					onclick={() => leaveThen(() => (refs.adding = { after: null, words: '' }), 'turn')}
				>
					<Icon name="plus" size={14} />{b.add}
				</button>
			{/if}
			<p class="muted caption">{b.saved}</p>
		</div>
	{/if}
</ReviewFrame>

<style>
	.notice {
		margin-bottom: var(--space-3);
	}
	.by {
		display: inline-flex;
		gap: var(--space-2);
		align-items: center;
		font-size: var(--type-sm);
	}
	.to-check {
		color: var(--warn-text);
	}
	/* What the page prints first of a reference begun on the one before. */
	.rest {
		display: grid;
		gap: var(--space-1);
		padding-bottom: var(--space-4);
		padding-inline-start: 2rem;
		border-bottom: 1px solid var(--line-soft);
	}
	.rest p {
		margin: 0;
	}
	.rest .own-direction {
		font-family: var(--font-text);
		font-size: var(--type-md);
		line-height: 1.5;
	}
	.buttons {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1);
		margin-inline-start: calc(-1 * var(--space-2));
	}
	.end {
		display: grid;
		gap: var(--space-3);
		justify-items: start;
		padding-block: var(--space-4);
	}
	.end .caption {
		margin: 0;
	}
	.add {
		border-style: dashed;
	}
</style>
