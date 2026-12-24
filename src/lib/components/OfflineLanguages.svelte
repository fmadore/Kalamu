<script lang="ts">
	// Tesseract in Settings › Offline models: the languages kept or asked for as rows, and a box
	// that finds the others by name.
	import type { Snippet } from 'svelte';
	import { messages } from '#lib/i18n/index.js';
	import { engineAnchor } from '#lib/offlineIndex.js';
	import { isWanted, type LanguageData } from '#lib/offlineLanguages.js';
	import { app } from '#lib/state.svelte.js';
	import LanguageDataPicker from './LanguageDataPicker.svelte';
	import type { EngineRow } from './OfflineEngineSection.svelte';
	import OfflineTitle from './OfflineTitle.svelte';

	let {
		rows,
		offered,
		none,
		wanted,
		busy,
		row,
		onpick
	}: {
		rows: LanguageData[];
		/** What can be found by name; empty hides the box. */
		offered: LanguageData[];
		/** Whether to say that no language is downloaded yet. */
		none: boolean;
		/** Languages whose data New job found missing, by code. */
		wanted: string[];
		/** While a download runs. */
		busy: boolean;
		/** A row; the second value says New job asked for it. */
		row: Snippet<[EngineRow, boolean]>;
		onpick: (id: string) => void;
	} = $props();

	const m = messages();
</script>

<OfflineTitle id={engineAnchor('tesseract')} title={m.settings.engines.tesseract.title} />
<p class="muted small">{m.settings.tesseractHint(app.offline?.tesseract_version ?? '')}</p>
{#if none}
	<p class="muted small">{m.settings.noLanguageData}</p>
{/if}
{#each rows as { status, name } (status.id)}
	{const asked = $derived(isWanted(status, wanted))}
	{const notes = $derived(status.languages.map((code) => m.settings.languageDataNotes[code] ?? ''))}
	{const description = $derived(
		[asked ? m.settings.askedByNewJob : '', ...notes].filter(Boolean).join(' ')
	)}
	{@render row(
		{ status, name, goodFor: undefined, description, licences: [], blocked: false },
		asked
	)}
{/each}
{#if offered.length > 0}
	<div class="add-language">
		<h4>{m.settings.addLanguageData}</h4>
		<LanguageDataPicker
			items={offered.map(({ status, name }) => ({
				id: status.id,
				name,
				bytes: Number(status.bytes)
			}))}
			disabled={busy}
			{onpick}
		/>
	</div>
{/if}

<style>
	.small {
		font-size: var(--type-sm);
	}
	/* With the rows above it, not set apart like the next engine. */
	.add-language {
		display: grid;
		gap: var(--space-2);
	}
	h4 {
		font-size: var(--type-sm);
		font-weight: 500;
	}
</style>
