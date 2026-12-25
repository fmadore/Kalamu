<script lang="ts">
	// Adding a server, or changing one, in three steps and nothing to describe by hand: its name
	// and address (and a key, only when it asks for one), Connect; the server says what it is and
	// lists its models, the researcher ticks those to use; Try and add tries each ticked model in
	// turn and saves the server with those that read the trial's picture or filled its form. A
	// model is offered only for what its trial showed, which the shell keeps; a model added before
	// at the same address keeps its trial and is not tried again, unless the server now has
	// another model under its name (its digest changed), which is said and tried. A model's two
	// limits are checked as they are typed, and Try and add with limits saving would refuse goes
	// to the field instead of to the shell. Once saved, the form gives way to what was tried and
	// how it went, the fields filled in gone, until Done (rc1's G8). Each model shows what the
	// server gives about it (its size, parameters, quantisation, whether it reads images); a model
	// the server says writes no answer (a speech model) is listed apart, with what it is, and never
	// ticked. An embedding model is ticked like the others and tried for the search by meaning
	// only: its *More choices* hold *Reads up to* alone (#373). For an address on this computer by
	// its host, one box says it leads to another computer (an SSH tunnel's end), with the server's
	// memory beside it once ticked; the shell then says the server is on another computer and
	// asks consent for it, and the default path is unchanged for whoever never ticks it (#502).
	// Connecting again (the box changed, the address typed again) keeps what was ticked and chosen
	// for the models still listed (`keptOnConnect`); *Select all the models* ticks every model that
	// may be ticked; a name another server has is refused at the name field before any trial.
	import type { OwnServer } from '#lib/bindings/OwnServer.js';
	import { formatDay, messages } from '#lib/i18n/index.js';
	import { osNames } from '#lib/platform.js';
	import { ServerFormState } from '#lib/serverForm.svelte.js';
	import { onDestroy, onMount } from 'svelte';
	import {
		aboutWords,
		apartWords,
		changedModel,
		MEMORY_GB,
		foundWords,
		sizeWords,
		hostOf,
		MOST_AT_ONCE,
		tickAll,
		unencrypted
	} from '#lib/servers.js';
	import ModelLimits from './ModelLimits.svelte';
	import OllamaDownload from './OllamaDownload.svelte';
	import TrialLine from './TrialLine.svelte';

	let {
		editing = null,
		prefill = null,
		others = [],
		onsaved,
		onclose
	}: {
		/** The server changed; none when one is added. */
		editing?: OwnServer | null;
		/** A server added with its name and address filled, and connected at once: Ollama found
		 *  on this computer (#374). */
		prefill?: { name: string; address: string } | null;
		/** The names of the other servers saved, which this one may not take (`server.same_name`). */
		others?: string[];
		onsaved: (server: OwnServer) => void;
		onclose: () => void;
	} = $props();

	const m = messages();
	const s = m.servers;
	const id = $props.id();

	// What the form holds and does: finding the server, trying its models, saving it
	// (`serverForm.svelte.ts`). It opens on the server as it is given now.
	// svelte-ignore state_referenced_locally
	const form = new ServerFormState({
		editing,
		prefill,
		others: () => others,
		id,
		onsaved: (server) => onsaved(server)
	});

	onMount(() => form.mounted());
	onDestroy(() => form.destroy());
</script>

