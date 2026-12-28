<script lang="ts">
	// The filter of a project's documents by a tag, shown once the project has tags. The tag
	// filtered on can be renamed across the project from beside it, and stays the one filtered on.
	import Icon from './Icon.svelte';
	import type { TagView } from '#lib/bindings/TagView.js';
	import type { Action } from '#lib/action.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import { toast } from '#lib/toast.svelte.js';
	import { api } from '#lib/tauri.js';

	let {
		projectId,
		tags,
		value,
		action,
		onpick,
		onchange
	}: {
		projectId: string;
		tags: TagView[];
		/** The tag filtered on; empty for none. */
		value: string;
		action: Action;
		onpick: (tag: string) => void;
		/** Reads the project again. */
		onchange: () => Promise<void>;
	} = $props();
	const m = messages();

	/** The new name typed for the tag filtered on, while renaming it: filtering on another one
	 * gives it up. */
	let renaming = $derived.by<string | null>(() => {
		void value;
		return null;
	});

	async function rename(e: SubmitEvent) {
		e.preventDefault();
		const from = value;
		const to = renaming?.trim() ?? '';
		renaming = null;
		if (!to || to === from) return;
		await action.run(
			() => api.renameTag(projectId, from, to),
			async (renamed) => {
				onpick(renamed.name);
				await onchange();
				toast(m.projects.tagRenamed(renamed.changed));
			}
		);
	}
</script>

{#if tags.length > 0}
	<select bind:value={() => value, onpick} aria-label={m.projects.tagFilter}>
		<option value="">{m.projects.anyTag}</option>
		{#each tags as t (t.name)}
			<option value={t.name}>{m.projects.tagCount(t.name, t.documents)}</option>
		{/each}
	</select>
	{#if value && renaming !== null}
		<form onsubmit={rename}>
			<!-- svelte-ignore a11y_autofocus -->
			<input
				type="text"
				bind:value={renaming}
				aria-label={m.projects.renameTagTo(value)}
				placeholder={m.projects.renameTagTo(value)}
				autofocus
				onkeydown={(e) => e.key === 'Escape' && (renaming = null)}
			/>
			<button class="btn sm" disabled={!renaming.trim()}>{m.projects.renameTag}</button>
		</form>
	{:else if value}
		<button type="button" class="btn ghost sm" onclick={() => (renaming = value)}>
			<Icon name="edit" size={14} />{m.projects.renameTag}
		</button>
	{/if}
{/if}

<style>
	form {
		display: inline-flex;
		gap: var(--space-2);
		align-items: center;
		max-width: 100%;
	}
	input {
		width: min(14rem, 100%);
		min-width: 0;
	}
</style>
