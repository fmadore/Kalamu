<script lang="ts">
	// One model set-up of a new job: its model, prompt and settings, and in a comparison the
	// siglum it will carry in the review.
	import { modelDescription, ownOf, providerNameOf } from '#lib/catalogText.js';
	import { serverSummary } from '#lib/servers.js';
	import TermLink from './TermLink.svelte';
	import Icon from './Icon.svelte';
	import ModelPicker from './ModelPicker.svelte';
	import { siglum } from '#lib/apparatus.js';
	import type { Catalog } from '#lib/bindings/Catalog.js';
	import type { ModelInfo } from '#lib/bindings/ModelInfo.js';
	import type { Preset } from '#lib/bindings/Preset.js';
	import type { Task } from '#lib/bindings/Task.js';
	import type { TaskRules } from '#lib/bindings/TaskRules.js';
	import { localiseFields, messages, readerOrder } from '#lib/i18n/index.js';
	import {
		acceptsPrompt,
		type Draft,
		labelsSpeakers,
		mergeDefault,
		mergeInfo,
		mergeModelsFor,
		mergePickerModels,
		mergeProviders,
		modelInfo,
		modelsFor,
		type Needs,
		pickerModels,
		replacedModel,
		providerDefault,
		suggestedReasoning,
		takesVocabulary,
		translates,
		vocabularyOf
	} from '#lib/newJobModels.js';
	import { languageLabel } from '#lib/languages.js';
	import { go, hasKey, isInstalled, onGraphics, secondsPerPage, toast } from '#lib/state.svelte.js';
	import { Action } from '#lib/action.svelte.js';
	import { fitFields } from '#lib/fieldWidth.js';
	import type { ModelsBy } from '#lib/tiers.js';
	import { onMount, tick } from 'svelte';

	let {
		draft: d = $bindable(),
		catalog,
		index: i,
		compare,
		task,
		presets,
		input,
		projectNames,
		rule,
		providers,
		by,
		onremove
	}: {
		draft: Draft;
		/** The catalogue it chooses from: from a project kept on this computer, only the engines
		 * on it (#282). */
		catalog: Catalog;
		/** Its place among the set-ups, which names its siglum. */
		index: number;
		/** Whether it is one of several set-ups compared. */
		compare: boolean;
		task: Task;
		presets: Preset[];
		/** What every model must read, such as YouTube links; any input of the task when absent. */
		input?: Needs;
		/** The names of the project the job is started from, for a model that spells them. */
		projectNames?: () => Promise<string[]>;
		/** The engine's rules for the task: which models do it. */
		rule: TaskRules;
		/** The providers with a model for the task. */
		providers: string[];
		/** By provider or by tier, as the researcher last listed them. */
		by: ModelsBy;
		/** Takes this set-up out of the comparison. */
		onremove: () => void;
	} = $props();

	/** Adds the project's names to those a set-up spells, after the researcher's own. */
	async function addProjectNames(d: Draft) {
		await action.run(async () => {
			const names = (await projectNames?.()) ?? [];
			if (names.length === 0) {
				toast(m.newJob.vocabulary.noProjectNames);
				return;
			}
			d.vocabulary = vocabularyOf([d.vocabulary, ...names].join('\n'));
		});
	}
	/** Reading the project's names, what went wrong said in an error toast. */
	const action = new Action({ report: (message) => toast(message, { kind: 'error' }) });

	const m = messages();
	/** What the prompt list is called for this task. */
	const promptLabel = $derived(
		task === 'analysis'
			? m.newJob.analysis
			: task === 'contents'
				? m.newJob.kindOfDocument
				: m.newJob.prompt
	);
	const info = $derived(modelInfo(catalog, d));
	const replaced = $derived(replacedModel(catalog, rule.models, info));

	/** A provider's models for this set-up: those offered, and the one it names if replaced. */
	const modelsOf = (provider: string) =>
		provider === d.provider
			? pickerModels(catalog, rule, d, input)
			: modelsFor(catalog, rule, provider, input);
	/** The card, whose fields share its row by what each shows (`fieldWidth.ts`). */
	let card = $state<HTMLElement>();
	// Measured again whenever what a field shows changes: the provider, the model, the prompt or
	// the level of thinking, or the prompts' names.
	$effect(() => {
		void [d.provider, d.model, d.presetId, d.reasoning, info, presets];
		const row = card;
		if (row) void tick().then(() => fitFields(row));
	});
	// And once the interface's font has loaded, which measures the names anew.
	onMount(() => {
		void document.fonts?.ready.then(() => {
			if (card) fitFields(card);
		});
	});

	/** What follows a model's name: whether it was replaced, is in preview or is being retired. */
	function suffix(mod: ModelInfo): string {
		const old = replacedModel(catalog, rule.models, mod);
		return old?.retired
			? ` (${m.common.retired})`
			: old
				? ` (${m.common.replaced})`
				: mod.status === 'preview'
					? ` (${m.common.preview})`
					: mod.status === 'deprecated'
						? ` (${m.common.retiring})`
						: '';
	}
