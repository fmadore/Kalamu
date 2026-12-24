<script lang="ts">
	// One question of a question set, in the editor: its text, its kind of answer, what a yes and
	// a no mean, a choice's options or a scale's levels, and its key under Advanced. Texts are
	// typed into the set as it is; every other change is an edit sent to Rust (`onedit`), whose
	// rules make it, and the set that comes back is shown.
	import Icon from './Icon.svelte';
	import type { KindName } from '#lib/bindings/KindName.js';
	import type { Question } from '#lib/bindings/Question.js';
	import type { QuestionEdit } from '#lib/bindings/QuestionEdit.js';
	import type { QuestionProblem } from '#lib/bindings/QuestionProblem.js';
	import { messages } from '#lib/i18n/index.js';
	import { problemAt, problemText } from '#lib/questionSets.js';

	let {
		question = $bindable(),
		index,
		count,
		given,
		problem,
		onedit,
		ontyped
	}: {
		question: Question;
		/** Its place, from 0. */
		index: number;
		/** How many questions the set has. */
		count: number;
		/** The key saving would give it. */
		given: string;
		/** What keeps the set from being saved, shown here when it concerns this question. */
		problem: QuestionProblem | null;
		onedit: (edit: QuestionEdit, focus?: string) => void;
		/** A text was typed: the set is checked again. */
		ontyped: () => void;
	} = $props();

	const m = messages();
	const q = m.questions;
	const kinds: KindName[] = ['yes_no', 'choice', 'scale'];
	const n = $derived(index + 1);
	const id = $derived(`question-${index}`);

	const textProblem = $derived(problemAt(problem, 'text', index));
	const keyProblem = $derived(problemAt(problem, 'key', index));
	const optionsProblem = $derived(problemAt(problem, 'options', index));
	const optionProblem = (option: number) => problemAt(problem, 'option', index, option);
	/** Advanced opens itself when its key is what keeps the set from being saved. */
	let advanced = $state(false);
	$effect(() => {
		if (keyProblem) advanced = true;
	});
</script>

