<script lang="ts">
	// Cross-interview comparison pane: reconciled Case × Theme matrix across every analysed
	// document, filterable by theme/speaker/site, clickable cells opening verbatim quotations with
	// speakers and turn ranges, attached theme/quotation memos, Excel/CSV/REFI-QDA exports, and
	// optional verified cross-interview AI synthesis + next-interview fieldwork brief.
	import Icon from './Icon.svelte';
	import MemoPanel from './MemoPanel.svelte';
	import ModelPicker from './ModelPicker.svelte';
	import type { CrossInterviewEstimate } from '#lib/bindings/CrossInterviewEstimate.js';
	import type { NextInterviewBrief } from '#lib/bindings/NextInterviewBrief.js';
	import type { ThemeMatrix } from '#lib/bindings/ThemeMatrix.js';
	import type { ThemeOrigin } from '#lib/bindings/ThemeOrigin.js';
	import type { ThemeQuotation } from '#lib/bindings/ThemeQuotation.js';
	import type { ThemeRow } from '#lib/bindings/ThemeRow.js';
	import type { ThemeSynthesisResult } from '#lib/bindings/ThemeSynthesisResult.js';
	import { Action } from '#lib/action.svelte.js';
	import {
		askConsent,
		askForFolders,
		pickQdaSave,
		pickTableSave,
		tableExported
	} from '#lib/dialogs.js';
	import { formatUsd, messages } from '#lib/i18n/index.js';
	import { catalogFor } from '#lib/keptHere.js';
	import { rulesFor } from '#lib/newJob.js';
	import { modelsFor, providerDefault } from '#lib/newJobModels.js';
	import { clock } from '#lib/pieces.js';
	import { folded } from '#lib/search.js';
	import { app, canRun, go, toast } from '#lib/state.svelte.js';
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
	const numberFormat = new Intl.NumberFormat(m.locale.tag);

	const action = new Action();
	let matrix = $state<ThemeMatrix | null>(null);
	let query = $state('');
	let selectedTheme = $state<ThemeRow | null>(null);
	let selectedDocId = $state<string | null>(null);
	let openQuotationMemo = $state<string | null>(null);

	// Model picker for cross-interview synthesis & next-interview brief.
	const catalog = $derived(app.catalog ? catalogFor(app.catalog, keptHere) : null);
	const rule = $derived(rulesFor(app.rules, 'analysis'));
	const providers = $derived(
		catalog
			? catalog.providers.map((p) => p.id).filter((id) => modelsFor(catalog, rule, id).length > 0)
			: []
	);
	let provider = $state('');
	let model = $state('');
	$effect(() => {
		if (!catalog || providers.length === 0) {
			provider = '';
			model = '';
			return;
		}
		if (!provider || !providers.includes(provider)) {
			const usable =
				providers.find((id) => canRun(id, providerDefault(catalog, rule, id, undefined, canRun))) ??
				providers[0];
			provider = usable;
			model = providerDefault(catalog, rule, usable, undefined, canRun);
		}
	});

	// Theme synthesis panel state.
	let synthOpen = $state(false);
	let counterReading = $state(false);
	let synthEstimate = $state<CrossInterviewEstimate | null>(null);
	let synthResult = $state<ThemeSynthesisResult | null>(null);
	let synthEstimating = $state(false);
	let synthRunning = $state(false);

	// Next-interview brief panel state.
	let briefOpen = $state(false);
	let researchQuestion = $state('');
	let guideLines = $state('');
	let leadLines = $state('');
	let briefEstimate = $state<CrossInterviewEstimate | null>(null);
	let briefResult = $state<NextInterviewBrief | null>(null);
	let briefEstimating = $state(false);
	let briefRunning = $state(false);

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
		synthResult = null;
		synthEstimate = null;
		briefOpen = false;
		briefResult = null;
		briefEstimate = null;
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

	function openCell(row: ThemeRow, docId: string | null) {
		selectedTheme = row;
		selectedDocId = docId;
		openQuotationMemo = null;
		synthOpen = false;
		synthResult = null;
		synthEstimate = null;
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
		await action.run(async () => {
			if (!(await askForFolders([path]))) return;
			await citedApi.exportProjectQda(projectId, path);
			toast(t.exportedQda);
		}, null);
	}

	function buildSynthRequest(row: ThemeRow) {
		const passages = Object.values(row.cells)
			.flatMap((c) => c.quotations)
			.map((qt) => ({
				document_name: qt.document_name,
				speaker: qt.speakers?.length ? qt.speakers.join(', ') : qt.speaker,
				turn: qt.turn,
				quote: qt.words,
				description: qt.description
			}));
		return {
			project_id: projectId,
			theme: row.name,
			passages,
			language: m.locale.name,
			provider,
			model,
			counter_reading: counterReading
		};
	}

	let briefTicket = 0;
	$effect(() => {
		if (!briefOpen || !provider || !model) {
			briefEstimate = null;
			briefEstimating = false;
			return;
		}
		const request = buildBriefRequest();
		const mine = ++briefTicket;
		let cancelled = false;
		briefEstimating = true;
		const timer = setTimeout(() => {
			citedApi
				.estimateNextInterview(request)
				.then((est) => {
					if (!cancelled && mine === briefTicket) briefEstimate = est;
				})
				.catch((e) => {
					if (!cancelled && mine === briefTicket) action.fail(e);
				})
				.finally(() => {
					if (!cancelled && mine === briefTicket) briefEstimating = false;
				});
		}, 250);
		return () => {
			cancelled = true;
			clearTimeout(timer);
		};
	});

	let synthTicket = 0;
	$effect(() => {
		if (!synthOpen || !selectedTheme || !provider || !model) {
			synthEstimate = null;
			synthEstimating = false;
			return;
		}
		const request = buildSynthRequest(selectedTheme);
		const mine = ++synthTicket;
		let cancelled = false;
		synthEstimating = true;
		citedApi
			.estimateThemeSynthesis(request)
			.then((est) => {
				if (!cancelled && mine === synthTicket) synthEstimate = est;
			})
			.catch((e) => {
				if (!cancelled && mine === synthTicket) action.fail(e);
			})
			.finally(() => {
				if (!cancelled && mine === synthTicket) synthEstimating = false;
			});
		return () => {
			cancelled = true;
		};
	});

	async function runSynthesis() {
		if (!selectedTheme || !provider || !model || !catalog || !canRun(provider, model)) return;
		synthRunning = true;
		try {
			if (!(await askConsent([provider], catalog))) return;
			synthResult = await citedApi.synthesiseTheme(buildSynthRequest(selectedTheme));
		} catch (e) {
			action.fail(e);
		} finally {
			synthRunning = false;
		}
	}

	function buildBriefRequest() {
		const covered_themes: [string, number][] = (matrix?.themes ?? []).map((r) => [
			r.name,
			r.document_count
		]);
		const absent = absentEntries.map(([name]) => name);
		const typedGuide = guideLines
			.split('\n')
			.map((l) => l.trim())
			.filter(Boolean);
		const guideText = typedGuide.length > 0 ? typedGuide.join('\n') : undefined;
		const leads = leadLines
			.split('\n')
			.map((l) => l.trim())
			.filter(Boolean);
		return {
			project_id: projectId,
			research_question: researchQuestion.trim() || undefined,
			guide: guideText,
			covered_themes,
			absent_guide_themes: absent,
			unexplored_leads: leads,
			language: m.locale.name,
			provider,
			model
		};
	}

	async function runBrief() {
		if (!provider || !model || !catalog || !canRun(provider, model)) return;
		briefRunning = true;
		try {
			if (!(await askConsent([provider], catalog))) return;
			briefResult = await citedApi.nextInterviewBrief(buildBriefRequest());
		} catch (e) {
			action.fail(e);
		} finally {
			briefRunning = false;
		}
	}
