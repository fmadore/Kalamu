<script lang="ts" module>
	import { PageReader, readPage } from '#lib/pageShown.js';
	import { api as tauriApi } from '#lib/tauri.js';

	/** Pages shown last in quick decision review, shared across visits so turning back is instant. */
	const pages = new PageReader(async ({ jobId, sourceId, index }) =>
		readPage(await tauriApi.piecePreview(jobId, sourceId, index))
	);
</script>

<script lang="ts">
	// Reviewing one document of a quick decision job: the source (scan, text file, audio, local
	// video or YouTube) on the left beside its questions, chosen answers, confidence and full
	// probability breakdown on the right. Multi-page/multi-segment sources show the current
	// piece's probabilities beside that piece alongside the combined document-level answers;
	// multi-setup comparisons show every set-up's answers. Where the document belongs to a
	// project, Keep and Set aside sit right above the answers, and the masthead links directly
	// to the job's table and *Sort and decide* view. There is no Correct or Mark as reviewed.
	import { onMount } from 'svelte';
	import AudioPane from './AudioPane.svelte';
	import Icon from './Icon.svelte';
	import PageStrip from './PageStrip.svelte';
	import PiecePager from './PiecePager.svelte';
	import ReviewFrame from './ReviewFrame.svelte';
	import VideoPane from './VideoPane.svelte';
	import type { DecisionTable } from '#lib/bindings/DecisionTable.js';
	import type { DecisionView } from '#lib/bindings/DecisionView.js';
	import type { Job } from '#lib/bindings/Job.js';
	import type { PieceRead } from '#lib/bindings/PieceRead.js';
	import type { PieceRef } from '#lib/bindings/PieceRef.js';
	import type { Question } from '#lib/bindings/Question.js';
	import type { QuestionRead } from '#lib/bindings/QuestionRead.js';
	import type { SetupDecisions } from '#lib/bindings/SetupDecisions.js';
	import type { SourceDecisions } from '#lib/bindings/SourceDecisions.js';
	import { Action } from '#lib/action.svelte.js';
	import {
		breakdown,
		decisionForSource,
		findPiecePlace,
		orderedSetups,
		pieceOffsetMs,
		pieceStripItems,
		setupSiglum,
		sourceKindOf
	} from '#lib/decisionReview.js';
	import { sortAsked, startQuestion } from '#lib/decisionSort.js';
	import {
		pieceName as decisionPieceName,
		probability,
		saidWords,
		unreadPieces
	} from '#lib/decisionTable.js';
	import { describeError, failureText } from '#lib/errors.js';
	import { listNames, messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { unreadPage, type PageShown } from '#lib/pageShown.js';
	import { toast } from '#lib/toast.svelte.js';
	import { api } from '#lib/tauri.js';

	let {
		jobId,
		sourceId,
		start,
		lead: leadSetupId
	}: {
		jobId: string;
		sourceId: string;
		/** The piece index to open on, from 0. */
		start?: number;
		/** The set-up to show first in a multi-setup comparison. */
		lead?: string;
	} = $props();

	const m = messages();
	const t = m.decisions;
	const tag = m.locale.tag;

	let job = $state.raw<Job | null>(null);
	let table = $state.raw<DecisionTable | null>(null);
	let text = $state<string | null>(null);
	let preview = $state.raw<PageShown | null>(null);
	let sortView = $state.raw<DecisionView | null>(null);
	let error = $state<string | null>(null);
	let at = $state(0);
	const deciding = new Action({ report: (message) => toast(message, { kind: 'error' }) });

	const source = $derived(job?.sources.find((s) => s.id === sourceId));
	const sourceKind = $derived(sourceKindOf(source?.kind));
	const paged = $derived(source?.kind === 'pdf' || source?.kind === 'image');
	const setups = $derived(orderedSetups(table?.setups ?? [], leadSetupId));
	const leadSetup = $derived(setups[0]);
	const rowOf = (setup: SetupDecisions | undefined): SourceDecisions | undefined =>
		setup?.sources.find((s) => s.source_id === sourceId);
	const leadRow = $derived(rowOf(leadSetup));
	const pieces = $derived<PieceRead[]>(leadRow?.read.pieces ?? []);
	const several = $derived(pieces.length > 1);
	const shownPiece = $derived(pieces[at] ?? pieces[0]);
	const pageLabels = $derived(source?.pages?.map((p) => p.label));
	const stripItems = $derived(pieceStripItems(pieces, m, source?.kind === 'youtube', pageLabels));
	const currentLabel = $derived(stripItems[at]?.label ?? null);
	const originalFile = $derived(
		shownPiece ? (source?.pages?.[shownPiece.index]?.path ?? null) : null
	);
	const hasAnswers = $derived(
		setups.some((s) => rowOf(s)?.read.pieces.some((p) => p.standing === 'read'))
	);

	const fileDecision = $derived(decisionForSource(sortView, sourceId));
	const linkedProjects = $derived.by(() => {
		if (!fileDecision || fileDecision.documents.length === 0 || !sortView) return [];
		const ids = new Set(fileDecision.documents.map((d) => d.project_id));
		return sortView.projects.filter((p) => ids.has(p.id));
	});
	const projectNames = $derived(listNames(linkedProjects.map((p) => p.name)));

	/** Applied once when `start` is given and pieces load. */
	let started: number | undefined;
	$effect(() => {
		if (start === undefined || started === start || pieces.length === 0) return;
		const place = pieces.findIndex((p) => p.index === start);
		if (place >= 0) {
			started = start;
			at = place;
		}
	});

	/** Load the page preview whenever a paged source's current piece changes. */
	let previewRequest = 0;
	$effect(() => {
		const piece = shownPiece;
		if (!paged || !piece) {
			preview = null;
			return;
		}
		const target = { jobId, sourceId, index: piece.index };
		const kept = pages.kept(target);
		const mine = ++previewRequest;
		preview = kept ?? null;
		if (!kept) {
			void pages.page(target).then(
				(loaded) => {
					if (mine === previewRequest) preview = loaded;
				},
				(e) => {
					if (mine === previewRequest) preview = unreadPage(describeError(e, m));
				}
			);
		}
		for (const neighbour of [pieces[at + 1], pieces[at - 1]]) {
			if (neighbour) pages.ahead({ jobId, sourceId, index: neighbour.index });
		}
	});

	function step(delta: number) {
		at = Math.min(Math.max(at + delta, 0), Math.max(pieces.length - 1, 0));
	}

	function gotoIndex(index: number) {
		const place = pieces.findIndex((p) => p.index === index);
		if (place >= 0) at = place;
	}

	function jumpToPiece(ref: PieceRef) {
		const place = findPiecePlace(pieces, ref);
		if (place >= 0) at = place;
	}

	async function loadDecision(setup: SetupDecisions | undefined) {
		const first = setup?.questions[0];
		if (!setup || !first) return;
		const startedQ = startQuestion(first, [], 1);
		if (!startedQ) return;
		try {
			sortView = await api.decisionSort(jobId, setup.setup_id, sortAsked([startedQ], 'every'), tag);
		} catch {
			sortView = null;
		}
	}

	async function decide(keep: boolean) {
		if (!fileDecision || fileDecision.documents.length === 0) return;
		const again = fileDecision.decision === (keep ? 'keep' : 'set_aside');
		const byProject = new Map<string, string[]>();
		for (const d of fileDecision.documents) {
			byProject.set(d.project_id, [...(byProject.get(d.project_id) ?? []), d.document_id]);
		}
		await deciding.run(async () => {
			let given: string | null = null;
			const takenOff: string[] = [];
			for (const [project, ids] of byProject) {
				const res = await api.decideDocuments(
					project,
					ids,
					again ? 'clear' : keep ? 'keep' : 'set_aside',
					tag
				);
				given = res.given ?? given;
				for (const w of res.taken_off) if (!takenOff.includes(w)) takenOff.push(w);
			}
			await loadDecision(leadSetup);
			toast(
				given ? m.screening.decided(given, 1) : m.screening.decisionTakenOff(listNames(takenOff))
			);
		});
	}

	async function load() {
		error = null;
		try {
			const [readJob, readTable] = await Promise.all([api.getJob(jobId), api.decisionTable(jobId)]);
			job = readJob;
			table = readTable;
			const src = readJob.sources.find((s) => s.id === sourceId);
			if (src?.kind === 'text' || src?.kind === 'captions' || src?.kind === 'ocr_xml') {
				text = await api.sourceText(jobId, sourceId).catch(() => null);
			}
			const firstSetup = orderedSetups(readTable.setups, leadSetupId)[0];
			void loadDecision(firstSetup);
		} catch (e) {
			error = describeError(e, m);
		}
	}

	onMount(() => {
		void load();
	});

	const witness = $derived.by(() => {
		if (!leadSetup) return { label: '', corrected: false };
		return {
			label: leadSetup.label,
			siglum: setups.length > 1 ? setupSiglum(0) : null,
			note: setups.length > 1 ? t.review.comparing(setups.length) : leadSetup.question_set || null,
			corrected: false
		};
	});
</script>

{#snippet questionList(questions: Question[], answers: QuestionRead[], clickable: boolean)}
	<ol class="questions">
		{#each questions as q (q.key)}
			{const read = $derived(answers.find((a) => a.key === q.key))}
			<li class="question">
				<div class="q-head">
					<span class="q-text">{q.instructions}</span>
					{#if read?.said}
						{const w = $derived(saidWords(read.said, t, tag))}
						<span class="q-result">
							<span class="q-answer">{w.answer}</span>
							<span class="q-sure mono">{w.sure}</span>
						</span>
					{:else}
						<span class="muted caption">{t.notAnswered}</span>
					{/if}
				</div>
				{#if read?.said}
					{const w = $derived(saidWords(read.said, t, tag))}
					{const rows = $derived(breakdown(read.said, q, t))}
					{#if w.more || (clickable && read.piece && several)}
						<div class="q-meta caption muted">
							{#if w.more}<span>{w.more}</span>{/if}
							{#if clickable && read.piece && several}
								{const piece = $derived(read.piece)}
								{const named = $derived(decisionPieceName(piece, t))}
								<button
									type="button"
									class="jump"
									aria-label={t.review.goToPiece(named)}
									onclick={() => jumpToPiece(piece)}
								>
									{named}
								</button>
							{/if}
						</div>
					{/if}
					<ul class="spread-list">
						{#each rows as item (item.label)}
							<li class={['spread-row', { chosen: item.chosen }]}>
								<span class="spread-label">{item.label}</span>
								<span class="spread-bar" aria-hidden="true">
									<i style:width="{Math.round(item.probability * 100)}%"></i>
								</span>
								<span class="spread-prob mono">{probability(item.probability, tag)}</span>
							</li>
						{/each}
					</ul>
				{/if}
			</li>
		{/each}
	</ol>
{/snippet}

{#snippet pager()}
	{#if several && shownPiece}
		<PiecePager items={stripItems} index={shownPiece.index} onstep={step} ongoto={gotoIndex} />
	{/if}
{/snippet}

{#snippet actions()}
	{#if hasAnswers}
		<button
			class="btn"
			title={t.looks.sort.label}
			onclick={() => go({ name: 'jobs', jobId, look: 'sort' })}
		>
			<Icon name="scale" size={14} /><span class="label">{t.looks.sort.label}</span>
		</button>
	{/if}
	<button
		class="btn ghost"
		title={t.review.openTable}
		onclick={() => go({ name: 'jobs', jobId, look: 'table' })}
	>
		<Icon name="table" size={14} /><span class="label">{t.review.openTable}</span>
	</button>
{/snippet}

{#snippet player()}
	{#if source?.kind === 'youtube'}
		<VideoPane
			url={source.path}
			title={source.title ?? source.file_name}
			segments={[]}
			transcript={false}
		/>
	{:else if source && (source.kind === 'audio' || source.kind === 'video')}
		<AudioPane
			{jobId}
			setupId={leadSetup?.setup_id}
			{sourceId}
			index={shownPiece?.index ?? 0}
			offsetMs={pieceOffsetMs(shownPiece?.piece)}
			segments={[]}
			transcript={false}
			video={source.kind === 'video'}
		/>
	{/if}
{/snippet}

{#snippet foot()}
	{#if leadSetup}
		<span class="foot-items">
			{#if leadSetup.models.length > 0}
				<span class="mono">{leadSetup.models.join(', ')}</span>
			{/if}
			{#if leadSetup.resolution}
				<span>{t.review.detail(t.details[leadSetup.resolution] ?? leadSetup.resolution)}</span>
			{/if}
		</span>
		<span>{t.review.estimateNote}</span>
	{/if}
{/snippet}

{#snippet strip()}
	{#if several && shownPiece}
		<PageStrip
			{jobId}
			{sourceId}
			items={stripItems}
			current={shownPiece.index}
			{paged}
			tally={false}
			onselect={gotoIndex}
		/>
	{/if}
{/snippet}

<ReviewFrame
	{jobId}
	{sourceId}
	jobName={job?.name ?? null}
	fileName={source?.file_name ?? ''}
	{error}
	{pager}
	{actions}
	reviewed={null}
	onstep={several ? step : undefined}
	source={sourceKind}
	piece={currentLabel}
	original={originalFile}
	{preview}
	{text}
	player={sourceKind === 'player' ? player : undefined}
	{witness}
	label={t.review.paneLabel}
	{foot}
	{strip}
>
	{#if fileDecision && fileDecision.documents.length > 0}
		<div class="decide-bar" role="region" aria-label={t.review.inProject(projectNames)}>
			<div class="decide-about">
				<span class="caption muted">{t.review.inProject(projectNames)}</span>
				{#if fileDecision.decision}
					<span class={['chip', { danger: fileDecision.decision === 'both' }]}>
						<Icon name="tag" size={12} />
						{t.decisionNow[fileDecision.decision]}{#if fileDecision.by_hand}&nbsp;({t.byHand}){/if}
					</span>
				{/if}
			</div>
			<div class="decide-actions">
				<button
					type="button"
					class="btn sm"
					aria-pressed={fileDecision.decision === 'keep'}
					disabled={deciding.busy}
					onclick={() => void decide(true)}
				>
					{t.keep}
				</button>
				<button
					type="button"
					class="btn sm"
					aria-pressed={fileDecision.decision === 'set_aside'}
					disabled={deciding.busy}
					onclick={() => void decide(false)}
				>
					{t.setAside}
				</button>
			</div>
		</div>
	{/if}

	{#if setups.length === 0 && table}
		<p class="muted">{t.review.noAnswers}</p>
	{/if}

	{#each setups as setup, si (setup.setup_id)}
		{const row = $derived(rowOf(setup))}
		{const piece = $derived(
			shownPiece
				? (row?.read.pieces.find((p) => p.index === shownPiece.index) ?? row?.read.pieces[at])
				: row?.read.pieces[0]
		)}
		{const unread = $derived(row ? unreadPieces(row) : { blocked: 0, failed: 0 })}
		<section class="setup-block" aria-label={setups.length > 1 ? setup.label : undefined}>
			{#if setups.length > 1}
				<h2 class="setup-head">
					<i class="siglum">{setupSiglum(si)}</i>
					<span class="mono">{setup.label}</span>
				</h2>
			{/if}

			{#if !row}
				<p class="muted">{t.review.noAnswers}</p>
			{:else if several}
				{#if piece}
					<div class="block">
						<div class="block-head">
							<h3>{t.review.pieceAnswers(decisionPieceName(piece.piece, t))}</h3>
							{#if piece.standing !== 'read'}
								<span class={['standing chip', { danger: piece.standing !== 'waiting' }]}>
									{t.standing[piece.standing]}
								</span>
							{/if}
						</div>
						{#if piece.error || piece.reason}
							<p class="err">{failureText(piece.error, piece.reason, m)}</p>
						{/if}
						{#if piece.standing === 'read'}
							{@render questionList(setup.questions, piece.answers, false)}
						{/if}
					</div>
				{/if}

				<div class="block">
					<div class="block-head">
						<h3>{t.review.wholeDocument}</h3>
						{#if unread.blocked > 0}
							<span class="chip danger">{t.blockedCount(unread.blocked)}</span>
						{/if}
						{#if unread.failed > 0}
							<span class="chip danger">{t.failedCount(unread.failed)}</span>
						{/if}
					</div>
					{@render questionList(setup.questions, row.read.answers, true)}
				</div>
			{:else}
				{#if piece && piece.standing !== 'read'}
					<div class="block-head">
						<span class={['standing chip', { danger: piece.standing !== 'waiting' }]}>
							{t.standing[piece.standing]}
						</span>
					</div>
					{#if piece.error || piece.reason}
						<p class="err">{failureText(piece.error, piece.reason, m)}</p>
					{/if}
				{/if}
				{#if !piece || piece.standing === 'read'}
					{@render questionList(
						setup.questions,
						piece?.answers.length ? piece.answers : row.read.answers,
						false
					)}
				{/if}
			{/if}
		</section>
	{/each}
</ReviewFrame>

<style>
	.decide-bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-2) var(--space-3);
		padding: var(--space-2) var(--space-3);
		margin-bottom: var(--space-4);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		background: var(--surface-1);
	}
	.decide-about {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	.decide-actions {
		display: flex;
		gap: var(--space-2);
	}
	.setup-block {
		display: grid;
		gap: var(--space-5);
	}
	.setup-block + .setup-block {
		margin-top: var(--space-6);
		padding-top: var(--space-5);
		border-top: 1px solid var(--line);
	}
	.setup-head {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--type-sm);
		font-weight: 600;
		color: var(--text-bright);
	}
	.block + .block {
		padding-top: var(--space-4);
		border-top: 1px solid var(--line-soft);
	}
	.block-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	.block-head h3 {
		font-size: var(--type-xs);
		font-weight: 600;
		letter-spacing: 0.02em;
		text-transform: uppercase;
		color: var(--text-muted);
	}
	.standing {
		font-weight: 500;
	}
	.err {
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	.questions {
		display: grid;
		gap: var(--space-4);
	}
	.question {
		display: grid;
		gap: var(--space-2);
		padding-bottom: var(--space-3);
		border-bottom: 1px solid var(--line-soft);
	}
	.question:last-child {
		padding-bottom: 0;
		border-bottom: 0;
	}
	.q-head {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		justify-content: space-between;
		gap: var(--space-1) var(--space-3);
	}
	.q-text {
		font-size: var(--type-sm);
		font-weight: 500;
		color: var(--text-bright);
	}
	.q-result {
		display: inline-flex;
		align-items: baseline;
		gap: var(--space-2);
	}
	.q-answer {
		font-size: var(--type-md);
		font-weight: 600;
		color: var(--text-bright);
	}
	.q-sure {
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	.q-meta {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	.jump {
		padding: 0;
		border: 0;
		background: none;
		color: var(--ink);
		font: inherit;
		text-decoration: underline;
		text-underline-offset: 0.2em;
		cursor: pointer;
	}
	.jump:hover {
		color: var(--ink-hover);
	}
	.spread-list {
		display: grid;
		gap: var(--space-1);
	}
	.spread-row {
		display: grid;
		grid-template-columns: minmax(6rem, 1fr) minmax(4rem, 10rem) 3.25rem;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--type-xs);
		color: var(--text-secondary);
	}
	.spread-row.chosen {
		color: var(--text-bright);
		font-weight: 500;
	}
	.spread-label {
		overflow-wrap: anywhere;
	}
	.spread-bar {
		display: block;
		height: 5px;
		border-radius: 3px;
		background: var(--line);
		overflow: hidden;
	}
	.spread-bar i {
		display: block;
		height: 100%;
		border-radius: 3px;
		background: var(--text-muted);
	}
	.spread-row.chosen .spread-bar i {
		background: var(--ink);
	}
	.spread-prob {
		text-align: right;
	}
	.foot-items {
		display: inline-flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-3);
	}
	@media (forced-colors: active) {
		.spread-bar {
			border: 1px solid CanvasText;
		}
		.spread-bar i {
			forced-color-adjust: none;
			background: CanvasText;
		}
	}
</style>
