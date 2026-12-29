<script lang="ts">
	// Import transcripts (#674): SRT and WebVTT files chosen or dropped, what was read in each,
	// who speaks and the recording it goes with, then one finished job made of them. A file that
	// cannot be read stays listed with what to put right, and is left out. No model is asked and
	// nothing is sent.
	import { onMount, tick } from 'svelte';
	import { Action } from '#lib/action.svelte.js';
	import { pickCaptions } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import {
		openImported,
		TranscriptsImport,
		type SubtitleFile
	} from '#lib/importTranscripts.svelte.js';
	import { giveFocusBack } from '#lib/keys.js';
	import { offeredLanguages } from '#lib/languages.js';
	import { app, takeDrops, type FromProject } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import CaptionCard from './CaptionCard.svelte';
	import Dialog from './Dialog.svelte';
	import Icon from './Icon.svelte';
	import LanguagePicker from './LanguagePicker.svelte';

	let {
		paths = [],
		project,
		onclose
	}: {
		/** The files it opens on, or folders that hold some. */
		paths?: string[];
		/** The project it is opened from, which the transcripts join. */
		project?: FromProject;
		/** It closes; whether anything was imported. */
		onclose: (imported: boolean) => void;
	} = $props();
	const m = messages();
	const t = m.transcripts;

	const asked = new TranscriptsImport();
	/** Whether the last files given held no subtitle file. */
	let none = $state(false);
	let adder = $state<HTMLButtonElement | null>(null);
	const reading = new Action();
	const importing = new Action();
	const busy = $derived(reading.busy || importing.busy);

	async function add(given: string[]) {
		if (given.length === 0) return;
		none = false;
		await reading.run(
			() => asked.add(given),
			(found) => (none = found === 0)
		);
	}

	/** Takes a file out; the keyboard goes on from the next one, or from what adds more. */
	async function remove(file: SubtitleFile) {
		const at = asked.files.indexOf(file);
		asked.remove(file);
		await tick();
		const others = adder?.closest('.dialog')?.querySelectorAll('[data-take-out]') ?? [];
		giveFocusBack(others[Math.min(at, others.length - 1)] ?? adder, null);
	}

	async function run() {
		const count = asked.ready.length;
		await importing.run(
			() => asked.import(project),
			(job) => {
				onclose(true);
				// In a project, its documents are what the researcher was adding to: they stay there.
				if (!project) openImported(job);
				toast(
					t.imported(count),
					project ? { action: { label: t.see, run: () => openImported(job) } } : {}
				);
			}
		);
	}

	onMount(() => {
		void add(paths);
		return takeDrops(t.dropHere, (dropped) => void add(dropped));
	});
</script>

<Dialog
	labelledby="import-title"
	size="wide"
	onescape={importing.busy ? undefined : () => onclose(false)}
>
	<h2 id="import-title">{t.title}</h2>
	<p class="muted">{t.lede}</p>

	{#each asked.files as file (file)}
		<CaptionCard
			{file}
			{busy}
			onpair={(path) => void reading.run(() => file.pair(path))}
			onremove={() => void remove(file)}
		/>
	{/each}
	{#if reading.busy}<p class="muted" role="status">{t.looking}</p>{/if}
	{#if reading.error}<p class="chip danger" role="alert">{reading.error}</p>{/if}
	{#if none}<p role="status">{t.noneFound}</p>{/if}

	<div class="row">
		<button
			bind:this={adder}
			type="button"
			class={['btn', { primary: asked.files.length === 0, sm: asked.files.length > 0 }]}
			disabled={busy}
			onclick={async () => add(await pickCaptions())}
		>
			<Icon name="plus" size={14} />{asked.files.length > 0 ? t.more : t.choose}
		</button>
		{#if asked.files.length === 0}<span class="muted">{t.drop}</span>{/if}
	</div>

	{#if asked.ready.length > 0}
		<div class="field" role="group" aria-labelledby="import-languages">
			<span id="import-languages">{t.languages}</span>
			{#if app.catalog}
				<LanguagePicker
					bind:selected={asked.languages}
					offered={offeredLanguages(app.catalog, [])}
				/>
			{/if}
			<small>{t.languagesHint}</small>
		</div>
		<label class="field">
			<span>{t.jobName}</span>
			<input type="text" placeholder={asked.firstName} bind:value={asked.name} />
		</label>
	{/if}
	{#if importing.error}<p class="chip danger" role="alert">{importing.error}</p>{/if}
	{#if asked.ready.length > 0 && asked.ready.length < asked.files.length}
		<p class="hint">{t.leftOut(asked.files.length - asked.ready.length)}</p>
	{/if}

	<div class="actions end bottom">
		<button
			type="button"
			class="btn ghost"
			disabled={importing.busy}
			onclick={() => onclose(false)}
		>
			{m.common.cancel}
		</button>
		{#if asked.files.length > 0}
			<button
				type="button"
				class="btn primary"
				disabled={busy || asked.ready.length === 0}
				onclick={() => void run()}
			>
				{importing.busy ? t.importing : t.import(asked.ready.length)}
			</button>
		{/if}
	</div>
</Dialog>

<style>
	/* The files' own length scrolls the dialog: what is done with them stays in view under it. */
	.bottom {
		position: sticky;
		bottom: calc(-1 * var(--space-5));
		margin: 0 calc(-1 * var(--space-5)) calc(-1 * var(--space-5));
		padding: var(--space-3) var(--space-5) var(--space-5);
		border-top: 1px solid var(--line);
		background: var(--surface-2);
	}
</style>
