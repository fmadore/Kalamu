<script lang="ts">
	// The strip under a document's heading: the reading its review opens on, with how far it was
	// reviewed, or a choice when several compete. Never changes which result is preferred.
	import Icon from './Icon.svelte';
	import PreferredMark from './PreferredMark.svelte';
	import ProjectActionMenu from './ProjectActionMenu.svelte';
	import type { DocumentResult } from '#lib/bindings/DocumentResult.js';
	import type { InputKind } from '#lib/bindings/InputKind.js';
	import {
		choiceLabel,
		directProgress,
		modelIdentity,
		readingOf,
		resultKey
	} from '#lib/documentReading.js';
	import { messages } from '#lib/i18n/index.js';
	import { shownReading } from '#lib/shownTask.js';

	let {
		results,
		kind,
		missing,
		onopen,
		onall,
		onreused
	}: {
		results: DocumentResult[];
		/** What the document is. */
		kind: InputKind;
		/** The original is no longer where it was. */
		missing: boolean;
		onopen: (result: DocumentResult) => void;
		/** Brings the list of every result into view. */
		onall: () => void;
		/** Finds the passages its text shares with the other documents; none without a text. */
		onreused?: () => void;
	} = $props();

	const m = messages();
	const reading = $derived(readingOf(results));
</script>

<section class="reading-bar" aria-label={m.projects.document.readingRegion}>
	<div class="reading-summary">
		{#if reading.kind === 'direct'}
			{const target = $derived(reading.result)}
			{const task = $derived(shownReading(target.task, kind))}
			{const model = $derived(modelIdentity(target, m))}
			{const progress = $derived(directProgress(target, reading.basis, m))}
			<div class="reading-identity">
				{#if reading.basis === 'preferred'}
					<PreferredMark />
				{:else if reading.basis === 'reviewed'}
					<span class="chip reviewed">
						<Icon name="check" size={12} />{m.projects.document.reviewed}
					</span>
				{:else}
					<span class="chip">{m.projects.document.notReviewed}</span>
				{/if}
				<span class="reading-task">
					<Icon name={task} size={14} />{m.task[task]}
				</span>
				<span class="reading-sep" aria-hidden="true">·</span>
				<span class="mono reading-model">{model}</span>
				{#if progress}
					<span class="reading-sep" aria-hidden="true">·</span>
					<span class="muted caption num">{progress}</span>
				{/if}
			</div>
		{:else if reading.kind === 'ambiguous'}
			<div class="reading-identity">
				{#if reading.basis === 'preferred'}
					<PreferredMark />
					<span class="reading-note">
						{m.projects.document.severalPreferred(reading.choices.length)}
					</span>
				{:else if reading.basis === 'reviewed'}
					<span class="chip reviewed">
						<Icon name="check" size={12} />{m.projects.document.reviewed}
					</span>
					<span class="reading-note">
						{m.projects.document.severalReviewed(reading.choices.length)}
					</span>
				{:else}
					<span class="reading-note">
						{m.projects.document.severalUnreviewed(reading.choices.length)}
					</span>
				{/if}
			</div>
		{:else if reading.kind === 'unreviewable'}
			<p class="reading-note">{m.projects.document.onlyDecisions(reading.count)}</p>
		{:else if missing}
			<p class="reading-missing">{m.projects.document.missingOriginalUnread}</p>
		{:else}
			<p class="muted">{m.projects.noResults}</p>
		{/if}
		{#if missing && reading.kind !== 'none'}
			<p class="reading-missing">{m.projects.document.missingOriginalReview}</p>
		{/if}
	</div>

	{#if reading.kind !== 'none'}
		<div class="reading-actions">
			{#if reading.kind === 'direct'}
				{const target = $derived(reading.result)}
				<button
					type="button"
					class="btn sm"
					aria-label={m.projects.document.openReadingLabel(
						m.task[shownReading(target.task, kind)],
						modelIdentity(target, m)
					)}
					onclick={() => onopen(target)}
				>
					{m.projects.document.openReading}
				</button>
				{#if results.length > 1}
					<button type="button" class="btn ghost sm" onclick={onall}>
						{m.projects.document.allResults(results.length)}
					</button>
				{/if}
			{:else if reading.kind === 'ambiguous'}
				{const choices = $derived(reading.choices)}
				<ProjectActionMenu
					label={m.projects.document.chooseReading}
					menuLabel={m.projects.document.chooseReadingLabel}
					items={choices.map((r) => ({
						id: resultKey(r),
						label: choiceLabel(r, kind, choices, m),
						icon: shownReading(r.task, kind),
						run: () => onopen(r)
					}))}
				/>
				<button type="button" class="btn ghost sm" onclick={onall}>
					{m.projects.document.allResults(results.length)}
				</button>
			{:else if reading.kind === 'unreviewable'}
				{#if results.length === 1}
					<button type="button" class="btn sm" onclick={() => onopen(results[0])}>
						{m.projects.document.openDecision}
					</button>
				{/if}
				<button type="button" class="btn ghost sm" onclick={onall}>
					{m.projects.document.seeResults(results.length)}
				</button>
			{/if}
			{#if onreused}
				<button type="button" class="btn ghost sm" onclick={onreused}>
					{m.reuse.ofDocument}
				</button>
			{/if}
		</div>
	{/if}
</section>

<style>
	.reading-bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-2) var(--space-4);
		padding: var(--space-3) var(--space-5);
		background: var(--surface-1);
		border-bottom: 1px solid var(--line);
		font-size: var(--type-sm);
	}
	.reading-summary {
		display: grid;
		gap: var(--space-1);
		flex: 1 1 16rem;
		min-width: 0;
	}
	.reading-identity {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1) var(--space-2);
		min-width: 0;
		color: var(--text-body);
	}
	.reading-task {
		display: inline-flex;
		align-items: center;
		gap: var(--space-1);
		color: var(--text-bright);
		font-weight: 500;
	}
	.reading-model {
		color: var(--text-bright);
		overflow-wrap: anywhere;
	}
	.reading-sep {
		color: var(--text-muted);
	}
	.reading-note {
		color: var(--text-secondary);
		overflow-wrap: anywhere;
	}
	.reading-missing {
		color: var(--warn-text);
		font-size: var(--type-xs);
		overflow-wrap: anywhere;
	}
	.reading-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
		flex: none;
		max-width: 100%;
	}
	.chip.reviewed {
		background: var(--ok-wash);
		color: var(--ok-text);
	}
	@media (max-width: 820px) {
		.reading-bar {
			padding: var(--space-3) var(--space-4);
		}
	}
</style>
