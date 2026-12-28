<script lang="ts">
	import Icon from './Icon.svelte';
	import { onMount } from 'svelte';
	import InputStep from './InputStep.svelte';
	import GlossaryStep from './GlossaryStep.svelte';
	import LanguageStep from './LanguageStep.svelte';
	import TaskStep from './TaskStep.svelte';
	import VideoAskStep from './VideoAskStep.svelte';
	import OutputStep from './OutputStep.svelte';
	import PaceDisclosure from './PaceDisclosure.svelte';
	import PipelineList from './PipelineList.svelte';
	import PromptStep from './PromptStep.svelte';
	import QuestionSetStep from './QuestionSetStep.svelte';
	import ReadingOptions from './ReadingOptions.svelte';
	import SetupList from './SetupList.svelte';
	import StartPanel from './StartPanel.svelte';
	import ThenStep from './ThenStep.svelte';
	import type { Pipeline } from '#lib/bindings/Pipeline.js';
	import type { SourceFile } from '#lib/bindings/SourceFile.js';
	import type { Task } from '#lib/bindings/Task.js';
	import { ask } from '#lib/dialogs.js';
	import { describeError, pipelineTaken } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import { primary } from '#lib/platform.js';
	import { languageLabel } from '#lib/languages.js';
	import { detailOf, glossaryTerms, type Mode, nameOfFile } from '#lib/newJob.js';
	import { isKept } from '#lib/keptHere.js';
	import { JobChoices } from '#lib/newJobChoices.svelte.js';
	import { JobCost } from '#lib/newJobCost.svelte.js';
	import { JobFiles } from '#lib/newJobFiles.svelte.js';
	import { forgetForm, formNow, formToOpen, keepForm } from '#lib/newJobForm.svelte.js';
	import { dictionaryNames, modelInfo } from '#lib/newJobModels.js';
	import { JobReadiness } from '#lib/newJobReady.svelte.js';
	import { startJob } from '#lib/newJobStart.svelte.js';
	import { JobSummaries } from '#lib/newJobSummaries.svelte.js';
	import { compatibleModes } from '#lib/newJobSummary.js';
	import { pageBeforeCost } from '#lib/records.js';
	import { FollowingAnalysis } from '#lib/newJobThen.svelte.js';
	import { api, listenWhileMounted, onDrop } from '#lib/tauri.js';
	import { go } from '#lib/nav.svelte.js';
	import {
		app,
		refreshOffline,
		shortcutsHeld,
		takeFiles,
		type FromProject
	} from '#lib/state.svelte.js';
	import { sayFailure, toast } from '#lib/toast.svelte.js';

	let {
		opening = {}
	}: {
		opening?: {
			task?: Task;
			paths?: string[];
			sources?: SourceFile[];
			project?: FromProject;
			/** An earlier job, to read these files as it read its own. */
			like?: string;
		};
	} = $props();

	const m = messages();
	/** The form left here earlier, given back when New job opens with nothing new to start. */
	// svelte-ignore state_referenced_locally
	const kept = formToOpen(opening);
	/** Where the form came from: text frozen from results, a project; kept with the form. */
	// svelte-ignore state_referenced_locally
	const from = {
		frozen: kept ? kept.frozen : opening.sources !== undefined,
		project: kept ? kept.project : opening.project
	};

	/** The files, the images as one document, and the job's name they suggest. */
	const files: JobFiles = new JobFiles(
		{
			mode: () => choices.mode,
			task: () => choices.task,
			rule: () => choices.rule,
			paged: () => choices.pagedIds,
			frozen: from.frozen,
			error: (message) => (error = message)
		},
		kept
	);
	/** The task, its set-ups and the settings they share. */
	const choices: JobChoices = new JobChoices(files, kept, from.project?.id);
	/** The analysis that can follow the reading. */
	const following = new FollowingAnalysis(choices, kept);
	/** What the job costs, the pace it goes at, and the ceiling it stops at. */
	const cost = new JobCost(choices, files, kept);
	const task = $derived(choices.task);
	const rule = $derived(choices.rule);
	const catalog = $derived(choices.catalog);
	const sources = $derived(files.sources);

	let error = $state<string | null>(null);
	let starting = $state(false);
	let pipelines = $state<Pipeline[]>([]);
	/** The name being typed for a new pipeline, while saving one. */
	let naming = $state<string | null>(null);
	/** Times a task was picked, so its diagram plays; opening New job shows it at rest. */
	let picked = $state(0);

	function pick(next: Mode): Promise<void> {
		picked++;
		return choices.loadTask(next);
	}

	/** A quick decision: its question set in place of the prompt, its model named when it is the
	 * only one. */
	const deciding = $derived(task === 'quick_decision');
	const oneModel = $derived(deciding && choices.taskChoices.offered_count <= 1);

	let outputStep = $state<ReturnType<typeof OutputStep>>();
	const selectedFormats = $derived(outputStep?.selectedFormats() ?? []);
	/** Whether the job can start, and why not. */
	const readiness = new JobReadiness({
		choices,
		files,
		cost,
		formats: () => selectedFormats,
		fromProject: !!from.project
	});
	const ready = $derived(readiness.ready);

	/** Tasks compatible with the files or videos already added, using shared eligibility rules. */
	const compatibleTasks = $derived(compatibleModes(app.rules, files.list));
	/** What Start says of the job: what is read, where it goes, what is written. */
	const summaries = new JobSummaries({
		choices,
		files,
		following,
		readiness,
		formats: () => selectedFormats,
		project: from.project
	});

	const startUnblock = $derived.by(() => {
		const target = readiness.blocker?.unblock;
		return target
			? { label: target.label, open: () => go({ name: 'settings', tab: target.tab }) }
			: null;
	});

	async function savePipeline() {
		const pipelineName = naming?.trim();
		if (!pipelineName) return;
		error = null;
		try {
			const pipeline = await choices.pipeline(pipelineName, cost.pace);
			const saved = await api.savePipeline(pipeline, false).catch(async (e) => {
				const taken = pipelineTaken(e);
				if (taken === null) throw e;
				// Saved over only once the researcher agrees; otherwise the name stays, to be changed.
				const go = await ask(m.newJob.pipelineReplaceConfirm(taken));
				return go ? api.savePipeline(pipeline, true) : null;
			});
			if (!saved) return;
			pipelines = await api.listPipelines();
			naming = null;
			toast(m.newJob.pipelineSaved(saved.name));
		} catch (e) {
			error = describeError(e, m);
		}
	}

	async function start() {
		error = null;
		starting = true;
		try {
			await startJob({
				choices,
				files,
				following,
				pace: () => cost.pace,
				project: from.project,
				ceiling: () => cost.ceilingUsd,
				started
			});
		} catch (e) {
			error = describeError(e, m);
		} finally {
			starting = false;
		}
	}

	/** Set once the job has started: the form is not kept for next time. */
	let done = false;

	function started() {
		done = true;
		forgetForm();
		choices.rememberStarted();
	}

	/** Empties the form, files and all, for a job of another kind. */
	function startOver() {
		done = true;
		forgetForm();
		go({ name: 'new' });
	}

	// The form is kept as it changes, so leaving New job (for Settings, say) loses nothing.
	$effect(() => {
		const form = formNow(choices, files, following, cost, from);
		if (!done) keepForm(form);
	});

	function onKey(e: KeyboardEvent) {
		if (primary(e) && e.key === 'Enter' && ready && !starting && !shortcutsHeld()) {
			e.preventDefault();
			void start();
		}
	}

	onMount(() => {
		// The OCR models' seconds a page and device change as jobs run: read them again.
		void refreshOffline().catch(sayFailure);
		// Opened from a finished job's "Summarise" button: its results are the files.
		const fail = (e: unknown) => (error = describeError(e, m));
		// Coming back to the form left here: only the task's prompts are read again.
		if (kept) {
			choices.loadPrompts().catch(fail);
		} else {
			const begun = opening.like
				? api
						.jobPipeline(opening.like)
						.then((job) => choices.applyPipeline(job, m.newJob.setUpAs(job.name)))
				: choices.loadTask(opening.task ?? choices.mode);
			begun
				.then(() => {
					// Text frozen from a job's corrected results, or an item's pages cut out of its
					// document: already inspected, nothing to do.
					if (opening.sources) {
						files.list = opening.sources.map((source) => ({
							path: source.path,
							source,
							warnings: [],
							error: null,
							pieces: null
						}));
						if (files.list[0]) files.suggest(nameOfFile(files.list[0], true));
					}
					return opening.paths ? files.add(opening.paths) : undefined;
				})
				.catch(fail);
		}
		api
			.listPipelines()
			.then((p) => (pipelines = p))
			.catch(() => undefined);
		following.load();
		const release = takeFiles(m.newJob.dropHere);
		const stop = listenWhileMounted(() => onDrop((paths) => void files.add(paths)));
		return () => {
			release();
			stop();
			files.photos.stop();
			files.sides.stop();
			files.pages.stop();
		};
	});
