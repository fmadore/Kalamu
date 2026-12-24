<script lang="ts">
	// Quotations checked against the project's documents (#478): one pasted here, or every one of
	// a Word draft, which is only read. Looked for in Rust; nothing is sent.
	import { onMount, tick } from 'svelte';
	import QuotationCard from './QuotationCard.svelte';
	import ScopePicks from './ScopePicks.svelte';
	import TextCoverageNote from './TextCoverageNote.svelte';
	import type { CollectionView } from '#lib/bindings/CollectionView.js';
	import type { QuotationReport } from '#lib/bindings/QuotationReport.js';
	import type { QuotedPassage } from '#lib/bindings/QuotedPassage.js';
	import type { TagView } from '#lib/bindings/TagView.js';
	import type { TextScope } from '#lib/bindings/TextScope.js';
	import type { Verdict } from '#lib/bindings/Verdict.js';
	import { Action } from '#lib/action.svelte.js';
	import { askForFolders, pickDraft, pickTableSave, tableExported } from '#lib/dialogs.js';
	import { describeError } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { baseName } from '#lib/paths.js';
	import { blankScope, keptFor } from '#lib/reading.svelte.js';
	import { readingApi } from '#lib/tauriReading.js';
	import { toast } from '#lib/toast.svelte.js';

	let {
		projectId,
		collections,
		tags
	}: { projectId: string; collections: CollectionView[]; tags: TagView[] } = $props();
	const m = messages();
	const t = m.quotations;
	const VERDICTS: Verdict[] = ['exact', 'close', 'differs', 'not_found'];

	// svelte-ignore state_referenced_locally
	const kept = keptFor(projectId);
	let text = $state(kept.quotations?.text ?? '');
	let scope = $state<TextScope>(blankScope());
	let report = $state.raw<QuotationReport | null>(kept.quotations?.report ?? null);
	/** The draft's file name; null for one quotation typed. */
	let draft = $state<string | null>(kept.quotations?.draft ?? null);
	let shown = $state<Verdict | null>(null);
	let busy = $state(false);
	let error = $state<string | null>(null);
	let root = $state<HTMLDivElement | null>(null);
	const exporting = new Action();
	let ticket = 0;

	async function check(name: string | null, work: () => Promise<QuotationReport>) {
		const mine = ++ticket;
		busy = true;
		error = null;
		try {
			const found = await work();
			if (mine !== ticket) return;
			report = found;
			draft = name;
			shown = null;
			kept.quotations = { text, draft: name, report: found };
		} catch (e) {
			if (mine !== ticket || (e as { id?: string })?.id === 'search.stopped') return;
			error = describeError(e, m);
		} finally {
			if (mine === ticket) busy = false;
		}
	}

	const checkOne = () =>
		check(null, () => readingApi.checkQuotation(projectId, text, $state.snapshot(scope)));

	async function checkFile() {
		const path = await pickDraft();
		if (!path || !(await askForFolders([path]))) return;
		await check(baseName(path), () =>
			readingApi.checkDraft(projectId, path, $state.snapshot(scope))
		);
	}

	const count = (v: Verdict) => (report ? report[v] : 0);
	const listed = $derived(
		(report?.quotations ?? []).filter((q) => shown === null || q.verdict === shown)
	);

	function open(p: QuotedPassage, target: string) {
		kept.opened = target;
		go({
			name: 'review',
			jobId: p.job_id,
			sourceId: p.source_id,
			find: {
				query: p.words,
				setupId: p.setup_id,
				index: p.index,
				nth: p.nth,
				field: null,
				entry: null
			}
		});
	}

	async function save() {
		const what = report;
		if (!what || !draft) return;
		const path = await pickTableSave(t.file(draft.replace(/\.docx$/i, '')));
		if (!path) return;
		await exporting.run(async () => {
			if (!(await askForFolders([path]))) return;
			toast(tableExported(t.exported, await readingApi.exportQuotations(what, path)));
		});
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
		onsubmit={(e) => {
			e.preventDefault();
			void checkOne();
		}}
	>
		<textarea
			bind:value={text}
			rows="3"
			dir="auto"
			placeholder={t.placeholder}
			aria-label={t.one}
			aria-describedby="one-quotation-hint"></textarea>
		<p id="one-quotation-hint" class="muted note">{t.oneHint}</p>
		<div class="actions">
			<button type="submit" class="btn primary sm" disabled={busy || !/[\p{L}\p{N}]/u.test(text)}>
				{t.check}
			</button>
			<button type="button" class="btn sm" disabled={busy} onclick={checkFile}>{t.draft}</button>
		</div>
		<p class="muted note">{t.draftHint}</p>
		<div class="picks">
			<ScopePicks bind:scope {collections} {tags} onchange={() => {}} />
		</div>
	</form>
	{#if error}<p class="chip danger" role="alert">{error}</p>{/if}
	{#if busy}<p class="muted" role="status">{t.checking}</p>{/if}

	{#if report}
		<section class={{ stale: busy }} aria-label={draft ? t.of(draft) : t.one}>
			{#if draft}
				<h3>{t.of(draft)}</h3>
				{#if report.quotations.length === 0}
					<p>{t.noneInDraft}</p>
				{:else}
					<div class="actions" role="group" aria-label={t.show}>
						<button
							type="button"
							class="btn sm verdict"
							aria-pressed={shown === null}
							onclick={() => (shown = null)}
						>
							{t.all} <span class="num">{report.quotations.length}</span>
						</button>
						{#each VERDICTS as v (v)}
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
							{t.export}
						</button>
					</div>
					{#if exporting.error}<p class="chip danger" role="alert">{exporting.error}</p>{/if}
				{/if}
			{/if}
			<TextCoverageNote {projectId} coverage={report.coverage} />
			<ol aria-live="polite">
				{#each listed as q (q.number)}
					<QuotationCard quotation={q} single={draft === null} onopen={open} />
				{/each}
			</ol>
		</section>
	{/if}
</div>

<style>
	.view,
	form,
	section {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
		min-width: 0;
	}
	.lede {
		max-width: 44rem;
		font-size: var(--type-sm);
	}
	.note {
		max-width: 44rem;
		font-size: var(--type-xs);
	}
	textarea {
		width: 100%;
		max-width: 44rem;
		font-family: var(--font-text);
		resize: vertical;
	}
	.actions,
	.picks {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-3);
	}
	.verdict[aria-pressed='true'] {
		background: var(--wash);
		border-color: var(--control-line-hover);
		color: var(--text-bright);
		font-weight: 600;
	}
	.stale {
		opacity: 0.55;
	}
	h3 {
		font-size: var(--type-lg);
	}
	ol {
		margin: 0;
		padding: 0;
		list-style: none;
	}
</style>
