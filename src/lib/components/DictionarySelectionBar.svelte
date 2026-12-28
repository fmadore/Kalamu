<script lang="ts">
	// What can be done with the names ticked in a project's dictionary: gather them into one entry
	// under the label the researcher gives, keep two of them apart, or mark them reviewed or to
	// review again. Shown while a name is ticked, so a label typed goes when the names do.
	import Icon from './Icon.svelte';
	import type { DictionaryRow } from '#lib/bindings/DictionaryRow.js';
	import type { Action } from '#lib/action.svelte.js';
	import { itemOf, labelChoices, proposedLabel } from '#lib/dictionary.js';
	import { messages } from '#lib/i18n/index.js';
	import { api } from '#lib/tauri.js';

	let {
		projectId,
		namespace,
		chosen,
		action,
		onclear
	}: {
		projectId: string;
		namespace: string;
		chosen: DictionaryRow[];
		/** Runs a change to the names ticked, then unticks them and reads the dictionary. */
		action: Action;
		onclear: () => void;
	} = $props();
	const m = messages();

	/** The label typed for the entry to be; null until merging is asked for. */
	let merging = $state<string | null>(null);

	function merge(event: SubmitEvent) {
		event.preventDefault();
		if (merging === null) return;
		const label = merging;
		void action.run(() => api.dictionaryMerge(projectId, namespace, chosen.map(itemOf), label));
	}

	function keepApart() {
		const [a, b] = chosen.map(itemOf);
		void action.run(() => api.dictionaryKeepApart(projectId, namespace, a, b));
	}

	function setReviewed(reviewed: boolean) {
		void action.run(() =>
			api.dictionarySetReviewed(projectId, namespace, chosen.map(itemOf), reviewed)
		);
	}
</script>

<div class="selection-bar" role="toolbar" aria-label={m.dictionary.selected(chosen.length)}>
	<span class="num">{m.dictionary.selected(chosen.length)}</span>
	<button class="btn ghost sm" onclick={onclear}>{m.dictionary.clearSelection}</button>
	<span class="grow"></span>
	{#if merging !== null}
		<form class="merge" onsubmit={merge}>
			<input
				type="text"
				dir="auto"
				list="merge-labels"
				bind:value={merging}
				aria-label={m.dictionary.mergeLabel}
			/>
			<datalist id="merge-labels">
				{#each labelChoices(chosen) as label (label)}
					<option value={label}></option>
				{/each}
			</datalist>
			<button class="btn primary sm" type="submit" disabled={!merging.trim()}>
				{m.dictionary.mergeConfirm}
			</button>
			<button class="btn ghost sm" type="button" onclick={() => (merging = null)}>
				{m.dictionary.cancel}
			</button>
		</form>
	{:else}
		<button
			class="btn primary sm"
			disabled={chosen.length < 2}
			onclick={() => (merging = proposedLabel(chosen))}
		>
			{m.dictionary.merge}
		</button>
		<button
			class="btn sm"
			disabled={chosen.length !== 2}
			title={m.dictionary.keepApartHint}
			onclick={keepApart}
		>
			{m.dictionary.keepApart}
		</button>
		<button class="btn sm" onclick={() => setReviewed(true)}>
			<Icon name="check" size={14} />{m.dictionary.markReviewed}
		</button>
		<button class="btn ghost sm" onclick={() => setReviewed(false)}>
			{m.dictionary.markToReview}
		</button>
	{/if}
</div>

<style>
	.grow {
		flex: 1;
	}
	.merge {
		display: inline-flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
</style>
