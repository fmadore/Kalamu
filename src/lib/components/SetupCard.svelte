<script lang="ts">
	// One model set-up of a new job: its model and settings, and in a comparison the siglum it
	// will carry in the review. The prompt is chosen in the step after (`PromptStep.svelte`).
	import type { Blocker } from '#lib/bindings/Blocker.js';
	import type { SetupBlocker } from '#lib/bindings/SetupBlocker.js';
	import {
		costsNothing,
		modelDescription,
		modelGoodFor,
		ownOf,
		providerNameOf
	} from '#lib/catalogText.js';
	import { serverSummary } from '#lib/servers.js';
	import ThinkingField from './ThinkingField.svelte';
	import Icon from './Icon.svelte';
	import ModelPicker from './ModelPicker.svelte';
	import { siglum } from '#lib/apparatus.js';
	import type { Catalog } from '#lib/bindings/Catalog.js';
	import type { ModelInfo } from '#lib/bindings/ModelInfo.js';
	import type { Task } from '#lib/bindings/Task.js';
	import type { TaskChoices } from '#lib/bindings/TaskChoices.js';
	import type { TaskRules } from '#lib/bindings/TaskRules.js';
	import { messages, readerOrder } from '#lib/i18n/index.js';
	import {
		type Draft,
		givesTimestamps,
		labelsSpeakers,
		mergeInfo,
		modelInfo,
		replacedModel,
		suggestedReasoning,
		takesVocabulary,
		translates,
		vocabularyOf
	} from '#lib/newJobModels.js';
	import {
		defaultForProvider,
		mergeDefaultForProvider,
		mergeModelsOf,
		mergePickerModelsOf,
		offeredModels,
		pickerModelsOf
	} from '#lib/taskChoices.svelte.js';
	import { languageLabel } from '#lib/languages.js';
	import { go } from '#lib/nav.svelte.js';
	import { hasKey, onGraphics, secondsPerPage } from '#lib/readiness.js';
	import { toast } from '#lib/toast.svelte.js';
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
		taskChoices,
		blockers,
		projectNames,
		rule,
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
		/** Offered providers, models, defaults and merge models from Rust (`task_choices`, #498). */
		taskChoices: TaskChoices;
		/** What keeps this set-up from starting, as Rust said (`resolve_setups`). */
		blockers: SetupBlocker[];
		/** The names of the project the job is started from, for a model that spells them. */
		projectNames?: () => Promise<string[]>;
		/** The engine's rules for the task: which models do it. */
		rule: TaskRules;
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
	const info = $derived(modelInfo(catalog, d));
	/** Whether Rust named `reason` for this set-up's own model. */
	const blocked = (reason: Blocker) => blockers.some((b) => !b.merge && b.reason === reason);
	const replaced = $derived(replacedModel(catalog, rule.models, info));

	/** A provider's models for this set-up: those offered, and the one it names if replaced. */
	const modelsOf = (provider: string) =>
		provider === d.provider
			? pickerModelsOf(catalog, taskChoices, d)
			: offeredModels(catalog, taskChoices, provider);
	/** The card, whose fields share its row by what each shows (`fieldWidth.ts`). */
	let card = $state<HTMLElement>();
	// Measured again whenever the provider, model or available thinking levels change (never when
	// only the chosen thinking level changes, so the field stays at one stable width).
	$effect(() => {
		void [d.provider, d.model, info];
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
		choices={taskChoices}
		{catalog}
		{by}
		providers={taskChoices.providers}
		models={modelsOf}
		defaultFor={(provider) => defaultForProvider(taskChoices, provider)}
		bind:provider={d.provider}
		bind:model={d.model}
		{suffix}
	/>
	{#if info?.reasoning}
		<ThinkingField
			class="thinking"
			levels={info.reasoning.levels}
			suggested={suggestedReasoning(rule, d)}
			free={costsNothing(catalog, d.provider, info)}
			bind:reasoning={d.reasoning}
		/>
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
				<input type="checkbox" bind:checked={d.timestamps} disabled={!givesTimestamps(info)} />
				{givesTimestamps(info) ? m.newJob.timestamps : m.newJob.noTimestamps}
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
		{const own = $derived(ownOf(catalog, info.provider))}
		<!-- Its tier in words (the field shows its bars), then what it is for; for a server's model,
		     which no tier describes, what serves it and where. -->
		<p class="muted small desc">
			{#if own}
				{serverSummary(m, own)}
			{:else}
				<span class="tier">{m.newJob.tiers.one[info.tier]}</span>
				{#if modelGoodFor(info)}
					<strong>{m.settings.goodFor}</strong>
					{modelGoodFor(info)}
				{/if}
				{#if info.description}{modelDescription(info)}{/if}
			{/if}
		</p>
	{/if}
	{#if info && secondsPerPage(info.id) !== undefined}
		{const seconds = $derived(secondsPerPage(info.id))}
		<!-- An offline OCR model: how long a page takes here, measured, not promised. -->
		<p class="muted small desc">
			{seconds ? m.settings.ocrSpeed(seconds, onGraphics(info.id)) : m.settings.ocrNotTimed}
		</p>
	{/if}
	{#if info && Array.isArray(info.languages)}
		{const names = $derived(
			info.languages.map((code) => languageLabel(catalog, code)).sort(readerOrder().compare)
		)}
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
				choices={taskChoices}
				{catalog}
				{by}
				providers={taskChoices.merge_providers}
				models={(provider) =>
					provider === d.mergeProvider
						? mergePickerModelsOf(catalog, taskChoices, d)
						: mergeModelsOf(catalog, taskChoices, provider)}
				defaultFor={(provider) => mergeDefaultForProvider(taskChoices, provider)}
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
	{#if replaced}
		<p class="warning small">
			{replaced.retired
				? m.newJob.modelRetired(replaced.model.name)
				: m.newJob.modelReplaced(replaced.model.name, replaced.replacement?.name ?? '')}
			{#if replaced.replacement}
				{const next = $derived(replaced.replacement)}
				<button class="btn sm" onclick={() => (d.model = next.id)}>
					{m.newJob.useModel(next.name)}
				</button>
			{/if}
		</p>
	{/if}
	{#if info?.costly}
		<p class="warning small">{m.newJob.costly}</p>
	{/if}
	{#if d.model && blocked('unavailable')}
		<p class="warning small">{m.newJob.cannotRunHere}</p>
	{/if}
	{#if d.model && blocked('not_downloaded')}
		<p class="warning small">
			{m.newJob.notDownloaded}
			<button class="btn sm" onclick={() => go({ name: 'settings', tab: 'offline' })}>
				{m.newJob.openSettings}
			</button>
		</p>
	{/if}
	{#if blocked('speakers_not_downloaded')}
		<p class="warning small">
			{m.newJob.diarisationNotDownloaded}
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
	/* A level of thinking keeps one stable width across all its options (measured from the longest
	   option, with a 14rem floor so switching levels never shifts the model button), while Model
	   fills the rest of the row. */
	.setup > :global(.thinking) {
		flex: 0 0 max(var(--want, 0px), 14rem);
		max-width: 100%;
	}
	/* In a comparison each column stacks its fields, so every set-up reads top to bottom. */
	:global(.compare) > .setup > :global(*) {
		flex-basis: 100%;
	}
	:global(.compare) > .setup > :global(.thinking) {
		flex: 1 1 100%;
		max-width: none;
	}
	/* The label's text field fills its column; the transcription's checkboxes keep their own
	   size, which WebKit (macOS) shrank to nothing in their labels under this rule. */
	.setup :global(.thinking select),
	.setup input[type='text'] {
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
