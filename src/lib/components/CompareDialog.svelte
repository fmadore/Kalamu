<script lang="ts">
	// "Compare with another model" (#215, #361), from a sample's page, a finished job's page or a
	// project's selection: the model that reads the same documents beside the earlier ones, first
	// one the job does not use, that can run now if there is one (#607); behind Other settings,
	// its prompt and thinking, so the same model asked otherwise can be compared too; which
	// documents; and before Start, what it costs. The earlier set-ups come from the cache, so only
	// the new model is paid for, and the earlier corrections are frozen as the comparison's
	// reference.
	import Dialog from './Dialog.svelte';
	import Icon from './Icon.svelte';
	import ModelPicker from './ModelPicker.svelte';
	import PromptChoice from './PromptChoice.svelte';
	import ThinkingField from './ThinkingField.svelte';
	import type { CompareEstimate } from '#lib/bindings/CompareEstimate.js';
	import type { Job } from '#lib/bindings/Job.js';
	import type { KeptProject } from '#lib/bindings/KeptProject.js';
	import type { Preset } from '#lib/bindings/Preset.js';
	import type { ReviewedSource } from '#lib/bindings/ReviewedSource.js';
	import { costsNothing, modelNameOf, providerNameOf } from '#lib/catalogText.js';
	import {
		comparisonAsked,
		costNotes,
		defaultScope,
		referenceNote,
		type Scope
	} from '#lib/compareWith.js';
	import { describeError } from '#lib/errors.js';
	import { listNames, messages } from '#lib/i18n/index.js';
	import { rulesFor } from '#lib/newJob.js';
	import { acceptsPrompt, modelInfo, suggestedReasoning } from '#lib/newJobModels.js';
	import {
		defaultForProvider,
		emptyChoices,
		emptyDraft,
		offeredModels,
		runsNow,
		whyNot
	} from '#lib/taskChoices.svelte.js';
	import { startComparison } from '#lib/sampleNext.svelte.js';
	import { go } from '#lib/nav.svelte.js';
	import { app } from '#lib/state.svelte.js';
	import { api } from '#lib/tauri.js';
	import { recallModelsBy } from '#lib/tiers.js';
	import type { TaskChoices } from '#lib/bindings/TaskChoices.js';

	let {
		job,
		kept: keptGiven,
		sources: fixed,
		onclose
	}: {
		job: Job;
		/** The kept project the job's documents belong to, when the opener knows it: only engines
		 * on this computer are offered then (#282). Asked of the engine when not given. */
		kept?: KeptProject | null;
		/** The job's documents to compare on, chosen in a project: no choice of documents then. */
		sources?: string[];
		onclose: () => void;
	} = $props();
	const m = messages();
	const t = m.jobs.compare;

	// svelte-ignore state_referenced_locally
	let kept = $state<KeptProject | null>(keptGiven ?? null);
	const catalog = $derived(app.catalog!);
	const rule = $derived(rulesFor(app.rules, job.task));
	const earlierPreset = $derived(
		job.setups.find((s) => s.prompt.preset_id)?.prompt.preset_id ?? null
	);
	const earlierUsed = $derived(job.setups.map((s) => `${s.provider}/${s.model}`));
	let taskChoices = $state<TaskChoices>(emptyChoices());
	// svelte-ignore state_referenced_locally
	let draft = $state(emptyDraft(earlierPreset));
	/** The documents with a page corrected or reviewed; null until the engine answers. */
	let reviewed = $state<ReviewedSource[] | null>(null);
	let scope = $state<Scope>('all');
	let presets = $state<Preset[]>([]);
	let estimate = $state<CompareEstimate | null>(null);
	/** The model chosen is in the job already, asked the same: the engine says so with its price,
	 * and would refuse the comparison. Nothing is said while a changed choice waits for its
	 * answer. */
	let same = $state(false);
	let others = $state(false);
	let busy = $state(false);
	let error = $state<string | null>(null);
	const by = recallModelsBy();

	const providers = $derived(taskChoices.providers);
	/** The model chosen is among those offered (a kept project's: on this computer). */
	const offered = $derived(providers.includes(draft.provider));
	/** Why the model chosen cannot run now, as Rust said of those it offered. */
	const cannot = $derived(whyNot(taskChoices, draft.provider, draft.model));
	const info = $derived(modelInfo(catalog, draft));
	const takesPrompt = $derived(acceptsPrompt(info));
	const earlierModels = $derived(
		listNames([...new Set(job.setups.map((s) => modelNameOf(app.catalog!, s.provider, s.model)))])
	);
	/** Several documents, none fixed by a selection: which of them is asked. */
	const choosing = $derived(!fixed && job.sources.length > 1);
	const audio = $derived(job.task === 'audio_transcription');
	const request = $derived(
		draft.model
			? comparisonAsked(job, draft, scope, fixed, m.jobs.sample.compareName(job.name))
			: null
	);

	$effect(() => {
		if (keptGiven === undefined) {
			void api
				.jobKeptHere(job.id)
				.then((found) => (kept = found))
				.catch(() => undefined);
		}
		void api
			.reviewedSources(job.id)
			.then((found) => {
				reviewed = found;
				scope = defaultScope(found);
			})
			.catch(() => (reviewed = []));
		void api
			.listPresets(job.task)
			.then((found) => (presets = found))
			.catch(() => undefined);
	});

	// Offered providers, defaults and first fresh choice from Rust (`task_choices`, #498).
	let choicesTicket = 0;
	$effect(() => {
		const keptHere = kept !== null;
		const sources = $state.snapshot(job.sources);
		const used = earlierUsed;
		const presetId = earlierPreset;
		void [app.keys, app.offline, app.catalog];
		const mine = ++choicesTicket;
		api
			.taskChoices({
				task: job.task,
				sources,
				needs: [],
				kept_here: keptHere,
				used,
				another_model: true,
				preset_id: presetId ?? undefined
			})
			.then((found) => {
				if (mine !== choicesTicket) return;
				taskChoices = found;
				if (!draft.model || !found.providers.includes(draft.provider)) {
					draft = { ...found.first_choice };
				}
			})
			.catch(() => undefined);
	});

	// Another model chosen: its thinking from its own levels, the suggested one first.
	let thinkingOf = '';
	$effect(() => {
		const key = `${draft.provider}/${draft.model}`;
		if (thinkingOf && thinkingOf !== key) draft.reasoning = null;
		thinkingOf = key;
	});

	// The same model as before, asked the same: the settings that would make it differ shown.
	$effect(() => {
		if (same) others = true;
	});

	// The price asked again a quarter of a second after a choice last changed; an older, slower
	// answer dropped.
	let ticket = 0;
	$effect(() => {
		const asked = request && offered ? $state.snapshot(request) : null;
		const mine = ++ticket;
		same = false;
		if (!asked) {
			estimate = null;
			return;
		}
		const timer = setTimeout(() => {
			api
				.compareEstimate(asked)
				.then((found) => {
					if (mine !== ticket) return;
					estimate = found;
					same = found.same_setup;
				})
				.catch(() => {
					if (mine === ticket) estimate = null;
				});
		}, 250);
		return () => clearTimeout(timer);
	});

	async function start() {
		if (!request) return;
		busy = true;
		error = null;
		try {
			const res = await api.resolveSetups({
				task: job.task,
				setups: [$state.snapshot(draft)],
				sources: $state.snapshot(job.sources),
				needs: [],
				kept_here: kept !== null
			});
			const setup = res.requests[0];
			if (setup && (await startComparison(job, $state.snapshot(request), setup))) onclose();
		} catch (e) {
			error = describeError(e, m);
		} finally {
			busy = false;
		}
	}
