<script lang="ts">
	// Under a file of a new job, the pages of it to read (#664): typed as 24-31, 60, or those of
	// its bibliography, looked for in the text it has. What is typed is read by Rust, which says
	// what the file does not have.
	import { tick } from 'svelte';
	import type { SourceFile } from '#lib/bindings/SourceFile.js';
	import { describeError } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import { giveFocusBack } from '#lib/keys.js';
	import type { JobPages } from '#lib/newJobPages.svelte.js';
	import { typedPages } from '#lib/pageRanges.js';
	import { referencesApi } from '#lib/tauriReferences.js';
	import Icon from './Icon.svelte';

	let {
		source,
		name,
		pages,
		bibliography,
		onclose
	}: {
		source: SourceFile;
		/** The file as its row names it. */
		name: string;
		pages: JobPages;
		/** The job reads the works publications cite: the pages they are on can be looked for. */
		bibliography: boolean;
		/** The pages are kept: the row says them. */
		onclose: () => void;
	} = $props();
	const m = messages();
	const t = m.newJob.choosePages;

	/** As typed, and the pages chosen again once they change otherwise: found, or all of them. */
	let typed = $derived(typedPages(source.chosen_pages ?? []));
	let error = $state<string | null>(null);
	/** Its bibliography is being looked for. */
	let finding = $state(false);
	const searchable = $derived(bibliography && pages.searchable.some((s) => s.id === source.id));

	async function keep(e: SubmitEvent) {
		e.preventDefault();
		error = null;
		try {
			const read = await referencesApi.typedPages($state.snapshot(source) as SourceFile, typed);
			pages.choose(source.id, read);
			onclose();
		} catch (e) {
			error = describeError(e, m);
		}
	}

	let field = $state<HTMLInputElement | null>(null);
	/** The pages were chosen by a button that is no longer there, or could not be pressed for a
	 * moment: the keyboard goes on from the pages, to look at them. */
	async function look() {
		await tick();
		giveFocusBack(field, null);
	}

	async function find() {
		error = null;
		finding = true;
		await pages.find([source]);
		finding = false;
		await look();
	}

	function readWhole() {
		pages.readWhole([source]);
		void look();
	}
</script>

<form class="chosen-pages" aria-label="{t.label}{m.common.colon} {name}" onsubmit={keep}>
	<label class="field">
		<span>{t.label}</span>
		<input
			type="text"
			bind:this={field}
			bind:value={typed}
			placeholder="24-31, 60"
			autocomplete="off"
			aria-invalid={error !== null}
			aria-describedby="pages-hint-{source.id}"
			{@attach (el) => el.focus()}
			onkeydown={(e) => {
				if (e.key !== 'Escape') return;
				e.stopPropagation();
				onclose();
			}}
		/>
	</label>
	<div class="does">
		<button class="btn sm" type="submit">{t.keep}</button>
		{#if searchable}
			<button class="btn sm" type="button" disabled={pages.looking !== null} onclick={find}>
				<Icon name="search" size={14} />{finding ? t.finding : t.find}
			</button>
		{/if}
		{#if source.chosen_pages?.length}
			<button class="btn sm ghost" type="button" onclick={readWhole}>{t.every}</button>
		{/if}
	</div>
	<p class="hint" id="pages-hint-{source.id}">
		{source.page_count ? t.hint(source.page_count) : t.hintText}
	</p>
	{#if error}<p class="wrong" role="alert">{error}</p>{/if}
</form>

<style>
	/* In the file's row, in line with its name. */
	.chosen-pages {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		gap: var(--space-2) var(--space-3);
		margin: 0 var(--space-2) var(--space-2) 1.125rem;
	}
	.field {
		flex: 0 1 14rem;
		min-width: 0;
	}
	.does {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
		min-height: var(--control);
		align-items: center;
	}
	p {
		flex-basis: 100%;
		margin: 0;
		font-size: var(--type-xs);
	}
	.wrong {
		color: var(--danger-text);
	}
</style>
