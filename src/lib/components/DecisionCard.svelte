<script lang="ts" module>
	/** The first lines of text files already read, by job and source, for the session. */
	const firstLines = new Map<string, string>();
</script>

<script lang="ts">
	// One file of *Sort and decide*: its page (or a text file's first line), its name, the number
	// each question sorts it by, its group said in words and by an icon, the decision its document
	// carries now, Keep and Set aside given by hand, and its pages' answers on asking.
	import DecisionPieces from './DecisionPieces.svelte';
	import Icon from './Icon.svelte';
	import PageThumb from './PageThumb.svelte';
	import type { FileDecision } from '#lib/bindings/FileDecision.js';
	import type { Group } from '#lib/bindings/Group.js';
	import type { Question } from '#lib/bindings/Question.js';
	import type { SortedBy } from '#lib/bindings/SortedBy.js';
	import type { SortedFile } from '#lib/bindings/SortedFile.js';
	import type { SourceDecisions } from '#lib/bindings/SourceDecisions.js';
	import { firstLine, valueText } from '#lib/decisionSort.js';
	import { messages } from '#lib/i18n/index.js';
	import { api } from '#lib/tauri.js';

	let {
		drawnAt,
		jobId,
		file,
		decided,
		sortedBy,
		questions,
		row,
		busy,
		blind = false,
		ondecide
	}: {
		/** Its place among the cards drawn, which drawing more moves the focus by. */
		drawnAt: number;
		jobId: string;
		file: SortedFile;
		decided: FileDecision;
		/** What the files were sorted by. */
		sortedBy: SortedBy[];
		questions: Question[];
		/** The file's row of the answers' table, for its pages. */
		row: SourceDecisions | undefined;
		busy: boolean;
		/** What the model answered left unsaid, for a file decided without knowing it: only a decision
		 * given by hand is shown. */
		blind?: boolean;
		/** Keep (true) or Set aside (false), by hand. */
		ondecide: ((keep: boolean) => void) | null;
	} = $props();
	const m = messages();
	const t = m.decisions;

	/** The decision shown: in a sample, only the researcher's own. */
	const now = $derived(blind && !decided.by_hand ? null : decided.decision);
	let open = $state(false);
	let text = $state<string | null>(null);
	const isText = $derived(file.kind === 'text');
	const iconOf = (group: Group) =>
		group === 'kept' ? 'check' : group === 'set_aside' ? 'close' : 'flag';

	$effect(() => {
		if (!isText) return;
		const key = `${jobId}/${file.source_id}`;
		const known = firstLines.get(key);
		if (known !== undefined) {
			text = known;
			return;
		}
		void api.sourceText(jobId, file.source_id).then(
			(read) => {
				const line = firstLine(read);
				firstLines.set(key, line);
				text = line;
			},
			() => (text = '')
		);
	});
</script>

<li class={['card', { open }]} data-group={blind ? undefined : file.group} data-row={drawnAt}>
	<div class="picture">
		{#if isText}
			<p class="text"><span class="sr-only">{t.textFile}: </span>{text ?? ''}</p>
		{:else}
			<PageThumb {jobId} sourceId={file.source_id} index={file.piece} width={112} />
		{/if}
	</div>
	<div class="about">
		<span class="name mono">{file.file_name}</span>
		{#if !blind}
			{#each sortedBy as by, i (i)}
				{const placed = $derived(file.by[i])}
				{const value = $derived(valueText(placed.value, by, m))}
				{#if sortedBy.length === 1}
					<span class="value mono">{value}</span>
				{:else}
					<span class="value numbered mono" title={by.question.instructions}>
						<span>{t.valueNumbered(i + 1, value)}</span>
						<Icon name={iconOf(placed.group)} size={12} />
						<span class="sr-only">{t.groups[placed.group]}</span>
					</span>
				{/if}
			{/each}
			<span class="group">
				<Icon name={iconOf(file.group)} size={12} />
				<span>
					{t.groups[file.group]}{#if file.why && file.why !== 'uncertain'}
						<span class="why">&nbsp;· {t.why[file.why]}</span>
					{/if}
				</span>
			</span>
		{/if}
		{#if now}
			<span class={['now chip', { danger: now === 'both' }]}>
				<Icon name="tag" size={12} />
				{t.decisionNow[now]}{#if decided.by_hand}&nbsp;({t.byHand}){/if}
			</span>
		{/if}
	</div>
	<div class="actions">
		{#if ondecide}
			<button
				class="btn sm"
				aria-pressed={now === 'keep'}
				aria-label={t.keepThis(file.file_name)}
				disabled={busy}
				onclick={() => ondecide(true)}
			>
				{t.keep}
			</button>
			<button
				class="btn sm"
				aria-pressed={now === 'set_aside'}
				aria-label={t.setAsideThis(file.file_name)}
				disabled={busy}
				onclick={() => ondecide(false)}
			>
				{t.setAside}
			</button>
		{/if}
		{#if row}
			<button
				class="btn ghost sm"
				aria-expanded={open}
				aria-label={t.showPages(file.file_name)}
				onclick={() => (open = !open)}
			>
				<Icon name={open ? 'expand' : 'chevron'} size={12} />{t.pagesButton}
			</button>
		{/if}
	</div>
	{#if open && row}
		<div class="pieces"><DecisionPieces {row} {questions} /></div>
	{/if}
</li>

<style>
	.card {
		display: grid;
		grid-template-columns: auto 1fr;
		gap: var(--space-2) var(--space-3);
		padding: var(--space-3);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		background: var(--surface-2);
	}
	/* Its pages' table as wide as the list. */
	.card.open {
		grid-column: 1 / -1;
	}
	.picture {
		grid-row: span 2;
	}
	.text {
		width: 7rem;
		aspect-ratio: 3 / 4;
		padding: var(--space-2);
		overflow: hidden;
		font-size: var(--type-xs);
		color: var(--text-secondary);
		background: var(--paper);
		box-shadow: 0 0 0 1px var(--line);
		border-radius: 2px;
		overflow-wrap: anywhere;
	}
	.about {
		display: grid;
		gap: var(--space-1);
		align-content: start;
		min-width: 0;
		font-size: var(--type-sm);
	}
	.name {
		color: var(--text-bright);
		overflow-wrap: anywhere;
	}
	.value {
		color: var(--text-secondary);
	}
	.numbered {
		display: flex;
		gap: var(--space-2);
		align-items: center;
	}
	/* Its icon on the first line of its words. */
	.group {
		display: flex;
		gap: var(--space-1);
		align-items: start;
		color: var(--text-bright);
		font-weight: 500;
	}
	.group :global(svg) {
		flex: none;
		margin-top: 0.3em;
	}
	.why {
		font-weight: 400;
		color: var(--text-muted);
	}
	.now {
		justify-self: start;
		display: inline-flex;
		gap: var(--space-1);
		align-items: center;
	}
	.actions {
		align-self: end;
	}
	.pieces {
		grid-column: 1 / -1;
		overflow-x: auto;
		background: var(--surface-1);
		border-radius: var(--radius-control);
	}
</style>
