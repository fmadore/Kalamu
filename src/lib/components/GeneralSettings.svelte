<script lang="ts">
	// Settings › General: how Kalamu looks and in which language, how many pages it sends at
	// once, the model list and the command line.
	import { Action } from '#lib/action.svelte.js';
	import type { Settings } from '#lib/bindings/Settings.js';
	import { formatDay, localeNames, messages } from '#lib/i18n/index.js';
	import settingsLimits from '#lib/settingsLimits.json';
	import { app, applyCurrency, applyLanguage, refreshRelease } from '#lib/state.svelte.js';
	import { api } from '#lib/tauri.js';
	import { toast } from '#lib/toast.svelte.js';
	import CommandLineSection from './CommandLineSection.svelte';
	import TextSizeSettings from './TextSizeSettings.svelte';

	let {
		settings,
		onsave
	}: {
		/** The app's settings (`app.settings`), changed in place and then saved. */
		settings: Settings;
		onsave: () => Promise<void>;
	} = $props();

	const m = messages();

	/** The most pages that may be sent at once, as the shell's settings bound them
	 *  (`settingsLimits.json`, written by its tests). */
	const MOST_AT_ONCE = settingsLimits.most_at_once;

	/** Keeps the pages sent at once within the field's bounds, as the app saves them, and saves. */
	async function setConcurrency() {
		const n = Math.floor(Number(settings.concurrency) || 1);
		settings.concurrency = Math.min(MOST_AT_ONCE, Math.max(1, n));
		await onsave();
	}

	/** Saved first, then applied: this screen is drawn again in the new language. */
	async function changeLanguage() {
		await onsave();
		applyLanguage();
	}

	/** Refreshing the model list, what went wrong said in an error toast. */
	const change = new Action({ report: (message) => toast(message, { kind: 'error' }) });

	async function refreshCatalog() {
		await change.run(async () => {
			const catalog = await api.refreshCatalog();
			app.catalog = catalog;
			applyCurrency();
			// A model added or retired changes which models suit each task.
			app.rules = await api.taskRules();
			// The list may name a newer release.
			await refreshRelease();
			toast(m.settings.catalogUpdated(formatDay(catalog.updated)));
		});
		await readCatalogRefused();
	}

	/** Whether the last model list downloaded failed Kalamu's checks and was set aside; said
	 *  under the date of the list in use until one passes. */
	let catalogRefused = $state(false);
	async function readCatalogRefused() {
		catalogRefused = await api.catalogRefused().catch(() => false);
	}
	void readCatalogRefused();
</script>

<section class="card block" aria-labelledby="look-settings">
	<h2 id="look-settings">{m.settings.appearanceTitle}</h2>
	<label class="field narrow">
		<span>{m.settings.theme}</span>
		<select id="settings-theme" bind:value={settings.theme} onchange={onsave}>
			<option value="system">{m.settings.themeSystem}</option>
			<option value="light">{m.settings.themeLight}</option>
			<option value="dark">{m.settings.themeDark}</option>
		</select>
	</label>
	<label class="field narrow">
		<span>{m.settings.language}</span>
		<select id="settings-language" bind:value={settings.language} onchange={changeLanguage}>
			<option value="system">{m.settings.languageSystem}</option>
			{#each localeNames() as { locale, name } (locale)}
				<option value={locale} lang={locale}>{name}</option>
			{/each}
		</select>
	</label>
	<p class="muted small">{m.settings.languageHint}</p>
	<TextSizeSettings />
</section>

<section class="card block" aria-labelledby="jobs-settings">
	<h2 id="jobs-settings">{m.settings.jobsTitle}</h2>
	<label class="field narrow">
		<span>{m.settings.concurrency}</span>
		<input
			id="settings-concurrency"
			type="number"
			min="1"
			max={MOST_AT_ONCE}
			bind:value={settings.concurrency}
			onchange={setConcurrency}
		/>
	</label>
	<p class="muted small">{m.settings.concurrencyHint}</p>
</section>

<section class="card block" aria-labelledby="catalog-settings">
	<h2 id="catalog-settings">{m.settings.catalogTitle}</h2>
	<p>
		{m.settings.catalogUpdated(
			app.catalog ? formatDay(app.catalog.updated) : m.common.unknown.toLowerCase()
		)}
	</p>
	{#if catalogRefused}<p class="notice" role="status">{m.settings.catalogRefused}</p>{/if}
	<div class="row">
		<button type="button" id="settings-catalog-refresh" class="btn sm" onclick={refreshCatalog}>
			{m.settings.catalogRefresh}
		</button>
		<label class="inline small">
			<input
				id="settings-catalog-auto"
				type="checkbox"
				bind:checked={settings.refresh_catalog}
				onchange={onsave}
			/>
			{m.settings.catalogAuto}
		</label>
	</div>
	<p class="muted small">{m.settings.catalogNote}</p>
</section>

<CommandLineSection />

<style>
	/* Room below as above, so the next section's line does not touch the last one's text. */
	.block {
		padding: var(--space-4) 0 var(--space-5);
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
	}
	.small {
		font-size: var(--type-sm);
	}
	.narrow {
		max-width: 18rem;
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-3);
		align-items: center;
	}
	/* A long button label wraps in a narrow window. */
	.row .btn {
		white-space: normal;
		text-align: left;
	}
	.inline {
		display: inline-flex;
		gap: var(--space-2);
		align-items: center;
	}
</style>
