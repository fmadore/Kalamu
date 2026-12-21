<script lang="ts">
	// Offline engines' downloads: Whisper's models, as in Live Translation's settings, the
	// language data of an engine built into the app (Tesseract), one file per language, the
	// OCR vision models, each with how long a page took on this computer, the language models
	// for analyses, the decision model for quick decisions, named with its licence, which is not
	// a free one, and the search by meaning's embedding model. Of the hundred-odd
	// languages only those downloaded are listed; the others are found by name in a search box.
	// What every engine shares is said once at the top, with what is downloaded and the graphics
	// processor; within an engine the models downloaded come first; Ollama closes the page.
	// While a download runs the lists are polled for the bytes received; on opening they are read
	// again, since the seconds a page took change as jobs run. A language New job asked for
	// whose data is missing (`wanted`) is listed among the rows with its Download button, in view
	// and focused, rather than left to be typed again.
	import { onMount, tick } from 'svelte';
	import ExternalLink from './ExternalLink.svelte';
	import TermLink from './TermLink.svelte';
	import { modelDescription, modelSummary } from '#lib/catalogText.js';
	import type { OfflineModel } from '#lib/bindings/OfflineModel.js';
	import { describeError } from '#lib/errors.js';
	import { listNames, messages, readerOrder } from '#lib/i18n/index.js';
	import { languageLabel } from '#lib/languages.js';
	import {
		allOf,
		downloadedSummary,
		isKept,
		keptFirst,
		keptIds,
		withDownload
	} from '#lib/offlineList.js';
	import { api, listenWhileMounted, on } from '#lib/tauri.js';
	import { onGraphics, secondsPerPage } from '#lib/readiness.js';
	import { app, refreshOffline } from '#lib/state.svelte.js';
	import { sayFailure, toast } from '#lib/toast.svelte.js';
	import LanguageDataPicker from './LanguageDataPicker.svelte';
	import LanguageModelPicker from './LanguageModelPicker.svelte';
	import OfflineGraphics from './OfflineGraphics.svelte';
	import {
		HARDWARE_ANCHOR,
		OLLAMA_ANCHOR,
		buildDownloadActivity,
		buildTaskIndex,
		matchesOfflineFilter,
		modelAnchor,
		taskAnchor,
		type OfflineFilter,
		type OfflineTaskKey
	} from '#lib/offlineIndex.js';
	import OfflineIndex from './OfflineIndex.svelte';
	import ProgressBar from './ProgressBar.svelte';
	import UsabilityBadge from './UsabilityBadge.svelte';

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

	/** The status read again; what kept it from being read is said in the failure toast. */
	const reread = () => refreshOffline().catch(sayFailure);

	let section = $state<HTMLElement | null>(null);
	onMount(async () => {
		await reread();
		if (wanted.length === 0) return;
		await tick();
		const first = section?.querySelector<HTMLElement>('[data-wanted]');
		first?.scrollIntoView({ block: 'center' });
		first?.querySelector<HTMLButtonElement>('.actions .primary')?.focus({ preventScroll: true });
	});
	/** Language data New job asked for, not downloaded yet. */
	const isWanted = (s: { languages: string[]; installed: boolean }) =>
		!s.installed && s.languages.some((code) => wanted.includes(code));

	const local = $derived(
		(app.catalog?.models ?? []).filter(
			(mod) => app.catalog?.providers.find((p) => p.id === mod.provider)?.local
		)
	);
	const status = (id: string) => app.offline?.models.find((s) => s.id === id);
	const cohereStatus = (id: string) => app.offline?.cohere_models.find((s) => s.id === id);
	const ocrStatus = (id: string) => app.offline?.ocr_models.find((s) => s.id === id);
	const llmStatus = (id: string) => app.offline?.llm_models.find((s) => s.id === id);
	const decisionStatus = (id: string) => app.offline?.decision_models.find((s) => s.id === id);
	const usabilityOf = (id: string) => app.offline?.model_usability?.[id];
	const hardware = $derived(app.offline?.hardware ?? null);
	const systemRamGb = $derived(
		hardware && hardware.system_memory_bytes > 0
			? Math.round(hardware.system_memory_bytes / (1024 * 1024 * 1024))
			: 0
	);
	const hardwareLine = $derived.by(() => {
		if (!hardware || systemRamGb === 0) return '';
		let gpu = m.settings.hardwareProcessorOnly;
		if (hardware.unified_memory && hardware.graphics_name) {
			gpu = hardware.graphics_name;
		} else if (hardware.graphics_active && hardware.graphics_name) {
			const vramGb = hardware.graphics_memory_bytes
				? Math.round(hardware.graphics_memory_bytes / (1024 * 1024 * 1024))
				: 0;
			gpu =
				vramGb > 0
					? m.settings.hardwareGpuWithVram(hardware.graphics_name, vramGb)
					: hardware.graphics_name;
		}
		return m.settings.hardwareSummary(systemRamGb, gpu);
	});
	/** The ids listed first in each engine, read again only while nothing downloads, so that a
	 *  row does not move under the pointer as its download starts; it moves up once it ends. */
	let first = $state<Set<string>>(new Set());
	const byId = (mod: { id: string }) => mod.id;
	/** Models downloaded on their own (Whisper). */
	const downloadable = $derived(
		keptFirst(
			local.filter((mod) => status(mod.id)),
			first,
			byId
		)
	);
	/** Cohere Transcribe 2 models, run through `transcribe-helper`. */
	const cohere = $derived(
		keptFirst(
			local.filter((mod) => cohereStatus(mod.id)),
			first,
			byId
		)
	);
	const matches = (s: OfflineModel | undefined) =>
		matchesOfflineFilter(s, filter, s !== undefined && s.id === starting);
	/** Language models for analyses, each with its encoder. */
	const languageModels = $derived(
		keptFirst(
			local.filter((mod) => llmStatus(mod.id)),
			first,
			byId
		)
	);
	const llm = $derived(languageModels.filter((mod) => matches(llmStatus(mod.id))));
	/** OCR vision models, each with its image encoder. */
	const ocr = $derived(
		keptFirst(
			local.filter((mod) => ocrStatus(mod.id)),
			first,
			byId
		)
	);
	/** Laptop default tier (<= 8 GB) or already kept / downloading: shown directly as rows. */
	const llmRows = $derived(
		llm.filter(
			(mod) =>
				(mod.recommended_memory_gb ?? 8) <= 8 || isKept(llmStatus(mod.id)) || mod.id === starting
		)
	);
	/** Larger curated tiers (16 GB, 32 GB, 64 GB) not yet downloaded: tucked into the picker. */
	const llmOffered = $derived(
		llm
			.filter(
				(mod) =>
					(mod.recommended_memory_gb ?? 8) > 8 && !isKept(llmStatus(mod.id)) && mod.id !== starting
			)
			.map((mod) => ({
				id: mod.id,
				name: mod.name,
				summary: modelSummary(mod),
				bytes: Number(llmStatus(mod.id)?.bytes ?? 0),
				recommendedMemoryGb: mod.recommended_memory_gb ?? 16,
				usability: usabilityOf(mod.id)
			}))
	);
	/** Pending confirmation before downloading a red ("unlikely") model larger than system RAM. */
	let confirmLarge = $state<{ id: string; name: string; needGb: number } | null>(null);
	/** Decision models for quick decisions, each with its image encoder. */
	const decision = $derived(
		keptFirst(
			local.filter((mod) => decisionStatus(mod.id)),
			first,
			byId
		)
	);
	/** Engines built into the app, which need language data only (Tesseract). */
	const builtIn = $derived(local.filter((mod) => mod.provider === 'tesseract'));
	/** The model whose Download was just clicked, until the shell says it is downloading or the
	 *  download ends: its row says so at once and no second download can be started meanwhile. */
	let starting = $state<string | null>(null);
	const downloading = $derived(
		starting !== null || (!!app.offline && allOf(app.offline).some((s) => s.downloading))
	);
	const noCohereEngine = $derived(app.offline !== null && !app.offline.cohere_engine);
	const noOcrEngine = $derived(app.offline !== null && !app.offline.ocr_engine);
	const noLlmEngine = $derived(app.offline !== null && !app.offline.llm_engine);
	const noDecisionEngine = $derived(app.offline !== null && !app.offline.decision_engine);
	/** Offline speaker labelling shared by Whisper and Cohere Transcribe 2. */
	const diarisation = $derived(keptFirst(app.offline?.diarisation_models ?? [], first, byId));
	/** The search by meaning's model, listed by the app rather than the model list. */
	const embedding = $derived(keptFirst(app.offline?.embedding_models ?? [], first, byId));
	const noEmbeddingEngine = $derived(app.offline !== null && !app.offline.embedding_engine);
	/** How long a page took with an OCR model on this computer, in words. */
	function ocrSpeed(id: string): string {
		const seconds = secondsPerPage(id);
		return seconds ? m.settings.ocrSpeed(seconds, onGraphics(id)) : m.settings.ocrNotTimed;
	}
	/** The graphics processor in use for the offline engines on Windows and Linux (the one chosen
	 *  when it is there, else Kalamu's own): found by Whisper's helper or the llama.cpp builds. */
	const graphics = $derived(app.offline?.ocr_graphics_processor ?? null);
	const missingCpu = $derived((app.offline?.missing_cpu.length ?? 0) > 0);

	/** Language data by the name of what it reads, in the interface language's order. */
	const languageData = $derived.by(() => {
		const catalog = app.catalog;
		if (!catalog) return [];
		const collator = readerOrder({ sensitivity: 'base' });
		return (app.offline?.language_data ?? [])
			.map((s) => {
				const names = s.languages.map((code) => languageLabel(catalog, code));
				const name = names.length === 1 ? names[0] : m.settings.latinScript(listNames(names));
				return { s, name, script: names.length > 1 };
			})
			.sort((a, b) => Number(a.script) - Number(b.script) || collator.compare(a.name, b.name));
	});
	/** Downloaded, downloading, stopped part-way, or asked for by New job: listed as rows. */
	const languagesKept = $derived(
		languageData.filter(
			({ s }) =>
				s.installed ||
				s.downloading ||
				s.id === starting ||
				Number(s.downloaded_bytes) > 0 ||
				isWanted(s)
		)
	);
	/** What the page lists as downloaded: models (Whisper's and Cohere's, the speaker labelling,
	 *  the OCR, language and embedding models) and Tesseract's languages, counted and summed. */
	const downloaded = $derived(
		app.offline &&
			downloadedSummary(
				[
					...downloadable.map((mod) => status(mod.id)),
					...cohere.map((mod) => cohereStatus(mod.id)),
					...diarisation,
					...ocr.map((mod) => ocrStatus(mod.id)),
					...languageModels.map((mod) => llmStatus(mod.id)),
					...decision.map((mod) => decisionStatus(mod.id)),
					...embedding
				],
				builtIn.length > 0 ? app.offline.language_data : []
			)
	);
	/** The others, found by name. */
	const languagesOffered = $derived(
		languageData
			.filter(
				({ s }) =>
					!s.installed &&
					!s.downloading &&
					s.id !== starting &&
					Number(s.downloaded_bytes) === 0 &&
					!isWanted(s)
			)
			.map(({ s, name }) => ({ id: s.id, name, bytes: Number(s.bytes) }))
	);

	let filter = $state<OfflineFilter>('all');
	let marked = $state<string | null>(null);
	let allFilterButton = $state<HTMLButtonElement | null>(null);

	const nameLookup = $derived({
		diarisationName: m.settings.diarisationName,
		embeddingName: m.settings.embeddingName,
		embeddingMediaName: m.settings.embeddingMediaName,
		languageName: (id: string) => languageData.find(({ s }) => s.id === id)?.name ?? id
	});
	const taskIndex = $derived(
		app.catalog && app.offline ? buildTaskIndex(app.catalog, app.offline, starting, nameLookup) : []
	);
	const downloadActivity = $derived(
		app.catalog && app.offline
			? buildDownloadActivity(app.catalog, app.offline, starting, nameLookup)
			: { active: [], interrupted: [] }
	);
	const installedCount = $derived(downloaded ? downloaded.models + downloaded.languages : 0);
	const interruptedCount = $derived(downloadActivity.interrupted.length);

	const visibleDownloadable = $derived(downloadable.filter((mod) => matches(status(mod.id))));
	const visibleCohere = $derived(cohere.filter((mod) => matches(cohereStatus(mod.id))));
	const visibleDiarisation = $derived(diarisation.filter((s) => matches(s)));
	const visibleLanguagesKept = $derived(languagesKept.filter(({ s }) => matches(s)));
	const showLanguagePicker = $derived(
		(filter === 'all' || filter === 'available') && languagesOffered.length > 0
	);
	const showTesseract = $derived(
		builtIn.length > 0 &&
			languageData.length > 0 &&
			(filter === 'all' || visibleLanguagesKept.length > 0 || showLanguagePicker)
	);
	const visibleOcr = $derived(ocr.filter((mod) => matches(ocrStatus(mod.id))));
	const visibleDecision = $derived(decision.filter((mod) => matches(decisionStatus(mod.id))));
	const visibleEmbedding = $derived(embedding.filter((s) => matches(s)));
	const showTranscription = $derived(
		visibleDownloadable.length > 0 || visibleCohere.length > 0 || visibleDiarisation.length > 0
	);
	const showExtraction = $derived(showTesseract || visibleOcr.length > 0);
	const hasVisibleModels = $derived(
		showTranscription ||
			showExtraction ||
			llm.length > 0 ||
			visibleDecision.length > 0 ||
			visibleEmbedding.length > 0
	);

	$effect(() => {
		if (filter === 'interrupted' && interruptedCount === 0) filter = 'all';
	});

	function taskVisible(key: OfflineTaskKey): boolean {
		switch (key) {
			case 'audio_transcription':
				return showTranscription;
			case 'text_extraction':
				return showExtraction;
			case 'analysis':
				return llm.length > 0;
			case 'quick_decision':
				return visibleDecision.length > 0;
			case 'meaning':
				return visibleEmbedding.length > 0;
		}
	}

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

	function cancelDownload() {
		void api
			.cancelModelDownload()
			.catch((e: unknown) => toast(describeError(e, m), { kind: 'error' }));
	}

	/** Whether `first` was read once: while a download runs it is not read again. */
	let settled = false;
	$effect(() => {
		const offline = app.offline;
		if (!offline || (downloading && settled)) return;
		settled = true;
		first = keptIds(offline);
	});

	// A download says how far it has come twice a second (`offline-download`): the one figure is
	// put in the status held, in place of the whole status read again, which lists every
	// engine's folder on the disk.
	let said = 0;
	onMount(() =>
		listenWhileMounted(() =>
			on.offlineDownload((progress) => {
				said = Date.now();
				if (app.offline) app.offline = withDownload(app.offline, progress);
			})
		)
	);

	// A download that says nothing (one `kalamu-cli` started through the app, or one waiting
	// for its server) is still followed, by the status read again every few seconds.
	const SILENT_FOR = 3000;
	$effect(() => {
		if (!downloading) return;
		const quiet = setInterval(() => {
			if (Date.now() - said >= SILENT_FOR) void reread();
		}, SILENT_FOR);
		return () => clearInterval(quiet);
	});

	/** Asks first when a model is rated red (`unlikely`) for this computer's memory. */
	function requestDownload(id: string, name: string) {
		if (downloading) return;
		const fit = usabilityOf(id);
		if (fit?.level === 'unlikely' && systemRamGb > 0) {
			confirmLarge = { id, name, needGb: fit.recommended_memory_gb };
			return;
		}
		void download(id);
	}

	async function download(id: string) {
		if (downloading) return;
		confirmLarge = null;
		starting = id;
		const started = api.downloadModel(id);
		await reread();
		try {
			await started;
		} catch (e) {
			if (!(typeof e === 'object' && e && 'id' in e && e.id === 'offline.cancelled')) {
				toast(describeError(e, m), { kind: 'error' });
			}
		} finally {
			starting = null;
			await reread();
		}
	}

	async function remove(id: string) {
		try {
			await api.removeModel(id);
		} catch (e) {
			toast(describeError(e, m), { kind: 'error' });
		} finally {
			await reread();
		}
	}
