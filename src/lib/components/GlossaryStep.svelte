<script lang="ts">
	// A translation's glossary (#167): the terms the researcher wants translated one way, one a
	// line, typed here or taken from the project's dictionary. One glossary for every set-up
	// compared. Each page is sent only the terms it holds, which the engine finds.
	import Icon from './Icon.svelte';
	import { Action } from '#lib/action.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import type { Draft } from '#lib/newJobModels.js';
	import { api } from '#lib/tauri.js';
	import { toast } from '#lib/toast.svelte.js';

	let {
		drafts = $bindable(),
		language,
		languageName,
		project,
		terms
	}: {
		drafts: Draft[];
		/** The language translated into, once chosen, and its name. */
		language: string | undefined;
		languageName: string;
		/** The project the job is started from, whose dictionary can fill the glossary. */
		project: string | undefined;
		/** The terms the glossary gives, as Rust read them (`resolve_setups`). */
		terms: number;
	} = $props();

	const m = messages();
	const action = new Action({ report: (message) => toast(message, { kind: 'error' }) });
	const text = $derived(drafts[0]?.glossary ?? '');

	function write(next: string) {
		for (const d of drafts) d.glossary = next || undefined;
	}
	// A set-up added to compare is given the glossary the others have.
	$effect(() => {
		for (const d of drafts) if ((d.glossary ?? '') !== text) d.glossary = text || undefined;
	});

	/** The dictionary's translations, after the terms typed, which win where both give one. */
	async function addProject(project: string, language: string) {
		await action.run(async () => {
			const found = await api.dictionaryGlossary(project, language);
			if (!found) {
				toast(m.newJob.glossary.noTranslations(languageName));
				return;
			}
			const typed = text.split('\n');
			const added = found.split('\n').filter((line) => !typed.includes(line));
			write([text.trimEnd(), ...added].filter(Boolean).join('\n'));
		});
	}
</script>

<section class="step block" aria-labelledby="glossary-title">
	<h2 id="glossary-title">{m.newJob.glossary.title}</h2>
	<textarea
		rows="4"
		dir="auto"
		value={text}
		oninput={(e) => write(e.currentTarget.value)}
		placeholder={m.newJob.glossary.placeholder}
		aria-labelledby="glossary-title"
		aria-describedby="glossary-hint"
		spellcheck="false"></textarea>
	<p class="hint" id="glossary-hint">
		{#if text.trim()}<b class="num">{m.newJob.glossary.terms(terms)}</b>{/if}
		{m.newJob.glossary.hint}
	</p>
	{#if project && language}
		<div>
			<button
				class="btn ghost sm"
				disabled={action.busy}
				onclick={() => void addProject(project, language)}
			>
				<Icon name="plus" size={14} />{m.newJob.glossary.fromProject(languageName)}
			</button>
		</div>
	{/if}
</section>

<style>
	.block {
		display: grid;
		gap: var(--space-3);
	}
	textarea {
		width: 100%;
		max-width: 60ch;
		resize: vertical;
	}
	.hint {
		font-size: var(--type-xs);
		color: var(--text-muted);
		max-width: 60ch;
	}
</style>
