<script lang="ts">
	// Settings › General › Command line: where kalamu-cli is in this copy, its path copied, and
	// a terminal made to find it by name (its folder on the PATH on Windows, a link on a Mac) and
	// undone; on Linux the package decides, and a copy without it says why
	// (docs/decisions/2026-12-15-the-command-line-in-the-app.md). The shell reads the system each
	// time, so what is shown is what the system has.
	import type { CommandLine } from '#lib/bindings/CommandLine.js';
	import { guideUrl } from '#lib/guide.js';
	import { messages } from '#lib/i18n/index.js';
	import { copyText } from '#lib/menu.js';
	import { forSystem } from '#lib/platform.js';
	import { sayFailure, toast } from '#lib/state.svelte.js';
	import { api } from '#lib/tauri.js';
	import ExternalLink from './ExternalLink.svelte';

	const m = messages();
	const t = m.commandLine;

	let found = $state<CommandLine | null>(null);
	let busy = $state(false);

	$effect(() => {
		void api
			.commandLine()
			.then((answer) => (found = answer))
			.catch(() => (found = null));
	});

	const reach = $derived(found?.kind === 'here' ? found.reach : null);

	async function copy() {
		if (found?.kind !== 'here') return;
		await copyText(found.program);
		toast(t.copied);
	}

	async function change(put: boolean) {
		busy = true;
		try {
			const before = reach?.kind;
			found = put
				? await api.putCommandLineOnPath(t.promptPut)
				: await api.takeCommandLineOffPath(t.promptTake);
			const after = found.kind === 'here' ? found.reach.kind : null;
			// A password dialog closed changes nothing, and says nothing.
			if (after !== before) toast(forSystem(put ? t.putDone : t.takeDone));
		} catch (e) {
			sayFailure(e);
		} finally {
			busy = false;
		}
	}
</script>

<section class="card block" aria-labelledby="command-line">
	<h2 id="command-line">{t.title}</h2>
	<p class="muted small">
		{t.intro}
		<ExternalLink href={guideUrl('command-line')}>{t.guide}</ExternalLink>
	</p>
	{#if found?.kind === 'absent'}
		<p class="small" role="status">
			{found.why === 'store' ? forSystem(t.absent.store) : t.absent[found.why]}
		</p>
	{:else if found?.kind === 'here' && reach}
		<div class="row">
			<span class="small">{t.program}{m.common.colon}</span>
			<span class="path small">{found.program}</span>
			<button class="btn sm ghost" onclick={copy}>{t.copyPath}</button>
		</div>
		{#if reach.kind === 'on_path'}
			<p class="small">{t.onPath}</p>
		{:else if reach.kind === 'manual'}
			<p class="small">{t.manual}</p>
		{:else if reach.kind === 'taken'}
			<p class="small" role="status">{t.taken(reach.at)}</p>
		{:else}
			<p class="small">
				{reach.kind === 'added'
					? forSystem(t.added)(reach.at)
					: reach.kind === 'addable'
						? forSystem(t.addable)(reach.at)
						: t.elsewhere(reach.at)}
			</p>
			{#if reach.password}<p class="muted small">{t.password}</p>{/if}
			<div class="row">
				{#if reach.kind === 'addable'}
					<button class="btn sm" disabled={busy} onclick={() => change(true)}>
						{forSystem(t.put)}
					</button>
				{:else if reach.kind === 'elsewhere'}
					<button class="btn sm" disabled={busy} onclick={() => change(true)}>
						{t.putAgain}
					</button>
				{/if}
				{#if reach.kind === 'added' || reach.kind === 'elsewhere'}
					<button class="btn sm ghost" disabled={busy} onclick={() => change(false)}>
						{forSystem(t.take)}
					</button>
				{/if}
			</div>
		{/if}
	{/if}
</section>

<style>
	/* A section like the others in General: a heading, lines of text, a row of buttons. */
	.block {
		padding: var(--space-4) 0 var(--space-5);
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
	}
	.block > * {
		margin: 0;
	}
	.small {
		font-size: var(--type-sm);
	}
	.path {
		overflow-wrap: anywhere;
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-3);
		align-items: center;
	}
</style>