<section class="form" aria-labelledby="{id}-title">
	<h3 id="{id}-title">{form.start ? s.editTitle(form.start.name) : s.addTitle}</h3>

	{#if !form.saved}
		<form
			class="part who"
			onsubmit={(e) => {
				e.preventDefault();
				void form.connect();
			}}
		>
			<label class="field">
				<span>{s.name}</span>
				<input
					type="text"
					bind:value={form.name}
					bind:this={form.nameField}
					autocomplete="off"
					disabled={form.locked}
					aria-invalid={form.nameError !== null || undefined}
					aria-describedby={form.nameError ? `${id}-name-error` : undefined}
					oninput={() => (form.nameError = null)}
				/>
				{#if form.nameError}
					<small class="err" id="{id}-name-error" role="alert">{form.nameError}</small>
				{/if}
				<small>{s.nameHint}</small>
			</label>
			<label class="field">
				<span>{s.address}</span>
				<input
					type="text"
					bind:value={form.address}
					placeholder="http://localhost:11434"
					autocomplete="off"
					spellcheck="false"
					inputmode="url"
					disabled={form.locked}
					oninput={form.addressChanged}
				/>
				<small>{s.addressHint}</small>
			</label>
			{#if form.here}
				<label class="inline">
					<input
						type="checkbox"
						bind:checked={form.anotherComputer}
						disabled={form.locked}
						aria-describedby="{id}-elsewhere-hint"
						onchange={form.boxChanged}
					/>
					{s.anotherComputer}
				</label>
				<small class="muted small hint" id="{id}-elsewhere-hint">{s.anotherComputerHint}</small>
				{#if form.anotherComputer}
					<label class="field narrow">
						<span>{s.memory}</span>
						<input
							type="number"
							min={MEMORY_GB.least}
							max={MEMORY_GB.most}
							step="1"
							bind:value={form.memoryGb}
							bind:this={form.memoryField}
							disabled={form.locked}
							aria-invalid={form.memoryRefused || undefined}
							aria-describedby="{id}-memory-hint"
						/>
						{#if form.memoryRefused}
							<small class="err" role="alert">
								{s.memoryOut(String(MEMORY_GB.least), String(MEMORY_GB.most))}
							</small>
						{/if}
						<small id="{id}-memory-hint">{s.memoryHint}</small>
					</label>
				{/if}
			{/if}
			<label class="inline">
				<input
					type="checkbox"
					bind:checked={form.asksKey}
					disabled={form.locked}
					onchange={() => (form.keyError = null)}
				/>
				{s.asksKey}
			</label>
			{#if form.asksKey}
				<label class="field">
					<span>{s.key}</span>
					<input
						type="password"
						bind:value={form.key}
						bind:this={form.keyField}
						autocomplete="off"
						spellcheck="false"
						disabled={form.locked}
						aria-invalid={form.keyError !== null || undefined}
						aria-describedby={form.keyError ? `${id}-key-error` : undefined}
						oninput={() => (form.keyError = null)}
					/>
					{#if form.keyError}
						<small class="err" id="{id}-key-error" role="alert">{form.keyError}</small>
					{/if}
					<small>
						{form.keyKept
							? s.keyKept(osNames().keychain)
							: form.start?.key
								? s.keyRetype
								: s.keyHint(osNames().keychain)}
					</small>
				</label>
			{/if}
			{#if form.plainHttp && form.found === null}
				<p class="notice" role="note">{form.asksKey ? s.unencryptedKey : s.unencrypted}</p>
			{/if}
			<div class="row">
				<button
					type="submit"
					class={['btn', { primary: form.found === null }]}
					disabled={form.connecting || form.locked}
				>
					{form.connecting ? s.connecting : s.connect}
				</button>
				{#if !form.saved}
					<button type="button" class="btn ghost" disabled={form.busy} onclick={onclose}>
						{m.common.cancel}
					</button>
				{/if}
			</div>
			{#if form.slow}
				<div class="slow" role="status">
					<p class="muted small">{s.stillConnecting}</p>
					<button type="button" class="btn sm" onclick={form.stopSearch}>{s.stop}</button>
				</div>
			{/if}
			{#if form.connectError}<p class="err small" role="alert">{form.connectError}</p>{/if}
		</form>
	{/if}

	{#if form.found}
		{const at = $derived(form.found)}
		<div class="part what">
			<p class="found"><strong>{foundWords(m, at)}</strong></p>
			{#if unencrypted(at)}
				<p class="notice" role="note">{form.asksKey ? s.unencryptedKey : s.unencrypted}</p>
			{/if}
			{#if !form.saved}<h4>{s.modelsTitle}</h4>{/if}
			{#if form.offered.length === 0}
				<p class="muted small">{s.noModels}</p>
			{:else}
				{#if !form.saved}
					<p class="muted small">{s.modelsHint}</p>
					{#if form.tickable.length > 1}
						<label class="inline">
							<input
								type="checkbox"
								checked={form.tickedCount === form.tickable.length}
								indeterminate={form.tickedCount > 0 && form.tickedCount < form.tickable.length}
								disabled={form.locked}
								onchange={() => (form.ticked = tickAll(form.offered, form.ticked))}
							/>
							{s.selectAll}
						</label>
					{/if}
				{/if}
				<ul class="models">
					{#each form.saved ? form.offered.filter((x) => form.trials[x.id]) : form.offered as x (x.id)}
						{const changed = $derived(changedModel(form.start, at, x.id))}
						<li class={['model', { off: x.elsewhere !== null }]}>
							<label class="tick">
								<input
									type="checkbox"
									bind:checked={form.ticked[x.id]}
									disabled={x.elsewhere !== null || form.locked}
									aria-describedby="{id}-{x.id}-about"
								/>
								<span class="mono id">{x.id}</span>
								{#if x.added}<span class="chip">{s.added}</span>{/if}
							</label>
							<p class="muted small about" id="{id}-{x.id}-about">
								{#if x.elsewhere !== null}
									{s.elsewhere(hostOf(x.elsewhere))}
								{:else}
									{aboutWords(m, x)}
								{/if}
							</p>
							{#if changed && !form.saved && !form.trials[x.id]}
								<p class="notice small changed" role="note">
									{s.changedSince(changed.tried_at ? formatDay(changed.tried_at) : null)}
								</p>
							{/if}
							{#if form.ticked[x.id] && x.elsewhere === null && !form.saved && !form.isAudioOnly(x)}
								<ModelLimits
									prefix="{id}-{x.id}"
									model={x}
									locked={form.locked}
									bind:choice={form.choices[x.id]}
									bind:open={form.moreOpen[x.id]}
								/>
							{/if}
							{#if form.trials[x.id]}
								<TrialLine state={form.trials[x.id]} model={x.id} onstop={form.stop} />
							{/if}
						</li>
					{/each}
				</ul>
				{#if !form.saved}
					<details class="more">
						<summary>{s.serverMore}</summary>
						<label class="field narrow">
							<span>{s.atOnce}</span>
							<input
								type="number"
								min="1"
								max={MOST_AT_ONCE}
								step="1"
								bind:value={form.atOnce}
								disabled={form.locked}
							/>
							<small>{s.atOnceHint(String(MOST_AT_ONCE))}</small>
						</label>
					</details>
				{/if}
			{/if}
			{#if at.dialect === 'ollama' && at.address_here && !form.saved}
				<OllamaDownload
					address={at.address}
					anotherComputer={at.another_computer}
					memoryGb={form.memoryTyped}
					present={at.models.map((x) => x.id)}
					disabled={form.running}
					onpulled={form.pulled}
					onbusy={(b) => (form.downloading = b)}
				/>
			{/if}
			{#if form.apart.length > 0 && !form.saved}
				<h4>{s.apartTitle}</h4>
				<p class="muted small">{s.apartHint}</p>
				<ul class="models apart">
					{#each form.apart as x (x.id)}
						<li class="model off">
							<span class="mono id">{x.id}</span>
							<p class="muted small about">
								{[x.apart ? apartWords(m, x.apart) : '', sizeWords(m, x)].filter(Boolean).join(' ')}
							</p>
						</li>
					{/each}
				</ul>
			{/if}
		</div>

		<div class="part go">
			{#if form.error}<p class="err small" role="alert">{form.error}</p>{/if}
			{#if form.saved}
				<p class="ok small" role="status">{s.saved(form.saved.name)}</p>
				<div class="row">
					<button type="button" class="btn primary" onclick={onclose}>{s.done}</button>
				</div>
			{:else}
				<div class="row">
					<button
						type="button"
						class="btn primary"
						disabled={form.busy || form.chosen.length === 0}
						onclick={form.tryAndAdd}
					>
						{form.toTry.length > 0 || form.chosen.length === 0
							? form.start
								? s.tryAndSave
								: s.tryAndAdd
							: m.settings.save}
					</button>
				</div>
			{/if}
		</div>
	{/if}
</section>

<style>
	.form {
		display: grid;
		gap: var(--space-4);
		padding: var(--space-4) 0;
		border-top: 1px solid var(--line);
		min-width: 0;
	}
	h3 {
		margin: 0;
		font-size: var(--type-md);
	}
	h4 {
		margin: 0;
		font-size: var(--type-sm);
		font-weight: 600;
	}
	.part {
		display: grid;
		gap: var(--space-3);
		max-width: 44rem;
		min-width: 0;
	}
	.part p {
		margin: 0;
	}
	.who .field {
		max-width: 28rem;
	}
	.small {
		font-size: var(--type-sm);
	}
	.row,
	.slow {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-3);
		align-items: center;
	}
	.slow p {
		margin: 0;
	}
	.inline {
		display: inline-flex;
		gap: var(--space-2);
		align-items: center;
		font-size: var(--type-sm);
		width: fit-content;
	}
	.err {
		color: var(--danger);
	}
	.ok {
		color: var(--ok);
	}
	.models {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		border-top: 1px solid var(--line);
	}
	.model {
		display: grid;
		gap: var(--space-2);
		padding: var(--space-3) 0;
		border-bottom: 1px solid var(--line);
		min-width: 0;
	}
	.tick {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
		min-width: 0;
		cursor: pointer;
	}
	.off .tick {
		cursor: not-allowed;
	}
	/* A model's name on the server can be long (`hf.co/bartowski/…:Q4_K_M`): it wraps anywhere
	   rather than pushing the page sideways. */
	.id {
		min-width: 0;
		overflow-wrap: anywhere;
		color: var(--text-bright);
		font-weight: 500;
	}
	.off .id {
		color: var(--text-muted);
	}
	/* Under the name, level with it past the box. */
	.model > .about,
	.model > :global(details),
	.model > :global(.trial) {
		padding-left: calc(1rem + var(--space-2));
	}
	/* A model shown apart has no box to tick: what it is stands under its name. */
	.apart .model > .about {
		padding-left: 0;
	}
	.model > .changed {
		margin-left: calc(1rem + var(--space-2));
	}
	.more summary {
		width: fit-content;
		color: var(--text-secondary);
		font-size: var(--type-sm);
		cursor: pointer;
	}
	.more > .field {
		margin-top: var(--space-3);
	}
	.narrow {
		max-width: 18rem;
	}
	.hint {
		margin-top: calc(-1 * var(--space-2));
		padding-left: calc(1rem + var(--space-2));
	}
</style>
