<script lang="ts">
	// A reference the model missed, typed or pasted as it is printed: after another, or at the
	// page's end. Its parts are filled in once it is there; no model is asked.
	import { tick } from 'svelte';
	import { growWithText } from '#lib/caret.js';
	import { messages } from '#lib/i18n/index.js';
	import type { ReferencesReview } from '#lib/referencesReview.svelte.js';

	let { refs, oncancel }: { refs: ReferencesReview; oncancel: () => void } = $props();
	const m = messages();
	const b = m.bibliography;
	const id = $props.id();

	let box = $state<HTMLTextAreaElement | null>(null);
	$effect(() => {
		if (box) void tick().then(() => box?.focus());
	});
	const words = $derived(refs.adding?.words ?? '');

	function onkeydown(e: KeyboardEvent) {
		if (e.isComposing) return;
		if (e.key === 'Escape') {
			e.preventDefault();
			oncancel();
		} else if (e.key === 'Enter' && !e.ctrlKey && !e.metaKey) {
			e.preventDefault();
			void refs.add();
		}
	}
</script>

<form
	class="adding"
	onsubmit={(e) => {
		e.preventDefault();
		void refs.add();
	}}
>
	<label for="{id}-words">{b.addLabel}</label>
	<textarea
		id="{id}-words"
		class="own-direction"
		rows="2"
		dir="auto"
		aria-describedby="{id}-hint"
		value={words}
		bind:this={box}
		oninput={(e) => {
			if (refs.adding) refs.adding.words = e.currentTarget.value;
		}}
		{onkeydown}
		{@attach growWithText}></textarea>
	<p class="muted caption" id="{id}-hint">{b.addHint}</p>
	<div class="buttons">
		<button type="submit" class="btn sm primary" disabled={words.trim() === ''}>{b.addNow}</button>
		<button type="button" class="btn sm ghost" onclick={oncancel}>{m.common.cancel}</button>
	</div>
</form>

<style>
	.adding {
		display: grid;
		gap: var(--space-2);
		width: 100%;
	}
	label {
		font-size: var(--type-sm);
		color: var(--text-bright);
	}
	textarea {
		field-sizing: content;
		min-height: 4rem;
		font-family: var(--font-text);
		font-size: var(--type-md);
	}
	.caption {
		margin: 0;
	}
	.buttons {
		display: flex;
		gap: var(--space-2);
	}
</style>
