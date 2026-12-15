<script lang="ts">
	// What *Read a YouTube video* asks of the video (#476): a transcript, with notes of what is
	// seen, a description or a summary. Each is a task with its own prompt, which the prompt step
	// below shows and the researcher can change; Google reads the video itself, sound and picture,
	// in one call, whichever is asked.
	import ChoiceStrip from './ChoiceStrip.svelte';
	import { messages } from '#lib/i18n/index.js';
	import { YOUTUBE_ASKS, type YoutubeAsk } from '#lib/newJob.js';

	let {
		ask,
		onask
	}: {
		ask: YoutubeAsk;
		/** Another thing was asked for. */
		onask: (ask: YoutubeAsk) => void;
	} = $props();
	const m = messages();

	const options = $derived(
		YOUTUBE_ASKS.map(({ ask: value }) => ({
			value,
			label: m.newJob.videoAsk[value],
			hint: m.newJob.videoAsk[`${value}Hint`]
		}))
	);
</script>

<section class="step block" aria-labelledby="video-ask-title">
	<h2 id="video-ask-title">{m.newJob.videoAskTitle}</h2>
	<ChoiceStrip bind:value={() => ask, (next) => onask(next)} {options} />
	<p class="hint">{m.newJob.videoAskOneCall}</p>
</section>

<style>
	.block {
		display: grid;
		gap: var(--space-3);
	}
	.hint {
		font-size: var(--type-xs);
		color: var(--text-muted);
		max-width: 60ch;
	}
</style>
