<script lang="ts">
	// Cross-interview comparison pane: reconciled Case × Theme matrix across every analysed
	// document, filterable by theme/speaker/site, clickable cells opening verbatim quotations with
	// speakers and turn ranges, attached theme/quotation memos, Excel/CSV/REFI-QDA exports, and
	// optional verified cross-interview AI synthesis + next-interview fieldwork brief.
	import { untrack } from 'svelte';
	import Icon from './Icon.svelte';
	import MemoPanel from './MemoPanel.svelte';
	import NextInterviewBriefPanel from './NextInterviewBriefPanel.svelte';
	import ProjectActionMenu from './ProjectActionMenu.svelte';
	import QdaLeftOut from './QdaLeftOut.svelte';
	import ThemeSynthesisPanel from './ThemeSynthesisPanel.svelte';
	import type { QdaExported } from '#lib/bindings/QdaExported.js';
	import type { TaskChoices } from '#lib/bindings/TaskChoices.js';
	import type { ThemeMatrix } from '#lib/bindings/ThemeMatrix.js';
	import type { ThemeOrigin } from '#lib/bindings/ThemeOrigin.js';
	import type { ThemeQuotation } from '#lib/bindings/ThemeQuotation.js';
	import type { ThemeRow } from '#lib/bindings/ThemeRow.js';
	import { Action } from '#lib/action.svelte.js';
	import { askForFolders, pickQdaSave, pickTableSave, tableExported } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { clock } from '#lib/pieces.js';
	import { folded } from '#lib/search.js';
	import { go, leaveThen } from '#lib/nav.svelte.js';
	import { app } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { defaultForProvider, emptyChoices, runsNow } from '#lib/taskChoices.svelte.js';
	import { api } from '#lib/tauri.js';
	import { citedApi } from '#lib/tauriCited.js';

	let {
		projectId,
		projectName,
		keptHere = false
	}: {
		projectId: string;
		projectName: string;
		keptHere?: boolean;
	} = $props();

	const m = messages();
	const t = m.themes;

	const action = new Action();
	// Replaced whole by each reading, never changed in place.
	let matrix = $state.raw<ThemeMatrix | null>(null);
	let query = $state('');
	let selectedTheme = $state<ThemeRow | null>(null);
	let selectedDocId = $state<string | null>(null);
	let openQuotationMemo = $state<string | null>(null);
	let qdaExported = $state<QdaExported | null>(null);

	// Model picker for cross-interview synthesis & next-interview brief.
	const catalog = $derived(app.catalog);
	let taskChoices = $state<TaskChoices>(emptyChoices());
	let choicesTicket = 0;
	$effect(() => {
		const kh = keptHere;
		void [app.keys, app.offline, app.catalog];
		const mine = ++choicesTicket;
		api
			.taskChoices({
				task: 'analysis',
				sources: [],
				needs: [],
				kept_here: kh,
				used: []
			})
			.then((found) => {
				if (mine !== choicesTicket) return;
				taskChoices = found;
				if (found.providers.length === 0) {
					provider = '';
					model = '';
				} else if (!provider || !found.providers.includes(provider)) {
					const usable =
						found.providers.find((id) => runsNow(found, id, defaultForProvider(found, id))) ??
						found.providers[0];
					provider = usable;
					model = defaultForProvider(found, usable);
				}
			})
			.catch(() => undefined);
	});
	let provider = $state('');
	let model = $state('');

	// The theme synthesis panel, in the drawer, and the next-interview brief's.
	let synthOpen = $state(false);
	let counterReading = $state(false);
	let synthPanel = $state<ThemeSynthesisPanel>();
	let briefOpen = $state(false);

	async function load() {
		matrix = await citedApi.projectThemeMatrix(projectId);
		if (selectedTheme) {
			selectedTheme = matrix.themes.find((r) => r.name === selectedTheme?.name) ?? null;
		}
	}

	$effect(() => {
		void projectId;
		selectedTheme = null;
		selectedDocId = null;
		synthOpen = false;
		briefOpen = false;
		qdaExported = null;
		// Not followed: the panel appearing is no other project.
		untrack(() => synthPanel?.reset());
		void action.run(load, null);
	});

	const filteredThemes = $derived.by(() => {
		if (!matrix) return [];
		const q = folded(query.trim());
		if (!q) return matrix.themes;
		return matrix.themes.filter(
			(row) =>
				folded(row.name).includes(q) ||
				Object.values(row.cells).some((cell) =>
					cell.quotations.some(
						(qt) =>
							folded(qt.words).includes(q) ||
							folded(qt.speaker ?? '').includes(q) ||
							folded(qt.document_name).includes(q)
					)
				)
		);
	});

	const visibleQuotations = $derived.by((): ThemeQuotation[] => {
		if (!selectedTheme) return [];
		if (selectedDocId) {
			return selectedTheme.cells[selectedDocId]?.quotations ?? [];
		}
		return Object.values(selectedTheme.cells).flatMap((c) => c.quotations);
	});

	const absentEntries = $derived.by(() =>
		matrix ? Object.entries(matrix.absent_guide_themes).sort(([a], [b]) => a.localeCompare(b)) : []
	);

	function originBadge(origins: ThemeOrigin[]): string {
		const hasGuide = origins.includes('guide');
		const hasEmerged = origins.includes('interview') || origins.includes('added');
		if (hasGuide && hasEmerged) return t.originMixed;
		return hasGuide ? t.originGuide : t.originEmerged;
	}

	function quoteMeta(qt: ThemeQuotation): string {
		const speakers = qt.speakers?.length ? qt.speakers.join(', ') : qt.speaker?.trim() || null;
		const turns =
			qt.end_turn && qt.end_turn > qt.turn ? m.cited.turnsRange(qt.turn, qt.end_turn) : null;
		const time = qt.start_ms != null ? clock(Number(qt.start_ms)) : null;
		return [speakers, turns, time].filter((x): x is string => x !== null).join(' · ');
	}

	/** Opens a theme's quotations; a memo being written on another is asked about first. */
	function openCell(row: ThemeRow, docId: string | null) {
		leaveThen(() => {
			selectedTheme = row;
			selectedDocId = docId;
			openQuotationMemo = null;
			synthOpen = false;
		});
	}

	async function exportMatrix() {
		const path = await pickTableSave(t.matrixFileName(projectName));
		if (!path) return;
		await action.run(async () => {
			if (!(await askForFolders([path]))) return;
			const renamed = await citedApi.exportThemeMatrixCsv(projectId, path);
			toast(tableExported(t.exported, renamed));
		}, null);
	}

	async function exportQuotations(theme: string | null) {
		const path = await pickTableSave(t.quotationsFileName(projectName, theme));
		if (!path) return;
		await action.run(async () => {
			if (!(await askForFolders([path]))) return;
			const renamed = await citedApi.exportThemeQuotationsCsv(projectId, theme, path);
			toast(tableExported(t.exported, renamed));
		}, null);
	}

	async function exportQda() {
		const path = await pickQdaSave(t.qdaFileName(projectName));
		if (!path) return;
		qdaExported = null;
		await action.run(async () => {
			if (!(await askForFolders([path]))) return;
			qdaExported = await citedApi.exportProjectQda(projectId, path);
			if (qdaExported.written) toast(t.exportedQda);
		}, null);
	}

	/** What the tab can export as it stands: the tables once there are themes, the project once
	 * there are documents. */
	const exports = $derived(
		[
			...(matrix && matrix.themes.length > 0
				? [
						{ id: 'matrix', label: t.exportMatrix, run: () => void exportMatrix() },
						{
							id: 'quotations',
							label: t.exportQuotations,
							run: () => void exportQuotations(null)
						}
					]
				: []),
			...(matrix && matrix.documents.length > 0
				? [{ id: 'qda', label: t.exportQda, run: () => void exportQda() }]
				: [])
		].map((item) => ({ ...item, disabled: action.busy }))
	);
