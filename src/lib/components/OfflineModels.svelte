<script lang="ts">
	// Offline engines' downloads, under the task each serves, as Rust lists the engines
	// (`OfflineStatus.engines`): one added there shows here with the texts its name is given in
	// `m.settings.engines`. Of Tesseract's hundred-odd languages only those downloaded are listed;
	// the others are found by name in a search box.
	// What every engine shares is said once at the top, with what is downloaded and the graphics
	// processor; within an engine the models downloaded come first; Ollama closes the page.
	// On opening the lists are read again, since the seconds a page took change as jobs run; a
	// download is followed by `OfflineDownloads`. A language New job asked for
	// whose data is missing (`wanted`) is listed among the rows with its Download button, in view
	// and focused, rather than left to be typed again.
	import { onMount, tick } from 'svelte';
	import ExternalLink from './ExternalLink.svelte';
	import TermLink from './TermLink.svelte';
	import { modelDescription, modelGoodFor, modelSummary } from '#lib/catalogText.js';
	import { licencesOf } from '#lib/credits.js';
	import type { OfflineEngine } from '#lib/bindings/OfflineEngine.js';
	import type { OfflineModel } from '#lib/bindings/OfflineModel.js';
	import { messages } from '#lib/i18n/index.js';
	import { OfflineDownloads, reread } from '#lib/offlineDownloads.svelte.js';
	import { languageData, languageRows } from '#lib/offlineLanguages.js';
	import {
		downloadedSummary,
		engineOf,
		hardwareSummary,
		isKept,
		keptFirst,
		memoryGb,
		modelsOf
	} from '#lib/offlineList.js';
	import { onGraphics, secondsPerPage } from '#lib/readiness.js';
	import { app } from '#lib/state.svelte.js';
	import LanguageModelPicker from './LanguageModelPicker.svelte';
	import OfflineGraphics from './OfflineGraphics.svelte';
	import {
		HARDWARE_ANCHOR,
		OFFLINE_TASKS,
		OLLAMA_ANCHOR,
		buildDownloadActivity,
		buildTaskIndex,
		listedModels,
		matchesOfflineFilter,
		modelAnchor,
		sectionOf,
		taskAnchor,
		type OfflineFilter,
		type OfflineTaskKey
	} from '#lib/offlineIndex.js';
	import OfflineEngineSection, { type EngineRow } from './OfflineEngineSection.svelte';
	import OfflineIndex from './OfflineIndex.svelte';
	import OfflineLanguages from './OfflineLanguages.svelte';
	import OfflineModelRow from './OfflineModelRow.svelte';
	import OfflineTitle from './OfflineTitle.svelte';

	let {
		wanted = [],
		onservers
	}: {
		/** Languages whose data New job found missing, by code: offered at once. */
		wanted?: string[];
		/** Opens Settings' servers, where Ollama is added; without it, no button points there. */
		onservers?: () => void;
	} = $props();

	const m = messages();

	const downloads = new OfflineDownloads();

	let section = $state<HTMLElement | null>(null);
	onMount(async () => {
		await reread();
		if (wanted.length === 0) return;
		await tick();
		const first = section?.querySelector<HTMLElement>('[data-wanted]');
		first?.scrollIntoView({ block: 'center' });
		first?.querySelector<HTMLButtonElement>('.actions .primary')?.focus({ preventScroll: true });
	});
	const local = $derived(
		(app.catalog?.models ?? []).filter(
			(mod) => app.catalog?.providers.find((p) => p.id === mod.provider)?.local
		)
	);
	const usabilityOf = (id: string) => app.offline?.model_usability?.[id];
	const systemRamGb = $derived(memoryGb(app.offline?.hardware));
	const hardwareLine = $derived(hardwareSummary(app.offline?.hardware));
	const matches = (s: OfflineModel | undefined) =>
		matchesOfflineFilter(s, filter, s !== undefined && s.id === downloads.starting);
	/** What the page lists of an engine, those kept first. */
	const listed = (engine: OfflineEngine) =>
		keptFirst(listedModels(engine, local), downloads.first, byId);
	const byId = (s: { id: string }) => s.id;
	const missingCpu = $derived((app.offline?.missing_cpu.length ?? 0) > 0);

	/** A model's row, or nothing when the filter leaves it out. */
	function rowOf(engine: OfflineEngine, s: OfflineModel): EngineRow[] {
		if (!matches(s)) return [];
		const mod = local.find((one) => one.id === s.id);
		let name = mod?.name ?? s.id;
		let description = mod ? modelDescription(mod) : '';
		const licences = licencesOf(engine.name, mod);
		let available = engine.available;
		if (engine.name === 'diarisation') name = m.settings.diarisationName;
		if (engine.name === 'embedding') {
			// The encoder for pictures and sound runs in the decision models' server.
			const media = s.id === 'embeddinggemma-2-media';
			name = media ? m.settings.embeddingMediaName : m.settings.embeddingName;
			description = media ? m.settings.embeddingMediaDescription : m.settings.embeddingDescription;
			if (media) available = engineOf(app.offline, 'decision')?.available ?? false;
		}
		if (engine.name === 'ocr' && s.installed) description += ` ${ocrSpeed(s.id)}`;
		const needsCpu = m.settings.engines[engine.name].cpu !== undefined;
		return [
			{
				status: s,
				name,
				goodFor: mod && modelGoodFor(mod),
				description,
				licences,
				blocked: !available || (needsCpu && missingCpu)
			}
		];
	}
	/** Every engine but Tesseract, whose languages are listed apart, with the rows the filter
	 *  leaves it. */
	const sections = $derived(
		(app.offline?.engines ?? [])
			.filter((engine) => engine.name !== 'tesseract')
			.map((engine) => ({ engine, rows: listed(engine).flatMap((s) => rowOf(engine, s)) }))
			.filter(({ rows }) => rows.length > 0)
	);

	/** Whether a language model is tucked into the picker: recommended for more memory than a
	 *  laptop's 8 GB, and neither kept nor downloading. */
	const inPicker = (engine: OfflineEngine, s: OfflineModel) =>
		engine.name === 'language' &&
		(local.find((mod) => mod.id === s.id)?.recommended_memory_gb ?? 8) > 8 &&
		!isKept(s) &&
		s.id !== downloads.starting;
	const pickerItems = (engine: OfflineEngine, rows: EngineRow[]) =>
		rows
			.filter(({ status }) => inPicker(engine, status))
			.map(({ status, name, goodFor }) => {
				const mod = local.find((one) => one.id === status.id);
				return {
					id: status.id,
					name,
					summary: goodFor ?? (mod ? modelSummary(mod) : ''),
					bytes: Number(status.bytes),
					recommendedMemoryGb: mod?.recommended_memory_gb ?? 16,
					usability: usabilityOf(status.id)
				};
			});
	/** Engines built into the app, which need language data only (Tesseract). */
	const builtIn = $derived(local.some((mod) => mod.provider === 'tesseract'));
	/** How long a page took with an OCR model on this computer, in words. */
	function ocrSpeed(id: string): string {
		const seconds = secondsPerPage(id);
		return seconds ? m.settings.ocrSpeed(seconds, onGraphics(id)) : m.settings.ocrNotTimed;
	}
	/** The graphics processor in use for the offline engines on Windows and Linux (the one chosen
	 *  when it is there, else Kalamu's own): found by Whisper's helper or the llama.cpp builds. */
	const graphics = $derived(app.offline?.ocr_graphics_processor ?? null);

	const languages = $derived(
		app.catalog ? languageData(app.catalog, modelsOf(app.offline, 'tesseract')) : []
	);
	const languageLists = $derived(languageRows(languages, wanted, downloads.starting));
	/** What the page lists as downloaded: models (the speech models, the speaker labelling,
	 *  the OCR, language and embedding models) and Tesseract's languages, counted and summed. */
	const downloaded = $derived(
		app.offline &&
			downloadedSummary(
				app.offline.engines
					.filter((engine) => engine.name !== 'tesseract')
					.flatMap((engine) => listedModels(engine, local)),
				builtIn ? modelsOf(app.offline, 'tesseract') : []
			)
	);
	let filter = $state<OfflineFilter>('all');
	let marked = $state<string | null>(null);
	let allFilterButton = $state<HTMLButtonElement | null>(null);

	const nameLookup = $derived({
		diarisationName: m.settings.diarisationName,
		embeddingName: m.settings.embeddingName,
		embeddingMediaName: m.settings.embeddingMediaName,
		languageName: (id: string) => languages.find(({ status }) => status.id === id)?.name ?? id
	});
	const taskIndex = $derived(
		app.catalog && app.offline
			? buildTaskIndex(app.catalog, app.offline, downloads.starting, nameLookup)
			: []
	);
	const downloadActivity = $derived(
		app.catalog && app.offline
			? buildDownloadActivity(app.catalog, app.offline, downloads.starting, nameLookup)
			: { active: [], interrupted: [] }
	);
	const installedCount = $derived(downloaded ? downloaded.models + downloaded.languages : 0);
	const interruptedCount = $derived(downloadActivity.interrupted.length);

	const visibleLanguages = $derived(languageLists.kept.filter(({ status }) => matches(status)));
	/** The languages found by name, where the filter leaves them. */
	const languagesOffered = $derived(
		filter === 'all' || filter === 'available' ? languageLists.offered : []
	);
	const showTesseract = $derived(
		builtIn &&
			languages.length > 0 &&
			(filter === 'all' || visibleLanguages.length > 0 || languagesOffered.length > 0)
	);
	function taskVisible(key: OfflineTaskKey): boolean {
		return (
			(key === 'text_extraction' && showTesseract) ||
			sections.some(({ engine }) => sectionOf(engine) === key)
		);
	}
	const hasVisibleModels = $derived(showTesseract || sections.length > 0);

	$effect(() => {
		if (filter === 'interrupted' && interruptedCount === 0) filter = 'all';
	});

	async function jumpTo(anchor: string, task?: OfflineTaskKey) {
		const isModel = anchor.startsWith('offline-model-');
		if (
			(task && !taskVisible(task)) ||
			(isModel && !section?.querySelector<HTMLElement>(`#${CSS.escape(anchor)}`))
		) {
			filter = 'all';
			await tick();
		}
		const target = section?.querySelector<HTMLElement>(`#${CSS.escape(anchor)}`);
		if (!target) return;
		marked = isModel ? anchor : null;
		const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
		target.scrollIntoView({
			block: isModel ? 'center' : 'start',
			behavior: still ? 'auto' : 'smooth'
		});
		const focusable = isModel
			? (target.closest('.model')?.querySelector<HTMLElement>('.actions button:not(:disabled)') ??
				target)
			: (target.querySelector<HTMLElement>('h3[tabindex="-1"]') ?? target);
		focusable.focus({ preventScroll: true });
	}

	/** A search result can point to an engine excluded by the current filter. */
	export function showAllModels() {
		filter = 'all';
	}

	async function resetFilter() {
		showAllModels();
		await tick();
		allFilterButton?.focus({ preventScroll: true });
	}
