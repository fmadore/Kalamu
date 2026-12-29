<script lang="ts">
	// The own fields of an entry that quotes the text, typed: an entry of the model's typed anew,
	// or one of the researcher's own added. A choice is its list, a short name one line, a
	// sentence and the rest a box that grows with what is typed.
	import type { Field } from '#lib/bindings/Field.js';
	import { choiceLabel, messages } from '#lib/i18n/index.js';

	let {
		fields,
		draft = $bindable(),
		sentences,
		save,
		busy,
		onsave,
		oncancel
	}: {
		fields: Field[];
		/** What is typed, by the fields' keys. */
		draft: Record<string, string>;
		/** Whether the first field is a sentence (an answer) rather than a name. */
		sentences: boolean;
		/** What the button that keeps it says. */
		save: string;
		busy: boolean;
		onsave: () => void;
		oncancel: () => void;
	} = $props();
	const m = messages();
</script>

{#each fields as f, k (f.key)}
	<label class="field">
		<span>{f.label}</span>
		{#if f.kind.type === 'choice'}
			<select bind:value={draft[f.key]}>
				<option value=""></option>
				{#each f.kind.values as v (v)}<option value={v}>{choiceLabel(f, v)}</option>{/each}
			</select>
		{:else if k === 0 && fields.length > 1 && !sentences}
			<!-- svelte-ignore a11y_autofocus -->
			<input type="text" dir="auto" bind:value={draft[f.key]} autofocus />
		{:else}
			<!-- svelte-ignore a11y_autofocus -->
			<textarea class="own-direction" rows="2" bind:value={draft[f.key]} autofocus={k === 0}
			></textarea>
		{/if}
	</label>
{/each}
<div class="edit-actions">
	<button class="btn sm" onclick={oncancel}>{m.common.cancel}</button>
	<button class="btn sm primary" disabled={busy} onclick={onsave}>{save}</button>
</div>

<style>
	input,
	textarea,
	select {
		width: 100%;
	}
	textarea {
		field-sizing: content;
		max-height: 16rem;
	}
	.edit-actions {
		display: flex;
		justify-content: flex-end;
		gap: var(--space-2);
	}
</style>
