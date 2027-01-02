<script lang="ts">
	// One PAGE XML or ALTO XML file in the import dialog (#699): pre-import preview (format,
	// schema, counts, creator, reading order, script/RTL, first/last lines, format-loss notes,
	// optional per-file scan pairing), or element/line refusal details.
	import { describeError } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import type { OcrXmlFile } from '#lib/importOcrXml.svelte.js';
	import Icon from './Icon.svelte';
	import ScanChoice from './ScanChoice.svelte';

	let {
		file,
		busy,
		showScan = true,
		reorder,
		onpair,
		onremove
	}: {
		file: OcrXmlFile;
		busy: boolean;
		showScan?: boolean;
		reorder?: {
			canUp: boolean;
			canDown: boolean;
			onup: () => void;
			ondown: () => void;
		};
		onpair: (paths: string[]) => void;
		onremove: () => void;
	} = $props();
	const m = messages();
	const t = m.ocrXml;
	const id = $props.id();

	const look = $derived(file.look);
	const preview = $derived(file.preview);

	const meta = $derived.by(() => {
		if (!preview) return '';
		const parts = [t.formats[preview.format]];
		if (preview.schema_version) parts.push(t.schema(preview.schema_version));
		parts.push(t.holds(preview.pages, preview.regions, preview.lines));
		return parts.join(' · ');
	});

	const details = $derived.by(() => {
		if (!preview) return '';
		const parts: string[] = [];
		if (preview.creator) parts.push(t.creator(preview.creator));
		parts.push(
			preview.reading_order === 'explicit' ? t.readingOrder.explicit : t.readingOrder.document
		);
		if (preview.script && preview.script !== 'other')
			parts.push(m.review.alphabets[preview.script]);
		if (preview.right_to_left) parts.push(t.rtl);
		return parts.join(' · ');
	});
</script>

<section aria-labelledby="{id}-name">
	<header>
		<div>
			<h3 id="{id}-name" class="path">{look.file_name}</h3>
			{#if preview}
				<p class="hint">{meta}</p>
				{#if details}<p class="hint">{details}</p>{/if}
			{/if}
		</div>
		<div class="head-controls">
			{#if reorder}
				<button
					type="button"
					class="btn ghost sm icon"
					aria-label={t.moveUp(look.file_name)}
					title={t.moveUp(look.file_name)}
					disabled={busy || !reorder.canUp}
					onclick={reorder.onup}
				>
					<Icon name="up" size={14} />
				</button>
				<button
					type="button"
					class="btn ghost sm icon"
					aria-label={t.moveDown(look.file_name)}
					title={t.moveDown(look.file_name)}
					disabled={busy || !reorder.canDown}
					onclick={reorder.ondown}
				>
					<Icon name="down" size={14} />
				</button>
			{/if}
			<button
				type="button"
				class="btn ghost sm icon"
				data-take-out
				aria-label={t.takeOut(look.file_name)}
				title={t.takeOut(look.file_name)}
				disabled={busy}
				onclick={onremove}
			>
				<Icon name="close" size={14} />
			</button>
		</div>
	</header>

	{#if preview}
		{#if preview.first_line}
			<div class="excerpt">
				<p class="sample">
					<span class="label">{t.first}</span>
					<span class="words" dir="auto">{preview.first_line}</span>
				</p>
				{#if preview.last_line && preview.last_line !== preview.first_line}
					<p class="sample">
						<span class="label">{t.last}</span>
						<span class="words" dir="auto">{preview.last_line}</span>
					</p>
				{/if}
			</div>
		{/if}
		{#if (preview.notes?.length ?? 0) > 0}
			<ul class="notes">
				{#each preview.notes ?? [] as note (note.about)}
					<li>
						{t.notes[note.about](note.count)}
						{#if (note.pages?.length ?? 0) > 0}
							<span class="muted">{t.notePages(note.pages!)}</span>
						{/if}
					</li>
				{/each}
			</ul>
		{/if}
		{#if showScan}
			<div class="part" role="group" aria-labelledby="{id}-scan">
				<h4 id="{id}-scan">{t.scan}</h4>
				<ScanChoice
					file={look.file_name}
					scan={file.scan}
					beside={look.scan}
					{busy}
					{onpair}
					onunpair={() => (file.scan = null)}
				/>
			</div>
		{/if}
	{:else}
		<p class="chip danger">{t.cannot}</p>
		{#if look.found.kind === 'refused'}
			<ul class="notes">
				<li>
					{t.refusedAt(look.found.line, look.found.element ?? null)}{m.common.colon}
					<code dir="ltr">{look.found.message}</code>
				</li>
			</ul>
			<p class="hint">{t.mend}</p>
		{:else if look.found.kind === 'unreadable'}
			<p>{describeError(look.found.reason, m)}</p>
		{/if}
	{/if}
</section>

<style>
	section,
	.part {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-2);
		justify-items: start;
		font-size: var(--type-sm);
	}
	section {
		gap: var(--space-3);
		padding-top: var(--space-4);
		border-top: 1px solid var(--line);
	}
	header {
		display: flex;
		align-items: start;
		justify-content: space-between;
		gap: var(--space-3);
		width: 100%;
	}
	.head-controls {
		display: flex;
		align-items: center;
		gap: var(--space-1);
		flex: none;
	}
	h4 {
		margin: 0;
		font-size: var(--type-xs);
		font-weight: 600;
		color: var(--text-secondary);
	}
	.excerpt {
		display: grid;
		gap: var(--space-1);
		width: 100%;
		padding: var(--space-2) var(--space-3);
		border-left: 2px solid var(--line-strong);
		background: var(--surface-1);
	}
	.sample {
		display: flex;
		align-items: baseline;
		gap: var(--space-3);
	}
	.label {
		flex: none;
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
	.words {
		flex: 1;
		min-width: 0;
		overflow-wrap: anywhere;
	}
	.notes {
		display: grid;
		gap: var(--space-1);
	}
	code {
		overflow-wrap: anywhere;
	}
</style>
