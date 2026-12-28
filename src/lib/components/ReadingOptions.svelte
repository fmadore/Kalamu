<script lang="ts">
	// New job's reading options, where the engine says they apply: whether the text keeps the
	// page's line breaks, how many pages of a PDF go in one call, and for records whether each
	// page is read with the page before (#54), with what that adds to the price.
	import ChoiceStrip from './ChoiceStrip.svelte';
	import type { LineBreaks } from '#lib/bindings/LineBreaks.js';
	import type { ModelInfo } from '#lib/bindings/ModelInfo.js';
	import type { Pace } from '#lib/bindings/Pace.js';
	import type { SourceFile } from '#lib/bindings/SourceFile.js';
	import { formatUsd, listNames, messages } from '#lib/i18n/index.js';
	import type { Together } from '#lib/newJob.js';

	let {
		lineBreaks = $bindable(),
		together = $bindable(),
		togetherPages = $bindable(),
		pageBefore = $bindable(false),
		records = false,
		bibliography = false,
		pageBeforeCost = null,
		withPage = $bindable(false),
		withPageOffered = false,
		linesApply,
		pagesTogether,
		models,
		noPrompt,
		pace,
		sources
	}: {
		lineBreaks: LineBreaks;
		/** How many pages of a PDF go in one call: one, several, or as many as fit. */
		together: Together;
		togetherPages: number;
		/** The task keeps or joins line breaks, as the engine says. */
		linesApply: boolean;
		/** The task can send several pages in one call, as the engine says. */
		pagesTogether: boolean;
		/** The chosen models. */
		models: (ModelInfo | undefined)[];
		/** Distinct names of the chosen models that take no prompt. */
		noPrompt: string[];
		/** The pace chosen. */
		pace: Pace;
		/** The sources as the job reads them. */
		sources: SourceFile[];
		/** Records read with the page before, in every set-up. */
		pageBefore?: boolean;
		/** Every set-up's analysis is records, which alone reads with the page before. */
		records?: boolean;
		/** Those records are the works publications cite, never read without the page before. */
		bibliography?: boolean;
		/** What the page before adds, as the estimate prices it; none until it is ticked. */
		pageBeforeCost?: { tokens: number; usd: number | null } | null;
		/** Text correction sent *with the page* (#262). */
		withPage?: boolean;
		/** Sources have scan/PDF pages and a chosen model reads images. */
		withPageOffered?: boolean;
	} = $props();
	const m = messages();

	const togetherOptions = (['one', 'several', 'whole'] as const).map((value) => ({
		value,
		label: m.newJob.together[value],
		hint: m.newJob.together[`${value}_hint`]
	}));
	const lineOptions = (['running_text', 'as_on_page'] as const).map((value) => ({
		value,
		label: m.newJob.lines[value],
		hint: m.newJob.lines[`${value}_hint`]
	}));
</script>

{#if linesApply}
	<section class="step block" aria-labelledby="lines-title">
		<h2 id="lines-title">{m.newJob.linesTitle}</h2>
		{#if noPrompt.length === models.length}
			<p class="hint">{m.newJob.linesNoPromptAll(listNames(noPrompt))}</p>
		{:else}
			<ChoiceStrip bind:value={lineBreaks} options={lineOptions} />
			{#if noPrompt.length > 0}
				<p class="hint">{m.newJob.linesNoPromptSome(listNames(noPrompt))}</p>
			{/if}
		{/if}
	</section>
{/if}

{#if pagesTogether}
	<section class="step block" aria-labelledby="together-title">
		<h2 id="together-title">{m.newJob.together.title}</h2>
		<ChoiceStrip bind:value={together} options={togetherOptions} />
		{#if together === 'several'}
			<label class="field pages">
				<span>{m.newJob.together.pages}</span>
				<input type="number" min="2" max="100" bind:value={togetherPages} />
			</label>
		{/if}
		{#if together !== 'one'}
			<p class="hint">{m.newJob.together.safety}</p>
			{#if pace === 'economy'}
				<p class="hint">{m.newJob.together.economy}</p>
			{/if}
			{#if sources.some((s) => s.kind !== 'pdf' || s.split_spreads)}
				<p class="hint">{m.newJob.together.alone}</p>
			{/if}
			{#if noPrompt.length > 0}
				<p class="hint">{m.newJob.together.noPrompt(listNames(noPrompt))}</p>
			{/if}
		{/if}
	</section>
{/if}

{#if records}
	<section class="step block" aria-labelledby="page-before-title">
		<h2 id="page-before-title">{m.pageBefore.title}</h2>
		{#if bibliography}
			<p class="hint">{m.pageBefore.bibliography}</p>
		{:else}
			<label class="inline">
				<input type="checkbox" bind:checked={pageBefore} />
				{m.pageBefore.label}
			</label>
			<p class="hint">{m.pageBefore.hint}</p>
		{/if}
		{#if (pageBefore || bibliography) && pageBeforeCost}
			<p class="hint" role="status">
				{m.pageBefore.cost(
					String(pageBeforeCost.tokens),
					pageBeforeCost.usd !== null ? formatUsd(pageBeforeCost.usd) : null
				)}
			</p>
		{/if}
	</section>
{/if}

{#if withPageOffered}
	<section class="step block" aria-labelledby="with-page-title">
		<h2 id="with-page-title">{m.newJob.withPageTitle}</h2>
		<label class="inline">
			<input type="checkbox" bind:checked={withPage} />
			{m.newJob.withPageLabel}
		</label>
		<p class="hint">{m.newJob.withPageHint}</p>
	</section>
{/if}

<style>
	/* A page count, not a sentence: as wide as a few digits. */
	.field.pages {
		max-width: 10rem;
	}
	.hint {
		max-width: 60ch;
	}
</style>
