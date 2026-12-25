<script lang="ts">
	// Settings in seven tabs: provider keys, offline engines, Ollama and the researcher's other
	// servers, how jobs run and look, the data folder and what it keeps, spending, and about.
	// The tab is part of the view, so a link from elsewhere ("Download in Settings") opens the
	// section it is about. At the first launch only, a welcome stands in for the tabs and offers the
	// two ways to start: a model on this computer, or a provider's key.
	import { tick } from 'svelte';
	import { MediaQuery } from 'svelte/reactivity';
	import { Action } from '#lib/action.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import { KeyForms } from '#lib/keyForms.svelte.js';
	import type { OfflineTaskKey } from '#lib/offlineIndex.js';
	import {
		buildSettingsIndex,
		resolveSettingsTarget,
		type SettingsSearchEntry
	} from '#lib/settingsSearch.js';
	import { api } from '#lib/tauri.js';
	import { go } from '#lib/nav.svelte.js';
	import { readyToWork } from '#lib/readiness.js';
	import { app, type SettingsTab } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import AboutSettings from './AboutSettings.svelte';
	import DatabaseCopies from './DatabaseCopies.svelte';
	import FirstLaunch from './FirstLaunch.svelte';
	import GeneralSettings from './GeneralSettings.svelte';
	import KeySettings from './KeySettings.svelte';
	import OfflineModels from './OfflineModels.svelte';
	import OtherServers from './OtherServers.svelte';
	import SettingsSearch from './SettingsSearch.svelte';
	import SpendingSettings from './SpendingSettings.svelte';
	import StorageSection from './StorageSection.svelte';
	import StoredAnswers from './StoredAnswers.svelte';

	const m = messages();

	const TABS: SettingsTab[] = [
		'keys',
		'offline',
		'servers',
		'general',
		'storage',
		'spending',
		'about'
	];
	/** Narrow windows replace the seven tabs with a single compact section picker. */
	const narrow = new MediaQuery('max-width: 760px');
	const tab = $derived<SettingsTab>((app.view.name === 'settings' && app.view.tab) || 'keys');
	const firstLaunch = $derived(!readyToWork());
	const explicitTab = $derived<SettingsTab | undefined>(
		app.view.name === 'settings' ? app.view.tab : undefined
	);
	/** The researcher stepped past the first-launch welcome into Settings tabs. */
	let enteredSettings = $state(false);
	/** Key entry forms were explicitly asked for while the first-launch welcome is active. */
	let keysRequested = $state(false);
	/** Full first-launch welcome stands in for the tabs until the researcher picks a route,
	 *  opens settings directly, searches, or arrives via a tab deep link. */
	const showWelcome = $derived(firstLaunch && !enteredSettings && !explicitTab);
	/** Configured users see empty key inputs ready to fill; while unconfigured, key forms stay
	 *  closed until explicitly requested. */
	const allowAutoKeyForms = $derived(!firstLaunch || keysRequested || explicitTab === 'keys');
	const cloudProviders = $derived((app.catalog?.providers ?? []).filter((p) => !p.local && !p.own));
	const searchEntries = $derived(
		buildSettingsIndex(m, {
			providers: cloudProviders.map(({ id, name }) => ({ id, name })),
			includeSupport: !app.info?.app_store
		})
	);
	/** What is typed and shown for each provider's key, kept while another tab is open. */
	const keyForms = new KeyForms();
	let storageRefresh = $state(0);
	let panel = $state<HTMLElement | null>(null);
	let offline = $state<ReturnType<typeof OfflineModels> | undefined>();
	let focusRun = 0;

	$effect(() => {
		return () => {
			focusRun++;
		};
	});

	function choose(next: SettingsTab) {
		focusRun++;
		go({ name: 'settings', tab: next });
	}

	/** Opens a tab from the keyboard or from a button in the panel, which goes with the panel it
	 *  was in: focus moves to the tab opened, as a tab chosen with the arrow keys has it. */
	function chooseAndFocus(next: SettingsTab) {
		choose(next);
		const id = narrow.current ? 'settings-section-picker' : `settings-tab-${next}`;
		document.getElementById(id)?.focus();
	}

	/** Scrolls a target control or section heading into view and focuses it. */
	function focusTargetElement(el: HTMLElement) {
		const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
		el.scrollIntoView({ block: 'center', behavior: still ? 'auto' : 'smooth' });
		if (el.tabIndex < 0 && !el.hasAttribute('tabindex')) {
			el.tabIndex = -1;
			el.addEventListener('blur', () => el.removeAttribute('tabindex'), { once: true });
		}
		el.focus({ preventScroll: true });
	}

	/** Opens the result's tab and moves keyboard focus to the matching control. */
	async function selectSearch(entry: SettingsSearchEntry) {
		const run = ++focusRun;
		if (firstLaunch) {
			enteredSettings = true;
			if (entry.tab === 'keys') {
				if (entry.id.startsWith('key-')) {
					keyForms.open(entry.id.slice(4));
				} else if (entry.id === 'keys-section') {
					keysRequested = true;
				}
			}
		}
		if (tab !== entry.tab) go({ name: 'settings', tab: entry.tab });
		else if (entry.tab === 'offline') offline?.showAllModels();
		await tick();
		const attempts = 6;
		for (let attempt = 0; attempt < attempts; attempt++) {
			if (run !== focusRun || !panel) return;
			const target = resolveSettingsTarget(panel, entry, attempt === attempts - 1);
			if (target) {
				const details = target.closest('details');
				if (details && target.tagName !== 'SUMMARY') details.open = true;
				focusTargetElement(target);
				return;
			}
			await new Promise<void>((resolve) => setTimeout(resolve, 45));
		}
	}

	/** Opens Offline models from the first-launch welcome, focusing the matching task heading. */
	async function openOffline(task?: OfflineTaskKey) {
		const run = ++focusRun;
		enteredSettings = true;
		if (tab !== 'offline') go({ name: 'settings', tab: 'offline' });
		await tick();
		if (run !== focusRun || !panel) return;
		if (task) {
			offline?.showAllModels();
			await tick();
			if (run !== focusRun || !panel) return;
			const anchor = panel.querySelector<HTMLElement>(`#offline-task-${task}`);
			if (anchor) {
				const heading = anchor.matches('h3')
					? anchor
					: (anchor.querySelector<HTMLElement>('h3[tabindex="-1"]') ?? anchor);
				focusTargetElement(heading);
				return;
			}
		}
		const id = narrow.current ? 'settings-section-picker' : 'settings-tab-offline';
		document.getElementById(id)?.focus();
	}

	/** Opens API keys from the first-launch welcome, exposing only requested provider forms. */
	async function openKeys(providerIds?: string[]) {
		const run = ++focusRun;
		enteredSettings = true;
		const wanted = providerIds?.filter(Boolean) ?? [];
		if (wanted.length > 0) {
			keyForms.open(...wanted);
		} else {
			keysRequested = true;
		}
		if (tab !== 'keys') go({ name: 'settings', tab: 'keys' });
		await tick();
		if (run !== focusRun) return;
		const firstId = wanted[0] ?? cloudProviders[0]?.id;
		const input = firstId ? document.getElementById(`settings-key-input-${firstId}`) : null;
		if (input instanceof HTMLElement) {
			focusTargetElement(input);
			return;
		}
		const id = narrow.current ? 'settings-section-picker' : 'settings-tab-keys';
		document.getElementById(id)?.focus();
	}

	/** Steps straight from the first-launch welcome into Settings tabs without opening key forms. */
	async function enterSettings() {
		const run = ++focusRun;
		enteredSettings = true;
		await tick();
		if (run !== focusRun) return;
		const id = narrow.current ? 'settings-section-picker' : `settings-tab-${tab}`;
		document.getElementById(id)?.focus();
	}

	/** Returns to the first-launch welcome while no key or offline model is set up yet. */
	async function showWelcomeAgain() {
		const run = ++focusRun;
		enteredSettings = false;
		keysRequested = false;
		keyForms.editing = {};
		if (app.view.name === 'settings' && app.view.tab !== undefined) {
			go({ name: 'settings' });
		}
		await tick();
		if (run !== focusRun) return;
		const heading = document.getElementById('welcome-title');
		if (heading instanceof HTMLElement) focusTargetElement(heading);
	}

	/** Arrow keys, Home and End move between tabs, as for any tab list. */
	function onTabKey(event: KeyboardEvent) {
		const i = TABS.indexOf(tab);
		const next =
			event.key === 'ArrowRight'
				? TABS[(i + 1) % TABS.length]
				: event.key === 'ArrowLeft'
					? TABS[(i + TABS.length - 1) % TABS.length]
					: event.key === 'Home'
						? TABS[0]
						: event.key === 'End'
							? TABS[TABS.length - 1]
							: null;
		if (!next) return;
		event.preventDefault();
		chooseAndFocus(next);
	}

	/** Saving the settings, what went wrong said in an error toast. */
	const change = new Action({ report: (message) => toast(message, { kind: 'error' }) });

	async function saveSettings() {
		if (!app.settings) return;
		const settings = $state.snapshot(app.settings);
		await change.run(() => api.saveSettings(settings));
	}
