<script lang="ts">
	// Settings › Ollama and other servers: Ollama found on this computer (#374). The shell asks Ollama's usual
	// address once as the tab opens; when it answers and is not added yet, one line and one button,
	// which fills the form's name and address and connects, so the models are listed at once. When
	// nothing answers there and no server is added, a link to the guide's steps for installing
	// Ollama, and nothing more: the network is never searched.
	import type { OllamaHere } from '#lib/bindings/OllamaHere.js';
	import { guideUrl } from '#lib/guide.js';
	import { messages } from '#lib/i18n/index.js';
	import ExternalLink from './ExternalLink.svelte';

	let {
		here,
		asked,
		empty,
		disabled = false,
		onadd
	}: {
		/** Ollama answering here and not added; none otherwise. */
		here: OllamaHere | null;
		/** The shell has answered. */
		asked: boolean;
		/** No server is added yet. */
		empty: boolean;
		disabled?: boolean;
		onadd: (name: string, address: string) => void;
	} = $props();

	const o = messages().ollamaHere;
</script>

{#if here}
	<div class="found" role="status">
		<p>{o.running}</p>
		<button
			type="button"
			class="btn primary"
			{disabled}
			onclick={() => onadd(o.name, here.address)}
		>
			{o.add}
		</button>
	</div>
{:else if asked && empty}
	<p class="muted small">
		<ExternalLink href={`${guideUrl('other-servers')}#${o.installSection}`}>
			{o.install}
		</ExternalLink>
	</p>
{/if}

<style>
	.found {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-3);
		padding: var(--space-3);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		max-width: 44rem;
	}
	.found p {
		margin: 0;
	}
	.small {
		font-size: var(--type-sm);
		margin: 0;
	}
</style>