</script>

{#snippet row(
	s: OfflineModel | undefined,
	id: string,
	name: string,
	description: string,
	blocked: boolean,
	asked = false
)}
	{@const received = Number(s?.downloaded_bytes ?? 0)}
	{@const pct = Math.floor((100 * received) / Math.max(1, Number(s?.bytes ?? 0)))}
	<!-- A download stopped part-way: what it kept is continued by the next one. -->
	{@const stopped = !!s && !s.downloading && !s.installed && received > 0}
	<!-- Clicked, not yet under way in the shell. -->
	{@const pending = starting === id && !s?.downloading}
	{@const fit = usabilityOf(id)}
	<div class="model" data-wanted={asked || undefined}>
		<div class="name" id={modelAnchor(id)} class:marked={marked === modelAnchor(id)} tabindex="-1">
			<strong>{name}</strong>
			<span class="muted small">{m.settings.size(Number(s?.bytes ?? 0))}</span>
			{#if fit}
				<UsabilityBadge usability={fit} />
			{/if}
			{#if pending}
				<span class="chip">{m.settings.modelStarting}</span>
			{:else if s?.downloading}
				<span class="chip">{m.settings.modelDownloading(pct)}</span>
			{:else if s?.installed}
				<span class="chip ok">{s.in_use ? m.settings.modelInUse : m.settings.modelInstalled}</span>
			{:else if stopped}
				<span class="chip">{m.settings.modelStopped(pct)}</span>
			{:else}
				<span class="chip">{m.settings.modelMissing}</span>
			{/if}
		</div>
		{#if description}
			<p class="muted small">{description}</p>
		{/if}
		{#if s?.downloading || stopped}
			<ProgressBar done={received} total={Number(s?.bytes ?? 0)} label={name} />
		{/if}
		{#if stopped}
			<p class="muted small">{m.settings.modelKept(m.settings.size(received))}</p>
		{/if}
		<div class="actions">
			{#if s?.downloading}
				<button
					class="btn sm"
					onclick={() =>
						api
							.cancelModelDownload()
							.catch((e: unknown) => toast(describeError(e, m), { kind: 'error' }))}
				>
					{m.settings.cancelDownload}
				</button>
			{:else if s?.installed}
				<button class="btn sm ghost danger" disabled={s.in_use} onclick={() => remove(id)}>
					{m.settings.removeModel}
				</button>
			{:else}
				<button
					class="btn sm primary"
					disabled={downloading || blocked}
					onclick={() => requestDownload(id, name)}
				>
					{stopped ? m.settings.continueDownload : m.settings.download}
				</button>
				{#if stopped}
					<button class="btn sm ghost danger" disabled={downloading} onclick={() => remove(id)}>
						{m.settings.discardDownload}
					</button>
				{/if}
				{#if downloading && !pending && !blocked}
					<span class="muted small">{m.settings.oneDownload}</span>
				{/if}
			{/if}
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
			oncancel={cancelDownload}
		/>
	{/if}
	{#if graphics && !missingCpu}
		<div class="task-group" id={HARDWARE_ANCHOR}>
			<h3 tabindex="-1">{m.settings.graphicsTitle}</h3>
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
	{#if showTranscription}
		<div class="task-group" id={taskAnchor('audio_transcription')}>
			{#if visibleDownloadable.length > 0}
				<h3 id="offline-whisper" tabindex="-1">{m.settings.whisperTitle}</h3>
				<p class="muted small">{m.settings.offlineHint}</p>
				{#if missingCpu}
					<p class="warning small">
						{m.settings.offlineCpu(app.offline?.missing_cpu.join(', ') ?? '')}
					</p>
				{/if}
				{#each visibleDownloadable as mod (mod.id)}
					{@render row(status(mod.id), mod.id, mod.name, modelDescription(mod), missingCpu)}
				{/each}
			{/if}
			{#if visibleCohere.length > 0}
				<h3 id="offline-cohere" tabindex="-1">{m.settings.cohereTitle}</h3>
				<p class="muted small">{m.settings.cohereHint}</p>
				{#if noCohereEngine}
					<p class="warning small">{m.settings.cohereNoEngine}</p>
				{:else if missingCpu}
					<p class="warning small">
						{m.settings.offlineCpu(app.offline?.missing_cpu.join(', ') ?? '')}
					</p>
				{/if}
				{#each visibleCohere as mod (mod.id)}
					{@render row(
						cohereStatus(mod.id),
						mod.id,
						mod.name,
						modelDescription(mod),
						missingCpu || noCohereEngine
					)}
				{/each}
			{/if}
			{#if visibleDiarisation.length > 0}
				<h3 id="offline-diarisation" tabindex="-1">{m.settings.diarisationTitle}</h3>
				<p class="muted small">{m.settings.diarisationHint}</p>
				{#each visibleDiarisation as s (s.id)}
					{@render row(s, s.id, m.settings.diarisationName, '', false)}
				{/each}
			{/if}
		</div>
	{/if}
	{#if showExtraction}
		<div class="task-group" id={taskAnchor('text_extraction')}>
			{#if showTesseract}
				<h3 id="offline-tesseract" tabindex="-1">{m.settings.tesseractTitle}</h3>
				<p class="muted small">{m.settings.tesseractHint(app.offline?.tesseract_version ?? '')}</p>
				{#if filter === 'all' && !languagesKept.some(({ s }) => s.installed || s.downloading)}
					<p class="muted small">{m.settings.noLanguageData}</p>
				{/if}
				{#each visibleLanguagesKept as { s, name } (s.id)}
					{@render row(
						s,
						s.id,
						name,
						isWanted(s) ? m.settings.askedByNewJob : '',
						false,
						isWanted(s)
					)}
				{/each}
				{#if showLanguagePicker}
					<div class="add-language">
						<h4>{m.settings.addLanguageData}</h4>
						<LanguageDataPicker
							items={languagesOffered}
							disabled={downloading}
							onpick={(id) => void download(id)}
						/>
					</div>
				{/if}
			{/if}
			{#if visibleOcr.length > 0}
				<h3 id="offline-ocr" tabindex="-1">{m.settings.ocrTitle}</h3>
				<p class="muted small">{m.settings.ocrHint}</p>
				{#if noOcrEngine}
					<p class="warning small">{m.settings.ocrNoEngine}</p>
				{:else if missingCpu}
					<p class="warning small">
						{m.settings.ocrCpu(app.offline?.missing_cpu.join(', ') ?? '')}
					</p>
				{/if}
				{#each visibleOcr as mod (mod.id)}
					{@const s = ocrStatus(mod.id)}
					{@render row(
						s,
						mod.id,
						mod.name,
						`${modelDescription(mod)}${s?.installed ? ` ${ocrSpeed(mod.id)}` : ''}`,
						missingCpu || noOcrEngine
					)}
				{/each}
			{/if}
		</div>
	{/if}
	{#if llm.length > 0}
		<h3 id={taskAnchor('analysis')} tabindex="-1">{m.settings.llmTitle}</h3>
		<p class="muted small">{m.settings.llmHint}</p>
		{#if noLlmEngine}
			<p class="warning small">{m.settings.llmNoEngine}</p>
		{:else if missingCpu}
			<p class="warning small">
				{m.settings.llmCpu(app.offline?.missing_cpu.join(', ') ?? '')}
			</p>
		{/if}
		{#each llmRows as mod (mod.id)}
			{@render row(
				llmStatus(mod.id),
				mod.id,
				mod.name,
				modelDescription(mod),
				missingCpu || noLlmEngine
			)}
		{/each}
		{#if llmOffered.length > 0}
			<div class="add-language">
				<h4>{m.settings.addLanguageModel}</h4>
				<LanguageModelPicker
					items={llmOffered}
					disabled={downloading || missingCpu || noLlmEngine}
					onpick={(id) => {
						const picked = llm.find((mod) => mod.id === id);
						requestDownload(id, picked?.name ?? id);
					}}
				/>
			</div>
		{/if}
		{#if confirmLarge && llm.some((mod) => mod.id === confirmLarge?.id)}
			<div class="warning small confirm-large" role="alert">
				<p>{m.settings.confirmLargeModel(confirmLarge.name, confirmLarge.needGb, systemRamGb)}</p>
				<div class="actions">
					<button
						class="btn sm primary"
						onclick={() => confirmLarge && void download(confirmLarge.id)}
					>
						{m.settings.downloadAnyway}
					</button>
					<button class="btn sm" onclick={() => (confirmLarge = null)}>
						{m.settings.cancel}
					</button>
				</div>
			</div>
		{/if}
	{/if}
	{#if visibleDecision.length > 0}
		<div class="task-group" id={taskAnchor('quick_decision')}>
			<h3 id="offline-decision" tabindex="-1">{m.settings.decisionTitle}</h3>
			<p class="muted small">{m.settings.decisionHint}</p>
			{#if noDecisionEngine}
				<p class="warning small">{m.settings.decisionNoEngine}</p>
			{:else if missingCpu}
				<p class="warning small">
					{m.settings.decisionCpu(app.offline?.missing_cpu.join(', ') ?? '')}
				</p>
			{/if}
			{#if app.offline}
				<!-- Not a free licence: said before the download, with the licence itself. -->
				<p class="notice small" data-testid="decision-licence">
					{m.settings.decisionLicence(app.offline.decision_licence.name)}
					<ExternalLink href={app.offline.decision_licence.url}>
						{m.settings.decisionLicenceLink}
					</ExternalLink>
				</p>
			{/if}
			{#each visibleDecision as mod (mod.id)}
				{@render row(
					decisionStatus(mod.id),
					mod.id,
					mod.name,
					modelDescription(mod),
					missingCpu || noDecisionEngine
				)}
			{/each}
			{#if confirmLarge && visibleDecision.some((mod) => mod.id === confirmLarge?.id)}
				<div class="warning small confirm-large" role="alert">
					<p>{m.settings.confirmLargeModel(confirmLarge.name, confirmLarge.needGb, systemRamGb)}</p>
					<div class="actions">
						<button
							class="btn sm primary"
							onclick={() => confirmLarge && void download(confirmLarge.id)}
						>
							{m.settings.downloadAnyway}
						</button>
						<button class="btn sm" onclick={() => (confirmLarge = null)}>
							{m.settings.cancel}
						</button>
					</div>
				</div>
			{/if}
		</div>
	{/if}
	{#if visibleEmbedding.length > 0}
		<div class="task-group" id={taskAnchor('meaning')}>
			<h3 id="offline-embedding" tabindex="-1">{m.settings.embeddingTitle}</h3>
			<p class="muted small">{m.settings.embeddingHint}</p>
			{#if noEmbeddingEngine}
				<p class="warning small">{m.settings.embeddingNoEngine}</p>
			{:else if missingCpu}
				<p class="warning small">
					{m.settings.embeddingCpu(app.offline?.missing_cpu.join(', ') ?? '')}
				</p>
			{/if}
			{#each visibleEmbedding as s (s.id)}
				{@const isMedia = s.id === 'embeddinggemma-2-media'}
				{@render row(
					s,
					s.id,
					isMedia ? m.settings.embeddingMediaName : m.settings.embeddingName,
					isMedia ? m.settings.embeddingMediaDescription : m.settings.embeddingDescription,
					missingCpu || (isMedia ? noDecisionEngine : noEmbeddingEngine)
				)}
			{/each}
		</div>
	{/if}
	{#if onservers}
		<div class="task-group" id={OLLAMA_ANCHOR}>
			<h3 tabindex="-1">{m.settings.ollamaTitle}</h3>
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
	/* Each block (the graphics processor, each engine, Ollama) starts below a stronger line and
	   well clear of the one before, so a part such as Tesseract's language download reads as the
	   engine's above it. */
	h3 {
		font-size: var(--type-md);
		margin-top: var(--space-5);
		padding-top: var(--space-5);
		border-top: 2px solid var(--line-strong);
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
	.model {
		display: grid;
		gap: var(--space-2);
		padding: var(--space-3) 0;
		border-top: 1px solid var(--line);
	}
	.name {
		display: flex;
		gap: var(--space-2);
		align-items: baseline;
		flex-wrap: wrap;
	}
	.task-group {
		display: grid;
		gap: var(--space-3);
		scroll-margin-top: var(--space-4);
		min-width: 0;
	}
	h3[tabindex='-1']:focus:not(:focus-visible),
	.name[tabindex='-1']:focus:not(:focus-visible) {
		outline: none;
	}
	.model:has(.marked) {
		background: var(--surface-1);
		box-shadow: inset 3px 0 0 var(--marker);
		padding-left: var(--space-3);
	}
	.empty-filter {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-3);
		padding-top: var(--space-3);
		border-top: 1px solid var(--line);
	}
	@media (forced-colors: active) {
		.model:has(.marked) {
			box-shadow: none;
			border-left: 3px solid Highlight;
		}
	}
	.actions {
		display: flex;
		gap: var(--space-2);
		align-items: center;
		flex-wrap: wrap;
	}
	.ok {
		color: var(--ok);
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
