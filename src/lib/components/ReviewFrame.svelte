<script lang="ts">
	// The frame every review shares. The masthead: back to where the review was opened from,
	// the job and the file, the menu of pages,
	// the actions and "mark as reviewed". Below it the source (a scan on its lightbox with zoom, a
	// text file set as text, or a player; over a scan, the regions where the review offers them,
	// with their switch, their card and the researcher's own drawn and adjusted), the text or
	// answers beside it, and a third pane while a
	// compared text is open, with handles on the boundaries; the strip of pages at the foot. In a
	// narrow window the panes stack. Ctrl Enter marks the piece reviewed; Page Up and Page Down,
	// or Alt and the arrows, turn the pages, except that Page Up and Page Down scroll a pane
	// focused to be scrolled; Ctrl F opens the search, under the masthead. The masthead keeps
	// one row as the window narrows (`fitRow`): the job's name over the file's, then the
	// shortcut and the labels of the buttons with an icon leave the eye, kept in their names.
	// On a Mac ⌘ takes Ctrl's place, as in every shortcut (`platform.ts`). The panes scroll
	// from the keyboard in every webview (`scrollableByKeys`). Its keys are on the document, so they come before the
	// window's own: Alt and the arrows turn pages here, not go back.
	import { tick, type Snippet } from 'svelte';
	import Icon from './Icon.svelte';
	import QueueBanner from './QueueBanner.svelte';
	import StepBanner from './StepBanner.svelte';
	import RegionLayer from './RegionLayer.svelte';
	import RegionNote from './RegionNote.svelte';
	import RegionReading from './RegionReading.svelte';
	import RegionTools from './RegionTools.svelte';
	import ReportLink from './ReportLink.svelte';
	import SourcePane from './SourcePane.svelte';
	import Splitter from './Splitter.svelte';
	import type { PagePreview } from '#lib/bindings/PagePreview.js';
	import { messages } from '#lib/i18n/index.js';
	import { FIELDS, pageKeysStay, scrollableByKeys } from '#lib/keys.js';
	import { backShortcut, primary, shortcut } from '#lib/platform.js';
	import type { Rotation } from '#lib/pdf.js';
	import type { Regions } from '#lib/regions.svelte.js';
	import { columns, layout } from '#lib/review.svelte.js';
	import { back, canGoBack, returnTo } from '#lib/nav.svelte.js';
	import { shortcutsHeld } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { describeError } from '#lib/errors.js';
	import { fitRow } from '#lib/fitRow.js';
	import { baseName } from '#lib/paths.js';
	import { api } from '#lib/tauri.js';

	let {
		jobId,
		sourceId,
		jobName,
		fileName,
		error,
		pager,
		actions,
		search,
		searching = $bindable(false),
		reviewed = null,
		onreviewed,
		onstep,
		source,
		piece = null,
		original = null,
		paging = null,
		preview = null,
		text = null,
		find = '',
		found = false,
		span = null,
		player,
		switchable = null,
		regions,
		regionPage = null,
		witness,
		label,
		tools,
		children,
		foot,
		panel,
		textPane = $bindable(null),
		third,
		thirdLabel = '',
		thirdBar,
		thirdPane = $bindable(null),
		strip
	}: {
		jobId: string;
		sourceId: string;
		jobName: string | null;
		fileName: string;
		error: string | null;
		/** The menu of pages, in the masthead. */
		pager?: Snippet;
		/** The masthead's actions, before "mark as reviewed". */
		actions?: Snippet;
		/** The search, under the masthead while it is open. */
		search?: Snippet;
		searching?: boolean;
		/** Whether the piece is reviewed; null where it cannot be marked (while correcting). */
		reviewed?: boolean | null;
		onreviewed?: () => void;
		/** Turns the page, by one forwards or backwards. */
		onstep?: (delta: number) => void;
		/** How the source is shown: a page of a scan, a text file's text, or a player. */
		source: 'scan' | 'text' | 'player';
		/** The piece shown, after "Source" over it. */
		piece?: string | null;
		/** For a page of a document of images, its original file, opened from the masthead. */
		original?: string | null;
		/** Buttons to turn the scan's pages over it, where there is no strip. */
		paging?: { at: number; count: number } | null;
		preview?: PagePreview | null;
		text?: string | null;
		/** Words to find in a text file, marked where they occur. */
		find?: string;
		/** Whether those words are a search's rather than a name pointed at. */
		found?: boolean;
		/** A passage of a text file shown where it stands (a quotation), in UTF-16 units. */
		span?: { start: number; end: number } | null;
		player?: Snippet;
		/** A PDF whose text was read: the source pane switches between its page and that text. */
		switchable?: { onswitch: () => void } | null;
		/** The regions over a scan, offered with their switch in the source pane's bar. */
		regions?: Regions;
		/** In the text review, the text beside the scan and what reads it again: a region read
		 * again can then replace its words there. */
		regionPage?: { text: string; refresh: () => Promise<unknown> } | null;
		/** Whose text or answers lead, over them. */
		witness: { label: string; siglum?: string | null; note?: string | null; corrected: boolean };
		/** What the text pane holds, for screen readers. */
		label: string;
		/** The text pane's tools, at the end of its bar. */
		tools?: Snippet;
		children: Snippet;
		/** One line under the text: model, cost, scores. */
		foot?: Snippet;
		/** A panel under the text, scrolling on its own. */
		panel?: Snippet;
		textPane?: HTMLElement | null;
		/** A third pane: given only while it is open. */
		third?: Snippet;
		thirdLabel?: string;
		thirdBar?: Snippet;
		thirdPane?: HTMLElement | null;
		strip?: Snippet;
	} = $props();
	const m = messages();

	let width = $state(0);
	const comparing = $derived(third !== undefined);
	const cuts = $derived(layout.cuts(comparing));

	let findRow = $state<HTMLElement | null>(null);

	/** Opens the search, or brings the focus back to it, its words selected. */
	async function openSearch() {
		searching = true;
		await tick();
		const input = findRow?.querySelector('input');
		input?.focus();
		input?.select();
	}

	function onkeydown(e: KeyboardEvent) {
		if (shortcutsHeld()) return;
		if (primary(e) && e.key.toLowerCase() === 'f' && search) {
			e.preventDefault();
			void openSearch();
			return;
		}
		if (primary(e) && e.key === 'Enter') {
			if (reviewed === null || !onreviewed) return;
			e.preventDefault();
			onreviewed();
			return;
		}
		if ((e.target as HTMLElement).closest(FIELDS)) return;
		const paging = e.key === 'PageDown' || e.key === 'PageUp';
		if (paging && pageKeysStay(e.target)) return;
		const delta =
			e.key === 'PageDown' || (e.altKey && e.key === 'ArrowRight')
				? 1
				: e.key === 'PageUp' || (e.altKey && e.key === 'ArrowLeft')
					? -1
					: 0;
		if (delta !== 0 && onstep) {
			e.preventDefault();
			onstep(delta);
		}
	}
