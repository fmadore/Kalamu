<script lang="ts">
	// The models that read a project's documents for one task (#588): which made fewer errors on
	// the pages two of them read, in a sentence, then each with how many pages were checked before
	// its rates, how it read the pages another read too, what a page cost and the job it was last
	// used in. The figures are the engine's.
	import type { ModelScore } from '#lib/bindings/ModelScore.js';
	import type { OnSamePages } from '#lib/bindings/OnSamePages.js';
	import type { SamePages } from '#lib/bindings/SamePages.js';
	import type { TaskScores } from '#lib/bindings/TaskScores.js';
	import { costsNothing, modelNameOf } from '#lib/catalogText.js';
	import { formatDate, formatUnitUsd, messages, placeholders } from '#lib/i18n/index.js';
	import { answerOf, askedWith, besides, namesOf, promptOf, sharing } from '#lib/modelScores.js';
	import { go } from '#lib/nav.svelte.js';
	import { formatRate } from '#lib/scores.js';
	import { app } from '#lib/state.svelte.js';

	let { of, enough }: { of: TaskScores; enough: number } = $props();
	const m = messages();
	const t = m.models;
	const id = $props.id();

	/** A recording is checked and paid for by its length, not by the page. */
	const spoken = $derived(of.task === 'audio_transcription');
	const nameOf = (provider: string, model: string) =>
		app.catalog ? modelNameOf(app.catalog, provider, model) : model;
	/** Each model's name, told from the others in the table. */
	const names = $derived(namesOf(of.models, nameOf, m));
	const answer = $derived(answerOf(of, enough));

	const shared = $derived(sharing(of));
	let chosen = $state('');
	/** The model the others are set beside: the one chosen, else the one with most pages checked. */
	const other = $derived(shared.find((model) => model.id === chosen) ?? shared[0]);

	const rate = (value: number | null) => (value === null ? '' : formatRate(value, m));
	const rates = (on: OnSamePages) => ({ characters: rate(on.cer), words: rate(on.wer) });
	const sentence = ({ pages, fewer, more, even }: SamePages) =>
		even ? t.even(pages, spoken, rates(fewer)) : t.fewer(pages, spoken, rates(fewer), rates(more));
	const cost = ({ cost_usd, provider, model }: ModelScore) => {
		if (cost_usd !== null) return formatUnitUsd(cost_usd);
		const known = app.catalog?.models.find((x) => x.provider === provider && x.id === model);
		return costsNothing(app.catalog, provider, known) ? t.free : t.notPriced;
	};
	const few = (model: ModelScore) => model.checked > 0 && model.checked < enough;
	const notes = $derived([
		of.models.some((model) => model.reads_best) && t.aheadNote(enough, spoken),
		of.models.some(few) && t.fewNote(enough, spoken),
		of.models.some((model) => model.unscored > 0) && t.unscoredNote
	]);
</script>

