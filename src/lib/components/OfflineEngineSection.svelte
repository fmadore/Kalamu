<script module lang="ts">
	import type { ModelLicence } from '#lib/bindings/ModelLicence.js';
	import type { OfflineModel } from '#lib/bindings/OfflineModel.js';

	/** One model as its row shows it. */
	export interface EngineRow {
		status: OfflineModel;
		name: string;
		/** The material or the work it suits best, before its description. */
		goodFor: string | undefined;
		description: string;
		/** What it is published under, each with its publisher's page. */
		licences: ModelLicence[];
		/** Its engine is missing, or this processor cannot run it. */
		blocked: boolean;
	}
</script>

<script lang="ts">
	// One engine of Settings › Offline models: its title and what it is good at, what keeps it
	// from running here, a notice its models call for, their rows, and what follows them.
	import type { Snippet } from 'svelte';
	import type { OfflineEngine } from '#lib/bindings/OfflineEngine.js';
	import { messages } from '#lib/i18n/index.js';
	import { engineAnchor } from '#lib/offlineIndex.js';
	import OfflineTitle from './OfflineTitle.svelte';

	let {
		engine,
		rows,
		missingCpu,
		notice,
		row,
		children
	}: {
		engine: OfflineEngine;
		rows: EngineRow[];
		/** Instruction sets this processor lacks. */
		missingCpu: string[];
		/** Before the rows: a licence to read first. */
		notice?: Snippet;
		row: Snippet<[EngineRow]>;
		children?: Snippet;
	} = $props();

	const text = $derived(messages().settings.engines[engine.name]);
</script>

<OfflineTitle id={engineAnchor(engine.name)} title={text.title} />
<p class="muted small">{text.hint}</p>
{#if !engine.available}
	<p class="warning small">{text.noEngine}</p>
{:else if missingCpu.length > 0 && text.cpu}
	<p class="warning small">{text.cpu(missingCpu.join(', '))}</p>
{/if}
{@render notice?.()}
{#each rows as one (one.status.id)}
	{@render row(one)}
{/each}
{@render children?.()}

<style>
	.small {
		font-size: var(--type-sm);
	}
	.warning {
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--warn-border);
		background: var(--warn-wash);
		border-radius: var(--radius-control);
	}
</style>