</script>

{#snippet row(
	{ status: s, name, goodFor, description, licences, blocked }: EngineRow,
	asked = false
)}
	<OfflineModelRow
		status={s}
		id={s.id}
		{name}
		{goodFor}
		{description}
		{licences}
		{blocked}
		{asked}
		downloading={downloads.busy}
		pending={downloads.starting === s.id && !s.downloading}
		usability={usabilityOf(s.id)}
		marked={marked === modelAnchor(s.id)}
		ondownload={() => downloads.request(s.id, name)}
		onremove={() => downloads.remove(s.id)}
	/>
{/snippet}

<!-- Not a free licence: said before the download, with the licence itself. -->
{#snippet notFree(testid: string, words: string, url: string)}
	<p class="notice small" data-testid={testid}>
		{words}
		<ExternalLink href={url}>{m.settings.decisionLicenceLink}</ExternalLink>
	</p>
{/snippet}

{#snippet confirmLarge({ id, name, needGb }: { id: string; name: string; needGb: number })}
	<div class="warning small confirm-large" role="alert">
		<p>{m.settings.confirmLargeModel(name, needGb, systemRamGb)}</p>
		<div class="actions">
			<button class="btn sm primary" onclick={() => void downloads.start(id)}>
				{m.settings.downloadAnyway}
			</button>
			<button class="btn sm" onclick={() => (downloads.large = null)}>
				{m.settings.cancel}
			</button>
		</div>
	</div>
{/snippet}

<section class="card block" aria-labelledby="offline-title" bind:this={section}>
	<h2 id="offline-title">{m.settings.offlineTitle}<TermLink term="openModels" /></h2>
	<p class="muted small">{m.settings.offlineIntro}</p>
	{#if downloaded}
		<p class="small">
			{downloaded.models + downloaded.languages > 0
				? m.settings.offlineSummary(
						downloaded.models,
						downloaded.languages,
						m.settings.size(downloaded.bytes)
					)
				: m.settings.offlineNothing}
		</p>
	{/if}
	{#if hardwareLine}
		<p class="muted small" data-testid="hardware-summary">{hardwareLine}</p>
	{/if}
	<!-- The graphics processor governs Whisper, the OCR and the language models alike: above them
	     all, wherever one of their engines found a device this processor can run them on. -->
	{#if app.catalog && app.offline}
		<OfflineIndex
			tasks={taskIndex}
			activeDownloads={downloadActivity.active}
			interruptedDownloads={downloadActivity.interrupted}
			bind:filter
			bind:allFilterButton
			{installedCount}
			{interruptedCount}
			hasGraphics={Boolean(graphics && !missingCpu)}
			hasOllama={Boolean(onservers)}
			onjump={(anchor, task) => void jumpTo(anchor, task)}
			oncancel={() => downloads.cancel()}
		/>
	{/if}
	{#if graphics && !missingCpu}
		<div class="task-group" id={HARDWARE_ANCHOR}>
			<OfflineTitle title={m.settings.graphicsTitle} />
			<OfflineGraphics {graphics} />
		</div>
	{/if}
	{#if filter !== 'all' && !hasVisibleModels}
		<div class="empty-filter">
			<p class="muted small">
				{filter === 'installed'
					? m.offlineIndex.emptyInstalled
					: filter === 'interrupted'
						? m.offlineIndex.emptyInterrupted
						: m.offlineIndex.emptyAvailable}
			</p>
			<button type="button" class="btn sm" onclick={() => void resetFilter()}>
				{m.offlineIndex.showAll}
			</button>
		</div>
	{/if}
	{#each OFFLINE_TASKS.filter(taskVisible) as task (task)}
		<div class="task-group" id={taskAnchor(task)}>
			{#if task === 'text_extraction' && showTesseract}
				<OfflineLanguages
					rows={visibleLanguages}
					offered={languagesOffered}
					none={filter === 'all' &&
						!languageLists.kept.some(({ status }) => status.installed || status.downloading)}
					{wanted}
					busy={downloads.busy}
					{row}
					onpick={(id) => void downloads.start(id)}
				/>
			{/if}
			{#each sections.filter(({ engine }) => sectionOf(engine) === task) as { engine, rows } (engine.name)}
				{const offered = $derived(pickerItems(engine, rows))}
				<OfflineEngineSection
					{engine}
					rows={rows.filter(({ status }) => !inPicker(engine, status))}
					missingCpu={app.offline?.missing_cpu ?? []}
					{row}
				>
					{#snippet notice()}
						{#if app.offline && engine.name === 'decision'}
							{const licence = $derived(app.offline.decision_licence)}
							{@render notFree(
								'decision-licence',
								m.settings.decisionLicence(licence.name),
								licence.url
							)}
						{/if}
					{/snippet}
					{#if offered.length > 0}
						<div class="add-language">
							<h4>{m.settings.addLanguageModel}</h4>
							<LanguageModelPicker
								items={offered}
								disabled={downloads.busy || missingCpu || !engine.available}
								onpick={(id) =>
									downloads.request(id, offered.find((one) => one.id === id)?.name ?? id)}
							/>
						</div>
					{/if}
					{#if app.offline && engine.name === 'language' && rows.some(({ status }) => status.id === 'mistral-5-nano')}
						{const licence = $derived(app.offline.llm_licence)}
						{@render notFree('llm-licence', m.settings.llmLicence(licence.name), licence.url)}
					{/if}
					{#if downloads.large && rows.some(({ status }) => status.id === downloads.large?.id)}
						{@render confirmLarge(downloads.large)}
					{/if}
				</OfflineEngineSection>
			{/each}
		</div>
	{/each}
	{#if onservers}
		<div class="task-group" id={OLLAMA_ANCHOR}>
			<OfflineTitle title={m.settings.ollamaTitle} />
			<p class="muted small">{m.settings.ollamaHint}</p>
			<div class="actions">
				<button class="btn sm" onclick={onservers}>{m.settings.ollamaOpen}</button>
			</div>
		</div>
	{/if}
</section>

<style>
	.block {
		padding: var(--space-4) 0 var(--space-5);
		display: grid;
		gap: var(--space-3);
	}
	.small {
		font-size: var(--type-sm);
	}
	/* With Tesseract's languages above it, not set apart like the next engine. */
	.add-language {
		display: grid;
		gap: var(--space-2);
	}
	h4 {
		font-size: var(--type-sm);
		font-weight: 500;
	}
	.task-group {
		display: grid;
		gap: var(--space-3);
		scroll-margin-top: var(--space-4);
		min-width: 0;
	}
	.empty-filter {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-3);
		padding-top: var(--space-3);
		border-top: 1px solid var(--line);
	}
	.actions {
		display: flex;
		gap: var(--space-2);
		align-items: center;
		flex-wrap: wrap;
	}
	.notice {
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-control);
	}
	.warning {
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--warn-border);
		background: var(--warn-wash);
		border-radius: var(--radius-control);
	}
	.confirm-large {
		display: grid;
		gap: var(--space-2);
	}
	.confirm-large p {
		margin: 0;
	}
</style>