</script>

<header class="masthead">
	<div>
		<h1>{m.settings.title}</h1>
	</div>
	<div class="search-slot">
		<SettingsSearch entries={searchEntries} onselect={(entry) => void selectSearch(entry)} />
	</div>
</header>

<div class="sheet settings">
	<!-- The first launch: no key and nothing installed offline. Gone by itself once either is. -->
	{#if showWelcome}
		<FirstLaunch
			onoffline={(task) => void openOffline(task)}
			onkeys={(ids) => void openKeys(ids)}
			onsettings={() => void enterSettings()}
		/>
	{:else}
		{#if firstLaunch}
			<div class="welcome-strip">
				<p class="muted small">{m.settings.welcome.collapsedNote}</p>
				<button type="button" class="btn sm ghost" onclick={() => void showWelcomeAgain()}>
					{m.settings.welcome.showWelcome}
				</button>
			</div>
		{/if}

		{#if narrow.current}
			<div class="settings-nav narrow-nav">
				<div class="nav-row">
					<select
						id="settings-section-picker"
						class="section-picker"
						aria-label={m.settings.tabsLabel}
						value={tab}
						onchange={(e) => choose(e.currentTarget.value as SettingsTab)}
					>
						{#each TABS as t (t)}
							<option value={t}>{m.settings.tabs[t]}</option>
						{/each}
					</select>
				</div>
			</div>
		{:else}
			<div class="settings-nav">
				<div
					class="tabs"
					role="tablist"
					aria-label={m.settings.tabsLabel}
					tabindex="-1"
					onkeydown={onTabKey}
				>
					{#each TABS as t (t)}
						<button
							type="button"
							id="settings-tab-{t}"
							class="tab"
							role="tab"
							aria-selected={tab === t}
							aria-controls="settings-panel"
							tabindex={tab === t ? 0 : -1}
							onclick={() => choose(t)}
						>
							{m.settings.tabs[t]}
						</button>
					{/each}
				</div>
			</div>
		{/if}

		<div
			bind:this={panel}
			id="settings-panel"
			role={narrow.current ? 'region' : 'tabpanel'}
			aria-labelledby={narrow.current ? undefined : `settings-tab-${tab}`}
			aria-label={narrow.current ? m.settings.tabs[tab] : undefined}
			class="panel"
		>
			{#if tab === 'keys'}
				<KeySettings
					providers={cloudProviders}
					forms={keyForms}
					openWhenMissing={allowAutoKeyForms}
					onsave={saveSettings}
					onremoving={() => (enteredSettings = true)}
				/>
			{:else if tab === 'offline'}
				<OfflineModels
					bind:this={offline}
					wanted={app.view.name === 'settings' ? (app.view.languages ?? []) : []}
					onservers={() => chooseAndFocus('servers')}
				/>
			{:else if tab === 'servers'}
				<OtherServers />
			{:else if tab === 'general' && app.settings}
				<GeneralSettings settings={app.settings} onsave={saveSettings} />
			{:else if tab === 'storage'}
				<StorageSection refresh={storageRefresh} />
				<StoredAnswers oncleared={() => storageRefresh++} />
				<DatabaseCopies />
			{:else if tab === 'spending'}
				<SpendingSettings onsave={saveSettings} />
			{:else if tab === 'about'}
				<AboutSettings />
			{/if}
		</div>
	{/if}
</div>

<style>
	.settings {
		gap: var(--space-4);
	}
	.settings-nav {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
		min-width: 0;
	}
	.search-slot {
		flex: 1 1 14rem;
		max-width: 26rem;
		min-width: 0;
	}
	.nav-row {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-2);
		align-items: center;
		padding-bottom: var(--space-3);
		border-bottom: 1px solid var(--line);
	}
	.section-picker {
		width: 100%;
		min-width: 0;
	}
	/* Compact return strip shown when browsing Settings tabs before a model or key is set up. */
	.welcome-strip {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-2) var(--space-3);
		padding-bottom: var(--space-2);
		border-bottom: 1px solid var(--line);
		min-width: 0;
	}
	.welcome-strip .btn {
		white-space: normal;
		text-align: left;
	}
	/* Wrapping rather than scrolling in a narrow window; slightly tighter padding keeps all seven
	   tabs on a single row at desktop width, and when wrapped in a narrow window the active pill
	   uses a clean underline/wash instead of floating over the second row's border. */
	.tabs {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1) 0.125rem;
		border-bottom: 1px solid var(--line);
		padding-bottom: 0;
	}
	.tab {
		padding: var(--space-2) 0.625rem;
		border: 0;
		border-bottom: 2px solid transparent;
		margin-bottom: -1px;
		background: none;
		color: var(--text-muted);
		font: inherit;
		font-size: var(--type-sm);
		white-space: nowrap;
		cursor: pointer;
	}
	.tab:hover {
		color: var(--text-bright);
	}
	.tab[aria-selected='true'] {
		color: var(--text-bright);
		border-bottom-color: var(--ink);
		font-weight: 600;
	}
	.tab:focus-visible {
		outline: var(--focus-width) solid var(--focus);
		outline-offset: -2px;
	}
	.panel {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
	}
	/* The tabs' own line already sits above the first section (Offline models' included). */
	.panel > :global(.card:first-child) {
		border-top: 0;
	}
	.small {
		font-size: var(--type-sm);
	}
</style>
