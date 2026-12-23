<script lang="ts">
	import Icon from './Icon.svelte';
	import { onMount } from 'svelte';
	import FileList from './FileList.svelte';
	import GlossaryStep from './GlossaryStep.svelte';
	import LanguageStep from './LanguageStep.svelte';
	import LinkList from './LinkList.svelte';
	import TaskStep from './TaskStep.svelte';
	import VideoAskStep from './VideoAskStep.svelte';
	import OutputStep from './OutputStep.svelte';
	import PaceStep from './PaceStep.svelte';
	import PageOrder from './PageOrder.svelte';
	import PipelineList from './PipelineList.svelte';
	import PromptStep from './PromptStep.svelte';
	import QuestionSetStep from './QuestionSetStep.svelte';
	import ReadingOptions from './ReadingOptions.svelte';
	import SampleOffer from './SampleOffer.svelte';
	import SetAsideNotice from './SetAsideNotice.svelte';
	import SetupList from './SetupList.svelte';
	import StartPanel from './StartPanel.svelte';
	import ThenStep from './ThenStep.svelte';
	import type { Blocker } from '#lib/bindings/Blocker.js';
	import type { Estimate } from '#lib/bindings/Estimate.js';
	import type { EstimateRow } from '#lib/bindings/EstimateRow.js';
	import type { Pace } from '#lib/bindings/Pace.js';
	import type { Pipeline } from '#lib/bindings/Pipeline.js';
	import type { SourceFile } from '#lib/bindings/SourceFile.js';
	import type { Task } from '#lib/bindings/Task.js';
	import { describeError } from '#lib/errors.js';
	import { exchangeRate, formatUsd, messages } from '#lib/i18n/index.js';
	import { followEstimate, tooLongOf } from '#lib/newJobEstimate.svelte.js';
	import { primary } from '#lib/platform.js';
	import { languageLabel } from '#lib/languages.js';
	import {
		type Mode,
		nameOfFile,
		forgetForm,
		formToOpen,
		glossaryTerms,
		keepForm
	} from '#lib/newJob.js';
	import { isKept } from '#lib/keptHere.js';
	import { fromLibrary } from '#lib/library.js';
	import LibraryDialog from './LibraryDialog.svelte';
	import { JobChoices } from '#lib/newJobChoices.svelte.js';
	import { JobFiles } from '#lib/newJobFiles.svelte.js';
	import { asksQuestion, dictionaryNames, findModel, modelInfo } from '#lib/newJobModels.js';
	import { longest, offersSample, SAMPLE_PAGES } from '#lib/newJobSample.js';
	import { startJob } from '#lib/newJobStart.svelte.js';
	import {
		compatibleModes,
		describeDestinations,
		resolveStartBlocker,
		summarizeInput,
		summarizeOutput
	} from '#lib/newJobSummary.js';
	import { pageBeforeCost } from '#lib/records.js';
	import { formatCeilingInput, parseCeilingInCurrency } from '#lib/spending.js';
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
		opening?: { task?: Task; paths?: string[]; sources?: SourceFile[]; project?: FromProject };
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
			frozen: from.frozen,
			error: (message) => (error = message)
		},
		kept
	);
	/** The task, its set-ups and the settings they share. */
	const choices: JobChoices = new JobChoices(files, kept, from.project?.id);
	/** The analysis that can follow the reading. */
	const following = new FollowingAnalysis(choices, kept);
	const task = $derived(choices.task);
	const rule = $derived(choices.rule);
	const catalog = $derived(choices.catalog);
	const sources = $derived(files.sources);

	let estimate = $state<Estimate | null>(null);
	const estimates = $derived(estimate?.rows ?? []);
	let error = $state<string | null>(null);
	let starting = $state(false);
	let pipelines = $state<Pipeline[]>([]);
	/** The name being typed for a new pipeline, while saving one. */
	let naming = $state<string | null>(null);
	/** Times a task was picked, so its diagram plays; opening New job shows it at rest. */
	let picked = $state(0);
	/** Add from a digital library (IIIF) is open. */
	let libraryOpen = $state(false);

	/** Moves the files set aside to a task that reads them. */
	async function switchTo(next: Mode) {
		const move = files.setAside?.move ?? [];
		files.setAside = null;
		picked++;
		await choices.loadTask(next);
		await files.add(move);
	}

	/** A video, or pages fetched from a library, have no folder to write beside. */
	const needsFolder = $derived(choices.mode === 'youtube' || sources.some(fromLibrary));

	/** A text too long for a model chosen, which the engine would refuse: Start stays off. */
	const tooLong = $derived(tooLongOf(estimate, catalog, m));

	/** The name of the model a blocker Rust named is about: a set-up's own, or the one that
	 * combines its table of contents. */
	const blockedName = (reason: Blocker) => {
		const found = choices.blockers.find((b) => b.reason === reason);
		const d = found && choices.drafts[found.setup];
		if (!found || !d) return null;
		const [provider, model] = found.merge ? [d.mergeProvider, d.mergeModel] : [d.provider, d.model];
		return findModel(catalog, provider, model)?.name ?? model;
	};
	/** The name of the first offline model chosen that is not downloaded, which Start waits for
	 * (#379); none when every one is on this computer. Also covers offline speaker labelling when
	 * Label speakers is on for Whisper or Cohere Transcribe 2 (#310). */
	const notDownloaded = $derived(
		blockedName('not_downloaded') ??
			(choices.blockers.some((b) => b.reason === 'speakers_not_downloaded')
				? m.settings.diarisationName
				: null)
	);
	/** The name of the first model chosen that nothing on this computer runs. */
	const cannotRunHere = $derived(blockedName('unavailable'));

	/** A quick decision: its question set in place of the prompt, its model named when it is the
	 * only one. */
	const deciding = $derived(task === 'quick_decision');
	const oneModel = $derived(deciding && choices.taskChoices.offered_count <= 1);

	/** *Does it speak of my question?* chosen with no question written under it (#51). */
	const questionMissing = $derived(
		choices.drafts.some((d) => asksQuestion(catalog, task, d) && !d.question?.trim())
	);

	let outputStep = $state<ReturnType<typeof OutputStep>>();
	const selectedFormats = $derived(outputStep?.selectedFormats() ?? []);
	const ready = $derived(
		sources.length > 0 &&
			!choices.offCatalog &&
			choices.languagesReady &&
			choices.drafts.length > 0 &&
			choices.setupsReady &&
			(!needsFolder || choices.destination.kind === 'folder') &&
			selectedFormats.length > 0 &&
			tooLong === null &&
			!questionMissing &&
			!choices.needsQuestions
	);

	followEstimate(
		() => ({
			task,
			sources: $state.snapshot(sources),
			setups: $state.snapshot(choices.requests),
			sample_pages: choices.sample && choices.paged ? choices.samplePages : null,
			sample_spread: choices.sample && choices.paged && choices.sampleSpread
		}),
		(e) => (estimate = e)
	);

	/** Economy mode is offered when one of the chosen models goes through a batch service. */
	const economyOffered = $derived(
		choices.mode !== 'youtube' && estimates.some((r) => r.estimate.economy_usd !== null)
	);
	const chosenPace = $derived<Pace>(economyOffered ? choices.pace : 'fast');
	/** Disclosed batching stays open whenever economy batching is active (from a pipeline or user). */
	let paceOpen = $state(false);
	$effect(() => {
		if (choices.pace === 'economy') paceOpen = true;
	});
	/** A model's cost at a pace; one without a batch service costs the same either way. */
	const rowCost = (row: EstimateRow, at: Pace) =>
		at === 'economy' ? (row.estimate.economy_usd ?? row.estimate.usd) : row.estimate.usd;
	/** The whole job at a pace, as the engine sums it; none while a price or a video's length
	 * is unknown. */
	const totalFor = (at: Pace) =>
		(at === 'economy' ? estimate?.total_economy_usd : estimate?.total_usd) ?? null;
	const totalEstimate = $derived(totalFor(chosenPace));
	const batchSummary = $derived.by(() => {
		if (chosenPace === 'economy') return m.newJob.batchEconomyShort;
		const economy = totalFor('economy');
		const fast = totalFor('fast');
		if (economy !== null && (fast === null || economy < fast)) {
			return `${m.newJob.batchFastShort} · ${m.newJob.batchSaveHint(formatUsd(economy))}`;
		}
		return m.newJob.batchFastShort;
	});

	/** Tasks compatible with the files or videos already added, using shared eligibility rules. */
	const compatibleTasks = $derived(compatibleModes(app.rules, files.list));
	const lengthUnknown = $derived(
		sources.some((s) => (s.kind === 'audio' || s.kind === 'video') && s.duration_ms === null)
	);
	const keptProjectName = $derived(
		from.project && isKept(app.projects, from.project.id)
			? from.project.name
			: (choices.keptBy?.name ?? null)
	);
	const destinationSummary = $derived(
		describeDestinations({
			catalog,
			fullCatalog: app.catalog,
			drafts: choices.activeDrafts,
			task,
			mode: choices.mode,
			followingDraft: following.chosen() ? following.draft : null,
			kept: choices.kept,
			keptName: keptProjectName,
			offCatalog: choices.offCatalog,
			m
		})
	);
	const inputSummary = $derived(
		summarizeInput({
			sources,
			mode: choices.mode,
			sample: choices.sample,
			paged: choices.paged,
			samplePages: choices.samplePages,
			sampleSpread: choices.sampleSpread,
			lengthUnknown,
			m
		})
	);
	const outputSummary = $derived(
		summarizeOutput({
			formats: selectedFormats,
			destination: choices.destination,
			needsFolder,
			m
		})
	);

	/** Why Start is unavailable, explained inline at Start. */
	const startBlock = $derived(
		resolveStartBlocker({
			tooLong,
			notDownloaded,
			offCatalog: choices.offCatalog,
			kept: choices.kept,
			keptBy: choices.keptBy,
			fromProject: !!from.project,
			catalog,
			mode: choices.mode,
			drafts: choices.drafts,
			blockers: choices.blockers,
			cannotRunHere,
			sourcesCount: sources.length,
			needsFolder,
			destination: choices.destination,
			languageBlocker: choices.languageBlocker,
			questionMissing,
			needsQuestions: choices.needsQuestions,
			formatsCount: selectedFormats.length,
			m
		})
	);
	const startUnblock = $derived.by(() => {
		const target = startBlock?.unblock;
		return target
			? { label: target.label, open: () => go({ name: 'settings', tab: target.tab }) }
			: null;
	});

	async function savePipeline() {
		const pipelineName = naming?.trim();
		if (!pipelineName) return;
		error = null;
		try {
			const saved = await api.savePipeline(await choices.pipeline(pipelineName, chosenPace));
			pipelines = await api.listPipelines();
			naming = null;
			toast(m.newJob.pipelineSaved(saved.name));
		} catch (e) {
			error = describeError(e, m);
		}
	}

	/** Stop at…: the default ceiling from Settings › Spending, as typed at Start (#281). */
	let ceiling = $state(formatCeilingInput(app.settings?.default_ceiling_usd, exchangeRate()));

	async function start() {
		error = null;
		starting = true;
		try {
			await startJob({
				choices,
				files,
				following,
				pace: () => chosenPace,
				project: from.project,
				ceiling: () => parseCeilingInCurrency(ceiling, exchangeRate()),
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
		const form = {
			mode: choices.mode,
			youtubeAsk: choices.youtubeAsk,
			files: $state.snapshot(files.list),
			frozen: from.frozen,
			project: from.project,
			languageMode: choices.languageMode,
			languages: $state.snapshot(choices.languages),
			lineBreaks: choices.lineBreaks,
			pace: choices.pace,
			drafts: $state.snapshot(choices.drafts),
			sample: choices.sample,
			samplePages: choices.samplePages,
			sampleSpread: choices.sampleSpread,
			together: choices.together,
			togetherPages: choices.togetherPages,
			formats: $state.snapshot(choices.formats),
			destination: $state.snapshot(choices.destination),
			name: files.name,
			suggested: files.suggested,
			fromFiles: files.fromFiles,
			thenPreset: following.presetId,
			thenCheck: following.check,
			grouping: files.grouping,
			pageDoc: $state.snapshot(files.pageDoc),
			docName: files.docName,
			byHand: files.byHand
		};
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
			api
				.listPresets(task)
				.then((p) => {
					choices.presets = p;
				})
				.catch(fail);
		} else {
			choices
				.loadTask(opening.task ?? choices.mode)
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
		};
	});
</script>

{#snippet inputs()}
	{#if choices.mode === 'youtube'}
		<LinkList
			bind:links={files.list}
			onadd={(added) => {
				const titled = added.find((l) => l.source?.title)?.source?.title;
				if (titled) files.suggest(titled);
			}}
			onerror={(e) => (error = e)}
		/>
	{:else}
		<FileList
			bind:files={files.list}
			{task}
			inspecting={files.inspecting}
			onadd={(paths) => files.add(paths)}
			photos={files.photos}
			onleaveout={(id) => files.leaveOut(id)}
			onlibrary={rule.page_documents ? () => (libraryOpen = true) : undefined}
			onextracttext={rule.reads_text_layer
				? () => {
						picked++;
						void choices.loadTask('text_extraction');
					}
				: undefined}
			recordings={estimate?.recording_pieces ?? []}
		/>
		{#if files.oneOffered}
			<PageOrder
				bind:grouping={files.grouping}
				bind:doc={files.pageDoc}
				bind:name={files.docName}
				bind:byHand={files.byHand}
				sorting={files.sorting}
				onnatural={() => void files.orderPages(true)}
			/>
		{/if}
		<!-- A long document: a few pages first, a sample the results step also shows. -->
		{#if offersSample(task, choices.paged, sources) && (!choices.sample || choices.sampleSpread)}
			<SampleOffer
				pages={longest(sources)}
				n={choices.sample ? choices.samplePages : SAMPLE_PAGES}
				chosen={choices.sample}
				two={choices.drafts.length > 1}
				comparable={choices.drafts.length > 1 || choices.secondDraft() !== null}
				ontry={(two) => choices.trySample(two)}
				onevery={() => choices.readEveryPage()}
			/>
		{/if}
	{/if}

	{#if files.setAside}
		<SetAsideNotice
			aside={files.setAside}
			mode={choices.mode}
			onswitch={(reader) => switchTo(reader).catch((e: unknown) => (error = describeError(e, m)))}
			ondismiss={() => (files.setAside = null)}
		/>
	{/if}
{/snippet}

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

		{@render inputs()}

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
			{catalog}
			offeredFormats={choices.offeredFormats}
			namesOf={choices.namesOf}
			sample={choices.sample && choices.paged ? choices.samplePages : null}
			samplePageNumbers={estimate?.sample_page_numbers ?? []}
			recordings={estimate?.recording_pieces ?? []}
			play={picked}
			onpick={(t) => {
				picked++;
				choices.loadTask(t).catch((e: unknown) => (error = describeError(e, m)));
			}}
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
			pageBeforeCost={pageBeforeCost(estimates)}
			bind:withPage={choices.withPage}
			withPageOffered={choices.withPageOffered}
			linesApply={choices.linesApply}
			pagesTogether={rule.pages_per_call}
			models={choices.models}
			noPrompt={choices.noPrompt}
			pace={chosenPace}
			{sources}
		/>

		{#if economyOffered}
			<details class="pace-disclosure" bind:open={paceOpen}>
				<summary>
					<Icon name="chevron" size={14} />
					<span>{m.newJob.batchDisclosure}</span>
					<span class="disclosure-meta">{batchSummary}</span>
				</summary>
				<div class="pace-body">
					<PaceStep bind:pace={choices.pace} {estimates} {catalog} {totalFor} />
				</div>
			</details>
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
		{estimates}
		cost={(row) => rowCost(row, chosenPace)}
		total={totalEstimate}
		video={choices.mode === 'youtube'}
		{lengthUnknown}
		{inputSummary}
		destination={destinationSummary}
		{outputSummary}
		paceLabel={economyOffered && chosenPace === 'economy' ? m.newJob.batchEconomyShort : null}
		hasSources={sources.length > 0}
		{error}
		blocker={startBlock?.text ?? null}
		unblock={startUnblock}
		{ready}
		{starting}
		canSave={choices.drafts.length > 0}
		bind:naming
		bind:ceiling
		analysisAfter={following.chosen() !== undefined}
		withPageNotice={choices.withPage}
		onstart={start}
		onsave={() => void savePipeline()}
	/>
</div>

{#if libraryOpen}
	<LibraryDialog
		onclose={() => (libraryOpen = false)}
		ondone={(fetched) => {
			libraryOpen = false;
			files.addLibrary(fetched);
		}}
	/>
{/if}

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
		padding: var(--space-5) var(--space-6) var(--space-7);
	}
	.pace-disclosure {
		margin-left: 2.75rem;
		min-width: 0;
		max-width: calc(100% - 2.75rem);
	}
	.pace-disclosure summary {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1) var(--space-2);
		min-height: var(--control-sm);
		list-style: none;
		color: var(--text-secondary);
		font-size: var(--type-sm);
		font-weight: 500;
		cursor: pointer;
	}
	.pace-disclosure summary::-webkit-details-marker {
		display: none;
	}
	.pace-disclosure summary:hover {
		color: var(--text-bright);
	}
	.pace-disclosure summary :global(.icon) {
		transition: transform 120ms ease-out;
	}
	.pace-disclosure[open] summary :global(.icon) {
		transform: rotate(90deg);
	}
	.disclosure-meta {
		font-size: var(--type-xs);
		font-weight: 400;
		color: var(--text-muted);
	}
	.pace-body {
		margin-top: var(--space-3);
	}
	.pace-body :global(.step) {
		padding-left: 0;
	}
	.pace-body :global(.step::before) {
		content: none;
		counter-increment: none;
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
