<script lang="ts">
	// The source pane for an unpaired imported PAGE/ALTO XML extraction (#699): scan pairing
	// controls at the top, current page metadata (dimensions, counts, source XML, expected scan),
	// and the page's imported regions in reading order so selecting one finds its text on the right.
	import ScanChoice from './ScanChoice.svelte';
	import type { SourceFile } from '#lib/bindings/SourceFile.js';
	import { messages } from '#lib/i18n/index.js';
	import type { Regions } from '#lib/regions.svelte.js';
	import type { Scans } from '#lib/scans.svelte.js';
	import { onOneLine } from '#lib/tableTags.js';

	let {
		source,
		index,
		scans,
		regions
	}: {
		source: SourceFile;
		index: number;
		scans: Scans;
		regions: Regions;
	} = $props();
	const m = messages();
	const t = m.ocrXml;

	const imported = $derived(source.imported_ocr);
	const page = $derived(imported?.pages[index]);
	const blocks = $derived(regions.page?.blocks ?? []);
	const chosenIndex = $derived(regions.chosen?.level === 'blocks' ? regions.chosen.index : -1);
</script>

<div class="imported-ocr">
	{#if scans.ready}
		<ScanChoice
			file={source.file_name}
			scan={scans.of(source.id)}
			none={t.noneHere}
			busy={scans.action.busy}
			onpair={(paths) => void scans.pair(source.id, paths)}
			onunpair={() => scans.unpair(source.id)}
		/>
	{/if}
	{#if scans.action.error}
		<p class="error" role="alert">{scans.action.error}</p>
	{/if}

	{#if page}
		<div class="page-info">
			<p class="mono small">{t.pageMeta(page.width, page.height, page.regions, page.lines)}</p>
			{#if page.source_file && page.source_file !== source.file_name}
				<p class="hint">{t.pageFile(page.source_file)}</p>
			{/if}
			{#if page.image_filename}
				<p class="hint">{t.expectedScan(page.image_filename)}</p>
			{/if}
		</div>
	{/if}

	{#if blocks.length > 0}
		<div class="rest">
			<p class="hint">{t.regionsHint}</p>
			<ol class="region-list">
				{#each blocks as block, i (i)}
					<li>
						<button
							type="button"
							class={['block-item', { active: chosenIndex === i }]}
							aria-pressed={chosenIndex === i}
							onclick={() => regions.choose('blocks', i)}
						>
							<span class="mono num">{i + 1}</span>
							<span class="words" dir="auto">{onOneLine(block.text)}</span>
						</button>
					</li>
				{/each}
			</ol>
		</div>
	{/if}
</div>

<style>
	.imported-ocr {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
		height: 100%;
		min-height: 0;
	}
	.page-info {
		display: grid;
		gap: var(--space-1);
		padding-top: var(--space-2);
		border-top: 1px solid var(--line);
	}
	.rest {
		display: grid;
		grid-template-rows: auto minmax(0, 1fr);
		gap: var(--space-2);
		flex: 1 1 0;
		min-height: 0;
	}
	.region-list {
		overflow: auto;
		display: grid;
		align-content: start;
		gap: var(--space-1);
	}
	.block-item {
		display: flex;
		align-items: baseline;
		gap: var(--space-2);
		width: 100%;
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--line);
		border-radius: var(--radius-control);
		background: var(--surface-2);
		color: var(--text-body);
		text-align: left;
		font-size: var(--type-sm);
		cursor: pointer;
	}
	.block-item:hover {
		background: var(--surface-3);
	}
	.block-item.active {
		border-color: var(--accent);
		background: var(--marker);
		color: var(--on-marker);
	}
	.num {
		flex: none;
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
	.block-item.active .num {
		color: inherit;
	}
	.words {
		flex: 1;
		min-width: 0;
		overflow-wrap: anywhere;
	}
</style>
