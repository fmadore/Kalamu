<script lang="ts">
	// New job's suggestion for a job that reads the works publications cite (#664): look in the
	// files' text, on this computer, for the pages their bibliographies are on, and read only
	// those. Taken or passed by; what is found is written beside each file, to be looked at.
	import { messages } from '#lib/i18n/index.js';
	import type { JobPages } from '#lib/newJobPages.svelte.js';
	import Icon from './Icon.svelte';

	let { pages }: { pages: JobPages } = $props();
	const m = messages();
	const t = m.newJob.bibliographies;

	const files = $derived(pages.searchable.length);
	const looked = $derived(pages.searchable.filter((s) => pages.found.has(s.id)).length);
	const found = $derived(pages.narrowed.length);
	const words = $derived.by(() => {
		if (pages.looking) return t.looking(pages.looking.at + 1, pages.looking.total);
		if (pages.waiting.length > 0) return t.offer(pages.waiting.length);
		return found > 0 ? t.found(found, files) : t.none(files);
	});
</script>

{#if files > 0 && (looked > 0 || pages.looking || pages.waiting.length > 0)}
	<section class="notice suggestion" aria-labelledby="bibliography-offer-title">
		<div class="said">
			<h2 id="bibliography-offer-title">{t.title}</h2>
			<p role="status">{words}</p>
		</div>
		<div class="actions">
			{#if pages.looking}
				<button class="btn sm" onclick={() => pages.stop()}>{t.stop}</button>
			{:else}
				{#if pages.waiting.length > 0}
					<button class="btn sm primary" onclick={() => pages.find(pages.waiting)}>
						<Icon name="search" size={14} />{t.find(pages.waiting.length)}
					</button>
				{/if}
				{#if found > 0}
					<button class="btn sm" onclick={() => pages.readWhole(pages.narrowed)}>{t.every}</button>
				{/if}
			{/if}
		</div>
	</section>
{/if}
