<script lang="ts" module>
	/** The first lines of text files already read, by job and source, for the session. */
	const firstLines = new Map<string, string>();
</script>

<script lang="ts">
	// One file of *Sort and decide*: its page (or a text file's first line), its name, the number
	// it was sorted by, its group said in words and by an icon, the decision its document carries
	// now, Keep and Set aside given by hand, and its pages' answers on asking.
	import DecisionPieces from './DecisionPieces.svelte';
	import Icon from './Icon.svelte';
	import PageThumb from './PageThumb.svelte';
	import type { FileDecision } from '#lib/bindings/FileDecision.js';
	import type { Question } from '#lib/bindings/Question.js';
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
		question,
		option,
		questions,
		row,
		busy,
		ondecide
	}: {
		/** Its place among the cards drawn, which drawing more moves the focus by. */
		drawnAt: number;
		jobId: string;
		file: SortedFile;
		decided: FileDecision;
		question: Question;
		option: string | null;
		questions: Question[];
		/** The file's row of the answers' table, for its pages. */
		row: SourceDecisions | undefined;
		busy: boolean;
		/** Keep (true) or Set aside (false), by hand. */
		ondecide: ((keep: boolean) => void) | null;
	} = $props();
	const m = messages();
	const t = m.decisions;

	let open = $state(false);
	let text = $state<string | null>(null);
	const isText = $derived(file.kind === 'text');
	const groupIcon = $derived(
		file.placed.group === 'kept' ? 'check' : file.placed.group === 'set_aside' ? 'close' : 'flag'
	);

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

<li class="card" data-group={file.placed.group} data-row={drawnAt}>
	<div class="picture">
		{#if isText}
			<p class="text" aria-label={t.textFile}>{text ?? ''}</p>
		{:else}
			<PageThumb {jobId} sourceId={file.source_id} index={file.piece} width={112} />
		{/if}
	</div>
	<div class="about">
		<span class="name mono">{file.file_name}</span>
		<span class="value mono">{valueText(file, question, option, m)}</span>
		<span class="group">
			<Icon name={groupIcon} size={12} />
			{t.groups[file.placed.group]}{#if file.placed.why && file.placed.why !== 'uncertain'}
				<span class="why">· {t.why[file.placed.why]}</span>{/if}
		</span>
		{#if decided.decision}
			<span class="now chip" class:danger={decided.decision === 'both'}>
				<Icon name="tag" size={12} />
				{t.decisionNow[decided.decision]}{#if decided.by_hand}&nbsp;({t.byHand}){/if}
			</span>
		{/if}
	</div>
	<div class="actions">
		{#if ondecide}
			<button
				class="btn sm"
				class:on={decided.decision === 'keep'}
				aria-pressed={decided.decision === 'keep'}
				aria-label={t.keepThis(file.file_name)}
				disabled={busy}
				onclick={() => ondecide(true)}
			>
				{t.keep}
			</button>
			<button
				class="btn sm"
				class:on={decided.decision === 'set_aside'}
				aria-pressed={decided.decision === 'set_aside'}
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
		border-left-width: 4px;
		border-radius: var(--radius-card);
		background: var(--surface-2);
		list-style: none;
	}
	/* The group is said in words and by an icon; the edge's colour only repeats it. */
	.card[data-group='kept'] {
		border-left-color: var(--ok);
	}
	.card[data-group='check'] {
		border-left-color: var(--warn);
	}
	.card[data-group='set_aside'] {
		border-left-color: var(--line-strong);
	}
	.picture {
		grid-row: span 2;
	}
	.text {
		width: 7rem;
		aspect-ratio: 3 / 4;
		margin: 0;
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
	.group {
		display: inline-flex;
		gap: var(--space-1);
		align-items: center;
		color: var(--text-bright);
		font-weight: 500;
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
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
		align-self: end;
	}
	/* As the documents' table marks a decision given. */
	.btn.on {
		background: var(--wash);
		color: var(--text-bright);
		font-weight: 500;
	}
	.pieces {
		grid-column: 1 / -1;
		overflow-x: auto;
		background: var(--surface-1);
		border-radius: var(--radius-control);
	}
</style>
