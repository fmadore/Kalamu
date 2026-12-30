<script lang="ts">
	// *Check the thresholds on a sample*, in *Sort and decide*: a few files drawn evenly from the
	// lowest answer to the highest, shown without what the model answered, for the researcher to
	// keep or set aside; then how many of them the thresholds get right and, for a sort by one
	// question, the two thresholds that would leave the fewest to check and the same count at every
	// threshold. Which files, every count and the suggestion are Rust's (`decision_calibration`).
	import DecisionCard from './DecisionCard.svelte';
	import MoreRows from './MoreRows.svelte';
	import type { Calibration } from '#lib/bindings/Calibration.js';
	import type { DecisionView } from '#lib/bindings/DecisionView.js';
	import type { Judged } from '#lib/bindings/Judged.js';
	import type { SortAsked } from '#lib/bindings/SortAsked.js';
	import { Action } from '#lib/action.svelte.js';
	import { count, thresholdText } from '#lib/decisionSort.js';
	import { messages } from '#lib/i18n/index.js';
	import { Paging } from '#lib/paging.svelte.js';
	import { api } from '#lib/tauri.js';

	let {
		jobId,
		setupId,
		view,
		busy,
		size = $bindable(),
		ondecide,
		onuse
	}: {
		jobId: string;
		setupId: string | null;
		view: DecisionView;
		busy: boolean;
		/** How many files the sample takes. */
		size: number;
		/** Keep (true) or Set aside (false) the file at a place of the view's files. */
		ondecide: (place: number, keep: boolean) => void;
		/** The suggested thresholds taken. */
		onuse: (keepAt: number, setAsideBelow: number) => void;
	} = $props();
	const m = messages();
	const t = m.decisions.check;
	const tag = m.locale.tag;

	let mostWrong = $state(5);
	let found = $state.raw<Calibration | null>(null);
	const action = new Action();
	const paging = new Paging(12);
	let grid = $state<HTMLElement | null>(null);

	/** What the view was sorted by. */
	const asked = $derived<SortAsked>({
		criteria: view.sort.criteria.map((by) => ({
			question: by.question.key,
			...(by.option ? { option: by.option } : {}),
			keep_at: by.keep_at,
			set_aside_below: by.set_aside_below
		})),
		together: view.sort.together
	});
	/** The only question, whose thresholds can be named and suggested. */
	const only = $derived(view.sort.criteria.length === 1 ? view.sort.criteria[0] : null);

	// The view is read again after every decision and every threshold moved: so is this.
	$effect(() => {
		void view;
		let current = true;
		void api
			.decisionCalibration(jobId, setupId, asked, { size, most_wrong: mostWrong / 100 }, tag)
			.then(
				(read) => {
					if (!current) return;
					found = read;
					action.error = null;
				},
				(e) => {
					if (current) action.fail(e);
				}
			);
		return () => (current = false);
	});

	const at = (value: number) => (only ? thresholdText(value, only.question, tag) : '');
	const places = $derived.by(() => {
		const byId = new Map(view.sort.files.map((f, i) => [f.source_id, i]));
		return (found?.files ?? []).flatMap((id) => byId.get(id) ?? []);
	});
	const drawn = $derived(paging.of(places));
	const percent = new Intl.NumberFormat(tag, { style: 'percent', maximumFractionDigits: 0 });
	/** A share written as a whole percentage, never below what it is. */
	const most = (share: number) => percent.format(Math.ceil(share * 100) / 100);
	const side = (j: Judged) =>
		j.wrong_at_most === null
			? t.sideNone
			: t.side(count(j.right + j.wrong, tag), j.wrong, most(j.wrong_at_most));
</script>

