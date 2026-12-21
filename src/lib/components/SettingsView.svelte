<script lang="ts">
	// Settings in seven tabs: provider keys, offline engines, Ollama and the researcher's other
	// servers, how jobs run and look, the data folder and what it keeps, spending, and about.
	// The tab is part of the view, so a link from elsewhere ("Download in Settings") opens the
	// section it is about. Above the tabs, at the first launch only, a welcome offers the two ways
	// to start: a model on this computer, or a provider's key.
	import { tick } from 'svelte';
	import { MediaQuery } from 'svelte/reactivity';
	import { AUTHOR_URL, CREDIT_URLS } from '#lib/credits.js';
	import { doiUrl } from '#lib/citation.js';
	import { Action } from '#lib/action.svelte.js';
	import { describeError } from '#lib/errors.js';
	import { guideUrl } from '#lib/guide.js';
	import settingsLimits from '#lib/settingsLimits.json';
	import { formatDay, localeNames, messages, placeholders } from '#lib/i18n/index.js';
	import type { OfflineTaskKey } from '#lib/offlineIndex.js';
	import { osNames } from '#lib/platform.js';
	import { ask } from '#lib/dialogs.js';
	import {
		buildSettingsIndex,
		resolveSettingsTarget,
		type SettingsSearchEntry
	} from '#lib/settingsSearch.js';
	import { api } from '#lib/tauri.js';
	import { go } from '#lib/nav.svelte.js';
	import { hasKey, readyToWork } from '#lib/readiness.js';
	import {
		app,
		applyCurrency,
		applyLanguage,
		refreshKeys,
		refreshRelease,
		type SettingsTab
	} from '#lib/state.svelte.js';
	import { openLink, sayFailure, toast } from '#lib/toast.svelte.js';
	import CommandLineSection from './CommandLineSection.svelte';
	import DatabaseCopies from './DatabaseCopies.svelte';
	import DiagnosticsDialog from './DiagnosticsDialog.svelte';
	import ExternalLink from './ExternalLink.svelte';
	import FirstLaunch from './FirstLaunch.svelte';
	import Icon from './Icon.svelte';
	import OfflineModels from './OfflineModels.svelte';
	import OtherServers from './OtherServers.svelte';
	import ReportLink from './ReportLink.svelte';
	import SettingsSearch from './SettingsSearch.svelte';
	import SpendingSettings from './SpendingSettings.svelte';
	import StorageSection from './StorageSection.svelte';
	import StoredAnswers from './StoredAnswers.svelte';
	import SupportLink from './SupportLink.svelte';
	import TextSizeSettings from './TextSizeSettings.svelte';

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
	/** Kalamu's DOI as a link, for About; `null` until it has one. */
	const citeUrl = doiUrl();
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
					editing = { ...editing, [entry.id.slice(4)]: true };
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
			const next = { ...editing };
			for (const id of wanted) next[id] = true;
			editing = next;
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
		editing = {};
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

	let drafts = $state<Record<string, string>>({});
	/** Providers with a saved key whose entry field is currently open for replacement. */
	let editing = $state<Record<string, boolean>>({});
	let status = $state<Record<string, { ok: boolean; text: string }>>({});
	let busy = $state<string | null>(null);

	async function withProvider(id: string, action: () => Promise<string>) {
		busy = id;
		try {
			status = { ...status, [id]: { ok: true, text: await action() } };
		} catch (e) {
			status = { ...status, [id]: { ok: false, text: describeError(e, m) } };
		} finally {
			busy = null;
			await refreshKeys().catch(sayFailure);
		}
	}

	async function startEditing(id: string) {
		editing = { ...editing, [id]: true };
		drafts = { ...drafts, [id]: '' };
		await tick();
		document.getElementById(`settings-key-input-${id}`)?.focus();
	}

	async function cancelEditing(id: string) {
		editing = { ...editing, [id]: false };
		drafts = { ...drafts, [id]: '' };
		await tick();
		const target = hasKey(id) ? `settings-key-change-${id}` : `settings-key-add-${id}`;
		document.getElementById(target)?.focus();
	}

	async function saveKey(id: string) {
		const value = drafts[id];
		if (!value?.trim() || busy === id) return;
		await withProvider(id, async () => {
			await api.setApiKey(id, value);
			drafts = { ...drafts, [id]: '' };
			editing = { ...editing, [id]: false };
			const models = await api.testApiKey(id);
			return m.settings.testOk(models.length);
		});
		if (hasKey(id) && !editing[id]) {
			await tick();
			document.getElementById(`settings-key-test-${id}`)?.focus();
		}
	}

	function onKeyInputKey(event: KeyboardEvent, id: string, canCancel: boolean) {
		if (event.key === 'Enter' && drafts[id]?.trim() && busy !== id) {
			event.preventDefault();
			void saveKey(id);
		} else if (event.key === 'Escape' && canCancel) {
			event.preventDefault();
			event.stopPropagation();
			void cancelEditing(id);
		}
	}

	/** Removes a provider's key from the system's keychain once the researcher has said so: a key
	 *  removed cannot be brought back, only pasted again (rc2's test pass). */
	async function removeKey(id: string, name: string) {
		const agreed = await ask(m.settings.removeKeyAsk(name, osNames().keychain), {
			ok: m.settings.remove,
			cancel: m.common.cancel
		});
		if (!agreed) return;
		enteredSettings = true;
		await withProvider(id, async () => {
			await api.clearApiKey(id);
			drafts = { ...drafts, [id]: '' };
			editing = { ...editing, [id]: false };
			return m.settings.keyMissing;
		});
		if (!hasKey(id)) {
			await tick();
			(
				document.getElementById(`settings-key-input-${id}`) ??
				document.getElementById(`settings-key-add-${id}`)
			)?.focus();
		}
	}

	/** Saving the settings and refreshing the catalogue, what went wrong said in an error toast. */
	const change = new Action({ report: (message) => toast(message, { kind: 'error' }) });

	async function saveSettings() {
		if (!app.settings) return;
		const settings = $state.snapshot(app.settings);
		await change.run(() => api.saveSettings(settings));
	}

	/** The most requests a minute that may be set for a provider, and the most pages sent at
	 *  once, as the shell's settings bound them (`settingsLimits.json`, written by its tests). */
	const { most_per_minute: MOST_PER_MINUTE, most_at_once: MOST_AT_ONCE } = settingsLimits;

	/** The requests a minute set for a provider, or `null` for none. */
	function perMinute(id: string): number | null {
		const n = app.settings?.requests_per_minute[id];
		return n && n > 0 ? n : null;
	}

	/** Keeps the pages sent at once within the field's bounds, as the app saves them, and saves. */
	async function setConcurrency() {
		if (!app.settings) return;
		const n = Math.floor(Number(app.settings.concurrency) || 1);
		app.settings.concurrency = Math.min(MOST_AT_ONCE, Math.max(1, n));
		await saveSettings();
	}

	/** Sets or clears (left empty, or 0) a provider's requests a minute, and saves. */
	async function setPerMinute(id: string, typed: string) {
		if (!app.settings) return;
		const n = Math.min(MOST_PER_MINUTE, Math.max(0, Math.floor(Number(typed) || 0)));
		const limits = { ...app.settings.requests_per_minute };
		if (n > 0) limits[id] = n;
		else delete limits[id];
		app.settings.requests_per_minute = limits;
		await saveSettings();
	}

	/** Saved first, then applied: this screen is drawn again in the new language. */
	async function changeLanguage() {
		await saveSettings();
		applyLanguage();
	}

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
	/** Whether Save a diagnostics file… is open (About). */
	let diagnosticsOpen = $state(false);
	async function readCatalogRefused() {
		catalogRefused = await api.catalogRefused().catch(() => false);
	}
	void readCatalogRefused();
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
				<section class="card block" aria-labelledby="keys-title">
					<h2 id="keys-title">{m.settings.keysTitle}</h2>
					<p class="muted small">{m.settings.keysHint(osNames().keychain)}</p>
					<!-- A server's key is set with the server, under Ollama and other servers. -->
					{#each cloudProviders as p, i (p.id)}
						{@const saved = hasKey(p.id)}
						{@const revealing = editing[p.id] || (!saved && allowAutoKeyForms)}
						{@const canCancel = saved || !allowAutoKeyForms}
						<div
							id="settings-key-{p.id}"
							class="key"
							role="group"
							aria-labelledby="settings-key-name-{p.id}"
						>
							<div class="key-name">
								<strong id="settings-key-name-{p.id}">{p.name}</strong>
								<span class="chip" class:ok={saved}>
									{saved ? m.settings.keySaved : m.settings.keyMissing}
								</span>
							</div>
							{#if revealing}
								<input
									id="settings-key-input-{p.id}"
									type="password"
									autocomplete="off"
									spellcheck="false"
									placeholder={m.settings.keyPlaceholder}
									aria-label="{p.name} {m.settings.keyPlaceholder}"
									bind:value={drafts[p.id]}
									onkeydown={(e) => onKeyInputKey(e, p.id, canCancel)}
								/>
								<div class="key-actions">
									<button
										type="button"
										class="btn sm primary"
										disabled={!drafts[p.id]?.trim() || busy === p.id}
										onclick={() => void saveKey(p.id)}
									>
										{m.settings.save}
									</button>
									{#if canCancel}
										<button
											type="button"
											class="btn sm ghost"
											disabled={busy === p.id}
											onclick={() => void cancelEditing(p.id)}
										>
											{m.common.cancel}
										</button>
									{/if}
									<!-- App Review Guideline 3.1.1: the Mac App Store build hides external links
									     that lead to third-party account and billing pages. -->
									{#if !app.info?.app_store}
										<button type="button" class="btn sm ghost" onclick={() => openLink(p.key_url)}>
											{m.settings.getKey}
										</button>
									{/if}
								</div>
							{:else if saved}
								<div class="key-actions">
									<button
										type="button"
										id="settings-key-test-{p.id}"
										class="btn sm"
										disabled={busy === p.id}
										onclick={() =>
											void withProvider(p.id, async () =>
												m.settings.testOk((await api.testApiKey(p.id)).length)
											)}
									>
										{m.settings.test}
									</button>
									<button
										type="button"
										id="settings-key-change-{p.id}"
										class="btn sm"
										disabled={busy === p.id}
										onclick={() => void startEditing(p.id)}
									>
										{m.settings.changeKey}
									</button>
									<button
										type="button"
										class="btn sm ghost danger remove-key"
										disabled={busy === p.id}
										onclick={() => void removeKey(p.id, p.name)}
									>
										{m.settings.remove}
									</button>
								</div>
							{:else}
								<div class="key-actions">
									<button
										type="button"
										id="settings-key-add-{p.id}"
										class="btn sm"
										disabled={busy === p.id}
										onclick={() => void startEditing(p.id)}
									>
										{m.settings.addKey}
									</button>
									<!-- App Review Guideline 3.1.1: the Mac App Store build hides external links
									     that lead to third-party account and billing pages. -->
									{#if !app.info?.app_store}
										<button type="button" class="btn sm ghost" onclick={() => openLink(p.key_url)}>
											{m.settings.getKey}
										</button>
									{/if}
								</div>
							{/if}
							<!-- Mounted empty, so the result of a test is read out when it comes. -->
							<p
								class="small result"
								role="status"
								class:ok={status[p.id]?.ok}
								class:err={status[p.id] && !status[p.id].ok}
							>
								{status[p.id]?.text ?? ''}
							</p>
							<!-- For a tier that allows few requests a minute: Kalamu slows down by itself
						     when the provider refuses, and this keeps it under the limit from the start. -->
							{#if app.settings}
								<details class="more" open={perMinute(p.id) !== null}>
									<summary>
										{m.settings.more}
									</summary>
									<label class="field narrow">
										<span>{m.settings.perMinute}</span>
										<input
											type="number"
											min="1"
											max={MOST_PER_MINUTE}
											id={i === 0 ? 'settings-rate-limit' : undefined}
											step="1"
											placeholder={m.settings.perMinuteNone}
											value={perMinute(p.id) ?? ''}
											onchange={(e) => setPerMinute(p.id, e.currentTarget.value)}
										/>
										<small class="muted">{m.settings.perMinuteHint}</small>
									</label>
								</details>
							{/if}
						</div>
					{/each}
				</section>
			{:else if tab === 'offline'}
				<OfflineModels
					bind:this={offline}
					wanted={app.view.name === 'settings' ? (app.view.languages ?? []) : []}
					onservers={() => chooseAndFocus('servers')}
				/>
			{:else if tab === 'servers'}
				<OtherServers />
			{:else if tab === 'general' && app.settings}
				<section class="card block" aria-labelledby="look-settings">
					<h2 id="look-settings">{m.settings.appearanceTitle}</h2>
					<label class="field narrow">
						<span>{m.settings.theme}</span>
						<select id="settings-theme" bind:value={app.settings.theme} onchange={saveSettings}>
							<option value="system">{m.settings.themeSystem}</option>
							<option value="light">{m.settings.themeLight}</option>
							<option value="dark">{m.settings.themeDark}</option>
						</select>
					</label>
					<label class="field narrow">
						<span>{m.settings.language}</span>
						<select
							id="settings-language"
							bind:value={app.settings.language}
							onchange={changeLanguage}
						>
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
							bind:value={app.settings.concurrency}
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
						<button
							type="button"
							id="settings-catalog-refresh"
							class="btn sm"
							onclick={refreshCatalog}
						>
							{m.settings.catalogRefresh}
						</button>
						<label class="inline small">
							<input
								id="settings-catalog-auto"
								type="checkbox"
								bind:checked={app.settings.refresh_catalog}
								onchange={saveSettings}
							/>
							{m.settings.catalogAuto}
						</label>
					</div>
					<p class="muted small">{m.settings.catalogNote}</p>
				</section>

				<CommandLineSection />
			{:else if tab === 'storage'}
				<StorageSection refresh={storageRefresh} />
				<StoredAnswers oncleared={() => storageRefresh++} />
				<DatabaseCopies />
			{:else if tab === 'spending'}
				<SpendingSettings onsave={saveSettings} />
			{:else if tab === 'about'}
				<section class="card block" aria-labelledby="about">
					<h2 id="about">{m.settings.aboutTitle}</h2>
					<p>{m.settings.version(app.info?.version ?? '')}</p>
					{#if app.release}
						<p class="small">
							{m.settings.newerRelease(app.release.version)}
							<ExternalLink href={app.release.url}>{m.settings.releasePage}</ExternalLink>
						</p>
					{/if}
					<p class="small">
						{m.settings.dataFolder}{m.common.colon} <span class="path">{app.info?.data_dir}</span>
					</p>
					<p class="small">
						{m.settings.aboutGuide}
						<ExternalLink href={guideUrl()}>{m.shell.guideLink}</ExternalLink>
						<button class="btn ghost sm" onclick={() => go({ name: 'glossary', term: 'keyboard' })}>
							{m.glossary.keysTitle}
						</button>
					</p>
					<!-- Nothing until Kalamu has a DOI (#291): never a placeholder. -->
					{#if citeUrl}
						<p class="small">
							{m.settings.aboutCite}
							<ExternalLink href={citeUrl}>{citeUrl}</ExternalLink>
						</p>
					{/if}
					<p class="muted small">{m.settings.privacy}</p>
					<p class="muted small">
						{#each placeholders(m.settings.credits) as part, i (i)}{#if 'name' in part}<ExternalLink
									href={CREDIT_URLS[part.name] ?? ''}
								>
									{m.settings.creditNames[part.name as keyof typeof m.settings.creditNames] ??
										part.name}
								</ExternalLink>{:else}{part.text}{/if}{/each}
					</p>
					<p class="muted small">{m.report.note}</p>
					<!-- The diagnostics file beside it, in every build, the Mac App Store's too: it is
				     saved where the researcher chooses and sent by nobody. -->
					<div class="report">
						<ReportLink />
						<button
							type="button"
							id="settings-diagnostics"
							class="btn sm"
							onclick={() => (diagnosticsOpen = true)}
						>
							<Icon name="download" size={14} />{m.diagnostics.button}
						</button>
					</div>
					{#if diagnosticsOpen}
						<DiagnosticsDialog onclose={() => (diagnosticsOpen = false)} />
					{/if}
				</section>

				<!-- Last, so it is there for anyone who looks and in the way of nobody. Not in the
			     Mac App Store's build, whose rules allow tips only through Apple's payments. -->
				{#if !app.info?.app_store}
					<section class="card block" aria-labelledby="support">
						<h2 id="support">{m.support.title}</h2>
						<p class="muted small">
							{#each placeholders(m.support.note) as part, i (i)}{#if 'name' in part}<ExternalLink
										href={AUTHOR_URL}
									>
										Frédérick Madore
									</ExternalLink>{:else}{part.text}{/if}{/each}
						</p>
						<SupportLink />
					</section>
				{/if}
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
	/* Report a problem and the diagnostics file beside it, wrapping in a narrow window. */
	.report {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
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
	.path {
		overflow-wrap: anywhere;
	}
	.key {
		display: grid;
		grid-template-columns: 12rem 1fr;
		gap: var(--space-2) var(--space-3);
		align-items: center;
		padding: var(--space-3) 0;
		border-top: 1px solid var(--line);
	}
	/* As wide as the server form's key field, however wide the window (#388). */
	.key > input {
		width: 100%;
		min-width: 0;
		max-width: 28rem;
	}
	.key-name {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
		align-items: start;
	}
	.key-actions {
		grid-column: 2;
		display: flex;
		gap: var(--space-2);
		flex-wrap: wrap;
		align-items: center;
	}
	/* Deliberately set apart from Test and Change so removal takes an intentional reach. */
	.remove-key {
		margin-inline-start: var(--space-2);
	}
	.key p,
	.key .more {
		grid-column: 2;
	}
	.more summary {
		width: fit-content;
		color: var(--text-secondary);
		font-size: var(--type-sm);
		cursor: pointer;
	}
	.more > .field {
		margin-top: var(--space-2);
	}
	/* No result yet: the row takes no room, and no gap above it. */
	.result:empty {
		position: absolute;
	}
	.ok {
		color: var(--ok);
	}
	.err {
		color: var(--danger);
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
	@media (max-width: 700px) {
		.key-name {
			flex-direction: row;
			flex-wrap: wrap;
			align-items: center;
		}
		.key {
			grid-template-columns: minmax(0, 1fr);
		}
		.key-actions,
		.key p,
		.key .more {
			grid-column: 1;
		}
		.remove-key {
			margin-inline-start: 0;
		}
	}
</style>
