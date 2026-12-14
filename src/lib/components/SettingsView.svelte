<script lang="ts">
	// Settings in five tabs: provider keys, offline engines, the researcher's own servers, how jobs
	// run and look, and about.
	// The tab is part of the view, so a link from elsewhere ("Download in Settings") opens the
	// section it is about. Above the tabs, at the first launch only, a welcome offers the two ways
	// to start: a model on this computer, or a provider's key.
	import { AUTHOR_URL, CREDIT_URLS } from '#lib/credits.js';
	import { doiUrl } from '#lib/citation.js';
	import { Action } from '#lib/action.svelte.js';
	import { describeError } from '#lib/errors.js';
	import { guideUrl } from '#lib/guide.js';
	import settingsLimits from '#lib/settingsLimits.json';
	import { formatDay, localeNames, messages, placeholders } from '#lib/i18n/index.js';
	import { osNames } from '#lib/platform.js';
	import { ask } from '#lib/dialogs.js';
	import { api } from '#lib/tauri.js';
	import type { UnusedResults } from '#lib/bindings/UnusedResults.js';
	import {
		app,
		applyLanguage,
		go,
		hasKey,
		openLink,
		readyToWork,
		refreshKeys,
		refreshRelease,
		sayFailure,
		toast,
		type SettingsTab
	} from '#lib/state.svelte.js';
	import DatabaseCopies from './DatabaseCopies.svelte';
	import DiagnosticsDialog from './DiagnosticsDialog.svelte';
	import ExternalLink from './ExternalLink.svelte';
	import Icon from './Icon.svelte';
	import OfflineModels from './OfflineModels.svelte';
	import OtherServers from './OtherServers.svelte';
	import ReportLink from './ReportLink.svelte';
	import SpendingSettings from './SpendingSettings.svelte';
	import StorageSection from './StorageSection.svelte';
	import SupportLink from './SupportLink.svelte';
	import TextSizeSettings from './TextSizeSettings.svelte';

	const m = messages();

	const TABS: SettingsTab[] = ['keys', 'offline', 'servers', 'general', 'spending', 'about'];
	/** Kalamu's DOI as a link, for About; `null` until it has one. */
	const citeUrl = doiUrl();
	const tab = $derived<SettingsTab>((app.view.name === 'settings' && app.view.tab) || 'keys');

	function choose(next: SettingsTab) {
		go({ name: 'settings', tab: next });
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
		choose(next);
		document.getElementById(`settings-tab-${next}`)?.focus();
	}

	let drafts = $state<Record<string, string>>({});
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

	/** Removes a provider's key from the system's keychain once the researcher has said so: a key
	 *  removed cannot be brought back, only pasted again (rc2's test pass). */
	async function removeKey(id: string, name: string) {
		const agreed = await ask(m.settings.removeKeyAsk(name, osNames().keychain), {
			ok: m.settings.remove,
			cancel: m.common.cancel
		});
		if (!agreed) return;
		await withProvider(id, async () => {
			await api.clearApiKey(id);
			return m.settings.keyMissing;
		});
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

	// The engine holds the database while it compacts it, so clearing waits until no job runs.
	const jobsRunning = $derived(app.jobs.some((j) => j.status === 'running'));
	/** Clearing unused results, busy meanwhile, what went wrong said in an error toast. */
	const clear = new Action({ report: (message) => toast(message, { kind: 'error' }) });
	/** What the last clearing removed, kept beside the button: compacting the database can take
	 * long enough for a toast to come and go unseen. */
	let cleared = $state<string | null>(null);

	/** Counts what would be removed first: nothing is said without asking, anything is named
	 *  with its size in the question. */
	async function clearUnused() {
		const format = (n: number) => new Intl.NumberFormat(m.locale.tag).format(n);
		const counted: { found?: UnusedResults } = {};
		const read = await clear.run(
			() => api.unusedResults(),
			(found) => (counted.found = found)
		);
		const found = counted.found;
		if (!read || !found) return;
		if (found.results === 0) {
			toast(m.settings.clearUnusedNothing);
			return;
		}
		const agreed = await ask(
			m.settings.clearUnusedAsk(found.results, format(found.results), found.bytes),
			{ ok: m.settings.clearUnusedOk, cancel: m.common.cancel }
		);
		if (!agreed) return;
		await clear.run(
			() => api.clearUnusedResults(),
			({ results, bytes }) => {
				cleared = m.settings.clearUnusedDone(results, format(results), m.settings.size(bytes));
				toast(cleared);
			}
		);
	}
</script>

<header class="masthead">
	<div>
		<h1>{m.settings.title}</h1>
		<p class="lede">{m.settings.lede}</p>
	</div>
</header>

<div class="sheet settings">
	<!-- The first launch: no key and nothing installed offline. Gone by itself once either is. -->
	{#if !readyToWork()}
		<section class="welcome" aria-labelledby="welcome-title">
			<h2 id="welcome-title">{m.settings.welcomeTitle}</h2>
			<p>{m.settings.welcomeLede}</p>
			<div class="ways">
				<div class="way">
					<button class="btn" onclick={() => choose('offline')}>{m.settings.welcomeOffline}</button>
					<p class="muted small">{m.settings.welcomeOfflineHint}</p>
				</div>
				<div class="way">
					<button class="btn" onclick={() => choose('keys')}>{m.settings.welcomeKey}</button>
					<p class="muted small">{m.settings.welcomeKeyHint}</p>
				</div>
			</div>
			<p class="small">
				{m.settings.welcomeGuide}
				<ExternalLink href={guideUrl()}>{m.shell.guideLink}</ExternalLink>
			</p>
		</section>
	{/if}

	<div
		class="tabs"
		role="tablist"
		aria-label={m.settings.tabsLabel}
		tabindex="-1"
		onkeydown={onTabKey}
	>
		{#each TABS as t (t)}
			<button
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

	<div id="settings-panel" role="tabpanel" aria-labelledby="settings-tab-{tab}" class="panel">
		{#if tab === 'keys'}
			<section class="card block" aria-labelledby="keys-title">
				<h2 id="keys-title">{m.settings.keysTitle}</h2>
				<p class="muted small">{m.settings.keysHint(osNames().keychain)}</p>
				<!-- A server's key is set with the server, under Other servers. -->
				{#each (app.catalog?.providers ?? []).filter((p) => !p.local && !p.own) as p (p.id)}
					<div class="key">
						<div class="key-name">
							<strong>{p.name}</strong>
							<span class="chip" class:ok={hasKey(p.id)}>
								{hasKey(p.id) ? m.settings.keySaved : m.settings.keyMissing}
							</span>
						</div>
						<input
							type="password"
							autocomplete="off"
							spellcheck="false"
							placeholder={m.settings.keyPlaceholder}
							aria-label="{p.name} {m.settings.keyPlaceholder}"
							bind:value={drafts[p.id]}
						/>
						<div class="key-actions">
							<button
								class="btn sm primary"
								disabled={!drafts[p.id]?.trim() || busy === p.id}
								onclick={() =>
									withProvider(p.id, async () => {
										await api.setApiKey(p.id, drafts[p.id]);
										drafts[p.id] = '';
										const models = await api.testApiKey(p.id);
										return m.settings.testOk(models.length);
									})}
							>
								{m.settings.save}
							</button>
							<button
								class="btn sm"
								disabled={!hasKey(p.id) || busy === p.id}
								onclick={() =>
									withProvider(p.id, async () =>
										m.settings.testOk((await api.testApiKey(p.id)).length)
									)}
							>
								{m.settings.test}
							</button>
							<button
								class="btn sm ghost danger"
								disabled={!hasKey(p.id) || busy === p.id}
								onclick={() => void removeKey(p.id, p.name)}
							>
								{m.settings.remove}
							</button>
							<button class="btn sm ghost" onclick={() => openLink(p.key_url)}>
								{m.settings.getKey}
							</button>
						</div>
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
								<summary>{m.settings.more}</summary>
								<label class="field narrow">
									<span>{m.settings.perMinute}</span>
									<input
										type="number"
										min="1"
										max={MOST_PER_MINUTE}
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
			<OfflineModels wanted={app.view.name === 'settings' ? (app.view.languages ?? []) : []} />
		{:else if tab === 'servers'}
			<OtherServers />
		{:else if tab === 'general' && app.settings}
			<section class="card block" aria-labelledby="jobs-settings">
				<h2 id="jobs-settings">{m.settings.jobsTitle}</h2>
				<label class="field narrow">
					<span>{m.settings.concurrency}</span>
					<input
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
					<button class="btn sm" onclick={refreshCatalog}>{m.settings.catalogRefresh}</button>
					<label class="inline small">
						<input
							type="checkbox"
							bind:checked={app.settings.refresh_catalog}
							onchange={saveSettings}
						/>
						{m.settings.catalogAuto}
					</label>
				</div>
				<p class="muted small">{m.settings.catalogNote}</p>
			</section>

			<StorageSection />

			<section class="card block" aria-labelledby="storage-settings">
				<h2 id="storage-settings">{m.settings.storageTitle}</h2>
				<p class="muted small">{m.settings.storageHint}</p>
				<div class="row">
					<button class="btn sm" disabled={jobsRunning || clear.busy} onclick={clearUnused}>
						{m.settings.clearUnused}
					</button>
					{#if jobsRunning}<span class="muted small">{m.settings.clearUnusedBusy}</span>
					{:else if cleared}<span class="muted small" role="status">{cleared}</span>{/if}
				</div>
			</section>

			<DatabaseCopies />

			<section class="card block" aria-labelledby="look-settings">
				<h2 id="look-settings">{m.settings.appearanceTitle}</h2>
				<label class="field narrow">
					<span>{m.settings.theme}</span>
					<select bind:value={app.settings.theme} onchange={saveSettings}>
						<option value="system">{m.settings.themeSystem}</option>
						<option value="light">{m.settings.themeLight}</option>
						<option value="dark">{m.settings.themeDark}</option>
					</select>
				</label>
				<label class="field narrow">
					<span>{m.settings.language}</span>
					<select bind:value={app.settings.language} onchange={changeLanguage}>
						<option value="system">{m.settings.languageSystem}</option>
						{#each localeNames() as { locale, name } (locale)}
							<option value={locale} lang={locale}>{name}</option>
						{/each}
					</select>
				</label>
				<p class="muted small">{m.settings.languageHint}</p>
			</section>

			<TextSizeSettings />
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
					<button class="btn sm" onclick={() => (diagnosticsOpen = true)}>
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
</div>

<style>
	/* Report a problem and the diagnostics file beside it, wrapping in a narrow window. */
	.report {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
	/* The first launch's welcome: a section like the others, a heading and no box, its two ways
	   side by side, stacked when the window is narrow. */
	.welcome {
		display: grid;
		gap: var(--space-3);
	}
	.welcome > * {
		margin: 0;
	}
	.ways {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(16rem, 1fr));
		gap: var(--space-3) var(--space-5);
		max-width: 56rem;
	}
	.way {
		display: grid;
		align-content: start;
		justify-items: start;
		gap: var(--space-2);
	}
	.way p {
		margin: 0;
	}
	.way .btn {
		white-space: normal;
		text-align: left;
	}
	/* Wrapping rather than scrolling in a narrow window. */
	.tabs {
		display: flex;
		flex-wrap: wrap;
		gap: 0 var(--space-1);
		border-bottom: 1px solid var(--line);
	}
	.tab {
		padding: var(--space-2) var(--space-3);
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
		max-width: 28rem;
	}
	.key-name {
		display: flex;
		gap: var(--space-2);
		align-items: center;
	}
	.key-actions {
		grid-column: 2;
		display: flex;
		gap: var(--space-2);
		flex-wrap: wrap;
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
		margin-top: calc(-1 * var(--space-2));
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
		.key {
			grid-template-columns: 1fr;
		}
		.key-actions,
		.key p {
			grid-column: 1;
		}
	}
</style>