</script>

<svelte:document {onkeydown} />

{#snippet regionTools()}{#if regions}<RegionTools {regions} />{/if}{/snippet}
{#snippet regionLayer(zoom: number, rotation: Rotation)}
	{#if regions?.shown}<RegionLayer {regions} {zoom} {rotation} />{/if}
{/snippet}
{#snippet regionNote()}{#if regions}<RegionNote {regions} />{/if}{/snippet}
{#if regions}<RegionReading {regions} {preview} page={regionPage} />{/if}

<div class="review">
	<header class="masthead" {@attach fitRow}>
		<div class="crumbs">
			{#if canGoBack()}
				{@const keys = backShortcut(true)}
				<button
					class="btn ghost icon sm go-back"
					aria-label={m.nav.back}
					title={keys ? `${m.nav.back} (${keys})` : m.nav.back}
					onclick={back}
				>
					<Icon name="back" size={14} />
				</button>
			{/if}
			<!-- The job's name over the file's, so neither takes the other's room. -->
			<div class="names">
				<button
					class="back"
					onclick={() => returnTo({ name: 'jobs', jobId })}
					title={m.review.back}
					data-fit-title
				>
					{jobName ?? m.review.title}
				</button>
				<h1 class="file mono" title={fileName} data-fit-title>{fileName}</h1>
			</div>
		</div>
		{#if pager}<div class="pager">{@render pager()}</div>{/if}
		<div class="actions">
			<ReportLink iconOnly />
			{#if original}
				{@const file = original}
				<button
					class="btn ghost sm original"
					title={m.review.originalHint}
					onclick={() =>
						api
							.openOriginal(jobId, file)
							.catch((e) => toast(describeError(e, m), { kind: 'error' }))}
				>
					<Icon name="folder" size={14} /><span class="mono label">
						{m.review.originalFile(baseName(file))}
					</span>
				</button>
			{/if}
			{#if search}
				<button
					class="btn icon toggle"
					aria-pressed={searching}
					aria-label={m.review.search}
					title="{m.review.search} ({shortcut(m.review.searchShortcut)})"
					onclick={() => (searching ? (searching = false) : openSearch())}
				>
					<Icon name="search" size={14} />
				</button>
			{/if}
			{@render actions?.()}
			{#if reviewed !== null && onreviewed}
				{#if reviewed}
					<button
						class="btn"
						aria-pressed="true"
						title="{m.review.markNotReviewed} ({shortcut(m.review.reviewedShortcut)})"
						onclick={onreviewed}
					>
						<Icon name="check" size={14} />{m.review.reviewed}<span class="kbd">
							{shortcut(m.review.reviewedShortcut)}
						</span>
					</button>
				{:else}
					<button
						class="btn primary"
						aria-pressed="false"
						title="{m.review.markReviewed} ({shortcut(m.review.reviewedShortcut)})"
						onclick={onreviewed}
					>
						<Icon name="check" size={14} />{m.review.markReviewed}<span class="kbd">
							{shortcut(m.review.reviewedShortcut)}
						</span>
					</button>
				{/if}
			{/if}
		</div>
	</header>

	<StepBanner {jobId} inReview />
	<QueueBanner {jobId} />

	{#if search && searching}<div bind:this={findRow}>{@render search()}</div>{/if}

	{#if error}<p class="error" role="alert">{error}</p>{/if}

	<div class="work" class:comparing style:--columns={columns(cuts)} bind:clientWidth={width}>
		<SourcePane
			kind={source}
			{sourceId}
			{piece}
			{paging}
			{onstep}
			{preview}
			{text}
			{find}
			{found}
			{span}
			{player}
			{switchable}
			tools={regions ? regionTools : undefined}
			overlay={regions ? regionLayer : undefined}
			note={regions ? regionNote : undefined}
		/>

		<Splitter
			label={m.review.resizeSource}
			position={cuts[0]}
			onset={(p) => layout.move(0, p, width, comparing)}
			onreset={() => layout.reset(0, width, comparing)}
		/>

		<section class="pane text" aria-label={label}>
			<div class="pane-bar">
				<span class="witness">
					{#if witness.siglum}<i class="siglum">{witness.siglum}</i>{/if}
					<span class="mono">{witness.label}</span>
					{#if witness.note}<span class="muted">{witness.note}</span>{/if}
					{#if witness.corrected}<span class="chip hand">{m.review.corrected}</span>{/if}
				</span>
				{#if tools}<span class="tools">{@render tools()}</span>{/if}
			</div>
			<div class="page" bind:this={textPane} {@attach scrollableByKeys(label)}>
				{@render children()}
			</div>
			{#if foot}<div class="foot">{@render foot()}</div>{/if}
			{#if panel}<div class="panel">{@render panel()}</div>{/if}
		</section>

		{#if third}
			<Splitter
				label={m.review.resizeCompare}
				position={cuts[1]}
				onset={(p) => layout.move(1, p, width, true)}
				onreset={() => layout.reset(1, width, true)}
			/>
			<section class="pane third" aria-label={thirdLabel}>
				<div class="pane-bar">{@render thirdBar?.()}</div>
				<div class="page" bind:this={thirdPane} {@attach scrollableByKeys(thirdLabel)}>
					{@render third()}
				</div>
			</section>
		{/if}
	</div>

	{@render strip?.()}
</div>

<style>
	/* The masthead, a step's banner and the page strip keep their height; the work area takes
	   what is left, never less than 12rem: in a window too short for that (a small one at the
	   largest text size) the whole review scrolls rather than the bars covering each other. */
	.review {
		display: flex;
		flex-direction: column;
		height: 100%;
		min-height: 0;
		overflow-y: auto;
	}
	.review > :global(*) {
		flex-shrink: 0;
	}
	/* The crumbs take what the pager and the actions leave, never pushing them to a second
	   row themselves; `fitRow` makes room for the names, which are cut at their end only when
	   that is not enough. */
	.masthead .crumbs {
		flex: 1 1 0;
		align-items: center;
		flex-wrap: nowrap;
		gap: var(--space-2);
		min-width: 0;
	}
	.go-back {
		flex: none;
		margin-left: calc(-1 * var(--space-2));
	}
	.names {
		display: grid;
		justify-items: start;
		min-width: 0;
		line-height: 1.3;
	}
	.crumbs .back {
		display: block;
		max-width: 100%;
		font-size: var(--type-sm);
		font-weight: 600;
		color: var(--text-bright);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.crumbs .back:hover {
		text-decoration: underline;
		text-underline-offset: 0.2em;
	}
	.file {
		max-width: 100%;
		font-size: var(--type-sm);
		font-weight: 400;
		letter-spacing: 0;
		color: var(--text-secondary);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.pager {
		display: flex;
		gap: var(--space-1);
		align-items: center;
		flex: none;
	}
	.actions {
		flex: none;
		display: flex;
		justify-content: flex-end;
		gap: var(--space-2);
	}
	/* The steps of `fitRow`, each keeping the one before. 1: the shortcut beside "Mark as
	   reviewed" leaves the eye (its tooltip says it). 2: so do the labels of the buttons with an
	   icon, which keep it, and their tooltips; either stays in the button's name. 3: still too
	   narrow, the names take a row of their own above the buttons. The attribute is set by
	   `fitRow`, not in the markup: global, so that the rules are not pruned. */
	.masthead:global(:is([data-fit='1'], [data-fit='2'], [data-fit='3'])) .actions .kbd,
	.masthead:global(:is([data-fit='2'], [data-fit='3'])) .actions :global(.btn > .label) {
		position: absolute;
		width: 1px;
		height: 1px;
		margin: -1px;
		overflow: hidden;
		clip: rect(0, 0, 0, 0);
		white-space: nowrap;
	}
	.masthead:global(:is([data-fit='2'], [data-fit='3'])) .actions :global(.btn:has(> .label)) {
		width: var(--control-md);
		padding: 0;
	}
	.masthead:global([data-fit='3']) .crumbs {
		flex-basis: 100%;
	}
	.masthead:global([data-fit='3']) .actions {
		margin-left: auto;
	}
	/* Narrower than the smallest window, as the largest text size makes it: the buttons wrap
	   rather than push the primary one past the edge. */
	@media (max-width: 560px) {
		.actions {
			flex: 1 1 16rem;
			flex-wrap: wrap;
		}
	}
	/* A view that is on reads as pressed in, not as an action. */
	.toggle[aria-pressed='true'] {
		background: var(--wash);
		border-color: var(--control-line-hover);
	}
	.error {
		color: var(--danger-text);
		padding: var(--space-2) var(--space-5);
	}
	.work {
		--columns: minmax(0, 0.95fr) minmax(0, 1.05fr);
		flex: 1 1 0;
		min-height: 12rem;
		display: grid;
		grid-template-columns: var(--columns);
		position: relative;
	}
	.text {
		background: var(--paper);
	}
	.witness {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--type-xs);
		color: var(--text-secondary);
	}
	.tools {
		margin-left: auto;
		display: inline-flex;
		flex-wrap: wrap;
		justify-content: flex-end;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
	/* The text or answers being checked. */
	.page {
		position: relative;
		overflow: auto;
		min-height: 0;
		padding: var(--space-5) var(--space-6) var(--space-7);
	}
	.foot {
		display: flex;
		flex-wrap: wrap;
		justify-content: space-between;
		align-items: center;
		gap: var(--space-2) var(--space-4);
		min-height: 2.25rem;
		padding: var(--space-1) var(--space-4);
		border-top: 1px solid var(--line-soft);
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
	.panel {
		display: grid;
		gap: var(--space-1);
		max-height: 11rem;
		overflow: auto;
		padding: var(--space-3) var(--space-6);
		border-top: 1px solid var(--line);
		background: var(--surface-1);
	}
	.third {
		border-left: 1px solid var(--line);
		background: var(--paper);
	}
	/* A narrow window: the panes stack, at fixed shares, with no handles between them. The text
	   keeps room enough to read and correct in, and a scan room enough to see the page around
	   its zoom bar below its own bar, never a strip (#388: 60 pt at 640 pt wide and 150 %); when
	   both do not fit, the panes scroll together above the page strip. In a window too short
	   even for the scan and a few lines of text, the work area keeps that much and the whole
	   review scrolls, its bars with it. */
	@media (max-width: 1000px) {
		.work {
			/* The least the source pane takes (`SourcePane.svelte`), its row sized from it. */
			--source-least: min(16rem, 26vh);
			--scan-least: 10rem;
			grid-template-columns: 1fr;
			grid-template-rows: minmax(auto, 42vh) minmax(16rem, 1fr);
			min-height: calc(var(--scan-least) + 8rem);
			overflow-y: auto;
		}
		.work.comparing {
			--source-least: min(14rem, 22vh);
			grid-template-rows: minmax(auto, 34vh) minmax(16rem, 1fr) minmax(12rem, 1fr);
		}
		.work :global(.splitter) {
			display: none;
		}
		.third {
			border-left: 0;
			border-top: 1px solid var(--line);
		}
	}
	@media (max-width: 820px) {
		.page {
			padding: var(--space-4) var(--space-4) var(--space-6);
		}
		.panel {
			padding: var(--space-3) var(--space-4);
		}
	}
</style>
