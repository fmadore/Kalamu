<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import CompareDialog from './CompareDialog.svelte';
	import DecisionResults from './DecisionResults.svelte';
	import ExportAgain from './ExportAgain.svelte';
	import Icon from './Icon.svelte';
	import ImportedFiles from './ImportedFiles.svelte';
	import ImportedOcrFiles from './ImportedOcrFiles.svelte';
	import JobAgreement from './JobAgreement.svelte';
	import JobFacts from './JobFacts.svelte';
	import JobFiles from './JobFiles.svelte';
	import JobHandoff from './JobHandoff.svelte';
	import JobMenu from './JobMenu.svelte';
	import JobOutputs from './JobOutputs.svelte';
	import JobReferences from './JobReferences.svelte';
	import JobRegisterChecks from './JobRegisterChecks.svelte';
	import JobTranslation from './JobTranslation.svelte';
	import ModelChanged from './ModelChanged.svelte';
	import ModelLoadLine from './ModelLoadLine.svelte';
	import QdaExport from './QdaExport.svelte';
	import SampleBanner from './SampleBanner.svelte';
	import SpendingHold from './SpendingHold.svelte';
	import StepBanner from './StepBanner.svelte';
	import UseTextMenu from './UseTextMenu.svelte';
	import type { Job } from '#lib/bindings/Job.js';
	import type { DerivedState } from '#lib/bindings/DerivedState.js';
	import type { JobScores } from '#lib/bindings/JobScores.js';
	import type { JobAgreement as Agreement } from '#lib/bindings/JobAgreement.js';
	import type { JobProgress } from '#lib/bindings/JobProgress.js';
	import type { PieceAsLeft } from '#lib/bindings/PieceAsLeft.js';
	import type { Unplaced } from '#lib/bindings/Unplaced.js';
	import { Action } from '#lib/action.svelte.js';
	import { providerNameOf } from '#lib/catalogText.js';
	import { offersComparison } from '#lib/compareWith.js';
	import { mayResume } from '#lib/dialogs.js';
	import { formatDateTime, listNames, messages } from '#lib/i18n/index.js';
	import { languageLabel } from '#lib/languages.js';
	import { jobMenuAt, renameJob } from '#lib/jobActions.svelte.js';
	import { rulesFor } from '#lib/newJob.js';
	import { findModel } from '#lib/newJobModels.js';
	import { Paging } from '#lib/paging.svelte.js';
	import { allRecords, isBibliography } from '#lib/records.js';
	import { isSample } from '#lib/sampleNext.svelte.js';
	import { api } from '#lib/tauri.js';
	import { coalesced } from '#lib/coalesced.js';
	import { go } from '#lib/nav.svelte.js';
	import { liveJob } from '#lib/progress.svelte.js';
	import { languageDataOf } from '#lib/readiness.js';
	import { app, refreshJobs } from '#lib/state.svelte.js';

	let { jobId, look }: { jobId: string; look?: 'table' | 'sort' } = $props();
	const m = messages();

	let job = $state<Job | null>(null);
	/** The drawn files' pieces counted, and the pieces held in batches. */
	let progress = $state<JobProgress>({ held: 0, failed_sources: [], files: [], unwritten: [] });
	/** Whether only the files with a failed piece are listed. */
	let onlyFailed = $state(false);
	/** The job's files with a failed piece, drawn or not, as the store last counted them. */
	const failed = $derived(new Set(progress.failed_sources));
	/** Once no file fails any longer (after a retry), the filter stops filtering. */
	const filtering = $derived(onlyFailed && failed.size > 0);
	/** The files listed, in the job's order: every one, or those that failed. */
	const listed = $derived(
		job ? (filtering ? job.sources.filter((s) => failed.has(s.id)) : job.sources) : []
	);
	/** How many of the listed files are drawn. */
	const paging = new Paging();
	const drawnSources = $derived(paging.of(listed).map((s) => s.id));
	/** The drawn files as one value, which changes only when they do: each reading makes a new
	 * list of failed files, and the same files drawn must not be read again for it. */
	const drawnKey = $derived(drawnSources.join(' '));

	function showFailed(only: boolean) {
		onlyFailed = only;
		paging.reset();
	}
	const action = new Action({ after: () => refreshJobs() });
	/** The files the job wrote that are still on disk. */
	let written = $state<string[]>([]);
	/** The formats chosen that it does not write for some of its models or files. */
	let unplaced = $state<Unplaced | null>(null);
	/** The name being typed while the job is renamed. */
	let draftName = $state<string | null>(null);
	/** Error rates against the pages reviewed so far, for tasks that produce text. */
	let scores = $state<JobScores | null>(null);
	/** For an analysis comparing set-ups, how far they agree over the whole job. */
	let agreement = $state<Agreement | null>(null);
	/** For an analysis of frozen text, whether that text was corrected since. */
	let sourcesFrom = $state<DerivedState[]>([]);
	/** The set-up whose text "Analyse this text" freezes, in a comparison. */
	let textSetup = $state('');
	/** Compare with another model is open (#361). */
	let comparing = $state(false);
	/** Where the page's ⋯ menu is open, for the job as it was then. */
	let menu = $state<ReturnType<typeof jobMenuAt>>(null);

	const summary = $derived(app.jobs.find((j) => j.id === jobId));
	const live = $derived(app.live[jobId]);
	const running = $derived(summary?.status === 'running');
	const waitingStep = $derived(app.waiting[jobId]?.state);
	const needsCheck = $derived(summary?.status === 'completed' && summary.pieces_truncated > 0);
	/** Cancel pressed: the pages already sent finish before the job ends, so it says so. */
	let cancelling = $state(false);
	$effect(() => {
		if (!running) cancelling = false;
	});
	/** Paused while the pages in flight finish: they are kept, and Pause again stops them. */
	const pausing = $derived(running && (live?.pausing ?? false));
	const stopped = $derived(summary?.status === 'interrupted' || summary?.status === 'paused');
	/** What the job has cost over all its runs: live while it runs, stored otherwise. */
	const spent = $derived(running && live ? live.spent : (summary?.cost_usd ?? 0));
	/** Pieces the provider's batch service holds, in economy mode. */
	const held = $derived(progress.held);
	/** When the last of the batches is due, as the engine last reported. */
	const dueBy = $derived(Math.max(0, ...Object.values(live?.batches ?? {}).map((b) => b.dueBy)));

	async function load() {
		action.error = null;
		try {
			job = await api.getJob(jobId);
		} catch (e) {
			action.fail(e);
			return;
		}
		textSetup = job.setups[0]?.id ?? '';
		if (job.sources.some((s) => s.derived_from)) {
			sourcesFrom = await api.derivedState(jobId).catch(() => []);
		}
	}

	/** The error rates against the pages reviewed: an extra, so the page stands without them. */
	async function readScores() {
		if (job && rulesFor(app.rules, job.task).yields_text) {
			scores = await api.jobScores(jobId).catch(() => scores);
		}
	}

	/** The agreement between set-ups: an extra like the scores, and only where several set-ups
	 * answered an analysis. */
	async function readAgreement() {
		if (job?.task === 'analysis' && job.setups.length > 1) {
			agreement = await api.jobAgreement(jobId).catch(() => agreement);
		}
	}

	// Read again as answers come in and when the job ends, not only on opening: it stayed at
	// "None yet" on a finished job until the page was left (1.13.0-rc2's C3). The scores too: a
	// comparison made from finished work said that the new model's page could not be scored
	// until the page was left, though it had been read since.
	// Each reading goes over the whole job, so files written in quick succession share one.
	const extras = coalesced(() => Promise.all([readScores(), readAgreement()]));
	$effect(() => {
		void live?.written.length;
		void summary?.status;
		void job;
		extras.ask();
	});

	/** The latest result as the researcher left it, read from the engine for the piece the
	 * job last reported, and the piece it is of: a correction saved in the review shows here,
	 * not the model's text the event carried (#386). */
	let asLeft = $state<{ key: string; piece: PieceAsLeft | null } | null>(null);
	const previewKey = $derived(
		live?.previewOf
			? `${live.previewOf.setupId}/${live.previewOf.sourceId}/${live.previewOf.index}`
			: ''
	);
	/** What *Latest result* shows: the piece as left once read, the event's text until then. */
	const latest = $derived(
		asLeft?.key === previewKey && asLeft.piece
			? asLeft.piece
			: live?.preview
				? { text: live.preview, corrected: false }
				: null
	);
	$effect(() => {
		const of = live?.previewOf;
		const key = previewKey;
		void live?.preview;
		if (!of) return;
		void api
			.pieceAsLeft(jobId, of.setupId, of.sourceId, of.index)
			.then((piece) => {
				if (key === previewKey) asLeft = { key, piece };
			})
			.catch(() => undefined);
	});

	// The written files, read again whenever the job reports new ones.
	const outputs = coalesced(async () => {
		({ files: written, unplaced } = await api.jobOutputs(jobId));
	});
	$effect(() => {
		void live?.written.length;
		void summary?.status;
		outputs.ask();
	});
	onMount(() => () => {
		extras.end();
		outputs.end();
	});

	async function open(path: string) {
		action.error = null;
		try {
			await api.openOutput(jobId, path);
		} catch (e) {
			action.fail(e);
		}
	}

	async function rename() {
		const typed = draftName ?? '';
		draftName = null;
		await action.run(async () => {
			await renameJob(jobId, typed);
		}, null);
	}

	// The list holds the job's name as it is now, renamed here, in the sidebar or from a terminal.
	$effect(() => {
		if (job && summary) job.name = summary.name;
	});

	function renameKeys(e: KeyboardEvent) {
		if (e.key === 'Enter') void rename();
		else if (e.key === 'Escape') draftName = null;
	}

	/** Raised by each reading, so a slower answer for fewer files is dropped. */
	let progressTicket = 0;
	function readProgress(sources: string[]) {
		const ticket = ++progressTicket;
		void api
			.jobProgress(jobId, sources)
			.then((p) => {
				if (ticket === progressTicket) progress = p;
			})
			.catch(() => undefined);
	}

	// The counts of the files drawn, read at once when more, or others, are drawn.
	$effect(() => {
		const drawn = drawnKey;
		if (job) readProgress(drawn ? drawn.split(' ') : []);
	});

	// Read again as progress arrives, at most twice a second while running, and at once when the
	// job pauses or ends so the file counts match Pieces immediately (1.14.0-rc2's J9).
	let timer: ReturnType<typeof setTimeout> | null = null;
	$effect(() => {
		void summary?.pieces_finished;
		void summary?.pieces_failed;
		const status = summary?.status;
		if (status && status !== 'running') {
			if (timer) {
				clearTimeout(timer);
				timer = null;
			}
			// Read job and drawnSources untracked: drawnSources is a new array whenever progress
			// updates, so tracking it here would re-fetch progress in a loop on filtered lists.
			untrack(() => {
				if (job) readProgress(drawnSources);
			});
			return;
		}
		if (timer) return;
		timer = setTimeout(() => {
			timer = null;
			if (job) readProgress(drawnSources);
		}, 500);
	});
	onMount(() => () => {
		if (timer) clearTimeout(timer);
	});

	/** Pauses, cancels, retries or starts the job, its progress followed live. */
	function act(work: () => Promise<void>) {
		return action.run(async () => {
			liveJob(jobId);
			await work();
		});
	}

	/** Starts the job again (`start`: resumed, or its failed pieces retried) once the researcher
	 * agrees to every provider it sends to, as New job asks before a new one. */
	async function resumed(start: (id: string) => Promise<void>) {
		if (await mayResume(jobId, app.catalog)) await start(jobId);
	}

	/** A new analysis of the text as corrected, frozen so later corrections do not change it. */
	async function analyseText(fromJob: string, setup: string) {
		action.error = null;
		try {
			const sources = await api.snapshotJob(fromJob, setup);
			go({ name: 'new', task: 'analysis', sources });
		} catch (e) {
			action.fail(e);
		}
	}

	/** A new analysis job over the text files this job wrote (a table of contents). */
	async function summarise() {
		action.error = null;
		try {
			const paths = await api.jobTextOutputs(jobId);
			if (paths.length === 0) {
				action.error = m.jobs.noTextOutputs;
				return;
			}
			go({ name: 'new', task: 'analysis', paths });
		} catch (e) {
			action.fail(e);
		}
	}

	onMount(() => {
		void load();
	});
