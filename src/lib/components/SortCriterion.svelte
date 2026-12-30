<script lang="ts">
	// A question the files of *Sort and decide* are sorted by: which one, the answer it is measured
	// by, and the two thresholds that split them. Alone, it says how the thresholds work; beside
	// others, it has a number, says how many files it would put in each group by itself, and can be
	// taken away.
	import Icon from './Icon.svelte';
	import ThresholdSlider from './ThresholdSlider.svelte';
	import type { GroupCounts } from '#lib/bindings/GroupCounts.js';
	import type { Question } from '#lib/bindings/Question.js';
	import {
		answersOf,
		count,
		freeAnswer,
		moved,
		NO,
		startQuestion,
		thresholdRange,
		thresholdText,
		type SortQuestion
	} from '#lib/decisionSort.js';
	import { messages } from '#lib/i18n/index.js';

	let {
		held,
		question,
		questions,
		others,
		number,
		counts,
		onchange,
		onremove
	}: {
		held: SortQuestion;
		/** The question `held` names. */
		question: Question;
		/** Every question the files answered. */
		questions: Question[];
		/** The other questions of the sort: an answer one of them measures is not offered here. */
		others: SortQuestion[];
		/** Its number among several; null for the only one. */
		number: number | null;
		/** How many files are in each group: by this question alone. */
		counts: GroupCounts | null;
		onchange: (next: SortQuestion) => void;
		onremove: () => void;
	} = $props();
	const m = messages();
	const t = m.decisions;
	const tag = m.locale.tag;

	const range = $derived(thresholdRange(question));
	const answers = $derived(answersOf(question));
	const choice = $derived(question.kind.type === 'choice');
	const answerName = (answer: string) => (choice ? answer : answer === NO ? t.no : t.yes);
	const measured = (answer: string) =>
		others.some((o) => o.key === held.key && o.answer === answer);

	/** Another question starts from its own thresholds. */
	function choose(key: string) {
		const next = questions.find((q) => q.key === key);
		const started = next && startQuestion(next, others, held.id);
		if (started) onchange(started);
	}
</script>

{#snippet chosen()}
	<div class="chosen">
		<label class="field">
			<span>{t.sortQuestion}</span>
			<select value={held.key} onchange={(e) => choose(e.currentTarget.value)}>
				{#each questions as q (q.key)}
					<option
						value={q.key}
						disabled={q.key !== held.key && freeAnswer(q, others) === undefined}
					>
						{q.instructions}
					</option>
				{/each}
			</select>
		</label>
		{#if answers.length > 0}
			<label class="field">
				<span>{choice ? t.sortOption : t.sortAnswer}</span>
				<select
					value={held.answer}
					onchange={(e) => onchange({ ...held, answer: e.currentTarget.value })}
				>
					{#each answers as answer (answer)}
						<option value={answer} disabled={measured(answer)}>{answerName(answer)}</option>
					{/each}
				</select>
			</label>
		{/if}
	</div>
{/snippet}

<div class="criterion" data-question={held.id}>
	{#if number === null}{@render chosen()}{/if}
	<fieldset>
		<legend>{number === null ? t.thresholds : t.questionNumber(number)}</legend>
		{#if number === null}
			<p class="help">{question.kind.type === 'scale' ? t.sortHelpScale : t.sortHelp}</p>
		{:else}
			{@render chosen()}
			{#if question.kind.type === 'scale'}<p class="help">{t.scaleNote}</p>{/if}
		{/if}
		<ThresholdSlider
			id="keep-at-{held.id}"
			label={t.keepAt}
			value={held.upper}
			{...range}
			valueText={thresholdText(held.upper, question, tag)}
			onmove={(v) => onchange({ ...held, upper: moved(v, range, { atLeast: held.lower }) })}
		/>
		<ThresholdSlider
			id="set-aside-below-{held.id}"
			label={t.setAsideBelow}
			value={held.lower}
			{...range}
			valueText={thresholdText(held.lower, question, tag)}
			onmove={(v) => onchange({ ...held, lower: moved(v, range, { atMost: held.upper }) })}
		/>
		{const said = $derived(
			counts &&
				t.counts(count(counts.kept, tag), count(counts.check, tag), count(counts.set_aside, tag))
		)}
		{#if number === null}
			<p class="counts" role="status">{said}</p>
		{:else}
			<div class="foot">
				<p class="alone">{t.alone}<span>{said}</span></p>
				<button
					type="button"
					class="btn ghost sm remove"
					aria-label={t.removeQuestion(number)}
					onclick={onremove}
				>
					<Icon name="close" size={12} />{t.remove}
				</button>
			</div>
		{/if}
	</fieldset>
</div>

<style>
	.criterion {
		display: grid;
		gap: var(--space-3);
		align-content: start;
		min-width: 0;
		max-width: 44rem;
	}
	.chosen {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-3);
	}
	fieldset {
		display: grid;
		gap: var(--space-3);
		min-width: 0;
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
	.help {
		font-size: var(--type-sm);
		color: var(--text-muted);
	}
	.counts {
		font-weight: 500;
		color: var(--text-bright);
		font-variant-numeric: tabular-nums;
	}
	.foot {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
		align-items: center;
	}
	.remove {
		margin-left: auto;
	}
	.alone {
		display: flex;
		flex-wrap: wrap;
		gap: 0 var(--space-2);
		font-size: var(--type-sm);
		color: var(--text-muted);
		font-variant-numeric: tabular-nums;
	}
	.alone span {
		color: var(--text-secondary);
	}
</style>
