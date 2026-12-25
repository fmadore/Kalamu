<script lang="ts">
	// One line of what to check: the document, place and set-up, each reason in words, and the
	// researcher's decisions on it (reviewed, corrected, kept aside with a note, drawn at random).
	// The line opens the review at its page; beside it, processing or stale items can jump straight
	// to their job to recover, and any item can be kept aside with a note or put back, which
	// changes no answer and resolves nothing.
	import Icon from './Icon.svelte';
	import type { QueueItem } from '#lib/bindings/QueueItem.js';
	import { formatDateTime, messages } from '#lib/i18n/index.js';
	import { isKept, itemKey, placeOf, reasonText } from '#lib/queue.js';

	let {
		item,
		onopen,
		onkeep,
		onopenjob
	}: {
		item: QueueItem;
		onopen: (item: QueueItem) => void;
		/** Keeps the item aside with a note, or with `null` puts it back. */
		onkeep: (item: QueueItem, note: string | null) => Promise<void>;
		/** Opens the job that produced this item, for recovery (retry, start, re-analyse). */
		onopenjob?: (item: QueueItem) => void;
	} = $props();
	const m = messages();
	const q = m.queue;

	/** The note being written, while the item is being kept aside. */
	let draft = $state<string | null>(null);
	let busy = $state(false);
	const kept = $derived(isKept(item));
	const id = $props.id();
	/** What a screen reader says after the row's name: why it is there, the note it was kept aside
	 *  with, the set-up and job it comes from, and whether that result is the one preferred. */
	const said = $derived(
		[`${id}-why`, kept && `${id}-note`, `${id}-from`, item.preferred && `${id}-preferred`]
			.filter(Boolean)
			.join(' ')
	);
	const canOpenJob = $derived(
		onopenjob !== undefined &&
			(item.processing || item.signals.some((s) => s.kind === 'stale' && !s.gone))
	);

	async function keep(note: string | null) {
		busy = true;
		try {
			await onkeep(item, note);
			draft = null;
		} finally {
			busy = false;
		}
	}

	function submit(event: SubmitEvent) {
		event.preventDefault();
		if (draft !== null) void keep(draft);
	}
</script>