</script>

{#if job && summary}
	<header class="masthead">
		<div>
			{#if draftName !== null}
				<!-- svelte-ignore a11y_autofocus -->
				<input
					class="rename"
					type="text"
					aria-label={m.jobs.nameLabel}
					bind:value={draftName}
					onkeydown={renameKeys}
					onblur={rename}
					autofocus
				/>
			{:else}
				<h1>{job.name}</h1>
				<button
					class="btn ghost sm icon"
					title={m.jobs.rename}
					aria-label={m.jobs.rename}
					onclick={() => (draftName = job?.name ?? '')}
				>
					<Icon name="edit" size={14} />
				</button>
			{/if}
			<span
				class={[
					'chip',
					{
						warn: stopped || summary.status === 'pending',
						ok: summary.status === 'completed' && !needsCheck && !waitingStep,
						danger: summary.status === 'completed_with_errors'
					}
				]}
			>
				{m.status[summary.status]}
			</span>
			{#if waitingStep || needsCheck}
				<span class="chip warn">
					{waitingStep ? m.workflows.stepState[waitingStep] : m.shell.toCheck}
				</span>
			{/if}
		</div>
		<div class="actions end">
			{#if running}
				<!-- Pressed again while the pages in flight finish, Pause stops them at once (#388). -->
				<button class="btn" disabled={cancelling} onclick={() => act(() => api.pauseJob(jobId))}>
					<Icon name="pause" size={12} />{pausing ? m.jobs.stopNow : m.jobs.pause}
				</button>
				<button
					class="btn danger"
					disabled={cancelling}
					onclick={() => {
						cancelling = true;
						void act(() => api.cancelJob(jobId));
					}}
				>
					{m.jobs.cancel}
				</button>
				{#if cancelling}
					<p class="muted caption" role="status">{m.jobs.cancelling}</p>
				{:else if pausing}
					<p class="muted caption" role="status">{m.jobs.pausing}</p>
				{/if}
			{:else}
				{#if summary.pieces_failed > 0}
					<button class="btn" onclick={() => act(() => resumed(api.retryFailed))}>
						{m.jobs.retry}
					</button>
				{/if}
				{#if job && rulesFor(app.rules, job.task).yields_text && summary.pieces_finished > 0}
					{#if job.setups.length > 1}
						<select bind:value={textSetup} aria-label={m.jobs.analyseSetup}>
							{#each job.setups as s (s.id)}
								<option value={s.id}>{m.jobs.analyseSetup}{m.common.colon} {s.label}</option>
							{/each}
						</select>
					{/if}
					<UseTextMenu
						{jobId}
						setupId={textSetup}
						task={job.task}
						onerror={(e) => (action.error = e)}
					/>
				{:else if summary.status === 'completed' && summary.task === 'contents'}
					<button class="btn" onclick={summarise}>{m.jobs.summarise}</button>
				{/if}
				{#if offersComparison(summary) && !isSample(job)}
					<!-- A sample offers it beside its rest, in its banner. -->
					<button class="btn" onclick={() => (comparing = true)}>{m.newJob.compareAdd}</button>
				{/if}
				{#if summary.status !== 'completed'}
					<button class="btn primary" onclick={() => act(() => resumed(api.startJob))}>
						<Icon name="play" size={12} />{m.jobs.resume}
					</button>
				{/if}
			{/if}
			<!-- What the lists offer for a job: its project, and deleting it, out of the way here. -->
			<button
				class="btn ghost icon"
				aria-label={m.shell.jobMenu(job.name)}
				title={m.shell.jobMenu(job.name)}
				aria-haspopup="menu"
				onclick={(e) => (menu = jobMenuAt(e, summary))}
			>
				<Icon name="more" size={16} />
			</button>
		</div>
	</header>

	<StepBanner {jobId} />

	{#if job && !running}
		<ModelChanged setups={job.setups} failed={summary.pieces_failed} />
	{/if}

	<!-- How each model runs on its server, as the server said once the first page loaded it
	     (#375). -->
	{#if running && live}
		{#each Object.entries(live.loads) as [key, load] (key)}
			<ModelLoadLine {load} />
		{/each}
	{/if}

	{#each sourcesFrom.filter((d) => d.freshness !== 'current') as d (d.source_id)}
		<p class="banner" role="status">
			{d.freshness === 'changed' ? m.jobs.derivedChanged : m.jobs.derivedGone}
			{#if d.freshness === 'changed'}
				<button class="btn sm" onclick={() => analyseText(d.from.job_id, d.from.setup_id)}>
					{m.jobs.derivedAgain}
				</button>
			{/if}
		</p>
	{/each}

	{#if held > 0 && running && dueBy > 0}
		<p class="banner calm" role="status">
			{m.jobs.waitingNotice(held, formatDateTime(dueBy))}
			{#if live?.restWaits}{m.jobs.restWaits}{/if}
		</p>
	{:else if held > 0 && !running}
		<p class="banner" role="status">{m.jobs.heldNotice(held)}</p>
	{:else if stopped && summary.hold?.kind === 'unreachable'}
		<p class="banner" role="status">
			{m.jobs.unreachableNotice(
				app.catalog ? providerNameOf(app.catalog, summary.hold.provider) : summary.hold.provider
			)}
		</p>
	{:else if stopped && summary.hold?.kind === 'no_consent'}
		<p class="banner" role="status">
			{m.jobs.noConsentNotice(
				app.catalog ? providerNameOf(app.catalog, summary.hold.provider) : summary.hold.provider
			)}
		</p>
	{:else if stopped && (summary.hold?.kind === 'ceiling' || summary.hold?.kind === 'past_estimate' || summary.hold?.kind === 'month')}
		<SpendingHold {jobId} hold={summary.hold} onresume={() => act(() => resumed(api.startJob))} />
	{:else if stopped && summary.hold?.kind === 'not_downloaded'}
		{const hold = $derived(summary.hold)}
		{const languages = $derived(languageDataOf(hold.model))}
		<p class="banner" role="status">
			{languages && app.catalog
				? m.jobs.languageDataNotice(
						listNames(languages.map((code) => languageLabel(app.catalog!, code)))
					)
				: m.jobs.notDownloadedNotice(
						hold.model === 'speaker-diarisation'
							? m.settings.diarisationName
							: ((app.catalog && findModel(app.catalog, hold.provider, hold.model)?.name) ??
									hold.model)
					)}
			<button class="btn sm" onclick={() => go({ name: 'settings', tab: 'offline' })}>
				{m.newJob.openSettings}
			</button>
		</p>
	{:else if stopped && summary.hold?.kind === 'disk_full'}
		<p class="banner" role="status">
			{m.jobs.diskFullNotice(
				summary.hold.folder ?? null,
				summary.hold.free_bytes == null ? null : m.settings.size(summary.hold.free_bytes)
			)}
		</p>
	{:else if stopped}
		<p class="banner" role="status">
			{summary.status === 'paused' ? m.jobs.pausedNotice : m.jobs.interruptedNotice}
		</p>
	{/if}

	{#if progress.unwritten.length > 0 && !running}
		<div class="banner" role="status">
			<p>{m.jobs.unwrittenNotice}</p>
			<ul class="bulleted">
				{#each progress.unwritten as u (`${u.setup_id}/${u.source_id}`)}
					<li>
						{job?.sources.find((s) => s.id === u.source_id)?.file_name ??
							''}{#if (job?.setups.length ?? 0) > 1}
							({job?.setups.find((s) => s.id === u.setup_id)?.label}){/if}{m.common.colon}
						{u.error}
					</li>
				{/each}
			</ul>
		</div>
	{/if}

	<div class="body">
		{#if action.error}<p class="chip danger">{action.error}</p>{/if}

		<!-- A sample, once read: the rest, or another model on the same pages. -->
		{#if isSample(job) && !running && summary.pieces_finished > 0}
			<SampleBanner {job} />
		{/if}

		<JobHandoff {jobId} />

		<JobFacts {job} {summary} {spent} {scores} />

		{#if summary.imported}
			{#if job.task === 'text_extraction'}
				<ImportedOcrFiles {job} {paging} />
				<ExportAgain {jobId} task={job.task} title={m.ocrXml.export} />
			{:else}
				<ImportedFiles {job} {paging} />
				<ExportAgain {jobId} task={job.task} title={m.transcripts.export} />
			{/if}
		{:else}
			<JobFiles
				{jobId}
				{job}
				sources={listed}
				failedCount={failed.size}
				{filtering}
				onfilter={showFailed}
				{progress}
				{paging}
				{scores}
				reviewable={job.task !== 'quick_decision'}
			/>
		{/if}

		{#if job.task === 'quick_decision'}
			<!-- Read again as each page is answered, and when the job ends. -->
			<DecisionResults
				{jobId}
				opening={look}
				answered={summary.pieces_finished +
					Object.values(live?.pieces ?? {}).filter((p) =>
						['done', 'cached', 'failed'].includes(p.status)
					).length}
			/>
		{/if}

		{#if isBibliography(job.setups[0]?.prompt.schema) && summary.pieces_finished > 0}
			<JobReferences {job} finished={summary.pieces_finished} written={live?.written.length ?? 0} />
		{:else if allRecords([job.setups[0]?.prompt.schema]) && summary.pieces_finished > 0}
			<JobRegisterChecks
				{job}
				finished={summary.pieces_finished}
				written={live?.written.length ?? 0}
			/>
		{/if}

		{#if job.task === 'translation' && summary.pieces_finished > 0}
			<JobTranslation
				{job}
				finished={summary.pieces_finished}
				written={live?.written.length ?? 0}
			/>
		{/if}

		{#if agreement && agreement.fields.length > 0}
			<JobAgreement {agreement} setups={job.setups} />
		{/if}

		{#if latest && job.task !== 'quick_decision'}
			<section aria-labelledby="preview-head" class="files">
				<h2 id="preview-head">{m.jobs.livePreview}</h2>
				{#if latest.corrected}
					<p class="muted said">{m.jobs.livePreviewCorrected}</p>
				{/if}
				<pre class="preview own-direction">{latest.text}</pre>
			</section>
		{/if}

		{#if written.length > 0}
			<JobOutputs {job} {written} {unplaced} onopen={open} />
		{/if}
		{#if summary.pieces_finished > 0}
			<QdaExport {job} />
		{/if}
	</div>

	{#if comparing}
		<CompareDialog {job} onclose={() => (comparing = false)} />
	{/if}
	{#if menu}
		{const at = $derived(menu)}
		<JobMenu
			job={at.job}
			x={at.x}
			y={at.y}
			onrename={() => (draftName = job?.name ?? '')}
			onclose={() => (menu = null)}
		/>
	{/if}
{:else if action.error}
	<!-- The job could not be read: why, and a way to try again, rather than a blank page. -->
	<header class="masthead">
		<div><h1>{summary?.name ?? m.jobs.title}</h1></div>
	</header>
	<div class="body">
		<p class="chip danger" role="alert">{action.error}</p>
		<div><button class="btn" onclick={() => void load()}>{m.unexpected.retry}</button></div>
	</div>
{/if}

<style>
	/* At the right of the title, or under it where the two do not fit side by side. */
	.masthead .actions {
		margin-inline-start: auto;
	}
	.banner ul {
		margin-top: var(--space-1);
	}
	.body {
		display: grid;
		gap: var(--space-6);
		padding: var(--space-5) var(--space-5) var(--space-7);
	}
	.files {
		display: grid;
		gap: var(--space-3);
	}
	.said {
		font-size: var(--type-sm);
	}
	.preview {
		margin: 0;
		padding: var(--space-4);
		background: var(--surface-1);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		font-family: var(--font-text);
		font-size: var(--type-lg);
		line-height: 1.6;
		white-space: pre-wrap;
		max-height: 16rem;
		overflow: auto;
	}
	/* The job's name being typed, in place of the title and at its size. */
	.rename {
		min-width: min(28rem, 100%);
		font-size: var(--type-xl);
		font-weight: 600;
	}
	@media (max-width: 820px) {
		.body {
			padding: var(--space-4);
		}
	}
</style>
