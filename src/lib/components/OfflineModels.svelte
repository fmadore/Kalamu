<script lang="ts">
	// Offline engines' downloads: Whisper's models, as in Live Translation's settings, the
	// language data of an engine built into the app (Tesseract), one file per language, the
	// OCR vision models, each with how long a page took on this computer, and the language
	// models for analyses, and the search by meaning's embedding model. Of the hundred-odd
	// languages only those downloaded are listed; the others are found by name in a search box.
	// While a download runs the lists are polled for the bytes received; on opening they are read
	// again, since the seconds a page took change as jobs run. A language New job asked for
	// whose data is missing (`wanted`) is listed among the rows with its Download button, in view
	// and focused, rather than left to be typed again.
	import { onMount, tick } from 'svelte';
	import TermLink from './TermLink.svelte';
	import { modelDescription } from '#lib/catalogText.js';
	import type { OfflineModel } from '#lib/bindings/OfflineModel.js';
	import { describeError } from '#lib/errors.js';
	import { listNames, messages, readerOrder } from '#lib/i18n/index.js';
	import { languageLabel } from '#lib/languages.js';
	import { api } from '#lib/tauri.js';
	import {
		app,
		onGraphics,
		refreshOffline,
		sayFailure,
		secondsPerPage,
		toast
	} from '#lib/state.svelte.js';
	import LanguageDataPicker from './LanguageDataPicker.svelte';
	import ProgressBar from './ProgressBar.svelte';

	let {
		wanted = []
	}: {
		/** Languages whose data New job found missing, by code: offered at once. */
		wanted?: string[];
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
	/** Models downloaded on their own (Whisper). */
	const downloadable = $derived(local.filter((mod) => status(mod.id)));
	/** Cohere Transcribe 2 models, run through `transcribe-helper`. */
	const cohere = $derived(local.filter((mod) => cohereStatus(mod.id)));
	/** OCR vision models, each with its image encoder. */
	const ocr = $derived(local.filter((mod) => ocrStatus(mod.id)));
	/** Language models for analyses, each with its encoder. */
	const llm = $derived(local.filter((mod) => llmStatus(mod.id)));
	/** Engines built into the app, which need language data only (Tesseract). */
	const builtIn = $derived(local.filter((mod) => mod.provider === 'tesseract'));
	/** The model whose Download was just clicked, until the shell says it is downloading or the
	 *  download ends: its row says so at once and no second download can be started meanwhile. */
	let starting = $state<string | null>(null);
	const downloading = $derived(
		starting !== null ||
			[
				...(app.offline?.models ?? []),
				...(app.offline?.cohere_models ?? []),
				...(app.offline?.diarisation_models ?? []),
				...(app.offline?.language_data ?? []),
				...(app.offline?.ocr_models ?? []),
				...(app.offline?.llm_models ?? []),
				...(app.offline?.embedding_models ?? [])
			].some((s) => s.downloading)
	);
	const noCohereEngine = $derived(app.offline !== null && !app.offline.cohere_engine);
	const noOcrEngine = $derived(app.offline !== null && !app.offline.ocr_engine);
	const noLlmEngine = $derived(app.offline !== null && !app.offline.llm_engine);
	/** Offline speaker labelling shared by Whisper and Cohere Transcribe 2. */
	const diarisation = $derived(app.offline?.diarisation_models ?? []);
	/** The search by meaning's model, listed by the app rather than the model list. */
	const embedding = $derived(app.offline?.embedding_models ?? []);
	const noEmbeddingEngine = $derived(app.offline !== null && !app.offline.embedding_engine);
	/** How long a page took with an OCR model on this computer, in words. */
	function ocrSpeed(id: string): string {
		const seconds = secondsPerPage(id);
		return seconds ? m.settings.ocrSpeed(seconds, onGraphics(id)) : m.settings.ocrNotTimed;
	}
	/** The graphics processor in use for the offline engines on Windows and Linux (the one chosen
	 *  when it is there, else Kalamu's own), offered as a choice. */
	const graphics = $derived(app.offline?.ocr_graphics_processor ?? null);
	/** The usable graphics processors, best first: a choice among them only when there are two.
	 *  Two identical cards share a name, which chooses the first: listed once. */
	const devices = $derived([...new Set(app.offline?.graphics_processors ?? [])]);
	/** The device chosen, or `''` for Kalamu's own choice, as it is when the name stored is no
	 *  longer among those found. */
	const chosenDevice = $derived.by(() => {
		const name = app.settings?.graphics_processor ?? null;
		return name !== null && devices.includes(name) ? name : '';
	});

	/** Another device chosen: saved as the checkbox is, the checkbox's name following it. */
	function chooseDevice(name: string) {
		if (!app.settings) return;
		app.settings.graphics_processor = name === '' ? null : name;
		void useGraphics();
	}

	/** Saved, then the status read again: the speeds shown follow the device. */
	async function useGraphics() {
		if (!app.settings) return;
		try {
			await api.saveSettings($state.snapshot(app.settings));
		} catch (e) {
			toast(describeError(e, m), { kind: 'error' });
		} finally {
			await reread();
		}
	}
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
	/** Downloaded or downloading, or asked for by New job: listed as rows. */
	const languagesKept = $derived(
		languageData.filter(({ s }) => s.installed || s.downloading || s.id === starting || isWanted(s))
	);
	/** The others, found by name. */
	const languagesOffered = $derived(
		languageData
			.filter(({ s }) => !s.installed && !s.downloading && s.id !== starting && !isWanted(s))
			.map(({ s, name }) => ({ id: s.id, name, bytes: Number(s.bytes) }))
	);

	let poll: ReturnType<typeof setInterval> | null = null;
	$effect(() => {
		if (downloading && !poll) {
			poll = setInterval(() => void reread(), 500);
		} else if (!downloading && poll) {
			clearInterval(poll);
			poll = null;
		}
		return () => {
			if (poll) clearInterval(poll);
			poll = null;
		};
	});

	async function download(id: string) {
		if (downloading) return;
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
	<div class="model" data-wanted={asked || undefined}>
		<div class="name">
			<strong>{name}</strong>
			<span class="muted small">{m.settings.size(Number(s?.bytes ?? 0))}</span>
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
					onclick={() => download(id)}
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
	{#if downloadable.length > 0}
		<h3>{m.settings.whisperTitle}</h3>
		<p class="muted small">{m.settings.offlineHint}</p>
		{#if missingCpu}
			<p class="warning small">
				{m.settings.offlineCpu(app.offline?.missing_cpu.join(', ') ?? '')}
			</p>
		{/if}
		{#each downloadable as mod (mod.id)}
			{@render row(status(mod.id), mod.id, mod.name, modelDescription(mod), missingCpu)}
		{/each}
	{/if}
	{#if cohere.length > 0}
		<h3>{m.settings.cohereTitle}</h3>
		<p class="muted small">{m.settings.cohereHint}</p>
		{#if noCohereEngine}
			<p class="warning small">{m.settings.cohereNoEngine}</p>
		{:else if missingCpu}
			<p class="warning small">
				{m.settings.offlineCpu(app.offline?.missing_cpu.join(', ') ?? '')}
			</p>
		{/if}
		{#each cohere as mod (mod.id)}
			{@render row(
				cohereStatus(mod.id),
				mod.id,
				mod.name,
				modelDescription(mod),
				missingCpu || noCohereEngine
			)}
		{/each}
	{/if}
	{#if diarisation.length > 0}
		<h3>{m.settings.diarisationTitle}</h3>
		<p class="muted small">{m.settings.diarisationHint}</p>
		{#each diarisation as s (s.id)}
			{@render row(s, s.id, m.settings.diarisationName, m.settings.diarisationDescription, false)}
		{/each}
	{/if}
	{#if builtIn.length > 0 && languageData.length > 0}
		<h3>{m.settings.tesseractTitle}</h3>
		<p class="muted small">{m.settings.tesseractHint(app.offline?.tesseract_version ?? '')}</p>
		{#if !languagesKept.some(({ s }) => s.installed || s.downloading)}
			<p class="muted small">{m.settings.noLanguageData}</p>
		{/if}
		{#each languagesKept as { s, name } (s.id)}
			{@render row(s, s.id, name, isWanted(s) ? m.settings.askedByNewJob : '', false, isWanted(s))}
		{/each}
		{#if languagesOffered.length > 0}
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
	{#if ocr.length > 0}
		<h3>{m.settings.ocrTitle}</h3>
		<p class="muted small">{m.settings.ocrHint}</p>
		{#if noOcrEngine}
			<p class="warning small">{m.settings.ocrNoEngine}</p>
		{:else if missingCpu}
			<p class="warning small">
				{m.settings.ocrCpu(app.offline?.missing_cpu.join(', ') ?? '')}
			</p>
		{/if}
		{#if graphics && app.settings && !noOcrEngine && !missingCpu}
			<div class="graphics">
				<label class="inline small">
					<input
						type="checkbox"
						bind:checked={app.settings.ocr_graphics_processor}
						onchange={useGraphics}
					/>
					{m.settings.ocrGraphics(graphics)}
				</label>
				<p class="muted small">{m.settings.ocrGraphicsHint}</p>
				{#if devices.length > 1}
					<label class="field device">
						<span>{m.settings.graphicsDevice}</span>
						<select
							value={chosenDevice}
							disabled={!app.settings.ocr_graphics_processor}
							onchange={(e) => chooseDevice(e.currentTarget.value)}
							aria-describedby="graphics-device-hint"
						>
							<option value="">{m.settings.graphicsDeviceAuto(devices[0])}</option>
							{#each devices as name (name)}
								<option value={name}>{name}</option>
							{/each}
						</select>
					</label>
					<p class="muted small" id="graphics-device-hint">{m.settings.graphicsDeviceHint}</p>
				{/if}
			</div>
		{/if}
		{#each ocr as mod (mod.id)}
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
	{#if llm.length > 0}
		<h3>{m.settings.llmTitle}</h3>
		<p class="muted small">{m.settings.llmHint}</p>
		{#if noLlmEngine}
			<p class="warning small">{m.settings.llmNoEngine}</p>
		{:else if missingCpu}
			<p class="warning small">
				{m.settings.llmCpu(app.offline?.missing_cpu.join(', ') ?? '')}
			</p>
		{/if}
		{#each llm as mod (mod.id)}
			{@render row(
				llmStatus(mod.id),
				mod.id,
				mod.name,
				modelDescription(mod),
				missingCpu || noLlmEngine
			)}
		{/each}
	{/if}
	{#if embedding.length > 0}
		<h3>{m.settings.embeddingTitle}</h3>
		<p class="muted small">{m.settings.embeddingHint}</p>
		{#if noEmbeddingEngine}
			<p class="warning small">{m.settings.embeddingNoEngine}</p>
		{:else if missingCpu}
			<p class="warning small">
				{m.settings.embeddingCpu(app.offline?.missing_cpu.join(', ') ?? '')}
			</p>
		{/if}
		{#each embedding as s (s.id)}
			{@render row(
				s,
				s.id,
				m.settings.embeddingName,
				m.settings.embeddingDescription,
				missingCpu || noEmbeddingEngine
			)}
		{/each}
	{/if}
</section>

<style>
	.block {
		padding: var(--space-4) 0 var(--space-5);
		display: grid;
		gap: var(--space-3);
	}
	/* Each engine after the first starts below a stronger line and well clear of the one before,
	   so a part such as Tesseract's language download reads as the engine's above it. */
	h3 {
		font-size: var(--type-md);
		margin-top: var(--space-5);
		padding-top: var(--space-5);
		border-top: 2px solid var(--line-strong);
	}
	h3:first-of-type {
		margin-top: var(--space-3);
		padding-top: 0;
		border-top: 0;
	}
	.small {
		font-size: var(--type-sm);
	}
	.graphics {
		display: grid;
		gap: var(--space-1);
	}
	/* Wide enough for a card's full name, as narrow as Settings' other choices otherwise. */
	.device {
		max-width: 24rem;
		margin-top: var(--space-2);
	}
	.inline {
		display: inline-flex;
		gap: var(--space-2);
		align-items: center;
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
	.actions {
		display: flex;
		gap: var(--space-2);
		align-items: center;
		flex-wrap: wrap;
	}
	.ok {
		color: var(--ok);
	}
	.warning {
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--warn-border);
		background: var(--warn-wash);
		border-radius: var(--radius-control);
	}
</style>
