<script lang="ts">
	// Settings › API keys: each cloud provider's key, typed, saved in the system's keychain,
	// tested, replaced or removed, and the requests a minute it allows.
	import { tick } from 'svelte';
	import type { ProviderInfo } from '#lib/bindings/ProviderInfo.js';
	import { ask } from '#lib/dialogs.js';
	import { describeError } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import type { KeyForms } from '#lib/keyForms.svelte.js';
	import { osNames } from '#lib/platform.js';
	import { hasKey } from '#lib/readiness.js';
	import settingsLimits from '#lib/settingsLimits.json';
	import { app, refreshKeys } from '#lib/state.svelte.js';
	import { api } from '#lib/tauri.js';
	import { openLink, sayFailure } from '#lib/toast.svelte.js';

	let {
		providers,
		forms,
		openWhenMissing,
		onsave,
		onremoving
	}: {
		providers: ProviderInfo[];
		forms: KeyForms;
		/** Whether a provider with no key saved shows its field at once. */
		openWhenMissing: boolean;
		/** Saves the settings, for the requests a minute. */
		onsave: () => Promise<void>;
		/** A key is about to be removed, perhaps the last thing Kalamu could work with. */
		onremoving: () => void;
	} = $props();

	const m = messages();

	async function withProvider(id: string, action: () => Promise<string>) {
		forms.busy = id;
		try {
			forms.status[id] = { ok: true, text: await action() };
		} catch (e) {
			forms.status[id] = { ok: false, text: describeError(e, m) };
		} finally {
			forms.busy = null;
			await refreshKeys().catch(sayFailure);
		}
	}

	async function startEditing(id: string) {
		forms.open(id);
		forms.drafts[id] = '';
		await tick();
		document.getElementById(`settings-key-input-${id}`)?.focus();
	}

	async function cancelEditing(id: string) {
		forms.close(id);
		await tick();
		const target = hasKey(id) ? `settings-key-change-${id}` : `settings-key-add-${id}`;
		document.getElementById(target)?.focus();
	}

	async function saveKey(id: string) {
		const value = forms.drafts[id];
		if (!value?.trim() || forms.busy === id) return;
		await withProvider(id, async () => {
			await api.setApiKey(id, value);
			forms.close(id);
			const models = await api.testApiKey(id);
			return m.settings.testOk(models.length);
		});
		if (hasKey(id) && !forms.editing[id]) {
			await tick();
			document.getElementById(`settings-key-test-${id}`)?.focus();
		}
	}

	function onKeyInputKey(event: KeyboardEvent, id: string, canCancel: boolean) {
		if (event.key === 'Enter' && forms.drafts[id]?.trim() && forms.busy !== id) {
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
		onremoving();
		await withProvider(id, async () => {
			await api.clearApiKey(id);
			forms.close(id);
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

	/** The most requests a minute that may be set for a provider, as the shell's settings bound
	 *  them (`settingsLimits.json`, written by its tests). */
	const MOST_PER_MINUTE = settingsLimits.most_per_minute;

	/** The requests a minute set for a provider, or `null` for none. */
	function perMinute(id: string): number | null {
		const n = app.settings?.requests_per_minute[id];
		return n && n > 0 ? n : null;
	}

	/** Sets or clears (left empty, or 0) a provider's requests a minute, and saves. */
	async function setPerMinute(id: string, typed: string) {
		if (!app.settings) return;
		const n = Math.min(MOST_PER_MINUTE, Math.max(0, Math.floor(Number(typed) || 0)));
		const limits = { ...app.settings.requests_per_minute };
		if (n > 0) limits[id] = n;
		else delete limits[id];
		app.settings.requests_per_minute = limits;
		await onsave();
	}
</script>

<section class="card block" aria-labelledby="keys-title">
	<h2 id="keys-title">{m.settings.keysTitle}</h2>
	<p class="muted small">{m.settings.keysHint(osNames().keychain)}</p>
	<!-- A server's key is set with the server, under Ollama and other servers. -->
	{#each providers as p, i (p.id)}
		{const saved = $derived(hasKey(p.id))}
		{const revealing = $derived(forms.editing[p.id] || (!saved && openWhenMissing))}
		{const canCancel = $derived(saved || !openWhenMissing)}
		<div
			id="settings-key-{p.id}"
			class="key"
			role="group"
			aria-labelledby="settings-key-name-{p.id}"
		>
			<div class="key-name">
				<strong id="settings-key-name-{p.id}">{p.name}</strong>
				<span class={['chip', { ok: saved }]}>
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
					bind:value={forms.drafts[p.id]}
					onkeydown={(e) => onKeyInputKey(e, p.id, canCancel)}
				/>
				<div class="key-actions">
					<button
						type="button"
						class="btn sm primary"
						disabled={!forms.drafts[p.id]?.trim() || forms.busy === p.id}
						onclick={() => void saveKey(p.id)}
					>
						{m.settings.save}
					</button>
					{#if canCancel}
						<button
							type="button"
							class="btn sm ghost"
							disabled={forms.busy === p.id}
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
						disabled={forms.busy === p.id}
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
						disabled={forms.busy === p.id}
						onclick={() => void startEditing(p.id)}
					>
						{m.settings.changeKey}
					</button>
					<button
						type="button"
						class="btn sm ghost danger remove-key"
						disabled={forms.busy === p.id}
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
						disabled={forms.busy === p.id}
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
				class={[
					'small result',
					{ ok: forms.status[p.id]?.ok, err: forms.status[p.id] && !forms.status[p.id].ok }
				]}
				role="status"
			>
				{forms.status[p.id]?.text ?? ''}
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
