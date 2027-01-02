<script lang="ts">
	// Import PAGE XML and ALTO XML (#699): files chosen or dropped, offline preview with counts,
	// metadata, reading order and format-loss notes, option to combine single-page XML files into
	// one ordered document, optional scan/PDF pairing, then one finished placed-extraction job.
	// No model is asked and nothing leaves this computer.
	import { onMount, tick } from 'svelte';
	import { Action } from '#lib/action.svelte.js';
	import { pickOcrXml } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { OcrXmlImportState, type OcrXmlFile } from '#lib/importOcrXml.svelte.js';
	import { openImported } from '#lib/importTranscripts.svelte.js';
	import { giveFocusBack } from '#lib/keys.js';
	import { offeredLanguages } from '#lib/languages.js';
	import { app, takeDrops, type FromProject } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import Dialog from './Dialog.svelte';
	import Icon from './Icon.svelte';
	import LanguagePicker from './LanguagePicker.svelte';
	import OcrXmlCard from './OcrXmlCard.svelte';
	import ScanChoice from './ScanChoice.svelte';

	let {
		paths = [],
		project,
		onclose
	}: {
		paths?: string[];
		project?: FromProject;
		onclose: (imported: boolean) => void;
	} = $props();
	const m = messages();
	const t = m.ocrXml;
	const id = $props.id();

	const asked = new OcrXmlImportState();
	let none = $state(false);
	let adder = $state<HTMLButtonElement | null>(null);
	const reading = new Action();
	const importing = new Action();
	const busy = $derived(reading.busy || importing.busy);

	async function add(given: string[]) {
		if (given.length === 0) return;
		none = false;
		await reading.run(
			() => asked.add(given),
			(found) => (none = found === 0)
		);
	}

	async function remove(file: OcrXmlFile) {
		const at = asked.files.indexOf(file);
		asked.remove(file);
		await tick();
		const others = adder?.closest('.dialog')?.querySelectorAll('[data-take-out]') ?? [];
		giveFocusBack(others[Math.min(at, others.length - 1)] ?? adder, null);
	}

	async function run() {
		const count = asked.documentCount;
		await importing.run(
			() => asked.import(project),
			(job) => {
				onclose(true);
				if (!project) openImported(job);
				toast(
					t.imported(count),
					project ? { action: { label: t.see, run: () => openImported(job) } } : {}
				);
			}
		);
	}

	onMount(() => {
		void add(paths);
		return takeDrops(t.dropHere, (dropped) => void add(dropped));
	});
</script>

<Dialog
	labelledby="import-ocr-title"
	size="wide"
	onescape={importing.busy ? undefined : () => onclose(false)}
>
	<h2 id="import-ocr-title">{t.title}</h2>
	<p class="muted">{t.lede}</p>

	{#if asked.canCombine}
		<div class="combine">
			<label class="inline">
				<input type="checkbox" bind:checked={asked.combine} disabled={busy} />
				{t.combine}
			</label>
			{#if asked.combining}
				<p class="hint">{t.combineHint(asked.ready.length)}</p>
			{/if}
		</div>
	{/if}

	{#each asked.files as file, i (file)}
		<OcrXmlCard
			{file}
			{busy}
			showScan={!asked.combining}
			reorder={asked.combining
				? {
						canUp: i > 0,
						canDown: i < asked.files.length - 1,
						onup: () => asked.move(i, -1),
						ondown: () => asked.move(i, 1)
					}
				: undefined}
			onpair={(scanPaths) => void reading.run(() => file.pair(scanPaths))}
			onremove={() => void remove(file)}
		/>
	{/each}
	{#if reading.busy}<p class="muted" role="status">{t.looking}</p>{/if}
	{#if reading.error}<p class="chip danger" role="alert">{reading.error}</p>{/if}
	{#if none}<p role="status">{t.noneFound}</p>{/if}

	<div class="row">
		<button
			bind:this={adder}
			type="button"
			class={['btn', { primary: asked.files.length === 0, sm: asked.files.length > 0 }]}
			disabled={busy}
			onclick={async () => add(await pickOcrXml())}
		>
			<Icon name="plus" size={14} />{asked.files.length > 0 ? t.more : t.choose}
		</button>
		{#if asked.files.length === 0}<span class="muted">{t.drop}</span>{/if}
	</div>

	{#if asked.combining}
		<div class="combined-scan" role="group" aria-labelledby="{id}-scan">
			<h3 id="{id}-scan">{t.scan}</h3>
			<ScanChoice
				file={asked.docName.trim() || asked.firstName}
				scan={asked.combinedScan}
				beside={asked.combinedBeside}
				{busy}
				onpair={(scanPaths) => void reading.run(() => asked.pairCombined(scanPaths))}
				onunpair={() => (asked.combinedScan = null)}
			/>
		</div>
	{/if}

	{#if asked.ready.length > 0}
		<div class="field" role="group" aria-labelledby="{id}-languages">
			<span id="{id}-languages">{t.languages}</span>
			{#if app.catalog}
				<LanguagePicker
					bind:selected={asked.languages}
					offered={offeredLanguages(app.catalog, [])}
				/>
			{/if}
			<small>{t.languagesHint}</small>
		</div>
		{#if asked.combining}
			<label class="field">
				<span>{t.documentName}</span>
				<input type="text" placeholder={asked.firstName} bind:value={asked.docName} />
			</label>
		{/if}
		<label class="field">
			<span>{t.jobName}</span>
			<input
				type="text"
				placeholder={asked.combining && asked.docName.trim()
					? asked.docName.trim()
					: asked.firstName}
				bind:value={asked.name}
			/>
		</label>
	{/if}
	{#if importing.error}<p class="chip danger" role="alert">{importing.error}</p>{/if}
	{#if asked.ready.length > 0 && asked.ready.length < asked.files.length}
		<p class="hint">{t.leftOut(asked.files.length - asked.ready.length)}</p>
	{/if}

	<div class="actions end bottom">
		<button
			type="button"
			class="btn ghost"
			disabled={importing.busy}
			onclick={() => onclose(false)}
		>
			{m.common.cancel}
		</button>
		{#if asked.files.length > 0}
			<button
				type="button"
				class="btn primary"
				disabled={busy || asked.ready.length === 0}
				onclick={() => void run()}
			>
				{importing.busy ? t.importing : t.import(asked.documentCount)}
			</button>
		{/if}
	</div>
</Dialog>

<style>
	.combine,
	.combined-scan {
		display: grid;
		gap: var(--space-1);
		padding-top: var(--space-3);
		border-top: 1px solid var(--line);
	}
	.combined-scan h3 {
		margin: 0;
		font-size: var(--type-xs);
		font-weight: 600;
		color: var(--text-secondary);
	}
	.bottom {
		position: sticky;
		bottom: calc(-1 * var(--space-5));
		margin: 0 calc(-1 * var(--space-5)) calc(-1 * var(--space-5));
		padding: var(--space-3) var(--space-5) var(--space-5);
		border-top: 1px solid var(--line);
		background: var(--surface-2);
	}
</style>
