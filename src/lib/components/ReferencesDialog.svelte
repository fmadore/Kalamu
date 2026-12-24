<script lang="ts">
	// Fill descriptions from Zotero (#217): a bibliography file exported from Zotero, read on this
	// computer, its references matched to the project's documents and shown before anything is
	// written; each match ticked or not, what it fills and what it keeps; then filled, with Undo
	// while the dialog is open. What matches and what is written are Rust's.
	import type { Filled } from '#lib/bindings/Filled.js';
	import type { ReferencesRead } from '#lib/bindings/ReferencesRead.js';
	import { Action } from '#lib/action.svelte.js';
	import { pickReferencesFile } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { forSystem } from '#lib/platform.js';
	import { fillable, referenceLabel, setAsideLabel, startTicked, ticked } from '#lib/references.js';
	import { api } from '#lib/tauri.js';
	import Dialog from './Dialog.svelte';
	import Icon from './Icon.svelte';

	let {
		projectId,
		onclose,
		onchange
	}: {
		projectId: string;
		onclose: () => void;
		/** After descriptions were filled or put back: the project reads them again. */
		onchange: () => void;
	} = $props();
	const m = messages();
	const t = m.references;
	const fields = m.projects.describe.fields;

	let read = $state<ReferencesRead | null>(null);
	let ticks = $state<Set<string>>(new Set());
	let filled = $state<Filled[] | null>(null);
	let undone = $state<number | null>(null);
	const action = new Action();

	const fills = $derived(read ? ticked(read.matches, ticks) : []);

	async function choose() {
		const path = await pickReferencesFile();
		if (!path) return;
		await action.run(
			() => api.readReferences(projectId, path),
			(found) => {
				read = found;
				ticks = startTicked(found.matches);
			}
		);
	}

	function toggle(id: string, on: boolean) {
		const next = new Set(ticks);
		if (on) next.add(id);
		else next.delete(id);
		ticks = next;
	}

	async function fill() {
		await action.run(
			() => api.fillReferences(projectId, fills),
			(written) => {
				filled = written;
				onchange();
			}
		);
	}

	async function undo() {
		if (!filled) return;
		const back = filled;
		await action.run(
			() => api.unfillReferences(projectId, back),
			(n) => {
				undone = n;
				onchange();
			}
		);
	}
</script>

