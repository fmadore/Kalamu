<script lang="ts">
	// One model of Settings › Offline models: its name, size and state, what it is good for, its
	// download's progress, and its one button (download, continue, stop or remove) at the end of
	// the row, under the words in a narrow window.
	import ExternalLink from './ExternalLink.svelte';
	import ProgressBar from './ProgressBar.svelte';
	import UsabilityBadge from './UsabilityBadge.svelte';
	import type { ModelLicence } from '#lib/bindings/ModelLicence.js';
	import type { ModelUsability } from '#lib/bindings/ModelUsability.js';
	import type { OfflineModel } from '#lib/bindings/OfflineModel.js';
	import { describeError } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import { modelAnchor } from '#lib/offlineIndex.js';
	import { api } from '#lib/tauri.js';
	import { toast } from '#lib/toast.svelte.js';

	let {
		status: s,
		id,
		name,
		goodFor,
		description,
		licences,
		blocked,
		asked = false,
		downloading,
		pending,
		usability,
		marked,
		ondownload,
		onremove
	}: {
		status: OfflineModel | undefined;
		id: string;
		name: string;
		/** The material or the work it suits best, before its description. */
		goodFor: string | undefined;
		description: string;
		/** What it is published under, each with its publisher's page. */
		licences: ModelLicence[];
		/** Its engine is missing, or this processor cannot run it. */
		blocked: boolean;
		/** A language New job asked for: brought into view and focused. */
		asked?: boolean;
		/** A download is under way, this one or another: one at a time. */
		downloading: boolean;
		/** Clicked, not yet under way in the shell. */
		pending: boolean;
		usability: ModelUsability | undefined;
		/** Just jumped to from the index. */
		marked: boolean;
		ondownload: () => void;
		onremove: () => void;
	} = $props();

	const m = messages();

	const size = $derived(Number(s?.bytes ?? 0));
	const received = $derived(Number(s?.downloaded_bytes ?? 0));
	const pct = $derived(Math.floor((100 * received) / Math.max(1, size)));
	/** A download stopped part-way: what it kept is continued by the next one. */
	const stopped = $derived(!!s && !s.downloading && !s.installed && received > 0);

	function cancel() {
		api.cancelModelDownload().catch((e: unknown) => toast(describeError(e, m), { kind: 'error' }));
	}
</script>

<div class="model" data-wanted={asked || undefined}>
	<div class="about">
		<div class={['name', { marked }]} id={modelAnchor(id)} tabindex="-1">
			<strong>{name}</strong>
			<span class="muted small">{m.settings.size(size)}</span>
			{#if usability}
				<UsabilityBadge {usability} />
			{/if}
			{#if pending}
				<span class="chip">{m.settings.modelStarting}</span>
			{:else if s?.downloading}
				<span class="chip">{m.settings.modelDownloading(pct)}</span>
			{:else if s?.installed}
				<span class="chip ok">{s.in_use ? m.settings.modelInUse : m.settings.modelInstalled}</span>
			{:else if stopped}
				<span class="chip">{m.settings.modelStopped(pct)}</span>
			{:else}
				<span class="chip">{m.settings.modelMissing}</span>
			{/if}
		</div>
		{#if goodFor}
			<p class="small"><strong>{m.settings.goodFor}</strong> {goodFor}</p>
		{/if}
		{#if description}
			<p class="muted small">{description}</p>
		{/if}
		{#if licences.length > 0}
			<p class="muted small">
				{m.settings.licence}
				{#each licences as licence, i (licence.page)}{i > 0 ? ', ' : ''}<ExternalLink
						href={licence.page}
					>
						{licence.name}
					</ExternalLink>{/each}
			</p>
		{/if}
		{#if s?.downloading || stopped}
			<ProgressBar done={received} total={size} label={name} />
		{/if}
		{#if stopped}
			<p class="muted small">{m.settings.modelKept(m.settings.size(received))}</p>
		{/if}
	</div>
	<div class="actions">
		{#if s?.downloading}
			<button class="btn sm" onclick={cancel}>
				{m.settings.cancelDownload}
			</button>
		{:else if s?.installed}
			<button class="btn sm ghost danger" disabled={s.in_use} onclick={onremove}>
				{m.settings.removeModel}
			</button>
		{:else}
			<button class="btn sm" disabled={downloading || blocked} onclick={ondownload}>
				{stopped ? m.settings.continueDownload : m.settings.download}
			</button>
			{#if stopped}
				<button class="btn sm ghost danger" disabled={downloading} onclick={onremove}>
					{m.settings.discardDownload}
				</button>
			{/if}
			{#if downloading && !pending && !blocked}
				<span class="muted small wait">{m.settings.oneDownload}</span>
			{/if}
		{/if}
	</div>
</div>

<style>
	.model {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-4);
		align-items: flex-start;
		padding: var(--space-3) 0;
		border-top: 1px solid var(--line);
	}
	.about {
		flex: 1 1 24rem;
		min-width: 0;
		display: grid;
		gap: var(--space-1);
	}
	.name {
		display: flex;
		gap: var(--space-2);
		align-items: baseline;
		flex-wrap: wrap;
	}
	.name:focus:not(:focus-visible) {
		outline: none;
	}
	.small {
		font-size: var(--type-sm);
	}
	.actions {
		flex: 0 1 auto;
		display: flex;
		gap: var(--space-2);
		align-items: center;
		justify-content: flex-end;
		flex-wrap: wrap;
		max-width: 16rem;
	}
	.wait {
		text-align: right;
	}
	.model:has(.marked) {
		background: var(--surface-1);
		box-shadow: inset 3px 0 0 var(--marker);
		padding-left: var(--space-3);
	}
	@media (forced-colors: active) {
		.model:has(.marked) {
			box-shadow: none;
			border-left: 3px solid Highlight;
		}
	}
</style>
