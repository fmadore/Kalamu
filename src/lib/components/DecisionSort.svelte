<script lang="ts">
	// *Sort and decide* on a quick decision's job page: the files sorted by one question or several
	// (`SortCriterion.svelte`), the thresholds of each splitting them into kept, to check and set
	// aside, what several say of a file together, the files to check filtered, Keep and Set aside
	// given by hand, and the decisions applied to the project's documents as its Kept and Set aside
	// tags. Where each file falls is Rust's (`decision_sort`), as are the tags given
	// (`apply_decisions`, `decide_documents`); this holds the controls. Each application is recorded
	// as a memo on the job, shown under the cards.
	import { tick, untrack } from 'svelte';
	import DecisionCard from './DecisionCard.svelte';
	import Dialog from './Dialog.svelte';
	import Icon from './Icon.svelte';
	import MemoPanel from './MemoPanel.svelte';
	import MoreRows from './MoreRows.svelte';
	import SortCriterion from './SortCriterion.svelte';
	import ThresholdCheck from './ThresholdCheck.svelte';
	import type { DecisionView } from '#lib/bindings/DecisionView.js';
	import type { SampleAgreement } from '#lib/bindings/SampleAgreement.js';
	import type { SetupDecisions } from '#lib/bindings/SetupDecisions.js';
	import type { SortAsked } from '#lib/bindings/SortAsked.js';
	import type { Together } from '#lib/bindings/Together.js';
	import { Action } from '#lib/action.svelte.js';
	import {
		count,
		nextQuestion,
		shownPlaces,
		sortAsked,
		startedAgain,
		startQuestion,
		type Shown,
		type SortQuestion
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
	/** The questions the files are sorted by, each with its answer and its thresholds. */
	let held = $state.raw<SortQuestion[]>([]);
	/** A number of its own for each question added. */
	let numbered = 0;
	const several = $derived(held.length > 1);
	let together = $state<Together>('every');
	const another = $derived(nextQuestion(setup?.questions ?? [], held));
	let boxes = $state<HTMLElement | null>(null);
	let adding = $state<HTMLButtonElement | null>(null);
	let shown = $state<Shown>('all');
	let view = $state.raw<DecisionView | null>(null);
	/** The last view read for these questions, kept while a threshold moves. */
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
	let sampleAgreement = $state.raw<SampleAgreement | null>(null);
	let asking = $state(false);
	let overwrite = $state(false);
	let clearCheck = $state(false);

	function restart() {
		shown = 'all';
		paging.reset();
	}

	// Another model's answers are sorted by the same questions, from their first thresholds again.
	let startedFor = '';
	$effect.pre(() => {
		const key = setup ? `${jobId}/${setup.setup_id}` : '';
		if (!setup || key === startedFor) return;
		startedFor = key;
		held = startedAgain(
			setup.questions,
			untrack(() => held)
		);
		restart();
	});

	function change(id: number, next: SortQuestion) {
		const before = held.find((h) => h.id === id);
		held = held.map((h) => (h.id === id ? next : h));
		if (before?.key !== next.key) restart();
	}

	/** One more question, and the focus on it: the button may have no other to offer. */
	async function add() {
		const question = another && startQuestion(another, held, ++numbered);
		if (!question) return;
		held = [...held, question];
		restart();
		await tick();
		boxes?.querySelector<HTMLElement>(`[data-question="${question.id}"] select`)?.focus();
	}

	async function remove(id: number) {
		held = held.filter((h) => h.id !== id);
		restart();
		await tick();
		adding?.focus();
	}

	const sortedBy = $derived(held.map((h) => `${h.key}=${h.answer ?? ''}`).join('&'));
	$effect.pre(() => {
		void jobId;
		void setup?.setup_id;
		void sortedBy;
		lastView = null;
	});

	const asked = $derived<SortAsked | null>(held.length > 0 ? sortAsked(held, together) : null);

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
						...(checking ? { sample } : {}),
						...(checking && sampleAgreement && sampleAgreement.both > 0
							? { agreement: $state.snapshot(sampleAgreement) }
							: {})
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

	{#if setups.length > 1}
		<label class="field narrow">
			<span>{t.sortSetup}</span>
			<select value={setup?.setup_id} onchange={(e) => (setupId = e.currentTarget.value)}>
				{#each setups as s (s.setup_id)}<option value={s.setup_id}>{s.label}</option>{/each}
			</select>
		</label>
	{/if}

	{#if several}<p class="note">{t.sortHelpSeveral}</p>{/if}
	<div class="criteria" bind:this={boxes}>
		{#each held as h, i (h.id)}
			{const question = $derived(setup?.questions.find((q) => q.key === h.key))}
			{#if question}
				<SortCriterion
					held={h}
					{question}
					questions={setup?.questions ?? []}
					others={held.filter((o) => o.id !== h.id)}
					number={several ? i + 1 : null}
					counts={view?.sort.criteria[i]?.counts ?? null}
					onchange={(next) => change(h.id, next)}
					onremove={() => remove(h.id)}
				/>
			{/if}
		{/each}
	</div>
	{#if another}
		<button type="button" class="btn sm add" bind:this={adding} onclick={add}>
			<Icon name="plus" size={14} />{t.anotherQuestion}
		</button>
	{/if}
	{#if several}
		<div class="together">
			<label class="field narrow">
				<span>{t.togetherTitle}</span>
				<select bind:value={together} aria-describedby="together-help">
					<option value="every">{t.together.every}</option>
					<option value="any">{t.together.any}</option>
				</select>
			</label>
			<p class="note" id="together-help">{t.togetherHelp[together]}</p>
			<p class="counts" role="status">
				{#if counts}{t.counts(
						count(counts.kept, tag),
						count(counts.check, tag),
						count(counts.set_aside, tag)
					)}{/if}
			</p>
		</div>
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
			bind:agreement={sampleAgreement}
			ondecide={decide}
			onuse={(thresholds) => {
				held = held.map((h, i) => {
					const th = thresholds[i] ?? thresholds[0];
					return th ? { ...h, lower: th.set_aside_below, upper: th.keep_at } : h;
				});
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
		{:else}
			<ul class="grid" bind:this={grid} aria-label={t.files}>
				{#each drawn as place, i (view.sort.files[place].source_id)}
					{const file = $derived(view.sort.files[place])}
					<DecisionCard
						drawnAt={i}
						{jobId}
						{file}
						decided={view.decisions[place]}
						sortedBy={view.sort.criteria}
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
	.narrow {
		justify-self: start;
	}
	/* Two questions side by side where there is room. */
	.criteria {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 26rem), 1fr));
		gap: var(--space-3);
	}
	.add {
		justify-self: start;
	}
	.together {
		display: grid;
		gap: var(--space-2);
	}
	.note {
		max-width: 60rem;
		font-size: var(--type-sm);
		color: var(--text-muted);
	}
	.counts {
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
