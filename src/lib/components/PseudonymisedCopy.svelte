<script lang="ts">
	// A document's pseudonymised copy (#214), on its page once the project's dictionary has a
	// replacement: made each time from the text the project reads the document in, every name
	// replaced shown where it stands and listed, each one left as written with a click (kept by
	// the core with the text it was left on), then exported as a text file. The export names the
	// copy shown by its fingerprints, and the core refuses it once the text or the dictionary
	// changed since. The words of a replaced name still there on their own are underlined and
	// listed, each replaced too with a click. The document, its text and the corrections are never
	// changed, and what replacement cannot promise is said before the copy is shown.
	import Icon from './Icon.svelte';
	import InterviewDialog from './InterviewDialog.svelte';
	import TermLink from './TermLink.svelte';
	import { onMount, tick } from 'svelte';
	import type { Piece } from '#lib/bindings/Piece.js';
	import type { PseudonymisedDocument } from '#lib/bindings/PseudonymisedDocument.js';
	import type { SourceFile } from '#lib/bindings/SourceFile.js';
	import { Action } from '#lib/action.svelte.js';
	import { askForFolders, pickTextSave } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { type FromProject } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { api } from '#lib/tauri.js';
	import { citedApi } from '#lib/tauriCited.js';

	let {
		projectId,
		documentId,
		project
	}: { projectId: string; documentId: string; project?: FromProject } = $props();
	const m = messages();
	const action = new Action();
	let analysis = $state<{ sources: SourceFile[]; initialPreset: string } | null>(null);

	/** Entries of the project with a replacement: none, and the card is not drawn. */
	let replacements = $state(0);
	// Replaced whole by each reading, never changed in place.
	let shown = $state.raw<PseudonymisedDocument | null>(null);
	const copy = $derived(shown?.state === 'ready' ? shown.copy : null);

	async function load() {
		shown = await api.pseudonymisedDocument(projectId, documentId);
	}

	function show() {
		void action.run(load, null);
	}

	function hide() {
		shown = null;
	}

	/** Leaves a name as written, or replaces it again; the core keeps the choice. */
	function flip(piece: Extract<Piece, { kind: 'name' }>) {
		if (!copy) return;
		const sha256 = copy.sha256;
		void action.run(async () => {
			try {
				await api.pseudonymLeaveAsWritten(
					projectId,
					documentId,
					sha256,
					piece.at,
					piece.entry,
					piece.written,
					!piece.kept
				);
			} finally {
				// Refused or not, the copy shown is the one the core makes now.
				await load();
			}
		}, null);
	}

	let foundTitle = $state<HTMLElement | null>(null);

	/** Replaces a word still in the copy too: it becomes a spelling of the name it is part of. */
	function replaceToo(entry: string, written: string) {
		void action.run(async () => {
			await api.pseudonymReplaceToo(projectId, entry, written);
			await load();
			await tick();
			// The word's own row is gone, and its button with it.
			foundTitle?.focus();
		}, null);
	}

	async function exportCopy() {
		if (!copy) return;
		const path = await pickTextSave(m.pseudonyms.fileName(copy.title));
		if (!path) return;
		const { sha256, made_with: madeWith } = copy;
		await action.run(async () => {
			if (!(await askForFolders([path]))) return;
			try {
				await api.exportPseudonymised(projectId, documentId, sha256, madeWith, path);
			} catch (e) {
				// Refused because the text or the dictionary changed: the copy is shown again, as
				// it would be written, for the researcher to read before exporting.
				await load().catch(() => undefined);
				throw e;
			}
			toast(m.pseudonyms.exported);
		}, null);
	}

	async function analyseCopy(initialPreset: string) {
		if (!copy) return;
		const { sha256, made_with: madeWith } = copy;
		await action.run(async () => {
			try {
				const snapshot = await citedApi.createPseudonymisedSnapshot(
					projectId,
					documentId,
					sha256,
					madeWith
				);
				analysis = { sources: [snapshot], initialPreset };
			} catch (e) {
				await load().catch(() => undefined);
				throw e;
			}
		}, null);
	}

	onMount(async () => {
		try {
			replacements = await api.dictionaryReplacementCount(projectId);
		} catch {
			// The document's page stands without its copy.
			replacements = 0;
		}
	});
</script>

