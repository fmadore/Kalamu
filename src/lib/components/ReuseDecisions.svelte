<script lang="ts">
	// Everything the researcher said of the passages the project's documents share (#672), the
	// latest first, each opening the search of the document it was said from; written as a table on
	// request. Shown while no document is chosen.
	import { onMount } from 'svelte';
	import type { DecidedReuse } from '#lib/bindings/DecidedReuse.js';
	import type { ReuseVerdict } from '#lib/bindings/ReuseVerdict.js';
	import { Action } from '#lib/action.svelte.js';
	import { askForFolders, pickTableSave, tableExported } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { REUSE_VERDICTS } from '#lib/reuse.svelte.js';
	import type { ReuseAsk } from '#lib/state.svelte.js';
	import { readingApi } from '#lib/tauriReading.js';
	import { toast } from '#lib/toast.svelte.js';

	let { projectId, onshow }: { projectId: string; onshow: (ask: ReuseAsk) => void } = $props();
	const m = messages();
	const t = m.reuse;
	/** The most words shown of a passage. */
	const BEGINNING = 28;

	let decided = $state.raw<DecidedReuse[] | null>(null);
	let shown = $state<ReuseVerdict | null>(null);
	const reading = new Action();
	const exporting = new Action();
	const listed = $derived(
		(decided ?? []).filter((d) => shown === null || d.decision.verdict === shown)
	);
	const count = (v: ReuseVerdict) => decided?.filter((d) => d.decision.verdict === v).length ?? 0;

	function beginning(text: string): string {
		const words = text.split(/\s+/);
		return words.length > BEGINNING ? `${words.slice(0, BEGINNING).join(' ')} …` : text;
	}

	async function save() {
		const path = await pickTableSave(t.decisionsFile);
		if (!path) return;
		await exporting.run(async () => {
			if (!(await askForFolders([path]))) return;
			toast(tableExported(t.exported, await readingApi.exportReuseDecisions(projectId, path)));
		});
	}

	onMount(() => {
		void reading.run(async () => {
			decided = (await readingApi.reuseDecisions(projectId)).toSorted(
				(a, b) => b.decision.decided_at - a.decision.decided_at
			);
		});
	});
</script>

{#if reading.error}<p class="chip danger" role="alert">{reading.error}</p>{/if}
{#if decided?.length === 0}
	<p class="muted none">{t.noneDecided}</p>
{:else if decided}
	<section class="block" aria-label={t.decided}>
		<h3>{t.decided}</h3>
		<div class="actions" role="group" aria-label={t.show}>
			<button
				type="button"
				class="btn sm verdict"
				aria-pressed={shown === null}
				onclick={() => (shown = null)}
			>
				{t.all} <span class="num">{decided.length}</span>
			</button>
			{#each REUSE_VERDICTS as v (v)}
				<button
					type="button"
					class="btn sm verdict"
					aria-pressed={shown === v}
					disabled={count(v) === 0}
					title={t.verdictHints[v]}
					onclick={() => (shown = v)}
				>
					{t.verdicts[v]} <span class="num">{count(v)}</span>
				</button>
			{/each}
			<button type="button" class="btn sm" disabled={exporting.busy} onclick={save}>
				{t.exportDecisions}
			</button>
		</div>
		{#if exporting.error}<p class="chip danger" role="alert">{exporting.error}</p>{/if}
		<ol>
			{#each listed as d (d.decision.id)}
				<li>
					<p class="row small">
						<span class="chip hand">{t.verdicts[d.decision.verdict]}</span>
						<button
							type="button"
							class="link"
							onclick={() =>
								onshow({ documentId: d.decision.own.document_id, task: d.decision.task })}
						>
							{t.with(d.own.title, d.other.title)}
						</button>
						<span class="muted num">{t.words(d.decision.shared, d.decision.near)}</span>
						{#if d.changed}<span class="chip warn">{t.changedShort}</span>{/if}
					</p>
					<p class="text" dir="auto">{beginning(d.decision.own.text)}</p>
					{#if d.decision.note}<p class="hand small" dir="auto">{d.decision.note}</p>{/if}
				</li>
			{/each}
		</ol>
	</section>
{/if}

<style>
	.none {
		max-width: 44rem;
		font-size: var(--type-sm);
	}
	h3 {
		font-size: var(--type-lg);
	}
	.verdict[aria-pressed='true'] {
		background: var(--wash);
		border-color: var(--control-line-hover);
		color: var(--text-bright);
		font-weight: 600;
	}
	ol {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: grid;
		gap: var(--space-1);
		padding-block: var(--space-3);
		border-top: 1px solid var(--line);
	}
	.link {
		overflow-wrap: anywhere;
	}
	.text {
		max-width: 44rem;
		font-family: var(--font-text);
		color: var(--text-secondary);
		overflow-wrap: anywhere;
	}
	.hand {
		color: var(--hand);
		overflow-wrap: anywhere;
	}
</style>
