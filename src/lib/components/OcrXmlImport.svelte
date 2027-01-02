<script lang="ts">
	// What New job and a project do with PAGE/ALTO XML files (#699): those added with other files
	// are said to be left out and offered to the import, which opens here.
	import { messages } from '#lib/i18n/index.js';
	import type { OcrXmlFiles } from '#lib/ocrXml.svelte.js';
	import type { FromProject } from '#lib/state.svelte.js';
	import Icon from './Icon.svelte';
	import ImportOcrXml from './ImportOcrXml.svelte';

	let {
		ocrXml,
		project,
		onimported
	}: {
		ocrXml: OcrXmlFiles;
		project?: FromProject;
		onimported?: () => void;
	} = $props();
	const m = messages();
	const t = m.ocrXml;
	const count = $derived(ocrXml.aside.length);
</script>

{#if count > 0}
	<p class="notice slim quiet" role="status">
		<span>{t.setAside(count)} {t.setAsideHint}</span>
		<button type="button" class="btn sm" onclick={() => ocrXml.open(ocrXml.aside)}>
			<Icon name="imported_ocr" size={14} />{t.importThem(count)}
		</button>
		<button
			type="button"
			class="btn ghost sm icon"
			aria-label={m.newJob.setAside.dismiss}
			title={m.newJob.setAside.dismiss}
			onclick={() => (ocrXml.aside = [])}
		>
			<Icon name="close" size={14} />
		</button>
	</p>
{/if}

{#if ocrXml.importing}
	<ImportOcrXml
		paths={ocrXml.importing}
		{project}
		onclose={(imported) => {
			ocrXml.closed(imported);
			if (imported) onimported?.();
		}}
	/>
{/if}