</script>

<Dialog
	labelledby="compare-title"
	size="medium"
	onescape={() => {
		if (!busy) onclose();
	}}
>
	<h2 id="compare-title">{m.newJob.compareAdd}</h2>
	<p class="lede">{t.lede(earlierModels)}</p>
	{#if kept}
		<p class="notice" role="note">
			<Icon name="lock" size={14} />{m.projects.keptChoicesOf(kept.name)}
		</p>
	{/if}
	{#if kept && providers.length === 0}
		<p class="notice" role="status">{m.projects.keptNone}</p>
	{:else}
		<div class="picker">
			<ModelPicker
				choices={taskChoices}
				{catalog}
				{by}
				{providers}
				models={(provider) => offeredModels(catalog, taskChoices, provider)}
				defaultFor={(provider) => defaultForProvider(taskChoices, provider)}
				bind:provider={draft.provider}
				bind:model={draft.model}
			/>
		</div>
		{#if takesPrompt || info?.reasoning}
			<details class="more" bind:open={others}>
				<summary>{t.other}</summary>
				<div class="choices">
					<p class="hint">{t.otherHint}</p>
					{#if takesPrompt && presets.length > 0}
						<div class="field">
							<span id="compare-prompt">{t.prompt}</span>
							<PromptChoice
								{presets}
								value={draft.presetId}
								onchoose={(id) => (draft.presetId = id)}
								name="compare-prompt"
								labelledby="compare-prompt"
								task={job.task}
								list
								linked={false}
							/>
						</div>
					{/if}
					{#if info?.reasoning}
						<ThinkingField
							levels={info.reasoning.levels}
							suggested={suggestedReasoning(rule, draft)}
							free={costsNothing(catalog, draft.provider, info)}
							bind:reasoning={draft.reasoning}
						/>
					{/if}
				</div>
			</details>
		{/if}
		{#if same}
			<p class="notice" role="status">
				{takesPrompt || info?.reasoning ? t.sameModel : t.sameModelOnly}
			</p>
		{/if}
	{/if}
	{#if cannot === 'key_missing'}
		<p class="notice" role="status">
			{m.newJob.noKey(providerNameOf(catalog, draft.provider))}
			<button class="btn sm" onclick={() => go({ name: 'settings', tab: 'keys' })}>
				{m.newJob.summary.openKeys}
			</button>
		</p>
	{:else if cannot === 'unavailable'}
		<p class="notice" role="status">{m.newJob.cannotRunHere}</p>
	{:else if cannot === 'not_downloaded'}
		<p class="notice" role="status">
			{m.newJob.notDownloaded}
			<button class="btn sm" onclick={() => go({ name: 'settings', tab: 'offline' })}>
				{m.newJob.openSettings}
			</button>
		</p>
	{/if}

	{#if fixed}
		<p class="scope-fixed">{t.selected(fixed.length)}</p>
	{:else if choosing && reviewed && reviewed.length > 0}
		<fieldset class="scope">
			<legend>{t.scope}</legend>
			<label class="inline">
				<input type="radio" name="compare-scope" value="reviewed" bind:group={scope} />
				{t.scopeReviewed(reviewed.length)}
			</label>
			<label class="inline">
				<input type="radio" name="compare-scope" value="all" bind:group={scope} />
				{t.scopeAll(job.sources.length)}
			</label>
		</fieldset>
	{:else if choosing}
		<p class="scope-fixed">{t.scopeAll(job.sources.length)}</p>
	{/if}

	<div class="told" role="status">
		{#if reviewed && rule.yields_text}
			<p>{referenceNote(reviewed, fixed, audio, m)}</p>
		{/if}
		{#if estimate && offered}
			{#each costNotes(job, draft, estimate, app.catalog!, m) as note, i (i)}
				<p class={{ cost: i === 0 }}>{note}</p>
			{/each}
		{/if}
	</div>
	{#if error}<p class="chip danger" role="alert">{error}</p>{/if}
	<div class="actions">
		<button class="btn" disabled={busy} onclick={onclose}>{m.common.cancel}</button>
		<button
			class="btn primary"
			disabled={busy || same || !draft.model || !runsNow(taskChoices, draft.provider, draft.model)}
			onclick={start}
		>
			{m.jobs.sample.compareStart}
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
	.lede,
	.told {
		color: var(--text-secondary);
		font-size: var(--type-sm);
		line-height: 1.5;
		max-width: 60ch;
	}
	.told {
		display: grid;
		gap: var(--space-1);
	}
	.told .cost {
		color: var(--text-body);
	}
	.picker {
		display: grid;
		gap: var(--space-3);
		max-width: 28rem;
	}
	.more summary {
		width: fit-content;
		color: var(--text-secondary);
		font-size: var(--type-sm);
		cursor: pointer;
	}
	.choices {
		display: grid;
		gap: var(--space-3);
		margin-top: var(--space-3);
		max-width: 28rem;
	}
	.hint {
		font-size: var(--type-xs);
		color: var(--text-muted);
		line-height: 1.45;
	}
	.scope {
		display: grid;
		gap: var(--space-2);
		margin: 0;
		padding: 0;
		border: 0;
		font-size: var(--type-sm);
	}
	.scope legend {
		padding: 0;
		margin-bottom: var(--space-2);
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
	.inline {
		display: inline-flex;
		gap: var(--space-2);
		align-items: baseline;
	}
	.scope-fixed {
		font-size: var(--type-sm);
		color: var(--text-body);
	}
	.actions {
		display: flex;
		justify-content: flex-end;
		gap: var(--space-2);
	}
</style>
