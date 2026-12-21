<script lang="ts">
	// "Analyse this interview": one question (what the research is about, which may be left
	// empty), the model that will read the transcript said in one line with what it would cost,
	// and one button. Another model, the researcher's own themes or interview guide (one per
	// line) and the language of the answers wait under "More choices", closed. The transcript is frozen as the dialog opens, so the estimate prices the text the job
	// will read, and says in its place when the text is too long for the model chosen (Start then
	// waits for another); a transcript too long to be read at once is said to be read in parts,
	// whose cost the estimate holds. Start then asks what New job asks before anything is sent.
	// What is typed can be kept for the next interviews, as a prompt of the researcher's own: once
	// one is kept, a choice above the box offers it, and the box only for a new description.
	import { onDestroy } from 'svelte';
	import Dialog from './Dialog.svelte';
	import Icon from './Icon.svelte';
	import LanguageStep from './LanguageStep.svelte';
	import ModelPicker from './ModelPicker.svelte';
	import { INTERVIEW_DRAFT, draftOf, keepDraft, type InterviewDraft } from '#lib/drafts.js';
	import type { SourceFile } from '#lib/bindings/SourceFile.js';
	import { formatUsd, messages } from '#lib/i18n/index.js';
	import {
		INTERVIEW_PRESET,
		INTERVIEW_PRESETS,
		InterviewAnalysis,
		tooLongOf
	} from '#lib/interviewStart.svelte.js';
	import { takesLanguage } from '#lib/languages.js';
	import { followEstimate } from '#lib/newJobEstimate.svelte.js';
	import { NEW_RESEARCH } from '#lib/research.js';
	import { go } from '#lib/nav.svelte.js';
	import { type FromProject } from '#lib/state.svelte.js';
	import { defaultForProvider, offeredModels, onReadinessChange } from '#lib/taskChoices.svelte.js';
	import { api } from '#lib/tauri.js';

	let {
		jobId,
		setupId,
		sourceId = null,
		sources,
		initialPreset,
		pseudonymised = false,
		project,
		onclose
	}: {
		jobId?: string;
		setupId?: string;
		sourceId?: string | null;
		sources?: SourceFile[];
		initialPreset?: string;
		pseudonymised?: boolean;
		project?: FromProject;
		onclose: () => void;
	} = $props();
	const m = messages();
	const t = m.interview;

	const a = new InterviewAnalysis();
	onReadinessChange(() => void a.refreshChoices());
	// svelte-ignore state_referenced_locally
	const hasFixedPreset = Boolean(initialPreset && initialPreset !== INTERVIEW_PRESET);
	// svelte-ignore state_referenced_locally
	if (sources) {
		a.prepareSources(sources, initialPreset, project);
	} else if (jobId && setupId) {
		void a.prepare(jobId, setupId, sourceId, initialPreset, project);
	}

	const providers = $derived(a.taskChoices.providers);
	const ignored = $derived(takesLanguage(a.model) ? [] : [a.model?.name ?? '']);

	// The job the engine makes of the choices, asked again as they change: the estimate prices
	// its set-up. An older, slower answer is dropped.
	let asking = 0;
	$effect(() => {
		const ask = a.ask($state.snapshot(a.sources) ?? []);
		const ticket = ++asking;
		api
			.interviewJob(ask)
			.then((job) => {
				if (ticket === asking) a.made = job;
			})
			.catch(() => {
				if (ticket === asking) a.made = null;
			});
	});

	followEstimate(
		() => ({
			task: 'analysis',
			sources: a.draft.model ? (a.sources ?? []) : [],
			setups: a.made?.setups ?? [],
			sample_pages: null
		}),
		(estimate) => {
			a.cost = estimate?.total_usd ?? null;
			a.nothingToPay =
				estimate !== null &&
				estimate.rows.length > 0 &&
				estimate.rows.every((r) => r.nothing_to_pay);
			a.tooLong = tooLongOf(estimate, a.catalog, m);
			a.parts = estimate?.rows.find((r) => r.parts)?.parts ?? null;
		}
	);

	// What was typed when the dialog last closed without starting comes back as it opens: the
	// box and the guide at once, the description chosen once the prompts are read.
	// svelte-ignore state_referenced_locally
	const draft = sources || hasFixedPreset ? null : draftOf<InterviewDraft>(INTERVIEW_DRAFT);
	if (draft) {
		a.question = draft.question;
		a.themes = draft.themes;
		a.keep = draft.keep;
		a.keptName = draft.keptName;
	}
	let restored = false;
	$effect(() => {
		if (!draft || restored || a.presets.length === 0) return;
		restored = true;
		if (draft.choice === NEW_RESEARCH || a.kept.some((p) => p.id === draft.choice)) {
			a.choice = draft.choice;
		}
		a.themes = draft.themes;
	});

	/** Set while the job is being made: what was typed is then spent, and kept no longer. */
	let starting = false;
	async function start() {
		starting = true;
		const started = await a.start(project);
		starting = started;
		if (started) onclose();
	}

	// Closed without starting (Cancel, Escape, a way to Settings or Prompts), the dialog keeps
	// what was typed for its next opening; once the job is made, nothing. Left as it opened, it
	// keeps nothing.
	onDestroy(() => {
		if (sources || hasFixedPreset) return;
		const typed: InterviewDraft = {
			question: a.question,
			themes: a.themes,
			choice: a.choice,
			keep: a.keep,
			keptName: a.keptName
		};
		const changed = typed.question.trim() !== '' || typed.themes !== (a.chosen?.themes ?? '');
		keepDraft(INTERVIEW_DRAFT, !starting && changed ? typed : null);
	});

	/** Prompts, on the kept description, where it is changed or deleted. */
	function openPrompts(presetId: string) {
		onclose();
		go({ name: 'prompts', presetId });
	}

	// The choice of description takes the focus when it appears, the prompts read after the
	// dialog opened on the box.
	let choiceBox = $state<HTMLSelectElement | null>(null);
	$effect(() => {
		choiceBox?.focus();
	});
