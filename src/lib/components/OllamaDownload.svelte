<script lang="ts">
	// A suggested model downloaded by Ollama on this computer, from the server form (#374): shown
	// only for Ollama at an address on this computer, never a server on the network, which the
	// shell refuses anyway. For a server said to lead to another computer through such an address
	// (an SSH tunnel's end, #502), the model goes to the server's disk, and the suggestions are
	// chosen for the memory typed in the form, or none is recommended. The models suggested are the shell's short list, less those the server has; each
	// says what it is suggested for and its download size before anything starts. Ollama makes the
	// download, from ollama.com; its progress comes as events, Stop closes the connection, Ollama
	// keeping what came down. Once downloaded, the form connects again and tries the model.
	import { onDestroy, onMount } from 'svelte';
	import type { PullProgress } from '#lib/bindings/PullProgress.js';
	import type { OllamaSuggestions } from '#lib/bindings/OllamaSuggestions.js';
	import { describeError } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import { pullWords, suggestionWords } from '#lib/ollamaPull.js';
	import { osNames } from '#lib/platform.js';
	import { api, listenWhileMounted, on } from '#lib/tauri.js';
	import ProgressBar from './ProgressBar.svelte';

	let {
		address,
		anotherComputer = false,
		memoryGb = null,
		present,
		disabled = false,
		onpulled,
		onbusy
	}: {
		/** Ollama's address on this computer, as the form found it. */
		address: string;
		/** The server is on another computer: the model goes to its disk. */
		anotherComputer?: boolean;
		/** The server's memory as typed in the form, for a server on another computer. */
		memoryGb?: number | null;
		/** The models the server lists now: none of them is suggested again. */
		present: string[];
		disabled?: boolean;
		/** A model is on the server now: the form connects again and tries it, done when the
		 *  trial has ended. */
		onpulled: (model: string) => Promise<void>;
		/** Called whenever a download starts or stops so the enclosing form stays locked. */
		onbusy?: (busy: boolean) => void;
	} = $props();

	const m = messages();
	const o = m.ollamaHere;

	let answer = $state<OllamaSuggestions | null>(null);
	const suggested = $derived(answer?.models ?? null);
	const away = $derived(answer?.another_computer ?? anotherComputer);
	/** The model being downloaded, and how far it has come. */
	let pulling = $state<string | null>(null);
	let progress = $state<PullProgress | null>(null);
	/** How each model's last download ended short of success, by model. */
	let ended = $state<Record<string, { stopped: true } | { error: string }>>({});
	/** The last model downloaded, now tried in the list above, and whether its trial is over:
	 *  the line no longer says it is being tried once it is not (#418). */
	let downloaded = $state<string | null>(null);
	let tried = $state(false);

	$effect(() => {
		let active = true;
		const models = [...present];
		const another = anotherComputer;
		const memory = memoryGb;
		void api
			.ollamaSuggestions(models, another, memory)
			.then((list) => {
				if (active) answer = list;
			})
			.catch(() => {
				if (active) answer = { another_computer: another, memory_gb: null, models: [] };
			});
		return () => {
			active = false;
		};
	});

	$effect(() => {
		onbusy?.(pulling !== null);
	});

	onDestroy(() => {
		if (pulling !== null) void api.stopOllamaPull().catch(() => undefined);
		onbusy?.(false);
	});

	onMount(() =>
		listenWhileMounted(() =>
			on.ollamaPull((p) => {
				if (p.model === pulling) progress = p;
			})
		)
	);

	async function download(model: string) {
		pulling = model;
		progress = null;
		delete ended[model];
		try {
			const end = await api.pullOllamaModel(address, model, anotherComputer);
			if (end === 'stopped') ended[model] = { stopped: true };
			else {
				downloaded = model;
				tried = false;
				pulling = null;
				progress = null;
				await onpulled(model);
				if (downloaded === model) tried = true;
			}
		} catch (e) {
			ended[model] = { error: describeError(e, m) };
		} finally {
			if (pulling === model) {
				pulling = null;
				progress = null;
			}
		}
	}

	function stop() {
		void api.stopOllamaPull().catch(() => undefined);
	}
</script>

{#if suggested !== null}
	<section class="download" aria-labelledby="ollama-download-title">
		<h4 id="ollama-download-title">{o.downloadTitle}</h4>
		<p class="muted small">{away ? o.downloadIntroServer : o.downloadIntro}</p>
		{#if downloaded}
			<p class="ok small" role="status">
				{#if away}
					{tried ? o.pulledTriedServer(downloaded) : o.pulledServer(downloaded)}
				{:else}
					{tried ? o.pulledTried(downloaded) : o.pulled(downloaded)}
				{/if}
			</p>
		{/if}
		{#if suggested.length === 0}
			<p class="muted small">{away ? o.allThereServer : o.allThere}</p>
		{:else}
			<p class="muted small">
				{#if !away}
					{o.memory(osNames().about)}
				{:else if answer?.memory_gb != null}
					{o.serverMemory(answer.memory_gb)}
				{:else}
					{o.serverMemoryUnknown}
				{/if}
			</p>
			<ul>
				{#each suggested as { model: s, fits } (s.id)}
					{const end = $derived(ended[s.id])}
					<li class="model">
						<div class="line">
							<span class="mono id">{s.id}</span>
							{#if pulling === s.id}
								<button type="button" class="btn sm" onclick={stop}>{o.stop}</button>
							{:else}
								<button
									type="button"
									class="btn sm"
									aria-label={o.downloadLabel(s.id)}
									disabled={disabled || pulling !== null}
									onclick={() => void download(s.id)}
								>
									{o.download}
								</button>
							{/if}
						</div>
						<p class="muted small">{suggestionWords(m, s, fits)}</p>
						{#if pulling === s.id}
							<p class="small" role="status">
								{progress ? pullWords(m, progress) : o.stage.starting}
							</p>
							{#if progress && progress.total > 0}
								<ProgressBar
									done={progress.completed}
									total={progress.total}
									label={o.downloadLabel(s.id)}
								/>
							{/if}
						{:else if end && 'stopped' in end}
							<p class="small" role="status">{o.stopped}</p>
						{:else if end && 'error' in end}
							<p class="err small" role="alert">{end.error}</p>
						{/if}
					</li>
				{/each}
			</ul>
		{/if}
	</section>
{/if}

<style>
	.download {
		display: grid;
		gap: var(--space-2);
		max-width: 44rem;
	}
	h4 {
		margin: var(--space-2) 0 0;
	}
	p {
		margin: 0;
	}
	.small {
		font-size: var(--type-sm);
	}
	.err {
		color: var(--danger);
	}
	.ok {
		color: var(--ok);
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-1);
	}
	.model {
		display: grid;
		gap: var(--space-1);
		padding: var(--space-2) 0;
		min-width: 0;
	}
	.line {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: var(--space-2) var(--space-3);
		min-width: 0;
	}
	.id {
		min-width: 0;
		overflow-wrap: anywhere;
		color: var(--text-bright);
		font-weight: 500;
	}
	.line .btn {
		flex: none;
	}
</style>