<li class={['row', { writing: draft !== null }]}>
	<button
		type="button"
		class={['item', { resolved: !item.open }]}
		data-item={itemKey(item)}
		onclick={() => onopen(item)}
		aria-label={q.open(item.document, placeOf(item, m))}
		aria-describedby={said}
	>
		<span class="body">
			<span class="line">
				<strong dir="auto">{item.document}</strong>
				<span>{placeOf(item, m)}</span>
				<span class="meta muted" id="{id}-from">
					<span class="mono" dir="auto">{item.setup_label}</span> ·
					<span dir="auto">{item.job_name}</span>
				</span>
				{#if item.preferred}
					<span class="chip preferred" id="{id}-preferred">
						<Icon name="star" size={11} />{q.preferredBadge}
					</span>
				{/if}
			</span>
			<span class="line" id="{id}-why">
				{#if item.sample}<span class="chip sample">{q.sample.badge}</span>{/if}
				{#each item.signals as s, i (i)}
					<span
						class={[
							'chip',
							{
								danger: s.kind === 'failed',
								warn: s.kind === 'truncated' || s.kind === 'stale',
								stale: s.kind === 'stale',
								marker: s.kind === 'disagrees',
								'not-read': s.kind === 'not_read',
								unreviewed: s.kind === 'not_reviewed'
							}
						]}
					>
						{reasonText(s, m, item.piece === null)}
					</span>
				{/each}
				{#if item.corrected}<span class="chip hand">{q.correctedBadge}</span>{/if}
				{#if item.reviewed}<span class="chip ok">{q.reviewedBadge}</span>{/if}
				{#if item.kept && !item.kept.current}
					<span class="chip muted" title={q.keep.earlierHint(item.kept.note)}>
						{q.keep.earlier}
					</span>
				{/if}
				<!-- When the answer was stored; its fingerprint tells no two rows apart, a piece
				     having one answer at a time. -->
				{#if item.answered_at}
					<span class="revision num muted" title={q.answeredHint}>
						{q.answered(formatDateTime(item.answered_at))}
					</span>
				{/if}
			</span>
			{#if kept && item.kept}
				<span class="line note" id="{id}-note">
					<span class="chip">{q.keep.badge}</span>
					{#if item.kept.note}<span class="own-direction">{item.kept.note}</span>{/if}
				</span>
			{/if}
		</span>
		<Icon name="chevron" size={14} />
	</button>
	<div class="actions">
		{#if draft !== null}
			<form class="keep" onsubmit={submit}>
				<!-- svelte-ignore a11y_autofocus -->
				<input
					type="text"
					bind:value={draft}
					placeholder={q.keep.notePlaceholder}
					aria-label={q.keep.note}
					maxlength="500"
					autofocus
				/>
				<button class="btn sm" type="submit" disabled={busy}>{q.keep.save}</button>
				<button class="btn ghost sm" type="button" onclick={() => (draft = null)}>
					{q.keep.cancel}
				</button>
			</form>
		{:else}
			{#if canOpenJob}
				<button
					type="button"
					class={['btn sm', { ghost: !item.processing }]}
					aria-label={q.openJobLabel(item.job_name)}
					onclick={() => onopenjob?.(item)}
				>
					{q.openJob}
				</button>
			{/if}
			{#if kept}
				<button type="button" class="btn ghost sm" disabled={busy} onclick={() => keep(null)}>
					{q.keep.putBack}
				</button>
			{:else}
				<button
					type="button"
					class="btn ghost sm"
					aria-label={q.keep.label(item.document, placeOf(item, m))}
					onclick={() => (draft = item.kept?.note ?? '')}
				>
					{q.keep.action}
				</button>
			{/if}
		{/if}
	</div>
</li>

<style>
	.row {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: center;
		border-bottom: 1px solid var(--line);
	}
	.item {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: center;
		gap: var(--space-2) var(--space-3);
		width: 100%;
		min-height: var(--control-md);
		padding: var(--space-2);
		border: 0;
		background: none;
		color: var(--text-secondary);
		font: inherit;
		font-size: var(--type-sm);
		text-align: left;
		cursor: pointer;
	}
	.item:hover {
		background: var(--wash);
		color: var(--text-bright);
	}
	.item.resolved {
		color: var(--text-muted);
	}
	.item.resolved strong {
		color: var(--text-secondary);
	}
	.body {
		display: grid;
		gap: var(--space-1);
		min-width: 0;
	}
	.line {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1) var(--space-2);
		min-width: 0;
	}
	.line strong {
		color: var(--text-bright);
		font-weight: 500;
		overflow-wrap: anywhere;
	}
	.meta {
		overflow-wrap: anywhere;
	}
	.line .chip {
		white-space: normal;
		overflow-wrap: anywhere;
		max-width: 100%;
	}
	.note {
		color: var(--text-body);
		overflow-wrap: anywhere;
	}
	/* Model disagreements keep the highlighter mark, distinct from amber warnings and blue hand. */
	.chip.marker {
		background: color-mix(in srgb, var(--marker) 28%, var(--surface-0));
		color: var(--text-bright);
	}
	:global([data-theme='dark']) .chip.marker {
		background: color-mix(in srgb, var(--marker) 16%, var(--surface-0));
	}
	.chip.marker::before {
		content: '';
		width: 7px;
		height: 7px;
		border-radius: 2px;
		background: var(--marker);
		box-shadow: inset 0 0 0 1px rgba(23, 22, 18, 0.22);
		flex: none;
	}
	.chip.not-read {
		background: var(--surface-1);
		color: var(--text-secondary);
		box-shadow: inset 0 0 0 1px var(--line-strong);
	}
	.chip.not-read::before {
		content: '';
		width: 6px;
		height: 6px;
		border-radius: 3px;
		border: 1.5px solid var(--text-muted);
		flex: none;
	}
	.chip.unreviewed {
		background: var(--chrome);
		color: var(--text-secondary);
	}
	.chip.stale {
		box-shadow: inset 0 0 0 1px var(--warn-border);
	}
	.chip.preferred {
		background: var(--surface-1);
		color: var(--text-secondary);
		box-shadow: inset 0 0 0 1px var(--line);
	}
	.chip.sample {
		border: 1px dashed var(--line-strong);
	}
	.revision {
		font-size: var(--type-xs);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1);
		padding: 0 var(--space-2);
	}
	/* The note box on a line of its own under the item: beside it, it took the room the item's
	   lines need, squeezing them to a word a line and, in WebKit, drawing them over the line
	   above. */
	.row.writing {
		grid-template-columns: minmax(0, 1fr);
	}
	.row.writing .actions {
		padding: 0 var(--space-2) var(--space-2);
	}
	.keep {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	.keep input {
		width: 16rem;
		max-width: 100%;
	}
	@media (forced-colors: active) {
		.chip.marker::before {
			forced-color-adjust: none;
			background: Highlight;
			border: 1px solid CanvasText;
		}
		.chip.not-read::before {
			forced-color-adjust: none;
			border-color: CanvasText;
		}
	}
	@container (max-width: 34rem) {
		.row {
			grid-template-columns: minmax(0, 1fr);
		}
		.actions {
			padding: 0 var(--space-2) var(--space-2);
		}
	}
	@media (max-width: 40rem) {
		.row {
			grid-template-columns: minmax(0, 1fr);
		}
		.actions {
			padding: 0 var(--space-2) var(--space-2);
		}
	}
</style>