</script>

<svelte:window onkeydown={onKey} />

<header class="masthead">
	<div>
		<h1>{m.newJob.title}</h1>
		<p class="lede">{m.newJob.lede}</p>
	</div>
	{#if files.list.length > 0 || files.name}
		<button class="btn ghost" title={m.newJob.startOverHint} onclick={startOver}>
			{m.newJob.startOver}
		</button>
	{/if}
</header>
{#if from.project}
	<p class="notice from-project">
		<Icon name="project" size={14} />{m.projects.fromProject(from.project.name)}
	</p>
	{#if isKept(app.projects, from.project.id)}
		<p class="notice from-project"><Icon name="lock" size={14} />{m.projects.keptChoices}</p>
	{/if}
{/if}
{#if choices.keptBy && !(from.project && isKept(app.projects, from.project.id))}
	<p class="notice from-project" role="status">
		<Icon name="lock" size={14} />{m.newJob.keptFiles(choices.keptBy.name)}
	</p>
{/if}

<div class="layout">
	<div class="form steps">
		<PipelineList
			bind:pipelines
			onapply={(p) => choices.applyPipeline(p)}
			onerror={(e) => (error = e)}
		/>

		<InputStep
			{files}
			{choices}
			recordings={cost.estimate?.recording_pieces ?? []}
			onpick={pick}
			onerror={(e) => (error = e)}
		/>

		<TaskStep
			mode={choices.mode}
			ask={choices.youtubeAsk}
			suggested={compatibleTasks}
			forVideos={choices.mode === 'youtube'}
			files={files.list}
			{sources}
			presets={choices.presets}
			drafts={choices.drafts}
			records={choices.records}
			bibliography={choices.bibliography}
			questions={choices.questionSet?.questions.map((q) => q.instructions) ?? []}
			{catalog}
			offeredFormats={choices.offeredFormats}
			namesOf={choices.namesOf}
			sample={choices.sample && choices.paged ? choices.samplePages : null}
			samplePageNumbers={cost.estimate?.sample_page_numbers ?? []}
			recordings={cost.estimate?.recording_pieces ?? []}
			play={picked}
			onpick={(t) => void pick(t).catch((e: unknown) => (error = describeError(e, m)))}
		/>

		{#if choices.mode === 'youtube'}
			<VideoAskStep
				ask={choices.youtubeAsk}
				onask={(next) => {
					picked++;
					choices.askVideo(next).catch((e: unknown) => (error = describeError(e, m)));
				}}
			/>
		{/if}

		{#if !oneModel}<SetupList
				bind:drafts={choices.drafts}
				{catalog}
				{task}
				taskChoices={choices.taskChoices}
				blockers={choices.blockers}
				onadd={() => choices.addSetup()}
				projectNames={from.project
					? () =>
							api.dictionaryView(from.project!.id, null).then((view) => dictionaryNames(view.rows))
					: undefined}
			/>{/if}

		{#if deciding}
			<QuestionSetStep
				{catalog}
				sets={choices.questionSets}
				chosen={choices.drafts[0]?.questionSet}
				model={choices.models[0]}
				single={oneModel}
				resolution={choices.drafts[0]?.resolution}
				seen={detailOf(choices.mode, sources)}
				onchoose={(set) => choices.askQuestions(set)}
				onresolution={(level) => choices.readAt(level)}
			/>
		{:else}
			<PromptStep bind:drafts={choices.drafts} {catalog} {task} presets={choices.presets} />
		{/if}

		<!-- A quick decision's questions are answered whatever the files' language. -->
		{#if !deciding}
			<LanguageStep
				bind:mode={choices.languageMode}
				bind:languages={choices.languages}
				{task}
				models={choices.models}
				ignored={choices.languageIgnored}
			/>
		{/if}
		{#if task === 'translation'}
			<GlossaryStep
				bind:drafts={choices.drafts}
				language={choices.languages[0]}
				languageName={choices.languages[0] ? languageLabel(catalog, choices.languages[0]) : ''}
				project={from.project?.id}
				terms={glossaryTerms(choices.requests[0])}
			/>
		{/if}

		<ReadingOptions
			bind:lineBreaks={choices.lineBreaks}
			bind:together={choices.together}
			bind:togetherPages={choices.togetherPages}
			bind:pageBefore={choices.pageBefore}
			records={choices.records}
			bibliography={choices.bibliography}
			pageBeforeCost={pageBeforeCost(cost.rows)}
			bind:withPage={choices.withPage}
			withPageOffered={choices.withPageOffered}
			linesApply={choices.linesApply}
			pagesTogether={rule.pages_per_call}
			models={choices.models}
			noPrompt={choices.noPrompt}
			pace={cost.pace}
			{sources}
		/>

		{#if cost.economyOffered}
			<PaceDisclosure bind:pace={choices.pace} {cost} {catalog} />
		{/if}

		<OutputStep
			bind:this={outputStep}
			bind:sample={choices.sample}
			bind:samplePages={choices.samplePages}
			bind:sampleSpread={choices.sampleSpread}
			bind:formats={choices.formats}
			bind:destination={choices.destination}
			bind:name={files.name}
			mode={choices.mode}
			{task}
			offered={choices.offeredFormats}
			unplaced={choices.unplaced}
			paged={choices.paged}
			{sources}
			hasSources={sources.length > 0}
		/>

		{#if following.offered}
			<ThenStep
				bind:presetId={following.presetId}
				bind:check={following.check}
				presets={following.presets}
				{task}
				model={modelInfo(catalog, following.draft)?.name ?? following.draft.model}
			/>
		{/if}
	</div>

	<!-- Stays in view while the form scrolls: count, destination, output, cost, and the one action. -->
	<StartPanel
		estimates={cost.rows}
		cost={cost.rowCost}
		total={cost.total}
		video={choices.mode === 'youtube'}
		lengthUnknown={summaries.lengthUnknown}
		inputSummary={summaries.input}
		destination={summaries.destination}
		outputSummary={summaries.output}
		paceLabel={cost.economyOffered && cost.pace === 'economy' ? m.newJob.batchEconomyShort : null}
		hasSources={sources.length > 0}
		{error}
		blocker={readiness.blocker?.text ?? null}
		unblock={startUnblock}
		{ready}
		reading={files.inspecting}
		{starting}
		canSave={choices.drafts.length > 0}
		bind:naming
		bind:ceiling={cost.ceiling}
		analysisAfter={following.chosen() !== undefined}
		withPageNotice={choices.withPage}
		onstart={start}
		onsave={() => void savePipeline()}
	/>
</div>

<style>
	@media (max-width: 700px) {
		.masthead .lede {
			display: none;
		}
	}
	.from-project {
		margin: var(--space-3) var(--space-5) 0;
	}
	/* The cost column is painted the whole height of the form, its line and its ground, so it
	   reaches the foot of the page however long the form; the panel stays in view over it. */
	.layout {
		--panel: 21rem;
		display: grid;
		grid-template-columns: minmax(0, 1fr) var(--panel);
		min-height: calc(100% - 3.5rem);
		background: linear-gradient(
			to right,
			transparent calc(100% - var(--panel)),
			var(--line) calc(100% - var(--panel)),
			var(--line) calc(100% - var(--panel) + 1px),
			var(--surface-1) calc(100% - var(--panel) + 1px)
		);
	}
	.form {
		display: grid;
		/* As wide as the window leaves, whatever the steps hold. */
		grid-template-columns: minmax(0, 1fr);
		align-content: start;
		gap: var(--space-6);
		padding: var(--space-5) var(--space-5) var(--space-7);
	}
	@media (max-width: 1100px) {
		.layout {
			grid-template-columns: minmax(0, 1fr);
			background: none;
		}
	}
	@media (max-width: 760px) {
		.form {
			padding: var(--space-4) var(--space-4) var(--space-6);
		}
	}
	@media (max-width: 520px) {
		.form {
			padding: var(--space-3) var(--space-3) var(--space-5);
			gap: var(--space-5);
		}
		.from-project {
			margin: var(--space-2) var(--space-3) 0;
		}
	}
</style>
