<script lang="ts">
	// New job's step for a quick decision, in place of the prompt: the saved question set asked of
	// every file, chosen by its name, and the way to Prompts › Question sets to make or change one;
	// the model, shown when it is the only one; and under *More options* the level of detail the
	// pictures, pages and videos are read at, which the estimate follows, unless the files have
	// nothing to see. Nothing is built here: the choices go into the set-ups, which Rust turns into
	// the job's request.
	import Icon from './Icon.svelte';
	import ModelBlocked from './ModelBlocked.svelte';
	import type { ModelInfo } from '#lib/bindings/ModelInfo.js';
	import type { SavedQuestions } from '#lib/bindings/SavedQuestions.js';
	import type { TaskChoices } from '#lib/bindings/TaskChoices.js';
	import { messages } from '#lib/i18n/index.js';
	import { providerNameOf } from '#lib/catalogText.js';
	import type { Catalog } from '#lib/bindings/Catalog.js';
	import { go } from '#lib/nav.svelte.js';
	import type { detailOf } from '#lib/newJob.js';
	import { whyNot } from '#lib/taskChoices.svelte.js';

	let {
		catalog,
		sets,
		chosen,
		model,
		single,
		choices,
		resolution,
		seen,
		onchoose,
		onresolution
	}: {
		catalog: Catalog;
		/** The question sets saved in Prompts › Question sets. */
		sets: SavedQuestions[];
		/** The set the set-ups ask, by its name; none yet. */
		chosen: string | undefined;
		/** The first set-up's model, for its levels of detail. */
		model: ModelInfo | undefined;
		/** The only model offered: named, not asked. */
		single: boolean;
		/** What Rust offers, which says why that model cannot run now. */
		choices: TaskChoices;
		/** The level chosen; the model's usual one when none. */
		resolution: string | undefined;
		/** What the level of detail changes the reading of; nothing for texts and recordings. */
		seen: ReturnType<typeof detailOf>;
		onchoose: (set: SavedQuestions) => void;
		onresolution: (level: string) => void;
	} = $props();
	const m = messages();
	const t = m.decisions;

	const levels = $derived(model?.resolutions ?? []);
	const usual = $derived(model?.image_detail ?? levels[0]?.name);
	const level = $derived(resolution ?? usual);
	const levelName = (name: string) => t.details[name] ?? name;
	/** Makes or changes a set: Prompts › Question sets, the set chosen open. */
	function openSets() {
		const id = sets.find((s) => s.name === chosen)?.id;
		go({ name: 'prompts', tab: 'questions', ...(id ? { questionSetId: id } : {}) });
	}
</script>

<section class="step block" aria-labelledby="question-set-title">
	<h2 id="question-set-title">{t.setTitle}</h2>
	{#if sets.length === 0}
		<p class="empty">{t.noSet}</p>
		<div>
			<button class="btn" onclick={openSets}><Icon name="plus" size={14} />{t.makeSet}</button>
		</div>
	{:else}
		<p class="hint">{t.setHint}</p>
		<div class="sets" role="radiogroup" aria-labelledby="question-set-title">
			{#each sets as set (set.id)}
				<label class={['set', { selected: chosen === set.name }]}>
					<input
						type="radio"
						name="question-set"
						checked={chosen === set.name}
						onchange={() => onchoose(set)}
					/>
					<span>
						<strong>{set.name}</strong>
						<span class="count">{m.questions.count(set.questions.length)}</span>
						{#if set.description}<span class="hint">{set.description}</span>{/if}
					</span>
				</label>
			{/each}
		</div>
		<div>
			<button class="btn ghost sm" onclick={openSets}>{t.changeSets}</button>
		</div>
	{/if}
	{#if single && model}
		<!-- The only model: named, and the key it needs asked for, as a set-up's card does. -->
		<p class="muted caption">{t.modelOne(model.name)}</p>
		<ModelBlocked
			cannot={whyNot(choices, model.provider, model.id)}
			provider={providerNameOf(catalog, model.provider)}
		/>
	{/if}
	{#if levels.length > 1 && seen}
		<details>
			<summary>{t.moreOptions}</summary>
			<label class="field detail">
				<span>{t.detailTitle}</span>
				<select value={level} onchange={(e) => onresolution(e.currentTarget.value)}>
					{#each levels as l (l.name)}
						<option value={l.name}>{levelName(l.name)}</option>
					{/each}
				</select>
				<small>{t.detailHint[seen]}</small>
			</label>
		</details>
	{/if}
</section>

<style>
	.empty,
	.hint {
		max-width: 70ch;
		color: var(--text-secondary);
	}
	.hint {
		display: block;
	}
	.sets {
		display: grid;
		overflow: clip;
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
	}
	.set {
		display: flex;
		gap: var(--space-3);
		align-items: start;
		padding: var(--space-3) var(--space-4);
		cursor: pointer;
	}
	.set + .set {
		border-top: 1px solid var(--line);
	}
	.set:hover {
		background: var(--surface-1);
	}
	.set.selected {
		background: var(--surface-2);
	}
	.count {
		margin-left: var(--space-2);
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
	.detail {
		display: grid;
		gap: var(--space-1);
		max-width: 24rem;
		margin-top: var(--space-2);
	}
	.detail small {
		color: var(--text-secondary);
		font-size: var(--type-xs);
	}
</style>
