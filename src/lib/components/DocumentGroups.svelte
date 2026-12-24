<script lang="ts">
	// The collections a document is in and its tags, each changed here.
	import Icon from './Icon.svelte';
	import TagInput from './TagInput.svelte';
	import type { ProjectView } from '#lib/bindings/ProjectView.js';
	import { messages } from '#lib/i18n/index.js';

	let {
		project,
		collections,
		tags,
		oncollection,
		ontag,
		onuntag
	}: {
		project: ProjectView;
		/** The collections the document is in, by their ids. */
		collections: string[];
		tags: string[];
		/** Puts the document in a collection, or takes it out when it is a `member`. */
		oncollection: (id: string, member: boolean) => void;
		ontag: (tag: string) => Promise<void>;
		onuntag: (tag: string) => void;
	} = $props();

	const m = messages();
</script>

<section class="card block" aria-labelledby="collections-title">
	<h2 id="collections-title">{m.projects.document.collections}</h2>
	{#if project.collections.length === 0}
		<p class="muted">{m.projects.document.notInCollection}</p>
	{:else}
		<div class="memberships">
			{#each project.collections as c (c.collection.id)}
				{const member = $derived(collections.includes(c.collection.id))}
				<label class="member">
					<input
						type="checkbox"
						checked={member}
						onchange={() => oncollection(c.collection.id, member)}
					/>
					{c.collection.name}
				</label>
			{/each}
		</div>
	{/if}
</section>

<section class="card block" aria-labelledby="tags-title">
	<h2 id="tags-title">{m.projects.document.tags}</h2>
	{#if tags.length === 0}
		<p class="muted">{m.projects.document.noTags}</p>
	{:else}
		<ul class="tags">
			{#each tags as tag (tag)}
				<li class="chip">
					<Icon name="tag" size={11} />{tag}
					<button
						class="untag"
						aria-label={m.projects.removeTagFrom(tag)}
						title={m.projects.removeTagFrom(tag)}
						onclick={() => onuntag(tag)}
					>
						<Icon name="close" size={11} />
					</button>
				</li>
			{/each}
		</ul>
	{/if}
	<TagInput known={project.tags.map((t) => t.name)} onadd={ontag} />
</section>

<style>
	.block {
		display: grid;
		gap: var(--space-2);
		padding-top: var(--space-4);
	}
	.tags {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
		margin: 0 0 var(--space-3);
		padding: 0;
		list-style: none;
	}
	.untag {
		display: inline-flex;
		padding: 0;
		border: 0;
		background: none;
		color: var(--text-muted);
		cursor: pointer;
	}
	.untag:hover {
		color: var(--text-bright);
	}
	.memberships {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-4);
	}
	.member {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--type-sm);
	}
</style>