</script>

<div class="setup" bind:this={card}>
	{#if compare}
		<div class="witness">
			<i class="siglum">{siglum(i)}</i>
			<span class="witness-name mono">{d.label || info?.name || d.model}</span>
			<button class="btn ghost sm" onclick={onremove}>{m.newJob.removeSetup}</button>
		</div>
	{/if}
	<ModelPicker
		{catalog}
		{by}
		{providers}
		models={modelsOf}
		defaultFor={(provider) => providerDefault(catalog, rule, provider, input)}
		bind:provider={d.provider}
		bind:model={d.model}
		{suffix}
	/>
	<!-- The label holds the glossary's button, which keeps it from naming the list: each list
	     is named by its own aria-label. -->
	<label class="field prompt">
		<span>{promptLabel}<TermLink term="prompt" /></span>
		{#if !acceptsPrompt(info)}
			<select disabled aria-label={promptLabel}><option>{m.newJob.noPrompt}</option></select>
		{:else}
			<select
				bind:value={d.presetId}
				aria-label={promptLabel}
				title={presets.find((p) => p.id === d.presetId)?.name}
			>
				{#each presets as p (p.id)}
					<option value={p.id}>{p.name}</option>
				{/each}
			</select>
		{/if}
	</label>
	{#if info?.reasoning}
		{@const suggested = suggestedReasoning(rule, d)}
		<label class="field thinking">
			<span>{m.newJob.reasoning.title}<TermLink term="reasoning" /></span>
			<!-- Each level once; choosing the suggested one leaves the choice to the engine. -->
			<select
				aria-label={m.newJob.reasoning.title}
				value={d.reasoning && info.reasoning.levels.includes(d.reasoning)
					? d.reasoning
					: (suggested ?? info.reasoning.levels[0])}
				onchange={(e) => {
					const level = e.currentTarget.value;
					d.reasoning = level === suggested ? null : level;
				}}
			>
				{#each info.reasoning.levels as level (level)}
					<option value={level}>
						{level === suggested
							? m.newJob.reasoning.suggested(m.newJob.reasoning.level(level))
							: m.newJob.reasoning.level(level)}
					</option>
				{/each}
			</select>
			<small>{m.newJob.reasoning.hint}</small>
		</label>
	{/if}
	{#if compare}
		<label class="field">
			<span>{m.newJob.label}</span>
			<input type="text" bind:value={d.label} placeholder={d.model} />
		</label>
	{/if}
	{#if task === 'audio_transcription'}
		<div class="row opts">
			<label class="inline">
				<input type="checkbox" bind:checked={d.diarize} disabled={!labelsSpeakers(info)} />
				{labelsSpeakers(info) ? m.newJob.diarize : m.newJob.noSpeakers}
			</label>
			<label class="inline">
				<input type="checkbox" bind:checked={d.timestamps} />
				{m.newJob.timestamps}
			</label>
			{#if translates(info, task)}
				<label class="inline" title={m.newJob.translateHint}>
					<input type="checkbox" bind:checked={d.translate} />
					{m.newJob.translate}
				</label>
			{/if}
		</div>
		{#if translates(info, task) && d.translate}
			<p class="muted small wide">{m.newJob.translateHint}</p>
		{/if}
		{#if takesVocabulary(info, task)}
			<label class="field wide">
				<span>{m.newJob.vocabulary.title}</span>
				<textarea
					rows="3"
					bind:value={d.vocabulary}
					placeholder={m.newJob.vocabulary.placeholder}
					spellcheck="false"></textarea>
				<span class="hint">{m.newJob.vocabulary.hint}</span>
			</label>
			{#if projectNames}
				<div class="wide">
					<button class="btn ghost sm" onclick={() => void addProjectNames(d)}>
						<Icon name="plus" size={14} />{m.newJob.vocabulary.fromProject}
					</button>
				</div>
			{/if}
		{/if}
	{/if}
	{#if info}
		{@const own = ownOf(catalog, info.provider)}
		<!-- Its tier in words (the field shows its bars), then what it is for; for a server's model,
		     which no tier describes, what serves it and where. -->
		<p class="muted small desc">
			{#if own}
				{serverSummary(m, own)}
			{:else}
				<span class="tier">{m.newJob.tiers.one[info.tier]}</span>
				{#if info.description}{modelDescription(info)}{/if}
			{/if}
		</p>
	{/if}
	{#if info && secondsPerPage(info.id) !== undefined}
		{@const seconds = secondsPerPage(info.id)}
		<!-- An offline OCR model: how long a page takes here, measured, not promised. -->
		<p class="muted small desc">
			{seconds ? m.settings.ocrSpeed(seconds, onGraphics(info.id)) : m.settings.ocrNotTimed}
		</p>
	{/if}
	{#if info && Array.isArray(info.languages)}
		{@const names = info.languages
			.map((code) => languageLabel(catalog, code))
			.sort(readerOrder().compare)}
		<!-- The languages its maker documents, for a model that lists them. -->
		<details class="langs">
			<summary class="small">{m.newJob.modelLanguages(names.length)}</summary>
			<p class="muted small">{names.join(', ')}</p>
		</details>
	{/if}
	{#if task === 'contents'}
		<!-- The second step: any provider's model that reads text. -->
		<div class="merge" role="group" aria-labelledby="merge-{i}">
			<p class="label merge-title" id="merge-{i}">{m.newJob.mergeTitle}</p>
			<ModelPicker
				{catalog}
				{by}
				providers={mergeProviders(catalog, rule)}
				models={(provider) =>
					provider === d.mergeProvider
						? mergePickerModels(catalog, rule, d)
						: mergeModelsFor(catalog, rule, provider)}
				defaultFor={(provider) => mergeDefault(catalog, rule, provider)}
				bind:provider={d.mergeProvider}
				bind:model={d.mergeModel}
			/>
			<p class="muted small desc">{m.newJob.mergeHint}</p>
			{#if d.mergeProvider && !hasKey(d.mergeProvider)}
				<p class="warning small">
					{m.newJob.noKey(providerNameOf(catalog, d.mergeProvider))}
				</p>
			{/if}
			{#if mergeInfo(catalog, d)?.costly}
				<p class="warning small">{m.newJob.costly}</p>
			{/if}
		</div>
	{/if}
	{#if task === 'analysis' || task === 'contents'}
		{@const preset = presets.find((p) => p.id === d.presetId)}
		{@const fields = localiseFields(preset?.id, preset?.schema)?.fields ?? []}
		{#if fields.length > 0}
			<p class="small desc finds">
				<span class="label">{task === 'contents' ? m.newJob.entryHas : m.newJob.finds}</span>
				{(task === 'contents'
					? [m.review.entryTitle, m.review.entryPages, ...fields.map((f) => f.label)]
					: fields.map((f) => f.label)
				).join(' · ')}
				<button class="link" onclick={() => go({ name: 'prompts' })}>{m.newJob.editFields}</button>
			</p>
		{/if}
	{/if}
	{#if replaced}
		<p class="warning small">
			{replaced.retired
				? m.newJob.modelRetired(replaced.model.name)
				: m.newJob.modelReplaced(replaced.model.name, replaced.replacement?.name ?? '')}
			{#if replaced.replacement}
				{@const next = replaced.replacement}
				<button class="btn sm" onclick={() => (d.model = next.id)}>
					{m.newJob.useModel(next.name)}
				</button>
			{/if}
		</p>
	{/if}
	{#if info?.costly}
		<p class="warning small">{m.newJob.costly}</p>
	{/if}
	{#if d.model && !isInstalled(d.provider, d.model)}
		<p class="warning small">
			{m.newJob.notDownloaded}
			<button class="btn sm" onclick={() => go({ name: 'settings', tab: 'offline' })}>
				{m.newJob.openSettings}
			</button>
		</p>
	{/if}
	{#if d.provider && !hasKey(d.provider)}
		<p class="warning small">
			{m.newJob.noKey(providerNameOf(catalog, d.provider))}
		</p>
	{/if}
</div>

<style>
	/* The chosen model's tier, its mark and name, before its description. */
	.tier {
		margin-right: var(--space-2);
		color: var(--text-secondary);
		font-weight: 500;
		white-space: nowrap;
	}
	.row {
		display: flex;
		gap: var(--space-3);
		align-items: center;
	}
	.small {
		font-size: var(--type-xs);
	}
	/* The fields share the card's width, wrapping below 10rem each; what spans the set-up (its
	   description, its switches, the second step) takes a line of its own. A grid of auto-fit
	   columns left the right of a wide card empty (rc1): the items spanning every column kept
	   the empty columns from collapsing, so three fields sat in three of six. */
	.setup {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-3);
		/* Top-aligned, so a field with a hint under it keeps its label and control in line. */
		align-items: flex-start;
		align-content: flex-start;
		padding: var(--space-4);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		background: var(--surface-2);
	}
	/* Each field starts from the width its value needs (`--want`, set by `fitFields`) and the
	   row's room left is shared evenly; a field too wide for the row wraps to the next line
	   rather than cutting the names (rc2's test pass), and none is narrower than 10rem. Before
	   it is measured, a field grows from nothing, as the row's other items do. */
	.setup > :global(*) {
		flex: 1 1 var(--want, 0);
		min-width: min(10rem, 100%);
	}
	/* A level of thinking is a word and "(suggested)": on a line of its own it keeps to that. */
	.setup > .thinking {
		max-width: max(var(--want, 0px), 16rem);
	}
	/* In a comparison each column stacks its fields, so every set-up reads top to bottom. */
	:global(.compare) > .setup > :global(*) {
		flex-basis: 100%;
	}
	:global(.compare) > .setup > .thinking {
		max-width: none;
	}
	.setup select,
	.setup input {
		width: 100%;
		min-width: 0;
	}
	.desc,
	.langs,
	.witness,
	.setup .warning {
		grid-column: 1 / -1;
		flex-basis: 100%;
	}
	.langs summary {
		width: fit-content;
		color: var(--text-secondary);
		cursor: pointer;
	}
	.langs p {
		margin: var(--space-1) 0 0;
		max-width: 75ch;
	}
	.witness {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		margin: 0;
		font-size: var(--type-sm);
		color: var(--text-bright);
	}
	.witness-name {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.warning {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-3);
		align-items: center;
		padding: var(--space-2) var(--space-3);
		border-radius: var(--radius-control);
		background: var(--warn-wash);
		color: var(--warn-text);
		font-size: var(--type-xs);
	}
	/* The transcription's switches, across the set-up and wrapping, never past its edge. */
	.opts {
		grid-column: 1 / -1;
		flex-basis: 100%;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-4);
		min-height: var(--control-md);
	}
	.finds {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
		align-items: baseline;
	}
	.link {
		border: 0;
		background: none;
		padding: 0;
		color: var(--text-bright);
		text-decoration: underline;
		text-underline-offset: 0.18em;
		cursor: pointer;
		font-size: var(--type-xs);
	}
	/* The second step, under the first: its own provider and model, side by side. */
	.merge {
		grid-column: 1 / -1;
		flex-basis: 100%;
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(12rem, 1fr));
		gap: var(--space-2) var(--space-3);
		align-items: end;
		padding: var(--space-3) 0 0;
		border-top: 1px solid var(--line);
	}
	.merge-title,
	.merge .desc,
	.merge .warning {
		grid-column: 1 / -1;
		margin: 0;
	}
	/* Across the whole set-up, as the second step of a table of contents is. */
	.wide {
		grid-column: 1 / -1;
		flex-basis: 100%;
		margin: 0;
	}
	.wide textarea {
		width: 100%;
		resize: vertical;
	}
	.inline {
		display: inline-flex;
		gap: var(--space-2);
		align-items: center;
		white-space: nowrap;
		font-size: var(--type-sm);
	}
</style>