</script>

<div class="themes-pane">
	<div class="head">
		<div>
			<h2>{t.title}</h2>
			<p class="muted lede">{t.lede}</p>
		</div>
		<div class="actions">
			{#if matrix && matrix.themes.length > 0}
				<button class="btn sm" disabled={action.busy} onclick={exportMatrix}>
					<Icon name="download" size={14} />{t.exportMatrix}
				</button>
				<button class="btn sm" disabled={action.busy} onclick={() => exportQuotations(null)}>
					<Icon name="download" size={14} />{t.exportQuotations}
				</button>
			{/if}
			{#if matrix && matrix.documents.length > 0}
				<button class="btn sm" disabled={action.busy} onclick={exportQda}>
					<Icon name="download" size={14} />{t.exportQda}
				</button>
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

	{#if briefOpen}
		<section class="card block" aria-label={t.nextBrief}>
			<h3>{t.nextBrief}</h3>
			{#if keptHere && providers.length === 0}
				<p class="notice">{t.keptNotice}</p>
			{:else if catalog && providers.length > 0}
				<div class="form-grid">
					<label class="field">
						<span>{t.researchQuestion}</span>
						<input type="text" dir="auto" bind:value={researchQuestion} />
					</label>
					<label class="field">
						<span>{t.guideLabel}</span>
						<textarea class="own-direction" rows="3" bind:value={guideLines}></textarea>
					</label>
					<label class="field">
						<span>{t.briefLeads}</span>
						<textarea class="own-direction" rows="3" bind:value={leadLines}></textarea>
					</label>
					<ModelPicker
						{catalog}
						by="tier"
						{providers}
						models={(p) => modelsFor(catalog, rule, p)}
						defaultFor={(p) => providerDefault(catalog, rule, p, undefined, canRun)}
						bind:provider
						bind:model
					/>
				</div>
				{#if briefEstimate}
					<p class="muted small">
						{t.estimateLine(
							briefEstimate.items,
							numberFormat.format(briefEstimate.chars),
							briefEstimate.usd != null ? formatUsd(briefEstimate.usd) : null,
							briefEstimate.offline
						)}
					</p>
				{/if}
				<div class="actions">
					<button
						class="btn sm primary"
						disabled={briefRunning ||
							briefEstimating ||
							!provider ||
							!model ||
							!canRun(provider, model)}
						onclick={runBrief}
					>
						{briefRunning ? t.preparingBrief : t.sendBrief}
					</button>
				</div>
			{/if}

			{#if briefResult}
				<div class="brief-result">
					<p class="own-direction" dir="auto">{briefResult.summary}</p>
					{#if briefResult.well_covered.length > 0}
						<h4>{t.wellCovered}</h4>
						<ul>
							{#each briefResult.well_covered as item, i (i)}<li>{item}</li>{/each}
						</ul>
					{/if}
					{#if briefResult.under_explored.length > 0}
						<h4>{t.underExplored}</h4>
						<ul>
							{#each briefResult.under_explored as item, i (i)}<li>{item}</li>{/each}
						</ul>
					{/if}
					{#if briefResult.follow_up_probes.length > 0}
						<h4>{t.followUpProbes}</h4>
						<ul>
							{#each briefResult.follow_up_probes as item, i (i)}<li>{item}</li>{/each}
						</ul>
					{/if}
					{#if briefResult.emergent_leads.length > 0}
						<h4>{t.emergentLeads}</h4>
						<ul>
							{#each briefResult.emergent_leads as item, i (i)}<li>{item}</li>{/each}
						</ul>
					{/if}
				</div>
			{/if}
		</section>
	{/if}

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
									<span class="muted small">
										{[doc.interlocutor, doc.site].filter(Boolean).join(' · ')}
									</span>
								{/if}
							</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					{#each filteredThemes as row (row.name)}
						<tr class:selected={selectedTheme?.name === row.name}>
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
							<td class="num small muted">
								{row.document_count} · {t.quotesColumn(row.quotation_count)}
							</td>
							{#each matrix.documents as doc (doc.id)}
								{@const cell = row.cells[doc.id]}
								<td class="cell">
									{#if cell}
										<button
											type="button"
											class="cell-btn"
											class:active={selectedTheme?.name === row.name && selectedDocId === doc.id}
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
							<span class="muted small">· {t.absentIn(docIds.length)}</span>
						</li>
					{/each}
				</ul>
			</section>
		{/if}
	{/if}

	{#if selectedTheme}
		<section class="card block drawer" aria-label={t.quotationsFor(selectedTheme.name)}>
			<div class="drawer-head">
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
					<button class="btn ghost sm" onclick={() => (selectedTheme = null)}>
						{t.closeDrawer}
					</button>
				</div>
			</div>

			{#if synthOpen}
				<div class="synth-box">
					{#if keptHere && providers.length === 0}
						<p class="notice">{t.keptNotice}</p>
					{:else if catalog && providers.length > 0}
						<ModelPicker
							{catalog}
							by="tier"
							{providers}
							models={(p) => modelsFor(catalog, rule, p)}
							defaultFor={(p) => providerDefault(catalog, rule, p, undefined, canRun)}
							bind:provider
							bind:model
						/>
						<label class="inline">
							<input type="checkbox" bind:checked={counterReading} />
							{t.counterReading}
						</label>
						{#if synthEstimate}
							<p class="muted small">
								{t.estimateLine(
									synthEstimate.items,
									numberFormat.format(synthEstimate.chars),
									synthEstimate.usd != null ? formatUsd(synthEstimate.usd) : null,
									synthEstimate.offline
								)}
							</p>
						{/if}
						<div class="actions">
							<button
								class="btn sm primary"
								disabled={synthRunning ||
									synthEstimating ||
									!provider ||
									!model ||
									!canRun(provider, model)}
								onclick={runSynthesis}
							>
								{synthRunning ? t.synthesising : t.sendSynthesis}
							</button>
						</div>
					{/if}

					{#if synthResult}
						<div class="synth-result">
							{#each synthResult.sentences as sent, idx (idx)}
								<p class="own-direction" dir="auto">
									{sent.text}
									{#each sent.quotes as q, qIdx (`${q.passage}-${qIdx}`)}
										<span class="chip" title={q.quote}>{t.passage(q.passage)}</span>
									{/each}
								</p>
							{/each}
							{#if synthResult.unchecked.length > 0}
								<p class="chip warn">{t.uncheckedWarning(synthResult.unchecked.length)}</p>
							{/if}
							{#if synthResult.left_out > 0}
								<p class="muted small">{t.leftOut(synthResult.left_out)}</p>
							{/if}
						</div>
					{/if}
				</div>
			{/if}

			<ul class="quote-list">
				{#each visibleQuotations as qt, qi (`${qt.document_id}-${qt.anchor.start}-${qi}`)}
					{@const meta = quoteMeta(qt)}
					{@const qKey = `${qt.job_id}:${qt.source_id}:${qt.anchor.start}`}
					<li class="quote-item">
						<div class="quote-meta">
							<strong dir="auto">{qt.document_name}</strong>
							{#if meta}<span class="muted small">{meta}</span>{/if}
							<span class="chip">{qt.origin === 'guide' ? t.originGuide : t.originEmerged}</span>
						</div>
						{#if qt.description}
							<p class="muted small own-direction" dir="auto">{qt.description}</p>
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
								onclick={() => (openQuotationMemo = openQuotationMemo === qKey ? null : qKey)}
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
	.head,
	.drawer-head {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-start;
		justify-content: space-between;
		gap: var(--space-3);
	}
	h2,
	h3,
	h4 {
		margin: 0;
	}
	.lede {
		max-width: 58ch;
		font-size: var(--type-sm);
		margin-top: var(--space-1);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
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
		color: var(--hand);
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
		border-color: var(--hand);
		background: var(--hand-wash);
	}
	.block {
		display: grid;
		gap: var(--space-3);
	}
	.form-grid,
	.synth-box,
	.brief-result,
	.synth-result {
		display: grid;
		gap: var(--space-2);
	}
	.synth-box {
		padding: var(--space-3);
		border: 1px solid var(--line);
		border-radius: var(--radius-control);
		background: var(--surface-2);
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
