<script lang="ts">
	// The project's other documents holding the same file as this one, each opened from here or
	// merged into it.
	import Icon from './Icon.svelte';
	import type { DocumentDetail } from '#lib/bindings/DocumentDetail.js';
	import { messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';

	let {
		projectId,
		documents,
		onmerge
	}: {
		projectId: string;
		documents: DocumentDetail['same_content'];
		onmerge: (id: string, title: string) => void;
	} = $props();

	const m = messages();
</script>

<section class="card block" aria-labelledby="same-title">
	<h2 id="same-title">{m.projects.document.sameContentTitle}</h2>
	<p class="muted">{m.projects.document.sameContentLede}</p>
	<ul class="same">
		{#each documents as other (other.id)}
			<li>
				<button
					class="link"
					onclick={() => go({ name: 'projects', projectId, documentId: other.id })}
				>
					{other.title}
				</button>
				<span class="mono muted path">{other.path}</span>
				<button class="btn sm" onclick={() => onmerge(other.id, other.title)}>
					<Icon name="merge" size={14} />{m.projects.document.merge}
				</button>
			</li>
		{/each}
	</ul>
</section>

<style>
	.block {
		display: grid;
		gap: var(--space-2);
		padding-top: var(--space-4);
	}
	.path {
		overflow-wrap: anywhere;
		color: var(--text-secondary);
	}
	.same {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-2);
	}
	.same li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-3);
	}
	.link {
		padding: 0;
		border: 0;
		background: none;
		color: var(--text-bright);
		font-weight: 500;
		cursor: pointer;
	}
	.link:hover {
		text-decoration: underline;
		text-underline-offset: 0.18em;
	}
</style>
