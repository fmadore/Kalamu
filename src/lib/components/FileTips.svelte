<script lang="ts">
	// New job's tips under the files: what makes a good file for the task, and what to check.
	import type { Task } from '#lib/bindings/Task.js';
	import { messages } from '#lib/i18n/index.js';

	let {
		task,
		bibliography = false
	}: {
		task: Task;
		/** The job reads the works publications cite. */
		bibliography?: boolean;
	} = $props();
	const m = messages();

	const tips = $derived.by((): string[] => {
		const t = m.tips;
		if (bibliography) return [t.referencesUnit, t.referencesPages, t.referencesCheck];
		switch (task) {
			case 'analysis':
				return [t.analysisUnit, t.analysisInput, t.analysisFields];
			case 'contents':
				return [t.contentsUnit, t.scanning, t.contentsCheck];
			case 'text_correction':
				return [t.correctionInput, t.correctionCheck, t.results];
			case 'translation':
				return [t.translationInput, t.translationCheck, t.results];
			case 'text_extraction':
				return [t.scanning, t.results];
			case 'audio_transcription':
			case 'quick_decision':
				return [t.recording, t.results];
		}
	});
</script>

<details class="tips">
	<summary>{m.tips.title}</summary>
	<ul>
		{#each tips as tip (tip)}<li>{tip}</li>{/each}
	</ul>
</details>

<style>
	.tips summary {
		min-height: var(--control-sm);
		font-weight: 500;
	}
	.tips ul {
		margin: var(--space-1) 0 0;
		padding-left: 1.25rem;
		display: grid;
		gap: var(--space-1);
		font-size: var(--type-sm);
		color: var(--text-muted);
		max-width: 75ch;
	}
</style>
