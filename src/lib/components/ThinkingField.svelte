<script lang="ts">
	// How much a model thinks, for a model that does: its levels, the one the engine suggests for
	// the task marked, and choosing that one leaves the choice to the engine (`null`). New job's
	// set-up card and the comparison's dialog ask it alike.
	import TermLink from './TermLink.svelte';
	import { messages } from '#lib/i18n/index.js';

	let {
		reasoning = $bindable(),
		levels,
		suggested,
		free = false,
		class: className = ''
	}: {
		/** The level chosen; `null` for the one suggested. */
		reasoning: string | null;
		/** The model's levels of thinking. */
		levels: string[];
		/** The level the engine suggests for the model and the task, if any. */
		suggested: string | undefined;
		/** Nothing to pay for the model: on this computer, given no price. Thinking then costs
		 *  only time (#418). */
		free?: boolean;
		/** Its place in the form around it. */
		class?: string;
	} = $props();
	const m = messages();
</script>

<label class="field {className}">
	<span>{m.newJob.reasoning.title}<TermLink term="reasoning" /></span>
	<!-- Each level once; choosing the suggested one leaves the choice to the engine. -->
	<select
		aria-label={m.newJob.reasoning.title}
		value={reasoning && levels.includes(reasoning) ? reasoning : (suggested ?? levels[0])}
		onchange={(e) => {
			const level = e.currentTarget.value;
			reasoning = level === suggested ? null : level;
		}}
	>
		{#each levels as level (level)}
			<option value={level}>
				{level === suggested
					? m.newJob.reasoning.suggested(m.newJob.reasoning.level(level))
					: m.newJob.reasoning.level(level)}
			</option>
		{/each}
	</select>
	<small>{free ? m.newJob.reasoning.hintFree : m.newJob.reasoning.hint}</small>
</label>