<fieldset class="question card" aria-labelledby="{id}-legend">
	<div class="head">
		<legend id="{id}-legend" class="label">{q.question(n)}</legend>
		<span class="moves">
			<button
				id="{id}-up"
				class="btn ghost sm icon"
				aria-label={q.moveUp(n)}
				title={q.moveUp(n)}
				disabled={index === 0}
				onclick={() =>
					onedit({ edit: 'move', from: index, to: index - 1 }, `question-${index - 1}-up`)}
			>
				<Icon name="up" />
			</button>
			<button
				id="{id}-down"
				class="btn ghost sm icon"
				aria-label={q.moveDown(n)}
				title={q.moveDown(n)}
				disabled={index === count - 1}
				onclick={() =>
					onedit({ edit: 'move', from: index, to: index + 1 }, `question-${index + 1}-down`)}
			>
				<Icon name="down" />
			</button>
			<button
				class="btn ghost sm icon danger"
				aria-label={q.remove(n)}
				title={q.remove(n)}
				onclick={() => onedit({ edit: 'remove', question: index }, 'add-question')}
			>
				<Icon name="close" />
			</button>
		</span>
	</div>

	<div class="field">
		<label class="label" for="{id}-text">{q.text}</label>
		<input
			id="{id}-text"
			type="text"
			bind:value={question.instructions}
			placeholder={q.textPlaceholder}
			aria-invalid={textProblem ? true : undefined}
			aria-describedby={textProblem ? `${id}-text-problem` : undefined}
			oninput={ontyped}
		/>
		{#if textProblem}
			<small class="problem" id="{id}-text-problem">{problemText(textProblem, m)}</small>
		{/if}
	</div>

	<label class="field kind">
		<span>{q.kind}</span>
		<select
			value={question.kind.type}
			onchange={(e) =>
				onedit(
					{ edit: 'kind', question: index, kind: e.currentTarget.value as KindName },
					`${id}-kind`
				)}
			id="{id}-kind"
		>
			{#each kinds as kind (kind)}
				<option value={kind}>{q.kinds[kind]}</option>
			{/each}
		</select>
	</label>

	{#if question.kind.type === 'yes_no'}
		{const yesNo = $derived(question.kind)}
		<div class="pair">
			<label class="field">
				<span>{q.yesMeans}</span>
				<input
					type="text"
					value={yesNo.yes ?? ''}
					aria-describedby="{id}-yes-no-hint"
					oninput={(e) => {
						yesNo.yes = e.currentTarget.value;
						ontyped();
					}}
				/>
			</label>
			<label class="field">
				<span>{q.noMeans}</span>
				<input
					type="text"
					value={yesNo.no ?? ''}
					aria-describedby="{id}-yes-no-hint"
					oninput={(e) => {
						yesNo.no = e.currentTarget.value;
						ontyped();
					}}
				/>
			</label>
		</div>
		<small class="muted" id="{id}-yes-no-hint">{q.yesNoHint}</small>
	{:else}
		{const choice = $derived(question.kind.type === 'choice')}
		{const items = $derived(
			question.kind.type === 'choice' ? question.kind.options : question.kind.levels
		)}
		<fieldset class="items" aria-describedby="{id}-items-hint">
			<legend class="label">{choice ? q.options : q.levels}</legend>
			<small class="muted" id="{id}-items-hint">{choice ? q.optionsHint : q.levelsHint}</small>
			<ol>
				{#each items as _, i (i)}
					{const at = $derived(optionProblem(i))}
					{const name = $derived(choice ? q.optionName(i + 1) : q.level(i + 1))}
					<li>
						<div class={['item', { choice }]}>
							{#if question.kind.type === 'choice'}
								{const option = $derived(question.kind.options[i])}
								<input
									id="{id}-option-{i}"
									type="text"
									aria-label={name}
									placeholder={name}
									bind:value={option.id}
									aria-invalid={at ? true : undefined}
									aria-describedby={at ? `${id}-option-${i}-problem` : undefined}
									oninput={ontyped}
								/>
								<input
									type="text"
									aria-label={q.optionDescription(i + 1)}
									placeholder={q.optionMeaning}
									bind:value={option.description}
									oninput={ontyped}
								/>
							{:else if question.kind.type === 'scale'}
								{const levels = $derived(question.kind.levels)}
								<input
									id="{id}-option-{i}"
									type="text"
									aria-label={name}
									placeholder={name}
									bind:value={levels[i]}
									aria-invalid={at ? true : undefined}
									aria-describedby={at ? `${id}-option-${i}-problem` : undefined}
									oninput={ontyped}
								/>
							{/if}
							<span class="moves">
								<button
									class="btn ghost sm icon"
									aria-label={choice ? q.moveOptionUp(i + 1) : q.moveLevelUp(i + 1)}
									title={choice ? q.moveOptionUp(i + 1) : q.moveLevelUp(i + 1)}
									disabled={i === 0}
									onclick={() =>
										onedit({ edit: 'move_option', question: index, from: i, to: i - 1 })}
								>
									<Icon name="up" />
								</button>
								<button
									class="btn ghost sm icon"
									aria-label={choice ? q.moveOptionDown(i + 1) : q.moveLevelDown(i + 1)}
									title={choice ? q.moveOptionDown(i + 1) : q.moveLevelDown(i + 1)}
									disabled={i === items.length - 1}
									onclick={() =>
										onedit({ edit: 'move_option', question: index, from: i, to: i + 1 })}
								>
									<Icon name="down" />
								</button>
								<button
									class="btn ghost sm icon danger"
									aria-label={choice ? q.removeOption(i + 1) : q.removeLevel(i + 1)}
									title={choice ? q.removeOption(i + 1) : q.removeLevel(i + 1)}
									onclick={() =>
										onedit(
											{ edit: 'remove_option', question: index, option: i },
											`${id}-add-option`
										)}
								>
									<Icon name="close" />
								</button>
							</span>
						</div>
						{#if at}
							<small class="problem" id="{id}-option-{i}-problem">{problemText(at, m)}</small>
						{/if}
					</li>
				{/each}
			</ol>
			{#if optionsProblem}
				<small class="problem">{problemText(optionsProblem, m)}</small>
			{/if}
			<div>
				<button
					id="{id}-add-option"
					class="btn sm"
					onclick={() =>
						onedit({ edit: 'add_option', question: index }, `${id}-option-${items.length}`)}
				>
					<Icon name="plus" size={14} />{choice ? q.addOption : q.addLevel}
				</button>
			</div>
		</fieldset>
	{/if}

	<details bind:open={advanced}>
		<summary>{q.advanced}</summary>
		<div class="field">
			<label class="label" for="{id}-key">{q.key}</label>
			<input
				id="{id}-key"
				type="text"
				class="mono"
				bind:value={question.key}
				placeholder={given ? q.keyGiven(given) : undefined}
				aria-invalid={keyProblem ? true : undefined}
				aria-describedby="{id}-key-hint{keyProblem ? ` ${id}-key-problem` : ''}"
				oninput={ontyped}
			/>
			{#if keyProblem}
				<small class="problem" id="{id}-key-problem">{problemText(keyProblem, m)}</small>
			{/if}
			<small class="muted" id="{id}-key-hint">{q.keyHint}</small>
		</div>
	</details>
</fieldset>

<style>
	.question {
		display: grid;
		gap: var(--space-3);
		margin: 0;
		padding: var(--space-3) var(--space-4) var(--space-4);
		min-width: 0;
	}
	.head {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: var(--space-2);
	}
	legend {
		float: left;
		padding: 0;
	}
	.moves {
		display: inline-flex;
		gap: 2px;
		flex-shrink: 0;
	}
	.kind select {
		max-width: 22rem;
	}
	.pair {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr));
		gap: var(--space-3);
	}
	.items {
		display: grid;
		gap: var(--space-2);
		margin: 0;
		padding: 0;
		border: 0;
		min-width: 0;
	}
	.items legend {
		float: none;
	}
	ol {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-2);
	}
	.item {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		gap: var(--space-2);
		align-items: center;
	}
	.item.choice {
		grid-template-columns: minmax(0, 1fr) minmax(0, 1.5fr) auto;
	}
	.problem {
		display: block;
		color: var(--danger-text);
		font-size: var(--type-sm);
	}
	small {
		font-size: var(--type-sm);
	}
	summary {
		cursor: pointer;
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	details[open] summary {
		margin-bottom: var(--space-2);
	}
	@media (max-width: 700px) {
		.item.choice {
			grid-template-columns: minmax(0, 1fr) auto;
		}
		.item.choice input:nth-of-type(2) {
			grid-column: 1;
		}
	}
</style>
