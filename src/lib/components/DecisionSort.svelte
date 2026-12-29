<script lang="ts">
	// *Sort and decide* on a quick decision's job page: the files sorted by one question, two
	// thresholds that split them into kept, to check and set aside, the files to check filtered,
	// Keep and Set aside given by hand, and the decisions applied to the project's documents as
	// its Kept and Set aside tags. Where each file falls is Rust's (`decision_sort`), as are the
	// tags given (`apply_decisions`, `decide_documents`); this holds the controls. Each application
	// is recorded as a memo on the job, shown under the cards.
	import DecisionCard from './DecisionCard.svelte';
	import Dialog from './Dialog.svelte';
	import MemoPanel from './MemoPanel.svelte';
	import MoreRows from './MoreRows.svelte';
	import ThresholdCheck from './ThresholdCheck.svelte';
	import ThresholdSlider from './ThresholdSlider.svelte';
	import type { DecisionView } from '#lib/bindings/DecisionView.js';
	import type { Question } from '#lib/bindings/Question.js';
	import type { SetupDecisions } from '#lib/bindings/SetupDecisions.js';
	import type { SortAsked } from '#lib/bindings/SortAsked.js';
	import { Action } from '#lib/action.svelte.js';
	import {
		count,
		moved,
		shownPlaces,
		startingThresholds,
		thresholdRange,
		thresholdText,
		type Shown
	} from '#lib/decisionSort.js';
	import { listNames, messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { Paging } from '#lib/paging.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { api } from '#lib/tauri.js';

	let { jobId, setups, answered }: { jobId: string; setups: SetupDecisions[]; answered: number } =
		$props();
	const m = messages();
	const t = m.decisions;
	const tag = m.locale.tag;

	/** Wait this long after a threshold stops moving before asking Rust again. */
	const SETTLE_MS = 150;

	let setupId = $state<string | null>(null);
	const setup = $derived(setups.find((s) => s.setup_id === setupId) ?? setups[0]);
	let questionKey = $state<string | null>(null);
	const question = $derived<Question | undefined>(
		setup?.questions.find((q) => q.key === questionKey) ?? setup?.questions[0]
	);
	let optionId = $state<string | null>(null);
	const option = $derived(
		question?.kind.type === 'choice'
			? (question.kind.options.find((o) => o.id === optionId)?.id ??
					question.kind.options[0]?.id ??
					null)
			: null
	);
	const range = $derived(question ? thresholdRange(question) : { min: 0, max: 1, step: 0.01 });
	let lower = $state(0.3);
	let upper = $state(0.7);
	let shown = $state<Shown>('all');
	let view = $state.raw<DecisionView | null>(null);
	/** The last view read for this question, kept while a threshold moves. */
	let lastView = $state.raw<DecisionView | null>(null);
	let currentPreview = $state(false);
	let memoProjects = $state.raw<DecisionView['projects']>([]);
	const memoTarget = $derived({ kind: 'job' as const, job_id: jobId });
	/** Bumped after a decision is given, to read the view again. */
	let given = $state(0);
	const action = new Action();
	const deciding = new Action();
	const paging = new Paging(60);
	let grid = $state<HTMLElement | null>(null);

	/** The thresholds being checked on a sample: the files then hide what the model answered. */
	let checking = $state(false);
	let sample = $state(50);
	let asking = $state(false);
	let overwrite = $state(false);
	let clearCheck = $state(false);

	// A question chosen starts from its own thresholds.
	let startedFor = '';
	$effect.pre(() => {
		const key = question ? `${setup?.setup_id}/${question.key}` : '';
		if (!question || key === startedFor) return;
		startedFor = key;
		const start = startingThresholds(question);
		lower = start.lower;
		upper = start.upper;
		shown = 'all';
		paging.reset();
	});

	$effect.pre(() => {
		void jobId;
		void setup?.setup_id;
		void question?.key;
		void option;
		lastView = null;
	});

	const asked = $derived<SortAsked | null>(
		question
			? {
					question: question.key,
					...(option ? { option } : {}),
					keep_at: upper,
					set_aside_below: lower
				}
			: null
	);

	$effect.pre(() => {
		// Changing a threshold must leave an unfinished memo in place.
		void jobId;
		void setup?.setup_id;
		void asked;
		view = null;
	});

	$effect(() => {
		void answered;
		void given;
		// Invalidate the confirmation immediately, including during the debounce.
		currentPreview = false;
		asking = false;
		let current = true;
		const id = jobId;
		const want = asked;
		const setupNow = setup?.setup_id ?? null;
		if (!want) return;
		const timer = setTimeout(() => {
			void api.decisionSort(id, setupNow, want, tag).then(
				(read) => {
					if (current) {
						view = read;
						lastView = read;
						memoProjects = read.projects;
						currentPreview = true;
						action.error = null;
					}
				},
				(e) => {
					if (current) action.fail(e);
				}
			);
		}, SETTLE_MS);
		return () => {
			current = false;
			clearTimeout(timer);
		};
	});

	const counts = $derived(view?.sort.counts ?? null);
	const places = $derived(view ? shownPlaces(view.sort.files, shown) : []);
	const drawn = $derived(paging.of(places));
	const projectNames = $derived(listNames((view?.projects ?? []).map((p) => p.name)));
	const keptSome = $derived(view?.decisions.some((d) => d.decision === 'keep') ?? false);
	const rowOf = (sourceId: string) => setup?.sources.find((s) => s.source_id === sourceId);

	function moveLower(v: number) {
		lower = moved(v, range, { atMost: upper });
	}
	function moveUpper(v: number) {
		upper = moved(v, range, { atLeast: lower });
	}

	/** Keep or Set aside a file's documents by hand, in each project; the same again takes it
	 * off, as on the project's page. */
	async function decide(place: number, keep: boolean) {
		if (!view || !currentPreview) return;
		const decided = view.decisions[place];
		// In a sample, a decision an earlier Apply gave is not shown: giving it is deciding.
		const again =
			decided.decision === (keep ? 'keep' : 'set_aside') && (decided.by_hand || !checking);
		const byProject = new Map<string, string[]>();
		for (const d of decided.documents) {
			byProject.set(d.project_id, [...(byProject.get(d.project_id) ?? []), d.document_id]);
		}
		await deciding.run(
			async () => {
				for (const [project, ids] of byProject) {
					await api.decideDocuments(
						project,
						ids,
						again ? 'clear' : keep ? 'keep' : 'set_aside',
						tag
					);
				}
			},
			() => given++
		);
	}

	async function apply() {
		if (!currentPreview || !view || !asked || !asking) return;
		const want = asked;
		await deciding.run(
			() =>
				api.applyDecisions(
					jobId,
					setup?.setup_id ?? null,
					want,
					{
						overwrite_by_hand: overwrite,
						clear_check: clearCheck,
						...(checking ? { sample } : {})
					},
					tag
				),
			(applied) => {
				asking = false;
				const sum = (f: (a: (typeof applied)[number]) => number) =>
					applied.reduce((n, a) => n + f(a), 0);
				toast(
					t.applied(
						sum((a) => a.kept),
						sum((a) => a.set_aside),
						sum((a) => a.left_by_hand)
					)
				);
				given++;
			}
		);
	}
</script>

<section class="sort" aria-labelledby="sort-title">
	<h2 id="sort-title">{t.sortTitle}</h2>

	<div class="choose">
		{#if setups.length > 1}
			<label class="field">
				<span>{t.sortSetup}</span>
				<select value={setup?.setup_id} onchange={(e) => (setupId = e.currentTarget.value)}>
					{#each setups as s (s.setup_id)}<option value={s.setup_id}>{s.label}</option>{/each}
				</select>
			</label>
		{/if}
		{#if setup}
			<label class="field">
				<span>{t.sortQuestion}</span>
				<select value={question?.key} onchange={(e) => (questionKey = e.currentTarget.value)}>
					{#each setup.questions as q (q.key)}<option value={q.key}>{q.instructions}</option>{/each}
				</select>
			</label>
		{/if}
		{#if question?.kind.type === 'choice'}
			<label class="field">
				<span>{t.sortOption}</span>
				<select value={option} onchange={(e) => (optionId = e.currentTarget.value)}>
					{#each question.kind.options as o (o.id)}<option value={o.id}>{o.id}</option>{/each}
				</select>
			</label>
		{/if}
	</div>

	{#if question}
		<fieldset class="thresholds">
			<legend>{t.thresholds}</legend>
			<p class="help">{question.kind.type === 'scale' ? t.sortHelpScale : t.sortHelp}</p>
			<ThresholdSlider
				id="keep-at"
				label={t.keepAt}
				value={upper}
				{...range}
				valueText={thresholdText(upper, question, tag)}
				onmove={moveUpper}
			/>
			<ThresholdSlider
				id="set-aside-below"
				label={t.setAsideBelow}
				value={lower}
				{...range}
				valueText={thresholdText(lower, question, tag)}
				onmove={moveLower}
			/>
			<p class="counts" role="status">
				{#if counts}{t.counts(
						count(counts.kept, tag),
						count(counts.check, tag),
						count(counts.set_aside, tag)
					)}{/if}
			</p>
		</fieldset>
	{/if}

	{#if view}
		{#if view.sort.models.length > 1}
			<p class="chip warn" role="note">{t.modelsMixed(listNames(view.sort.models))}</p>
		{/if}
		{#if view.projects.length === 0}
			<p class="note">{t.noProject}</p>
		{:else}
			<div class="apply">
				<p class="note">{t.inProjects(projectNames)}</p>
				<button
					class="btn primary"
					disabled={deciding.busy || !currentPreview}
					onclick={() => (asking = true)}
				>
					{t.apply}
				</button>
				<button class="btn" aria-expanded={checking} onclick={() => (checking = !checking)}>
					{checking ? t.check.close : t.check.open}
				</button>
			</div>
			{#if keptSome}
				<!-- The decisions are the project's documents': going on with them is there (#671). -->
				<div class="onwards">
					{#each view.projects as p (p.id)}
						<button
							type="button"
							class="link"
							onclick={() => go({ name: 'projects', projectId: p.id, pane: 'handoff' })}
						>
							{t.continueIn(p.name)}
						</button>
					{/each}
				</div>
			{/if}
		{/if}
	{/if}
	{#if checking && lastView && lastView.projects.length > 0}
		<ThresholdCheck
			{jobId}
			setupId={setup?.setup_id ?? null}
			view={lastView}
			busy={deciding.busy || !currentPreview}
			bind:size={sample}
			ondecide={decide}
			onuse={(keepAt, setAsideBelow) => {
				lower = setAsideBelow;
				upper = keepAt;
			}}
		/>
	{:else if view}
		<label class="field show">
			<span>{t.filterTitle}</span>
			<select
				value={shown}
				onchange={(e) => {
					shown = e.currentTarget.value as Shown;
					paging.reset();
				}}
			>
				{#each ['all', 'check', 'kept', 'set_aside'] as f (f)}
					<option value={f}>{t.filters[f]}</option>
				{/each}
			</select>
		</label>

		{#if places.length === 0}
			<p class="muted">{t.none_in_group}</p>
		{:else if question}
			<ul class="grid" bind:this={grid} aria-label={t.files}>
				{#each drawn as place, i (view.sort.files[place].source_id)}
					{const file = $derived(view.sort.files[place])}
					<DecisionCard
						drawnAt={i}
						{jobId}
						{file}
						decided={view.decisions[place]}
						{question}
						{option}
						questions={setup?.questions ?? []}
						row={rowOf(file.source_id)}
						busy={deciding.busy || !currentPreview}
						ondecide={view.decisions[place].documents.length > 0
							? (keep) => decide(place, keep)
							: null}
					/>
				{/each}
			</ul>
			<MoreRows {paging} total={places.length} table={grid} />
		{/if}
	{/if}
	{#each memoProjects as p (p.id)}
		<MemoPanel projectId={p.id} projectName={p.name} target={memoTarget} refresh={given} compact />
	{/each}
	{#if action.error}<p class="chip danger" role="alert">{action.error}</p>{/if}
	{#if deciding.error}<p class="chip danger" role="alert">{deciding.error}</p>{/if}
</section>

{#if asking && view && counts}
	<Dialog labelledby="apply-title" size="medium" onescape={() => (asking = false)}>
		<h2 id="apply-title">{t.applyTitle}</h2>
		<p>{t.applyBody(counts.kept, counts.set_aside, projectNames, (n) => count(n, tag))}</p>
		<p class="muted">{t.applyAfter}</p>
		<label class="check">
			<input type="checkbox" bind:checked={overwrite} />{t.overwriteByHand}
		</label>
		<label class="check"><input type="checkbox" bind:checked={clearCheck} />{t.clearCheck}</label>
		{#if deciding.error}<p class="chip danger" role="alert">{deciding.error}</p>{/if}
		<div class="actions end">
			<button class="btn" onclick={() => (asking = false)}>{t.cancel}</button>
			<button class="btn primary" disabled={deciding.busy} onclick={apply}>{t.applyConfirm}</button>
		</div>
	</Dialog>
{/if}

<style>
	.sort {
		display: grid;
		gap: var(--space-3);
	}
	.choose {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-3);
	}
	.thresholds {
		display: grid;
		gap: var(--space-3);
		max-width: 44rem;
		margin: 0;
		padding: var(--space-3) var(--space-4);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
	}
	legend {
		padding: 0 var(--space-1);
		font-size: var(--type-sm);
		font-weight: 500;
	}
	.help,
	.note {
		margin: 0;
		max-width: 60rem;
		font-size: var(--type-sm);
		color: var(--text-muted);
	}
	.counts {
		margin: 0;
		font-weight: 500;
		color: var(--text-bright);
		font-variant-numeric: tabular-nums;
	}
	.apply {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-3);
		align-items: center;
	}
	.onwards {
		display: grid;
		justify-items: start;
		gap: var(--space-1);
		font-size: var(--type-sm);
	}
	.show {
		justify-self: start;
	}
	.grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(18rem, 1fr));
		gap: var(--space-3);
		margin: 0;
		padding: 0;
	}
	.check {
		display: flex;
		gap: var(--space-2);
		align-items: center;
		margin-top: var(--space-2);
		font-size: var(--type-sm);
	}
	.actions {
		margin-top: var(--space-4);
	}
</style>