<section class="check" aria-labelledby="check-title">
	<h3 id="check-title">{t.title}</h3>
	<p class="help">{t.help}</p>
	{#if !only}<p>{t.together[view.sort.together]}</p>{/if}
	<div class="choose">
		<label class="field">
			<span>{t.size}</span>
			<select
				value={size}
				onchange={(e) => {
					size = Number(e.currentTarget.value);
					paging.reset();
				}}
			>
				{#each [25, 50, 100, 200] as n (n)}<option value={n}>{t.files(n)}</option>{/each}
			</select>
		</label>
		{#if only}
			<label class="field">
				<span>{t.mostWrong}</span>
				<select value={mostWrong} onchange={(e) => (mostWrong = Number(e.currentTarget.value))}>
					{#each [0, 2, 5, 10] as n (n)}<option value={n}>{percent.format(n / 100)}</option>{/each}
				</select>
			</label>
		{/if}
	</div>

	{#if found}
		<p class="progress" role="status">
			{t.decided(
				count(found.measured.decided, tag),
				count(found.measured.sampled, tag),
				count(found.drawn_from, tag)
			)}
		</p>
		{#if found.measured.decided > 0}
			<dl class="found">
				<dt>{only ? t.keptAt(at(only.keep_at)) : m.decisions.groups.kept}</dt>
				<dd>{side(found.measured.kept)}</dd>
				<dt>{only ? t.setAsideAt(at(only.set_aside_below)) : m.decisions.groups.set_aside}</dt>
				<dd>{side(found.measured.set_aside)}</dd>
				<dt>{t.between}</dt>
				<dd>{t.files(found.measured.check)}</dd>
			</dl>
			{#if found.suggested}
				{const s = $derived(found.suggested)}
				<div class="suggested">
					<p>
						{t.suggested(
							at(s.keep_at),
							at(s.set_aside_below),
							s.measured.kept.wrong + s.measured.set_aside.wrong,
							s.measured.check
						)}
					</p>
					<button class="btn sm" onclick={() => onuse(s.keep_at, s.set_aside_below)}>
						{t.use}
					</button>
				</div>
			{:else}
				<p class="help">{only ? t.noneSuggested : t.noneForSeveral}</p>
			{/if}
			{#if only}
				<details>
					<summary>{t.table}</summary>
					<div class="scroll">
						<table>
							<thead>
								<tr>
									<th scope="col">{t.threshold}</th>
									<th scope="col">{t.aboveRight}</th>
									<th scope="col">{t.aboveWrong}</th>
									<th scope="col">{t.belowRight}</th>
									<th scope="col">{t.belowWrong}</th>
								</tr>
							</thead>
							<tbody>
								{#each found.steps as step (step.at)}
									<tr>
										<th scope="row">{at(step.at)}</th>
										<td>{step.above.right}</td>
										<td>{step.above.wrong}</td>
										<td>{step.below.right}</td>
										<td>{step.below.wrong}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				</details>
			{/if}
		{/if}

		<ul class="grid" bind:this={grid} aria-label={t.list}>
			{#each drawn as place, i (view.sort.files[place].source_id)}
				<DecisionCard
					drawnAt={i}
					{jobId}
					file={view.sort.files[place]}
					decided={view.decisions[place]}
					sortedBy={view.sort.criteria}
					questions={[]}
					row={undefined}
					{busy}
					blind
					ondecide={(keep) => ondecide(place, keep)}
				/>
			{/each}
		</ul>
		<MoreRows {paging} total={places.length} table={grid} />
	{/if}
	{#if action.error}<p class="chip danger" role="alert">{action.error}</p>{/if}
</section>

<style>
	.check {
		display: grid;
		gap: var(--space-3);
		padding: var(--space-4);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
	}
	h3,
	p,
	dl,
	dd {
		margin: 0;
	}
	h3 {
		font-size: var(--type-base);
	}
	.help {
		max-width: 60rem;
		font-size: var(--type-sm);
		color: var(--text-muted);
	}
	.choose,
	.suggested {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-3);
		align-items: center;
	}
	.progress {
		font-weight: 500;
		color: var(--text-bright);
	}
	.found {
		display: grid;
		grid-template-columns: max-content 1fr;
		gap: var(--space-1) var(--space-4);
		font-size: var(--type-sm);
	}
	dt {
		color: var(--text-muted);
	}
	.scroll {
		overflow-x: auto;
		margin-top: var(--space-2);
	}
	table {
		width: auto;
		font-variant-numeric: tabular-nums;
	}
	th,
	td {
		padding: var(--space-1) var(--space-3);
		text-align: end;
		border-bottom: 1px solid var(--line);
		font-weight: 400;
	}
	thead th {
		font-weight: 500;
	}
	.grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(18rem, 1fr));
		gap: var(--space-3);
	}
	@media (max-width: 40rem) {
		.found {
			grid-template-columns: 1fr;
		}
	}
</style>