</script>

<Dialog labelledby="interview-title" size="medium" onescape={onclose}>
	<h2 id="interview-title">
		{initialPreset === 'analysis.quasi_identifiers'
			? t.quasiIdentifiersTitle
			: pseudonymised
				? t.pseudonymisedTitle
				: t.title}
	</h2>
	<p class="lede">{pseudonymised ? t.pseudonymisedLede : t.lede}</p>
	{#if a.keptProject}
		<p class="notice" role="note">
			<Icon name="lock" size={14} />{m.projects.keptChoicesOf(a.keptProject.name)}
		</p>
	{/if}

	{#if !a.fixedPreset && a.kept.length > 0}
		<label class="field">
			<span>{t.research}</span>
			<select
				bind:this={choiceBox}
				value={a.choice}
				onchange={(e) => a.choose(e.currentTarget.value)}
			>
				{#each a.kept as p (p.id)}
					<option value={p.id}>{p.name}</option>
				{/each}
				<option value={NEW_RESEARCH}>{t.researchNew}</option>
			</select>
		</label>
	{/if}

	{#if a.chosen}
		<div class="kept">
			<p class="described">{a.chosen.question}</p>
			<p class="small muted">
				{t.keptHint}
				<button class="btn sm ghost" onclick={() => openPrompts(a.chosen!.id)}>
					{t.openPrompts}
				</button>
			</p>
		</div>
	{:else}
		<label class="field">
			<span>{t.question}</span>
			<textarea
				rows="3"
				bind:value={a.question}
				placeholder={t.questionPlaceholder}
				aria-describedby="interview-question-hint"></textarea>
			<small id="interview-question-hint">{t.questionHint}</small>
		</label>
		{#if a.question.trim()}
			<div class="keep">
				<label class="inline">
					<input
						type="checkbox"
						checked={a.keep}
						onchange={(e) => a.setKeep(e.currentTarget.checked, project?.name)}
					/>
					{t.keep}
				</label>
				{#if a.keep}
					<label class="field name">
						<span>{t.keptName}</span>
						<input type="text" bind:value={a.keptName} />
					</label>
				{/if}
			</div>
		{/if}
	{/if}

	{#if a.keptProject && providers.length === 0}
		<p class="notice" role="status">{m.projects.keptNone}</p>
	{:else}
		<p class="model">
			<span>{t.model(a.model?.name ?? a.draft.model, a.providerName)}</span>
			{#if !a.tooLong && a.nothingToPay}
				<span class="cost">{m.newJob.estimateHere}</span>
			{:else if a.cost !== null && !a.tooLong}
				<span class="cost">{t.cost(formatUsd(a.cost))}</span>
			{/if}
		</p>
		{#if a.parts && !a.tooLong}<p class="small parts">{t.inParts(a.parts)}</p>{/if}
		{#if a.tooLong}<p class="chip danger" role="alert">{a.tooLong}</p>{/if}
		{#if !a.keyed}
			<p class="notice" role="status">
				{m.newJob.noKey(a.providerName)}
				<button class="btn sm" onclick={() => go({ name: 'settings', tab: 'keys' })}>
					{m.newJob.openSettings}
				</button>
			</p>
		{:else if a.cannot === 'unavailable'}
			<p class="notice" role="status">{m.newJob.cannotRunHere}</p>
		{:else if a.draft.model && !a.installed}
			<p class="notice" role="status">
				{m.newJob.notDownloaded}
				<button class="btn sm" onclick={() => go({ name: 'settings', tab: 'offline' })}>
					{m.newJob.openSettings}
				</button>
			</p>
		{/if}
	{/if}

	<details class="more">
		<summary>{t.more}</summary>
		<div class="choices">
			{#if !a.chosen}
				<label class="field">
					<span>{t.presetLabel}</span>
					<select
						value={a.presetId}
						onchange={(e) => a.choosePreset(e.currentTarget.value)}
						aria-describedby="interview-preset-hint"
					>
						{#each INTERVIEW_PRESETS as id (id)}
							<option value={id}>{t.presetNames[id] ?? id}</option>
						{/each}
					</select>
					{#if t.presetHints[a.presetId]}
						<small id="interview-preset-hint">{t.presetHints[a.presetId]}</small>
					{/if}
				</label>
			{/if}
			{#if providers.length > 0}
				<ModelPicker
					choices={a.taskChoices}
					catalog={a.catalog}
					by="tier"
					{providers}
					models={(provider) => offeredModels(a.catalog, a.taskChoices, provider)}
					defaultFor={(provider) => defaultForProvider(a.taskChoices, provider)}
					bind:provider={a.draft.provider}
					bind:model={a.draft.model}
				/>
			{/if}
			<label class="field">
				<span>{t.themes}</span>
				<textarea
					rows="4"
					bind:value={a.themes}
					placeholder={t.themesPlaceholder}
					aria-describedby="interview-themes-hint"></textarea>
				<small id="interview-themes-hint">{t.themesHint}</small>
			</label>
			<label class="inline">
				<input type="checkbox" bind:checked={a.counterReading} />
				{t.counterReading}
			</label>
			<LanguageStep
				bind:mode={a.languageMode}
				bind:languages={a.languages}
				task="analysis"
				models={[a.model]}
				{ignored}
			/>
		</div>
	</details>

	{#if a.error}<p class="chip danger" role="alert">{a.error}</p>{/if}
	{#if !a.sources && !a.error}<p class="muted small" role="status">{t.preparing}</p>{/if}

	<div class="actions">
		<button class="btn" onclick={onclose}>{m.common.cancel}</button>
		<button
			class="btn primary"
			disabled={!a.sources || !a.runs || a.busy || a.tooLong !== null}
			onclick={start}
		>
			{t.start}
		</button>
	</div>
</Dialog>

<style>
	h2 {
		margin: 0;
		font-size: var(--type-lg);
	}
	p {
		margin: 0;
	}
	.lede {
		color: var(--text-secondary);
		font-size: var(--type-sm);
		line-height: 1.5;
		max-width: 60ch;
	}
	select {
		max-width: 24rem;
	}
	.kept {
		display: grid;
		gap: var(--space-2);
	}
	.described {
		padding: var(--space-2) var(--space-3);
		border-left: 3px solid var(--line-strong);
		background: var(--wash);
		border-radius: var(--radius-control);
		font-size: var(--type-md);
		line-height: 1.5;
		white-space: pre-wrap;
		max-width: 60ch;
	}
	.kept .small {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	.keep {
		display: grid;
		gap: var(--space-2);
		margin-top: calc(-1 * var(--space-2));
	}
	.inline {
		display: inline-flex;
		gap: var(--space-2);
		align-items: center;
		width: fit-content;
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	.name input {
		max-width: 24rem;
	}
	textarea {
		width: 100%;
		font-size: var(--type-md);
		line-height: 1.5;
		resize: vertical;
	}
	.model {
		display: flex;
		flex-wrap: wrap;
		gap: 0 var(--space-3);
		font-size: var(--type-sm);
		color: var(--text-body);
	}
	/* New job's language step, here one choice among others: no step number, a field's label. */
	.choices :global(.step) {
		padding-left: 0;
	}
	.choices :global(.step::before) {
		content: none;
	}
	.choices :global(.step > h2) {
		font-size: var(--type-sm);
		font-weight: 500;
		color: var(--text-secondary);
	}
	.cost {
		color: var(--text-secondary);
	}
	.notice {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--type-sm);
		color: var(--warn-text);
	}
	.more summary {
		width: fit-content;
		color: var(--text-secondary);
		font-size: var(--type-sm);
		cursor: pointer;
	}
	.choices {
		display: grid;
		gap: var(--space-4);
		margin-top: var(--space-3);
	}
	.small {
		font-size: var(--type-xs);
	}
	.parts {
		color: var(--text-secondary);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		justify-content: flex-end;
		gap: var(--space-2);
	}
</style>
