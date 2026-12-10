<script lang="ts">
	// New job's prompt step, after the model's: what the model is asked to do, chosen among the
	// task's prompts, each with what it does. A model that takes no prompt is said so. In a
	// comparison the models share one choice, unless the researcher chooses for each. Under *Does
	// it speak of my question?*, the researcher's question, one for every model that follows it.
	import PromptChoice from './PromptChoice.svelte';
	import TermLink from './TermLink.svelte';
	import { siglum } from '#lib/apparatus.js';
	import type { Catalog } from '#lib/bindings/Catalog.js';
	import type { Preset } from '#lib/bindings/Preset.js';
	import type { Task } from '#lib/bindings/Task.js';
	import { listNames, messages } from '#lib/i18n/index.js';
	import { acceptsPrompt, asksQuestion, type Draft, modelInfo } from '#lib/newJobModels.js';
	import { chooseForAll, promptTakers, promptWord, sharedPrompt } from '#lib/promptStep.js';

	let {
		drafts = $bindable(),
		catalog,
		task,
		presets
	}: {
		drafts: Draft[];
		catalog: Catalog;
		task: Task;
		presets: Preset[];
	} = $props();

	const m = messages();
	const t = m.newJob.promptStep;
	const title = $derived(t.title[promptWord(task)]);
	const takers = $derived(promptTakers(catalog, drafts));
	const shared = $derived(sharedPrompt(catalog, drafts));
	/** The models chosen that take no prompt, each named once. */
	const without = $derived([
		...new Set(
			drafts
				.map((d) => modelInfo(catalog, d))
				.filter((info) => !acceptsPrompt(info))
				.map((info) => info?.name ?? '')
		)
	]);
	/** Asked for: a choice for each model compared, though they share one. */
	let wanted = $state(false);
	/** One choice for each model compared: asked for, or their prompts already differ. */
	const separate = $derived(takers.length > 1 && (wanted || shared === undefined));
	const nameOf = (d: Draft) => d.label || modelInfo(catalog, d)?.name || d.model;

	/** The set-ups that follow the prompt asking for the researcher's question (#51). */
	const asking = $derived(drafts.filter((d) => asksQuestion(catalog, task, d)));
	/** The question, the same for each of them: what the first holds. */
	const question = $derived(asking[0]?.question ?? '');
	function ask(text: string) {
		for (const d of drafts) d.question = text;
	}

	/** Back to one choice: the first model's prompt for all. */
	function together() {
		const first = takers[0] === undefined ? undefined : drafts[takers[0]]?.presetId;
		if (first) chooseForAll(drafts, first);
		wanted = false;
	}
</script>

<section class="step block" aria-labelledby="prompt-title">
	<h2 id="prompt-title">{title}<TermLink term="prompt" /></h2>
	{#if takers.length === 0}
		<p class="none">{t.none(listNames(without), without.length)}</p>
	{:else}
		{#if without.length > 0}
			<p class="muted small">{t.some(listNames(without), without.length)}</p>
		{/if}
		<!-- One button, its words changing, so the focus stays on it as the choice splits or joins. -->
		{#if takers.length > 1}
			<p class="switch">
				{#if !separate}<span class="muted">{t.shared}</span>{/if}
				<button class="btn sm" onclick={() => (separate ? together() : (wanted = true))}>
					{separate ? t.together : t.separate}
				</button>
			</p>
		{/if}
		{#if separate}
			<div class="each">
				{#each takers as i (i)}
					{@const d = drafts[i]}
					<div class="setup">
						<p class="witness">
							<i class="siglum">{siglum(i)}</i>
							<span class="mono">{nameOf(d)}</span>
						</p>
						<PromptChoice
							{presets}
							{task}
							value={d.presetId}
							onchoose={(id) => (drafts[i].presetId = id)}
							name="prompt-{i}"
							label={t.forSetup(siglum(i), nameOf(d))}
							list
						/>
					</div>
				{/each}
			</div>
		{:else}
			<PromptChoice
				{presets}
				{task}
				value={shared ?? null}
				onchoose={(id) => chooseForAll(drafts, id)}
				name="prompt"
				labelledby="prompt-title"
			/>
		{/if}
		{#if asking.length > 0}
			<label class="field question">
				<span>{m.screening.question}</span>
				<textarea
					rows="3"
					value={question}
					oninput={(e) => ask(e.currentTarget.value)}
					placeholder={m.screening.questionPlaceholder}
					aria-describedby="prompt-question-hint"></textarea>
				<small id="prompt-question-hint">{m.screening.questionHint}</small>
			</label>
		{/if}
	{/if}
</section>

<style>
	.block {
		display: grid;
		gap: var(--space-3);
	}
	.small {
		font-size: var(--type-xs);
	}
	.none {
		margin: 0;
		max-width: 70ch;
		color: var(--text-secondary);
	}
	/* One column per model compared, as the set-ups above stand. */
	.each {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(17rem, 1fr));
		gap: var(--space-3);
	}
	.setup {
		display: grid;
		align-content: start;
		gap: var(--space-2);
		padding: var(--space-4);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		background: var(--surface-2);
	}
	.witness {
		display: flex;
		gap: var(--space-2);
		align-items: baseline;
		margin: 0;
		font-size: var(--type-sm);
		color: var(--text-bright);
		overflow-wrap: anywhere;
	}
	/* As the screening dialog's box: the question in a sentence or two. */
	.question {
		display: grid;
		gap: var(--space-1);
		max-width: 70ch;
	}
	.question textarea {
		width: 100%;
		resize: vertical;
	}
	.question small {
		color: var(--text-secondary);
		font-size: var(--type-xs);
	}
	.switch {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-3);
		align-items: center;
		margin: 0;
		font-size: var(--type-xs);
	}
</style>