</script>

<div class="themes-pane">
	<div class="head">
		<div class="about">
			<h2>{t.title}</h2>
			<p class="muted lede">{t.lede}</p>
		</div>
		<div class="actions">
			{#if exports.length > 0}
				<ProjectActionMenu label={t.exportMenu} menuLabel={t.exportMenuLabel} items={exports} />
			{/if}
			{#if matrix && matrix.documents.length > 0}
				<button
					class="btn sm"
					disabled={action.busy}
					onclick={() => {
						briefOpen = !briefOpen;
					}}
				>
					<Icon name="prompts" size={14} />{t.nextBrief}
				</button>
			{/if}
		</div>
	</div>

	{#if action.error}<p class="chip danger" role="alert">{action.error}</p>{/if}
	<QdaLeftOut exported={qdaExported} />

	{#key projectId}
		<NextInterviewBriefPanel
			open={briefOpen}
			{projectId}
			{matrix}
			{keptHere}
			{catalog}
			{taskChoices}
			{action}
			bind:provider
			bind:model
		/>
	{/key}

	{#if matrix && matrix.themes.length === 0}
		<p class="muted">{t.empty}</p>
	{:else if matrix}
		<div class="filter-bar">
			<label class="field inline-search">
				<span class="sr-only">{t.filter}</span>
				<input type="search" dir="auto" bind:value={query} placeholder={t.filterPlaceholder} />
			</label>
		</div>

		<div class="matrix-frame">
			<table class="data-table matrix">
				<thead>
					<tr>
						<th scope="col">{t.themeColumn}</th>
						<th scope="col" class="num">{t.casesColumn(matrix.documents.length)}</th>
						{#each matrix.documents as doc (doc.id)}
							<th scope="col" class="case-col">
								<span dir="auto">{doc.title}</span>
								{#if doc.interlocutor || doc.site}
									<span class="muted caption">
										{[doc.interlocutor, doc.site].filter(Boolean).join(' · ')}
									</span>
								{/if}
							</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					{#each filteredThemes as row (row.name)}
						<tr class={{ selected: selectedTheme?.name === row.name }}>
							<th scope="row">
								<button
									type="button"
									class="theme-link"
									onclick={() => openCell(row, null)}
									dir="auto"
								>
									{row.name}
								</button>
							</th>
							<td class="num caption muted">
								{row.document_count} · {t.quotesColumn(row.quotation_count)}
							</td>
							{#each matrix.documents as doc (doc.id)}
								{const cell = $derived(row.cells[doc.id])}
								<td>
									{#if cell}
										<button
											type="button"
											class={[
												'cell-btn',
												{ active: selectedTheme?.name === row.name && selectedDocId === doc.id }
											]}
											onclick={() => openCell(row, doc.id)}
										>
											<strong class="num">{cell.count}</strong>
											<span class="chip">{originBadge(cell.origins)}</span>
										</button>
									{:else}
										<span class="muted">—</span>
									{/if}
								</td>
							{/each}
						</tr>
					{/each}
				</tbody>
			</table>
		</div>

		{#if absentEntries.length > 0}
			<section class="absent">
				<h3>{t.absentSection}</h3>
				<ul>
					{#each absentEntries as [theme, docIds] (theme)}
						<li>
							<strong dir="auto">{theme}</strong>
							<span class="muted caption">· {t.absentIn(docIds.length)}</span>
						</li>
					{/each}
				</ul>
			</section>
		{/if}
	{/if}

	{#if selectedTheme}
		<section class="card block" aria-label={t.quotationsFor(selectedTheme.name)}>
			<div class="head">
				<h3>{t.quotationsFor(selectedTheme.name)}</h3>
				<div class="actions">
					<button class="btn sm" onclick={() => exportQuotations(selectedTheme?.name ?? null)}>
						<Icon name="download" size={14} />{t.exportQuotations}
					</button>
					<button
						class="btn sm"
						onclick={() => {
							synthOpen = !synthOpen;
						}}
					>
						<Icon name="analysis" size={14} />{t.synthesise}
					</button>
					<button class="btn ghost sm" onclick={() => leaveThen(() => (selectedTheme = null))}>
						{t.closeDrawer}
					</button>
				</div>
			</div>

			<ThemeSynthesisPanel
				bind:this={synthPanel}
				open={synthOpen}
				{projectId}
				theme={selectedTheme}
				{keptHere}
				{catalog}
				{taskChoices}
				{action}
				bind:provider
				bind:model
				bind:counterReading
			/>

			<ul class="quote-list">
				{#each visibleQuotations as qt, qi (`${qt.document_id}-${qt.anchor.start}-${qi}`)}
					{const meta = $derived(quoteMeta(qt))}
					{const qKey = $derived(`${qt.job_id}:${qt.source_id}:${qt.anchor.start}`)}
					<li class="quote-item">
						<div class="quote-meta">
							<strong dir="auto">{qt.document_name}</strong>
							{#if meta}<span class="muted caption">{meta}</span>{/if}
							<span class="chip">{qt.origin === 'guide' ? t.originGuide : t.originEmerged}</span>
						</div>
						{#if qt.description}
							<p class="muted caption own-direction" dir="auto">{qt.description}</p>
						{/if}
						<blockquote dir="auto">{qt.words}</blockquote>
						<div class="quote-actions">
							<button
								class="btn ghost sm"
								onclick={() =>
									go({
										name: 'review',
										jobId: qt.job_id,
										sourceId: qt.source_id,
										setupId: qt.setup_id
									})}
							>
								{t.openReview}
							</button>
							<button
								class="btn ghost sm"
								onclick={() =>
									leaveThen(() => (openQuotationMemo = openQuotationMemo === qKey ? null : qKey))}
							>
								<Icon name="edit" size={12} />{m.memos.noteQuotation}
							</button>
						</div>
						{#if openQuotationMemo === qKey}
							<MemoPanel
								{projectId}
								{projectName}
								target={{
									kind: 'quotation',
									job_id: qt.job_id,
									setup_id: qt.setup_id,
									source_id: qt.source_id,
									anchor: qt.anchor
								}}
								compact
							/>
						{/if}
					</li>
				{/each}
			</ul>

			<MemoPanel
				{projectId}
				{projectName}
				target={{ kind: 'theme', theme: selectedTheme.name }}
				compact
			/>
		</section>
	{/if}
</div>

<style>
	.themes-pane {
		display: grid;
		gap: var(--space-4);
	}
	.head {
		align-items: flex-start;
	}
	/* Narrows before the buttons go under it. */
	.about {
		flex: 1 1 20rem;
	}
	h2,
	h3 {
		margin: 0;
	}
	.lede {
		max-width: 58ch;
		font-size: var(--type-sm);
		margin-top: var(--space-1);
	}
	.filter-bar {
		display: flex;
	}
	.inline-search {
		min-width: 18rem;
		max-width: 28rem;
	}
	.matrix-frame {
		overflow-x: auto;
	}
	.matrix th,
	.matrix td {
		vertical-align: top;
	}
	/* The theme whose quotations are open below. */
	.matrix tr.selected > * {
		background: var(--wash);
	}
	.case-col {
		min-width: 10rem;
	}
	.case-col span {
		display: block;
	}
	.theme-link {
		background: none;
		border: 0;
		padding: 0;
		font: inherit;
		font-weight: 600;
		color: var(--text-bright);
		cursor: pointer;
		text-align: left;
	}
	.theme-link:hover {
		text-decoration: underline;
	}
	.cell-btn {
		display: inline-flex;
		align-items: center;
		gap: var(--space-1);
		padding: 2px var(--space-2);
		border: 1px solid var(--line);
		border-radius: var(--radius-control);
		background: var(--surface-1);
		cursor: pointer;
		font: inherit;
	}
	.cell-btn.active {
		border-color: var(--text-bright);
		background: var(--wash);
	}
	.quote-list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-3);
	}
	.quote-item {
		display: grid;
		gap: var(--space-2);
		padding: var(--space-3);
		border: 1px solid var(--line);
		border-radius: var(--radius-control);
		background: var(--surface-1);
	}
	.quote-meta,
	.quote-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	.quote-item blockquote {
		margin: 0;
		padding-inline-start: var(--space-3);
		border-inline-start: 3px solid var(--line-strong);
		font-style: italic;
	}
	.absent ul {
		margin: var(--space-2) 0 0;
		padding-left: var(--space-4);
	}
</style>
