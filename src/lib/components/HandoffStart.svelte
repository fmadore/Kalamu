<script lang="ts">
	// What the researcher agrees to before a reviewed selection goes on: where the documents are
	// sent and how many leave this computer for the first time, what it costs, where the results
	// go, what keeps it from starting, and the documents kept that would stay behind. Rust
	// works all of it out with the selection; Start makes nothing of one that changed since.
	import Icon from './Icon.svelte';
	import type { HandoffPreview } from '#lib/bindings/HandoffPreview.js';
	import type { OutputDestination } from '#lib/bindings/OutputDestination.js';
	import type { Continuing } from '#lib/continuing.svelte.js';
	import { pickFolder } from '#lib/dialogs.js';
	import { blockerWords, costWords, sendsTo } from '#lib/handoff.js';
	import { currencyLabel, listNames, messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { app } from '#lib/state.svelte.js';

	let {
		c,
		preview,
		destination
	}: {
		c: Continuing;
		preview: HandoffPreview;
		/** Where the pipeline says its results go. */
		destination: OutputDestination;
	} = $props();
	const m = messages();
	const t = m.handoff;

	const targets = $derived(sendsTo(preview.pipeline, app.catalog));
	const cost = $derived(costWords(preview, m));
	const free = $derived(preview.estimate?.rows.every((row) => row.nothing_to_pay) ?? false);
	const behind = $derived(preview.counts.not_chosen + preview.counts.cannot_read);
	const blockers = $derived(preview.blockers.map((b) => blockerWords(b, app.catalog, m)));
	const nothing = $derived(preview.counts.reads === 0);
	const place = $derived(
		c.folder ?? (destination.kind === 'folder' ? destination.path : null) ?? m.newJob.besideSources
	);

	async function chooseFolder() {
		const folder = await pickFolder();
		if (folder) c.folder = folder;
	}
</script>

<section class="before-start" aria-labelledby="handoff-start">
	<h3 id="handoff-start">{t.start}</h3>
	{#if !nothing}
		<dl class="facts">
			<div>
				<dt>{m.newJob.summary.destinationLabel}</dt>
				<dd>
					<span class="with-icon">
						<Icon name={targets.length > 0 ? 'cloud' : 'laptop'} size={14} />
						<span>
							{targets.length > 0
								? m.newJob.summary.sentTo(listNames(targets))
								: m.newJob.summary.staysHere}
						</span>
					</span>
					{#if preview.sent_first > 0}
						<span class="muted">{t.firstTime(preview.sent_first)}</span>
					{/if}
				</dd>
			</div>
			<div>
				<dt>{m.newJob.estimate}</dt>
				<dd>
					{#if cost}<strong class={{ mono: !free }}>{cost}</strong>{:else}{t.costUnknown}{/if}
				</dd>
			</div>
			<div>
				<dt>{t.results}</dt>
				<dd>
					<span class={{ path: place !== m.newJob.besideSources }} dir="auto">{place}</span>
					<button type="button" class="btn sm" onclick={chooseFolder}>
						<Icon name="folder" size={14} />{t.chooseFolder}
					</button>
					{#if c.folder}
						<button type="button" class="btn ghost sm" onclick={() => (c.folder = null)}>
							{t.ownPlace}
						</button>
					{/if}
				</dd>
			</div>
		</dl>
		<div class="fields">
			<label class="field">
				<span>{t.name}</span>
				<input type="text" bind:value={c.name} placeholder={preview.pipeline.name} dir="auto" />
			</label>
			{#if !free}
				<label class="field ceiling">
					<span>{m.spending.ceiling(currencyLabel())}</span>
					<input
						type="text"
						inputmode="decimal"
						bind:value={c.ceiling}
						aria-describedby="handoff-ceiling"
					/>
					<small id="handoff-ceiling">{m.spending.ceilingHint}</small>
				</label>
			{/if}
		</div>
	{/if}

	{#each blockers as b (b.text)}
		{const settings = $derived(b.settings)}
		<p class="notice">
			<span>{b.text}</span>
			{#if settings}
				<button
					type="button"
					class="btn sm"
					onclick={() => go({ name: 'settings', tab: settings.tab })}
				>
					{settings.label}
				</button>
			{/if}
		</p>
	{/each}
	{#if !nothing && behind > 0}
		<label class="check">
			<input type="checkbox" bind:checked={c.leaveBehind} />
			<span>
				{t.leaveBehind(behind)}
				{#if !c.leaveBehind}<small id="handoff-behind">{t.mustLeave}</small>{/if}
			</span>
		</label>
	{/if}
	{#if c.refused}<p class="chip danger" role="alert">{c.refused}</p>{/if}
	{#if !nothing}
		<div>
			<button
				type="button"
				class="btn primary lg"
				disabled={!c.ready}
				aria-describedby={behind > 0 && !c.leaveBehind ? 'handoff-behind' : undefined}
				onclick={() => void c.start()}
			>
				{c.starting ? t.going : t.go(preview.counts.reads)}
			</button>
		</div>
	{/if}
</section>

<style>
	.before-start {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-4);
		max-width: 44rem;
	}
	h3 {
		margin: 0;
		font-size: var(--type-md);
	}
	.facts {
		display: grid;
		gap: var(--space-2);
		margin: 0;
	}
	.facts > div {
		display: grid;
		grid-template-columns: 9rem minmax(0, 1fr);
		gap: var(--space-3);
		align-items: baseline;
	}
	dt {
		color: var(--text-secondary);
		font-size: var(--type-sm);
	}
	dd {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1) var(--space-3);
		margin: 0;
		min-width: 0;
		overflow-wrap: anywhere;
	}
	.with-icon {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
	}
	.fields {
		display: flex;
		flex-wrap: wrap;
		align-items: start;
		gap: var(--space-4);
	}
	.fields .field {
		flex: 1 1 16rem;
	}
	.fields .ceiling {
		flex: 1 1 12rem;
	}
	.notice {
		margin: 0;
	}
	.check {
		display: flex;
		align-items: start;
		gap: var(--space-2);
	}
	.check small {
		display: block;
		color: var(--text-secondary);
	}
	@container project (max-width: 45rem) {
		.facts > div {
			grid-template-columns: minmax(0, 1fr);
			gap: 0;
		}
	}
</style>