{#if replacements > 0}
	<section class="card block" aria-labelledby="pseudonymised-title">
		<h2 id="pseudonymised-title">{m.pseudonyms.copyTitle}<TermLink term="pseudonym" /></h2>
		<p class="muted lede">{m.pseudonyms.copyLede}</p>
		<p class="notice" role="note">{m.pseudonyms.notice}</p>
		{#if action.error}<p class="chip danger" role="alert">{action.error}</p>{/if}
		<div class="row">
			{#if shown === null}
				<button class="btn sm" disabled={action.busy} onclick={show}>{m.pseudonyms.show}</button>
			{:else}
				<button class="btn ghost sm" onclick={hide}>{m.pseudonyms.hide}</button>
			{/if}
		</div>

		{#if shown?.state === 'undecided'}
			<p class="muted">{m.pseudonyms.undecided}</p>
		{:else if shown?.state === 'no_text'}
			<p class="muted">{m.pseudonyms.noText}</p>
		{:else if copy}
			{#if copy.set_aside > 0}
				<p class="chip warn" role="status">{m.pseudonyms.setAside(copy.set_aside)}</p>
			{/if}
			<h3 bind:this={foundTitle} tabindex="-1">{m.pseudonyms.foundTitle}</h3>
			{#if copy.found.length === 0}
				<p class="muted">{m.pseudonyms.nothingFound}</p>
			{:else}
				<ul class="found">
					{#each copy.found as f (f.entry)}
						<li>
							<span dir="auto">{f.written.map(m.pseudonyms.quoted).join(', ')}</span>
							<span aria-hidden="true">→</span>
							<strong dir="auto">{f.replacement}</strong>
							<span class="muted num">{m.pseudonyms.times(f.replaced)}</span>
							{#if f.kept > 0}<span class="chip warn num">{m.pseudonyms.left(f.kept)}</span>{/if}
						</li>
					{/each}
				</ul>
			{/if}

			{#if copy.remains.length > 0}
				<h3 id="pseudonymised-remains">{m.pseudonyms.remainsTitle}</h3>
				<p class="muted small lede">{m.pseudonyms.remainsHint}</p>
				<ul class="found" aria-labelledby="pseudonymised-remains">
					{#each copy.remains as r (r.written)}
						<li>
							<strong dir="auto">{r.written}</strong>
							<span class="muted num">{m.pseudonyms.times(r.times)}</span>
							{#each r.of as name (name.entry)}
								<span class="muted" dir="auto">{m.pseudonyms.partOf(name.name)}</span>
								<button
									class="btn sm"
									disabled={action.busy}
									aria-label={m.pseudonyms.replaceTooLabel(r.written, name.replacement)}
									onclick={() => replaceToo(name.entry, r.written)}
								>
									{m.pseudonyms.replaceToo(name.replacement)}
								</button>
							{/each}
						</li>
					{/each}
				</ul>
			{/if}

			<h3>{m.pseudonyms.textTitle}</h3>
			{#if copy.found.length > 0}<p class="muted small">{m.pseudonyms.textHint}</p>{/if}
			<!-- The text's own spaces and line breaks are shown as they are (pre-wrap): nothing of
			     the template may stand between its pieces, so Prettier leaves these lines alone. -->
			<!-- prettier-ignore -->
			<div class="copy" dir="auto" aria-busy={action.busy}>{#each copy.pieces as piece, i (i)}{#if piece.kind === 'text'}{piece.text}{:else if piece.kind === 'part'}<mark>{piece.written}</mark>{:else}<button class={['name', { kept: piece.kept }]} aria-pressed={piece.kept} aria-label={piece.kept ? m.pseudonyms.replaceAgain(piece.written, piece.replacement) : m.pseudonyms.leaveAsWritten(piece.written, piece.replacement)} title={piece.kept ? piece.replacement : piece.written} disabled={action.busy} onclick={() => flip(piece)}>{piece.kept ? piece.written : piece.replacement}</button>{/if}{/each}</div>
			<p class="muted small">{m.pseudonyms.voice}</p>
			<div class="row">
				<button class="btn primary sm" disabled={action.busy} onclick={exportCopy}>
					<Icon name="download" size={14} />{m.pseudonyms.export}
				</button>
				<button
					class="btn sm"
					disabled={action.busy}
					onclick={() => analyseCopy('analysis.interview')}
				>
					<Icon name="analysis" size={14} />{m.pseudonyms.analyseCopy}
				</button>
				<button
					class="btn sm"
					disabled={action.busy}
					onclick={() => analyseCopy('analysis.quasi_identifiers')}
				>
					<Icon name="search" size={14} />{m.pseudonyms.checkIdentifiers}
				</button>
			</div>
		{/if}
	</section>
{/if}

{#if analysis}
	<InterviewDialog
		sources={analysis.sources}
		initialPreset={analysis.initialPreset}
		pseudonymised
		{project}
		onclose={() => (analysis = null)}
	/>
{/if}

<style>
	.block {
		display: grid;
		gap: var(--space-2);
		padding-top: var(--space-4);
	}
	.lede {
		max-width: 44rem;
		font-size: var(--type-sm);
	}
	.notice {
		max-width: 48rem;
		margin: 0;
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--warn-border);
		border-radius: var(--radius-control);
		background: var(--warn-wash);
		color: var(--warn-text);
		font-size: var(--type-sm);
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
	h3 {
		margin: var(--space-2) 0 0;
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	.found {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-1);
		font-size: var(--type-sm);
	}
	.found li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	.copy {
		max-height: 28rem;
		overflow: auto;
		padding: var(--space-3);
		border: 1px solid var(--line);
		border-radius: var(--radius-control);
		background: var(--surface-2);
		white-space: pre-wrap;
		overflow-wrap: anywhere;
		line-height: 1.6;
	}
	/* A replaced name: marked where it stands, a button to leave it as written. */
	.name {
		padding: 0 2px;
		border: 0;
		border-radius: 3px;
		background: var(--hand-wash);
		color: var(--hand);
		font: inherit;
		font-weight: 600;
		cursor: pointer;
	}
	.name.kept {
		background: var(--warn-wash);
		color: var(--warn-text);
		font-weight: inherit;
		text-decoration: underline dotted;
	}
	.name:disabled {
		cursor: progress;
	}
	/* Part of a replaced name, still there: not a button, the list above has one. */
	mark {
		background: none;
		color: inherit;
		text-decoration: underline 2px var(--warn-text);
		text-underline-offset: 3px;
	}
</style>