<section aria-labelledby={id}>
	<h3 {id}>{m.task[of.task]}</h3>
	<div class="answer">
		{#each answer.pairs as pair (pair)}
			<p>
				{#each placeholders(sentence(pair)) as part, i (i)}{#if 'text' in part}{part.text}{:else}<strong>
							{names.get(part.name === 'fewer' ? pair.fewer.id : pair.more.id)}
						</strong>{/if}{/each}
			</p>
		{:else}
			{#if answer.kind === 'apart' || answer.kind === 'alone' || answer.kind === 'unchecked'}
				<p>{t[answer.kind]}</p>
			{/if}
		{/each}
		{#if answer.kind === 'few'}<p>{t.tooFew(enough, spoken)}</p>{/if}
		{#if answer.kind === 'apart' || answer.kind === 'alone'}
			<p>{t.compare(m.newJob.compareAdd)}</p>
		{/if}
	</div>

	{#if shared.length > 2}
		<label class="beside">
			<span>{t.compareWith}</span>
			<select value={other.id} onchange={(e) => (chosen = e.currentTarget.value)}>
				{#each shared as model (model.id)}
					<option value={model.id}>{names.get(model.id)}</option>
				{/each}
			</select>
		</label>
	{/if}
	<div class="frame">
		<table class="data-table" aria-labelledby={id}>
			<thead>
				<tr>
					<th scope="col">{t.columns.model}</th>
					<th scope="col" class="figure">{t.columns.checked(spoken)}</th>
					<th scope="col" class="figure">{t.columns.characters}</th>
					<th scope="col" class="figure">{t.columns.words}</th>
					{#if other}
						<th scope="col" class="figure">
							{t.columns.beside(names.get(other.id) ?? '', spoken)}
						</th>
					{/if}
					<th scope="col" class="figure">{t.columns.cost(spoken)}</th>
					<th scope="col">{t.columns.used}</th>
				</tr>
			</thead>
			<tbody>
				{#each of.models as model (model.id)}
					{const both = $derived(other && besides(of, model.id, other.id))}
					{const day = $derived(formatDate(model.last_used))}
					<tr>
						<th scope="row" class="model">
							<span class="name">
								<span class="mono">{nameOf(model.provider, model.model)}</span>
								{#if model.reads_best}<span class="chip ok">{t.ahead}</span>{/if}
							</span>
							<span class="asked">
								{[promptOf(model, m), ...askedWith(model.asked_with, m)]
									.filter(Boolean)
									.join(' · ')}
							</span>
						</th>
						<td class="figure">
							{model.checked}
							{#if few(model)}<span class="sub">
									<span class="chip">{t.few(spoken)}</span>
								</span>{/if}
							{#if model.unscored > 0}<span class="sub">{t.unscored(model.unscored)}</span>{/if}
						</td>
						<td class="figure value">{rate(model.cer)}</td>
						<td class="figure value">{rate(model.wer)}</td>
						{#if other}
							<td class="figure">
								{#if both}
									<span class={{ value: both.pages >= enough }}>
										{t.against(rate(both.own.cer), rate(both.other.cer))}
									</span>
									<span class="sub">{t.on(both.pages, spoken)}</span>
								{:else if model.id !== other.id}
									<span class="sub">{t.noneShared(spoken)}</span>
								{/if}
							</td>
						{/if}
						<td class="figure">{cost(model)}</td>
						<td class="used">
							<button
								type="button"
								class="link"
								title={model.last_job_name}
								aria-label={t.openJob(day, model.last_job_name)}
								onclick={() => go({ name: 'jobs', jobId: model.last_job })}
							>
								{day}
							</button>
						</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
	<ul class="notes">
		{#each notes.filter(Boolean) as note (note)}<li>{note}</li>{/each}
	</ul>
</section>

<style>
	section {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
		padding-top: var(--space-4);
		border-top: 1px solid var(--line);
	}
	h3 {
		font-size: var(--type-lg);
	}
	.answer {
		display: grid;
		gap: var(--space-2);
		max-width: 44rem;
	}
	.answer strong {
		font-weight: 600;
		color: var(--text-bright);
	}
	.beside {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		max-width: 100%;
		color: var(--text-secondary);
		font-size: var(--type-sm);
	}
	.beside select {
		min-width: 0;
		max-width: 24rem;
	}
	/* Scrolls sideways on a narrow window rather than squeezing the figures: its columns keep
	   their own widths, and their words whole. */
	.frame {
		overflow-x: auto;
	}
	.frame table {
		table-layout: auto;
		min-width: 46rem;
	}
	.frame :is(th, td, .chip) {
		overflow-wrap: normal;
	}
	.frame .chip {
		white-space: nowrap;
	}
	.figure {
		text-align: right;
		font-variant-numeric: tabular-nums;
	}
	td.figure {
		white-space: nowrap;
	}
	.value {
		color: var(--text-bright);
		font-weight: 500;
	}
	/* The row's name, as the other cells are set. */
	tbody .model {
		min-width: 14rem;
		padding: var(--space-2);
		border-bottom-color: var(--line-soft);
		color: var(--text-bright);
		font-size: var(--type-sm);
		vertical-align: top;
	}
	.name {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0 var(--space-2);
	}
	.asked,
	.sub {
		display: block;
		color: var(--text-muted);
		font-size: var(--type-xs);
		font-weight: 400;
	}
	.used {
		white-space: nowrap;
	}
	.link {
		font-weight: inherit;
	}
	.notes {
		display: grid;
		gap: var(--space-1);
		max-width: 48rem;
		margin: 0;
		padding: 0;
		list-style: none;
		color: var(--text-muted);
		font-size: var(--type-xs);
	}
</style>
