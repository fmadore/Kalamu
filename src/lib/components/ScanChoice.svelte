<script lang="ts">
	// The scan or PDF an imported PAGE/ALTO XML extraction is paired with (#699): which file(s),
	// how many pages, any page-count or aspect-ratio doubts against the XML, and controls to pair,
	// replace, or unpair. Used in the import dialog, on the job's page, and in the review.
	import { tick } from 'svelte';
	import type { ScanLook } from '#lib/bindings/ScanLook.js';
	import { pickScans } from '#lib/dialogs.js';
	import { scanDoubtText } from '#lib/fileNotes.js';
	import { messages } from '#lib/i18n/index.js';
	import { giveFocusBack } from '#lib/keys.js';
	import Icon from './Icon.svelte';

	let {
		file,
		scan,
		beside,
		none,
		busy = false,
		onpair,
		onunpair
	}: {
		/** The XML file's or document's name: which extraction each button is for. */
		file: string;
		scan: ScanLook | null;
		/** A scan or PDF found beside the XML, offered in the import dialog. */
		beside?: ScanLook;
		/** Text shown while nothing is paired, in place of the longer import hint. */
		none?: string;
		busy?: boolean;
		onpair: (paths: string[]) => void;
		onunpair: () => unknown;
	} = $props();
	const m = messages();
	const t = m.ocrXml;

	/** The scan found beside the XML while not yet paired: offered with any doubts. */
	const offered = $derived(scan ? undefined : beside);
	const doubtful = $derived(scan ?? offered);
	const doubts = $derived(doubtful?.doubts ?? []);

	let box = $state<HTMLElement | null>(null);

	async function choose() {
		const paths = await pickScans();
		if (paths.length > 0) onpair(paths);
	}

	async function takeAway() {
		await onunpair();
		await tick();
		giveFocusBack(box?.querySelector('button') ?? null, null);
	}
</script>

<div class="scan-choice" bind:this={box}>
	{#if scan}
		<p class="which">
			<Icon name="file" size={14} />
			<span class="path">{scan.file_name}</span>
			{#if scan.page_count}
				<span class="muted">{t.scanPages(scan.page_count)}</span>
			{/if}
		</p>
		{#if beside && scan.paths.length === beside.paths.length && scan.paths.every((p, i) => p === beside.paths[i])}
			<p class="hint">{t.beside}</p>
		{/if}
	{:else}
		<p class={['hint', { alone: !none }]}>{none ?? t.noScan}</p>
	{/if}
	{#each doubts as doubt, i (i)}
		<p class={doubt.kind === 'unmeasured' ? 'hint' : 'notice slim'}>
			<span>
				{offered && i === 0
					? `${t.liesBeside(offered.file_name)} ${scanDoubtText(doubt, m)}`
					: scanDoubtText(doubt, m)}
			</span>
		</p>
	{/each}
	<div class="actions">
		{#if offered}
			<button type="button" class="btn sm" disabled={busy} onclick={() => onpair(offered.paths)}>
				{t.pairThis}
			</button>
		{/if}
		<button
			type="button"
			class="btn sm"
			aria-label={scan ? t.pairOtherFor(file) : t.pairFor(file)}
			disabled={busy}
			onclick={() => void choose()}
		>
			{scan ? t.pairOther : t.pair}
		</button>
		{#if scan}
			<button
				type="button"
				class="btn ghost sm"
				aria-label={t.unpairFor(scan.file_name, file)}
				disabled={busy}
				onclick={() => void takeAway()}
			>
				{t.unpair}
			</button>
		{/if}
	</div>
</div>

<style>
	.scan-choice {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-4);
	}
	.scan-choice > .notice,
	.scan-choice > .alone {
		flex-basis: 100%;
	}
	.which {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1) var(--space-2);
		min-width: 0;
		font-size: var(--type-sm);
	}
</style>