<Dialog labelledby="references-title" size="wide" onescape={action.busy ? undefined : onclose}>
	<h2 id="references-title">{t.title}</h2>

	{#if action.error}<p class="chip danger" role="alert">{action.error}</p>{/if}

	{#if filled}
		<p class="done" role="status">
			{undone != null
				? t.undone(undone)
				: filled.length > 0
					? t.filled(filled.length)
					: t.filledNone}
		</p>
		{#if filled.length > 0 && undone == null}<p class="muted">{t.undoLede}</p>{/if}
		<div class="actions">
			{#if filled.length > 0 && undone == null}
				<button class="btn ghost" onclick={undo} disabled={action.busy}>{t.undo}</button>
			{/if}
			<button class="btn primary" onclick={onclose} disabled={action.busy}>{t.close}</button>
		</div>
	{:else if !read}
		<p>{forSystem(t.lede)}</p>
		<p class="muted">{t.privacy}</p>
		{#if action.busy}<p class="muted" role="status">{t.reading}</p>{/if}
		<div class="actions">
			<button class="btn ghost" onclick={onclose} disabled={action.busy}>{t.cancel}</button>
			<button class="btn primary" onclick={choose} disabled={action.busy}>
				<Icon name="file" size={14} />{t.choose}
			</button>
		</div>
	{:else}
		<p role="status">{t.summary(read.matches.length, read.references, t.formats[read.format])}</p>
		<p class="muted">{t.privacy}</p>

		{#if read.matches.length > 0}
			<section aria-labelledby="references-matches">
				<h3 id="references-matches">{t.matchesTitle}</h3>
				<p class="muted">{t.matchesLede}</p>
				<ul class="matches">
					{#each read.matches as match (match.document.id)}
						{const can = $derived(fillable(match))}
						<li class={{ still: !can }}>
							<label class="head">
								<input
									type="checkbox"
									checked={can && ticks.has(match.document.id)}
									disabled={!can || action.busy}
									onchange={(e) => toggle(match.document.id, e.currentTarget.checked)}
								/>
								<span class="doc">{match.document.title}</span>
								<span class="muted file">{match.document.file_name}</span>
							</label>
							<p class="ref">
								<span class="chip">{match.by === 'file_name' ? t.byFileName : t.byTitle}</span>
								{referenceLabel(match.reference, m)}
							</p>
							{#if match.reference.key}
								<p class="muted small">{t.key(match.reference.key)}</p>
							{/if}
							{#if !can}
								<p class="muted small">{t.nothingNew}</p>
							{:else}
								<dl class="parts">
									{#if match.plan.title}
										<dt>{t.titleLabel}</dt>
										<dd>{match.plan.title.after}</dd>
									{/if}
									{#each match.plan.parts as part (part.field)}
										<dt>{fields[part.field]}</dt>
										<dd>
											{#if part.held != null}
												<span class="muted">{t.kept(part.held)}</span>
											{:else}
												{part.value}
												{#if part.shared != null}
													<small class="muted">{t.replacesShared}</small>
												{/if}
											{/if}
										</dd>
									{/each}
									{#if match.plan.reference}
										<dt>{t.wholeLabel}</dt>
										<dd>{t.whole}</dd>
									{/if}
								</dl>
							{/if}
						</li>
					{/each}
				</ul>
			</section>
		{:else}
			<p>{t.none}</p>
		{/if}

		{#if read.several.length > 0}
			<details>
				<summary>{t.severalTitle(read.several.length)}</summary>
				<p class="muted">{t.severalLede}</p>
				<ul>
					{#each read.several as several (several.document.id)}
						<li>
							<span class="doc">{several.document.title}</span>
							<ul>
								{#each several.references as reference (reference.place)}
									<li>{referenceLabel(reference, m)}</li>
								{/each}
							</ul>
						</li>
					{/each}
				</ul>
			</details>
		{/if}
		{#if read.documents_alone.length > 0}
			<details>
				<summary>{t.documentsAloneTitle(read.documents_alone.length)}</summary>
				<ul>
					{#each read.documents_alone as document (document.id)}
						<li>{document.title} <span class="muted file">{document.file_name}</span></li>
					{/each}
				</ul>
			</details>
		{/if}
		{#if read.references_alone.length > 0}
			<details>
				<summary>{t.referencesAloneTitle(read.references_alone.length)}</summary>
				<ul>
					{#each read.references_alone as reference (reference.place)}
						<li>{referenceLabel(reference, m)}</li>
					{/each}
				</ul>
			</details>
		{/if}
		{#if read.set_aside.length > 0}
			<details>
				<summary>{t.setAsideTitle(read.set_aside.length)}</summary>
				<ul>
					{#each read.set_aside as entry (entry.place)}
						<li>{setAsideLabel(entry, m)}</li>
					{/each}
				</ul>
			</details>
		{/if}

		<div class="actions">
			<button class="btn ghost" onclick={choose} disabled={action.busy}>{t.chooseAnother}</button>
			<span class="grow"></span>
			<button class="btn ghost" onclick={onclose} disabled={action.busy}>{t.cancel}</button>
			<button class="btn primary" onclick={fill} disabled={action.busy || fills.length === 0}>
				{t.fill(fills.length)}
			</button>
		</div>
	{/if}
</Dialog>

<style>
	h3 {
		font-size: var(--type-sm);
		margin: var(--space-3) 0 var(--space-1);
	}
	p {
		overflow-wrap: anywhere;
	}
	.small {
		font-size: var(--type-sm);
	}
	.matches {
		list-style: none;
		margin: var(--space-2) 0;
		padding: 0;
		display: grid;
		gap: var(--space-3);
	}
	.matches > li {
		display: grid;
		gap: var(--space-1);
		padding-bottom: var(--space-3);
		border-bottom: 1px solid var(--line);
	}
	.matches > li > p {
		margin: 0;
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: var(--space-2);
	}
	.doc {
		font-weight: 600;
		overflow-wrap: anywhere;
	}
	.file {
		font-size: var(--type-sm);
		overflow-wrap: anywhere;
	}
	.ref {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: var(--space-2);
	}
	.parts {
		display: grid;
		grid-template-columns: minmax(8rem, max-content) minmax(0, 1fr);
		gap: var(--space-1) var(--space-3);
		margin: var(--space-1) 0 0;
		font-size: var(--type-sm);
	}
	.parts dt {
		color: var(--text-muted);
	}
	.parts dd {
		margin: 0;
		overflow-wrap: anywhere;
	}
	.parts small {
		display: block;
	}
	details {
		margin-top: var(--space-3);
	}
	details ul {
		margin: var(--space-1) 0;
		padding-left: var(--space-4);
	}
	.done {
		font-weight: 600;
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
		margin-top: var(--space-4);
		justify-content: flex-end;
	}
	.grow {
		flex: 1;
	}
</style>
