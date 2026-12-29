<script lang="ts">
	// What New job and a project do with subtitle files (#674): those added with other files are
	// said to be left out and offered to the import, which opens here.
	import { messages } from '#lib/i18n/index.js';
	import type { FromProject } from '#lib/state.svelte.js';
	import type { Subtitles } from '#lib/subtitles.svelte.js';
	import Icon from './Icon.svelte';
	import ImportTranscripts from './ImportTranscripts.svelte';

	let {
		subtitles,
		project,
		onimported
	}: {
		subtitles: Subtitles;
		/** The project the transcripts join. */
		project?: FromProject;
		onimported?: () => void;
	} = $props();
	const m = messages();
	const t = m.transcripts;
	const count = $derived(subtitles.aside.length);
</script>

{#if count > 0}
	<p class="notice slim quiet" role="status">
		<span>{t.setAside(count)} {t.setAsideHint}</span>
		<button type="button" class="btn sm" onclick={() => subtitles.open(subtitles.aside)}>
			<Icon name="imported" size={14} />{t.importThem(count)}
		</button>
		<button
			type="button"
			class="btn ghost sm icon"
			aria-label={m.newJob.setAside.dismiss}
			title={m.newJob.setAside.dismiss}
			onclick={() => (subtitles.aside = [])}
		>
			<Icon name="close" size={14} />
		</button>
	</p>
{/if}

{#if subtitles.importing}
	<ImportTranscripts
		paths={subtitles.importing}
		{project}
		onclose={(imported) => {
			subtitles.closed(imported);
			if (imported) onimported?.();
		}}
	/>
{/if}
