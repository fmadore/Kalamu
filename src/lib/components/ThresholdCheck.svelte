<script lang="ts">
	// *Check the thresholds on a sample*, in *Sort and decide*: a few files drawn evenly from the
	// lowest answer to the highest, shown without what the model answered, for the researcher to
	// keep or set aside; then how many of them the thresholds get right and the thresholds that
	// would leave the fewest to check (for one question or several together), plus exporting the
	// blind sample or your hand decisions and comparing against a colleague's CSV/TSV file for
	// inter-rater agreement (Cohen's kappa). Which files, every count, every suggestion and the
	// agreement are Rust's (`decision_calibration`, `export_decision_sample`,
	// `compare_decision_sample`).
	import DecisionCard from './DecisionCard.svelte';
	import MoreRows from './MoreRows.svelte';
	import type { Calibration } from '#lib/bindings/Calibration.js';
	import type { DecisionView } from '#lib/bindings/DecisionView.js';
	import type { Judged } from '#lib/bindings/Judged.js';
	import type { SampleAgreement } from '#lib/bindings/SampleAgreement.js';
	import type { SortAsked } from '#lib/bindings/SortAsked.js';
	import type { SuggestedThreshold } from '#lib/bindings/SuggestedThreshold.js';
	import { Action } from '#lib/action.svelte.js';
	import { count, thresholdText } from '#lib/decisionSort.js';
	import { askForFolders, pickCsvOpen, pickCsvSave } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { Paging } from '#lib/paging.svelte.js';
	import { baseName } from '#lib/paths.js';
	import { api } from '#lib/tauri.js';
	import { toast } from '#lib/toast.svelte.js';

	let {
		jobId,
		setupId,
		view,
		busy,
		size = $bindable(),
		agreement = $bindable<SampleAgreement | null>(null),
		ondecide,
		onuse
	}: {
		jobId: string;
		setupId: string | null;
		view: DecisionView;
		busy: boolean;
		/** How many files the sample takes. */
		size: number;
		/** Inter-rater agreement loaded against a colleague's file, kept for the Apply memo. */
		agreement?: SampleAgreement | null;
		/** Keep (true) or Set aside (false) the file at a place of the view's files. */
		ondecide: (place: number, keep: boolean) => void;
		/** The suggested thresholds taken, one pair per criterion in the sort's order. */
		onuse: (thresholds: SuggestedThreshold[]) => void;
	} = $props();
	const m = messages();
	const t = m.decisions.check;
	const tag = m.locale.tag;

	let mostWrong = $state(5);
	let found = $state.raw<Calibration | null>(null);
	const action = new Action();
	const colleagueAction = new Action();
	let colleaguePath = $state<string | null>(null);
	let onlyDisagreements = $state(false);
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
	/** The only question, when sorting by one alone. */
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

	// Keep the colleague comparison fresh whenever hand decisions, criteria or sample size change.
	$effect(() => {
		void view;
		const path = colleaguePath;
		if (!path) {
			agreement = null;
			onlyDisagreements = false;
			return;
		}
		let current = true;
		void api.compareDecisionSample(jobId, setupId, asked, size, path, tag).then(
			(read) => {
				if (!current) return;
				agreement = read;
				colleagueAction.error = null;
				if (read.disagreements.length === 0) onlyDisagreements = false;
			},
			(e) => {
				if (!current) return;
				agreement = null;
				onlyDisagreements = false;
				colleagueAction.fail(e);
			}
		);
		return () => (current = false);
	});

	const at = (value: number) => (only ? thresholdText(value, only.question, tag) : '');
	const disagreementIds = $derived(
		new Set((agreement?.disagreements ?? []).map((d) => d.source_id))
	);
	const places = $derived.by(() => {
		const byId = new Map(view.sort.files.map((f, i) => [f.source_id, i]));
		return (found?.files ?? [])
			.filter((id) => !onlyDisagreements || disagreementIds.has(id))
			.flatMap((id) => byId.get(id) ?? []);
	});
	const drawn = $derived(paging.of(places));
	const percent = new Intl.NumberFormat(tag, { style: 'percent', maximumFractionDigits: 0 });
	const kappaFormat = new Intl.NumberFormat(tag, {
		minimumFractionDigits: 2,
		maximumFractionDigits: 2
	});
	/** A share written as a whole percentage, never below what it is. */
	const most = (share: number) => percent.format(Math.ceil(share * 100) / 100);
	const side = (j: Judged) =>
		j.wrong_at_most === null
			? t.sideNone
			: t.side(count(j.right + j.wrong, tag), j.wrong, most(j.wrong_at_most));
	const decisionWord = (keep: boolean) =>
		keep ? m.decisions.decisionNow.keep : m.decisions.decisionNow.set_aside;

	/** Formats per-question suggested thresholds for a multi-question sort. */
	function suggestedList(thresholds: SuggestedThreshold[]): string {
		return view.sort.criteria
			.map((by, i) => {
				const th = thresholds[i];
				if (!th) return '';
				const label = by.option
					? `${by.question.instructions} (${by.option})`
					: by.question.instructions;
				return t.suggestedOne(
					i + 1,
					label,
					thresholdText(th.keep_at, by.question, tag),
					thresholdText(th.set_aside_below, by.question, tag)
				);
			})
			.filter(Boolean)
			.join(' · ');
	}

	async function exportSheet(includeDecisions: boolean) {
		const defaultName = includeDecisions ? 'sample-my-decisions' : 'sample-blank';
		const path = await pickCsvSave(defaultName);
		if (!path) return;
		await colleagueAction.run(async () => {
			if (!(await askForFolders([path]))) return;
			const written = await api.exportDecisionSample(
				jobId,
				setupId,
				asked,
				size,
				includeDecisions,
				path,
				tag
			);
			const name = baseName(path) || path;
			toast(
				includeDecisions
					? t.colleague.exportedMine(written, name)
					: t.colleague.exportedBlank(written, name)
			);
		});
	}

	async function compareColleague() {
		const path = await pickCsvOpen();
		if (!path) return;
		colleagueAction.error = null;
		colleaguePath = path;
	}

	function clearColleague() {
		colleaguePath = null;
		agreement = null;
		onlyDisagreements = false;
		colleagueAction.error = null;
	}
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
		<label class="field">
			<span>{t.mostWrong}</span>
			<select value={mostWrong} onchange={(e) => (mostWrong = Number(e.currentTarget.value))}>
				{#each [0, 2, 5, 10] as n (n)}<option value={n}>{percent.format(n / 100)}</option>{/each}
			</select>
		</label>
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
				{const thresholds = $derived(
					s.criteria.length > 0
						? s.criteria
						: [{ keep_at: s.keep_at, set_aside_below: s.set_aside_below }]
				)}
				<div class="suggested">
					<p>
						{#if only}
							{t.suggested(
								at(s.keep_at),
								at(s.set_aside_below),
								s.measured.kept.wrong + s.measured.set_aside.wrong,
								s.measured.check
							)}
						{:else}
							{t.suggestedSeveral(
								suggestedList(thresholds),
								s.measured.kept.wrong + s.measured.set_aside.wrong,
								s.measured.check
							)}
						{/if}
					</p>
					<button class="btn sm" onclick={() => onuse(thresholds)}>
						{t.use}
					</button>
				</div>
			{:else}
				<p class="help">{t.noneSuggested}</p>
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

		<details class="colleague">
			<summary>{t.colleague.title}</summary>
			<div class="colleague-body">
				<p class="help">{t.colleague.help}</p>
				<div class="colleague-actions">
					<button
						type="button"
						class="btn sm"
						disabled={colleagueAction.busy}
						onclick={() => exportSheet(false)}
					>
						{t.colleague.exportBlank}
					</button>
					<button
						type="button"
						class="btn sm"
						disabled={colleagueAction.busy}
						onclick={() => exportSheet(true)}
					>
						{t.colleague.exportMine}
					</button>
					<button
						type="button"
						class="btn sm"
						disabled={colleagueAction.busy}
						onclick={compareColleague}
					>
						{t.colleague.compare}
					</button>
				</div>

				{#if colleaguePath && agreement}
					<div class="colleague-head">
						<p class="progress" role="status">
							{t.colleague.loaded(baseName(colleaguePath) || colleaguePath)}
						</p>
						<button type="button" class="btn sm" onclick={clearColleague}>
							{t.colleague.clear}
						</button>
					</div>
					{#if agreement.both === 0}
						<p class="help">
							{t.colleague.noneBoth(agreement.only_first, agreement.only_second)}
						</p>
					{:else}
						<p class="progress">
							{t.colleague.summary(
								count(agreement.both, tag),
								count(agreement.sampled, tag),
								percent.format(agreement.agreement ?? 0),
								count(agreement.both_kept + agreement.both_set_aside, tag),
								agreement.kappa !== undefined ? kappaFormat.format(agreement.kappa) : null
							)}
						</p>
						<p class="help">
							{t.colleague.breakdown(
								count(agreement.both_kept, tag),
								count(agreement.both_set_aside, tag),
								count(agreement.disagreements.length, tag)
							)}
						</p>
						{#if agreement.only_first > 0 || agreement.only_second > 0}
							<p class="help">
								{t.colleague.oneOnly(agreement.only_first, agreement.only_second)}
							</p>
						{/if}
					{/if}
					{#if agreement.unmatched > 0}
						<p class="help">{t.colleague.unmatched(agreement.unmatched)}</p>
					{/if}
					{#if agreement.disagreements.length > 0}
						<label class="only-disagreements">
							<input
								type="checkbox"
								bind:checked={onlyDisagreements}
								onchange={() => paging.reset()}
							/>
							{t.colleague.onlyDisagreements}
						</label>
						<ul class="colleague-list" aria-label={t.colleague.disagreementsTitle}>
							{#each agreement.disagreements as d (d.source_id)}
								<li>
									<strong>{d.file_name}</strong> —
									{t.colleague.disagreement(
										decisionWord(d.first_keep),
										decisionWord(d.second_keep)
									)}
								</li>
							{/each}
						</ul>
					{/if}
				{/if}
				{#if colleagueAction.error}
					<p class="chip danger" role="alert">{colleagueAction.error}</p>
				{/if}
			</div>
		</details>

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
	.suggested,
	.colleague-actions,
	.colleague-head {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-3);
		align-items: center;
	}
	.colleague {
		border-top: 1px solid var(--line);
		padding-top: var(--space-2);
	}
	.colleague-body {
		display: grid;
		gap: var(--space-2);
		margin-top: var(--space-2);
	}
	.only-disagreements {
		display: flex;
		gap: var(--space-2);
		align-items: center;
		font-size: var(--type-sm);
	}
	.colleague-list {
		display: grid;
		gap: var(--space-1);
		font-size: var(--type-sm);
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
