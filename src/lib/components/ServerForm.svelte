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
	// only: its *More choices* hold *Reads up to* alone (#373).
	import type { FoundServer } from '#lib/bindings/FoundServer.js';
	import type { FoundServerModel } from '#lib/bindings/FoundServerModel.js';
	import type { OwnServer } from '#lib/bindings/OwnServer.js';
	import type { TrialServer } from '#lib/bindings/TrialServer.js';
	import { describeError, isAppError } from '#lib/errors.js';
	import { formatDay, messages } from '#lib/i18n/index.js';
	import { osNames } from '#lib/platform.js';
	import { onDestroy, onMount, tick } from 'svelte';
	import {
		aboutWords,
		apartWords,
		changedModel,
		didSomething,
		embedContextProblem,
		embedsOnly,
		forWork,
		foundWords,
		sizeWords,
		hostOf,
		IMAGE_SIDES,
		keptModel,
		limitsProblem,
		modelDraft,
		MOST_AT_ONCE,
		sameAddress,
		serverDraft,
		sideProblem,
		trainedWords,
		trialModel,
		typedUnencrypted,
		unencrypted,
		type ModelChoices
	} from '#lib/servers.js';
	import { api } from '#lib/tauri.js';
	import OllamaDownload from './OllamaDownload.svelte';
	import TrialLine, { type TrialState } from './TrialLine.svelte';

	let {
		editing = null,
		prefill = null,
		onsaved,
		onclose
	}: {
		/** The server changed; none when one is added. */
		editing?: OwnServer | null;
		/** A server added with its name and address filled, and connected at once: Ollama found
		 *  on this computer (#374). */
		prefill?: { name: string; address: string } | null;
		onsaved: (server: OwnServer) => void;
		onclose: () => void;
	} = $props();

	const m = messages();
	const s = m.servers;
	const id = $props.id();

	// svelte-ignore state_referenced_locally
	const start = editing;
	// svelte-ignore state_referenced_locally
	const filled = start ? null : prefill;
	let name = $state(start?.name ?? filled?.name ?? '');
	let address = $state(start?.address ?? filled?.address ?? '');
	let asksKey = $state(start?.key ?? false);
	let key = $state('');

	let found = $state<FoundServer | null>(null);
	let connecting = $state(false);
	let connectError = $state<string | null>(null);
	/** The key asked for and left empty, said at the field (#388); the shell refuses it too. */
	let keyError = $state<string | null>(null);
	let keyField = $state<HTMLInputElement | null>(null);
	let ticked = $state<Record<string, boolean>>({});
	let choices = $state<Record<string, ModelChoices>>({});
	let atOnce = $state(start?.at_once ?? 1);
	let trials = $state<Record<string, TrialState>>({});
	let running = $state(false);
	let downloading = $state(false);
	const busy = $derived(running || downloading);
	let error = $state<string | null>(null);
	let saved = $state<OwnServer | null>(null);
	/** Each model's *More choices*, open or not: opened on a save its limits refuse. */
	let moreOpen = $state<Record<string, boolean>>({});

	/** The saved key, which goes only to the address it was saved for. */
	const keyKept = $derived(start?.key === true && sameAddress(start.address, address));
	/** Before connecting: an address that sends the files, and a key, unencrypted. */
	const plainHttp = $derived(typedUnencrypted(address));

	/** The key typed, sent only while the server is said to ask for one. */
	const typedKey = () => (asksKey && key.trim() ? key.trim() : null);
	const chosen = $derived(found?.models.filter((x) => ticked[x.id] && forWork(x)) ?? []);
	/** Models ticked that must be tried: those without a stored trial that still holds. */
	const toTry = $derived(found ? chosen.filter((x) => !keptModel(start, found!, x.id)) : []);

	/** What Kalamu fills for a model found, and what the researcher gave a model added before. */
	function choiceOf(x: FoundServerModel): ModelChoices {
		const own = start?.models.find((o) => o.id === x.id);
		return {
			context: x.context,
			max_output: x.max_output,
			input_price: own?.input_per_mtok ?? null,
			output_price: own?.output_per_mtok ?? null,
			image_side: x.image_max_side
		};
	}

	async function connect() {
		connectError = null;
		keyError = null;
		error = null;
		if (asksKey && !key.trim() && !keyKept) {
			keyError = describeError({ id: 'server.key_empty' }, m);
			keyField?.focus();
			return;
		}
		connecting = true;
		found = null;
		trials = {};
		try {
			const answer = await api.findServer(address, typedKey(), start?.id ?? null, asksKey);
			ticked = Object.fromEntries(
				answer.models.filter((x) => x.added && forWork(x)).map((x) => [x.id, true])
			);
			choices = Object.fromEntries(answer.models.map((x) => [x.id, choiceOf(x)]));
			found = answer;
		} catch (e) {
			if (isAppError(e) && e.id === 'server.key_empty') keyError = describeError(e, m);
			else connectError = describeError(e, m);
		} finally {
			connecting = false;
		}
	}

	let unmounted = false;
	let activeTrial: string | null = null;

	onMount(() => {
		if (filled) void connect();
	});

	onDestroy(() => {
		unmounted = true;
		if (activeTrial) {
			void api.cancelServerTrial(activeTrial).catch(() => undefined);
			activeTrial = null;
		}
	});

	/** A model Ollama on this computer has just downloaded (#374): the server is asked again for
	 *  its models, what was ticked and tried kept, and the new model ticked and tried at once
	 *  through the usual trial. */
	async function pulled(model: string) {
		running = true;
		try {
			let answer: FoundServer;
			try {
				answer = await api.findServer(address, typedKey(), start?.id ?? null, asksKey);
			} catch (e) {
				connectError = describeError(e, m);
				return;
			}
			for (const x of answer.models) choices[x.id] ??= choiceOf(x);
			found = answer;
			const x = answer.models.find((y) => y.id === model);
			if (!x) return;
			ticked[model] = true;
			await tryOne(
				{
					id: start?.id ?? null,
					name: name.trim(),
					address: answer.address,
					dialect: answer.dialect,
					asks_key: asksKey
				},
				x
			);
		} finally {
			running = false;
		}
	}

	/** The address changed: what was found there no longer stands. */
	function addressChanged() {
		found = null;
		trials = {};
		connectError = null;
	}

	/** Under *Reads up to*: what the model was trained to read, where the server says, and that
	 *  more takes more memory. */
	function contextHint(x: FoundServerModel): string {
		const trained = trainedWords(m, x.trained_context);
		return trained ? `${trained} ${s.contextHint}` : s.contextHint;
	}

	async function tryOne(server: TrialServer, x: FoundServerModel): Promise<void> {
		if (unmounted) return;
		const trial = crypto.randomUUID();
		activeTrial = trial;
		trials[x.id] = { stage: 'trying', trial };
		try {
			const result = await api.tryServerModel(trial, server, trialModel(x), typedKey());
			if (!unmounted) trials[x.id] = { stage: 'done', result };
		} catch (e) {
			if (!unmounted) {
				trials[x.id] =
					isAppError(e) && e.id === 'server.trial_stopped'
						? { stage: 'stopped' }
						: { stage: 'failed', error: describeError(e, m) };
			}
		} finally {
			if (activeTrial === trial) activeTrial = null;
		}
	}

	/** The first model ticked whose limits, as typed, saving would refuse: its *More choices*
	 *  opened and the field at fault focused, its sentence already under the two fields. The shell
	 *  checks again on saving. */
	async function limitsRefused(): Promise<boolean> {
		const faulty = chosen.find((x) =>
			embedsOnly(x)
				? embedContextProblem(choices[x.id])
				: limitsProblem(choices[x.id]) !== null || sideProblem(choices[x.id])
		);
		if (!faulty) return false;
		moreOpen[faulty.id] = true;
		await tick();
		if (embedsOnly(faulty)) {
			document.getElementById(`${id}-${faulty.id}-context`)?.focus();
			return true;
		}
		const problem = limitsProblem(choices[faulty.id]);
		const field =
			problem === 'no_answer_room' ? 'max' : problem === 'context_too_small' ? 'context' : 'side';
		document.getElementById(`${id}-${faulty.id}-${field}`)?.focus();
		return true;
	}

	async function tryAndAdd() {
		const at = found;
		if (!at) return;
		error = null;
		if (!name.trim()) {
			error = describeError({ id: 'server.no_name' }, m);
			return;
		}
		if (await limitsRefused()) return;
		running = true;
		const models = chosen;
		const server: TrialServer = {
			id: start?.id ?? null,
			name: name.trim(),
			address: at.address,
			dialect: at.dialect,
			asks_key: asksKey
		};
		trials = Object.fromEntries(
			models.map((x): [string, TrialState] => {
				const kept = keptModel(start, at, x.id);
				// Tried already in this form, after Ollama downloaded it: not tried twice.
				const tried = trials[x.id];
				if (!kept && tried?.stage === 'done' && !tried.result.failure && didSomething(tried.result))
					return [x.id, tried];
				return [x.id, kept ? { stage: 'kept', model: kept } : { stage: 'waiting' }];
			})
		);
		for (const x of models) {
			if (unmounted) {
				running = false;
				return;
			}
			if (trials[x.id]?.stage === 'waiting') await tryOne(server, x);
		}
		if (unmounted) {
			running = false;
			return;
		}
		const keep = models.filter((x) => {
			const t = trials[x.id];
			return t?.stage === 'kept' || (t?.stage === 'done' && didSomething(t.result));
		});
		if (keep.length === 0 && models.length > 0) {
			error = s.notSaved;
			running = false;
			return;
		}
		try {
			saved = await api.saveServer(
				serverDraft({
					editing: start,
					name,
					found: at,
					asksKey,
					atOnce,
					models: keep.map((x) => modelDraft(x.id, choices[x.id]))
				}),
				typedKey()
			);
			onsaved(saved);
		} catch (e) {
			error = describeError(e, m);
		} finally {
			running = false;
		}
	}

	function stop(trial: string) {
		void api.cancelServerTrial(trial).catch(() => undefined);
	}

	/** The models that may be tried, and those the server says write no answer, shown apart. */
	const offered = $derived(found?.models.filter((x) => x.apart === null) ?? []);
	const apart = $derived(found?.models.filter((x) => x.apart !== null) ?? []);
	const locked = $derived(busy || saved !== null);
</script>

<section class="form" aria-labelledby="{id}-title">
	<h3 id="{id}-title">{start ? s.editTitle(start.name) : s.addTitle}</h3>

	{#if !saved}
		<form
			class="part who"
			onsubmit={(e) => {
				e.preventDefault();
				void connect();
			}}
		>
			<label class="field">
				<span>{s.name}</span>
				<input type="text" bind:value={name} autocomplete="off" disabled={locked} />
				<small>{s.nameHint}</small>
			</label>
			<label class="field">
				<span>{s.address}</span>
				<input
					type="text"
					bind:value={address}
					placeholder="http://localhost:11434"
					autocomplete="off"
					spellcheck="false"
					inputmode="url"
					disabled={locked}
					oninput={addressChanged}
				/>
				<small>{s.addressHint}</small>
			</label>
			<label class="inline">
				<input
					type="checkbox"
					bind:checked={asksKey}
					disabled={locked}
					onchange={() => (keyError = null)}
				/>
				{s.asksKey}
			</label>
			{#if asksKey}
				<label class="field">
					<span>{s.key}</span>
					<input
						type="password"
						bind:value={key}
						bind:this={keyField}
						autocomplete="off"
						spellcheck="false"
						disabled={locked}
						aria-invalid={keyError !== null || undefined}
						aria-describedby={keyError ? `${id}-key-error` : undefined}
						oninput={() => (keyError = null)}
					/>
					{#if keyError}
						<small class="err" id="{id}-key-error" role="alert">{keyError}</small>
					{/if}
					<small>
						{keyKept
							? s.keyKept(osNames().keychain)
							: start?.key
								? s.keyRetype
								: s.keyHint(osNames().keychain)}
					</small>
				</label>
			{/if}
			{#if plainHttp && found === null}
				<p class="notice" role="note">{asksKey ? s.unencryptedKey : s.unencrypted}</p>
			{/if}
			<div class="row">
				<button
					type="submit"
					class="btn"
					class:primary={found === null}
					disabled={connecting || locked}
				>
					{connecting ? s.connecting : s.connect}
				</button>
				{#if !saved}
					<button type="button" class="btn ghost" disabled={busy} onclick={onclose}>
						{m.common.cancel}
					</button>
				{/if}
			</div>
			{#if connectError}<p class="err small" role="alert">{connectError}</p>{/if}
		</form>
	{/if}

	{#if found}
		{@const at = found}
		<div class="part what">
			<p class="found"><strong>{foundWords(m, at)}</strong></p>
			{#if unencrypted(at)}
				<p class="notice" role="note">{asksKey ? s.unencryptedKey : s.unencrypted}</p>
			{/if}
			{#if !saved}<h4>{s.modelsTitle}</h4>{/if}
			{#if offered.length === 0}
				<p class="muted small">{s.noModels}</p>
			{:else}
				{#if !saved}<p class="muted small">{s.modelsHint}</p>{/if}
				<ul class="models">
					{#each saved ? offered.filter((x) => trials[x.id]) : offered as x (x.id)}
						{@const changed = changedModel(start, at, x.id)}
						<li class="model" class:off={x.elsewhere !== null}>
							<label class="tick">
								<input
									type="checkbox"
									bind:checked={ticked[x.id]}
									disabled={x.elsewhere !== null || locked}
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
							{#if changed && !saved && !trials[x.id]}
								<p class="notice small changed" role="note">
									{s.changedSince(changed.tried_at ? formatDay(changed.tried_at) : null)}
								</p>
							{/if}
							{#if ticked[x.id] && x.elsewhere === null && !saved && embedsOnly(x)}
								{@const badContext = embedContextProblem(choices[x.id])}
								<details class="more" bind:open={moreOpen[x.id]}>
									<summary>{s.more}</summary>
									<div class="limits">
										<label class="field">
											<span>{s.context}</span>
											<input
												type="number"
												min="1"
												step="1"
												bind:value={choices[x.id].context}
												id="{id}-{x.id}-context"
												aria-invalid={badContext || undefined}
												disabled={locked}
											/>
											<small>{s.embedsContextHint}</small>
										</label>
										{#if badContext}
											<p class="err small" role="alert">
												{describeError({ id: 'server.context_too_small' }, m)}
											</p>
										{/if}
									</div>
								</details>
							{:else if ticked[x.id] && x.elsewhere === null && !saved}
								{@const problem = limitsProblem(choices[x.id])}
								{@const sideOut = sideProblem(choices[x.id])}
								{@const limitsId = `${id}-${x.id}-limits`}
								<details class="more" bind:open={moreOpen[x.id]}>
									<summary>{s.more}</summary>
									<div class="limits">
										<label class="field">
											<span>{s.context}</span>
											<input
												type="number"
												min="1"
												step="1"
												bind:value={choices[x.id].context}
												id="{id}-{x.id}-context"
												aria-invalid={problem === 'context_too_small'}
												aria-describedby={problem === 'context_too_small' ? limitsId : undefined}
												disabled={locked}
											/>
											<small>{contextHint(x)}</small>
										</label>
										<label class="field">
											<span>{s.maxOutput}</span>
											<input
												type="number"
												min="1"
												step="1"
												bind:value={choices[x.id].max_output}
												id="{id}-{x.id}-max"
												aria-invalid={problem !== null}
												aria-describedby={problem !== null ? limitsId : undefined}
												disabled={locked}
											/>
											<small>{s.maxOutputHint}</small>
										</label>
										{#if problem}
											<p class="err small wide" id={limitsId} aria-live="polite">
												{problem === 'no_answer_room' ? s.limitsNoAnswer : s.limitsTooSmall}
											</p>
										{/if}
										<label class="field">
											<span>{s.pictureSide}</span>
											<input
												type="number"
												min={IMAGE_SIDES.least}
												max={IMAGE_SIDES.most}
												step="1"
												bind:value={choices[x.id].image_side}
												id="{id}-{x.id}-side"
												aria-invalid={sideOut}
												disabled={locked}
											/>
											<small class:err={sideOut} aria-live="polite">
												{sideOut ? s.pictureSideOut : s.pictureSideHint}
											</small>
										</label>
										<label class="field">
											<span>{s.priceIn}</span>
											<input
												type="number"
												min="0"
												step="any"
												bind:value={choices[x.id].input_price}
												disabled={locked}
											/>
										</label>
										<label class="field">
											<span>{s.priceOut}</span>
											<input
												type="number"
												min="0"
												step="any"
												bind:value={choices[x.id].output_price}
												disabled={locked}
											/>
										</label>
										<p class="muted small wide">{s.priceHint}</p>
									</div>
								</details>
							{/if}
							{#if trials[x.id]}
								<TrialLine state={trials[x.id]} model={x.id} onstop={stop} />
							{/if}
						</li>
					{/each}
				</ul>
				{#if !saved}
					<details class="more">
						<summary>{s.serverMore}</summary>
						<label class="field narrow">
							<span>{s.atOnce}</span>
							<input
								type="number"
								min="1"
								max={MOST_AT_ONCE}
								step="1"
								bind:value={atOnce}
								disabled={locked}
							/>
							<small>{s.atOnceHint}</small>
						</label>
					</details>
				{/if}
			{/if}
			{#if at.dialect === 'ollama' && at.this_computer && !saved}
				<OllamaDownload
					address={at.address}
					present={at.models.map((x) => x.id)}
					disabled={running}
					onpulled={pulled}
					onbusy={(b) => (downloading = b)}
				/>
			{/if}
			{#if apart.length > 0 && !saved}
				<h4>{s.apartTitle}</h4>
				<p class="muted small">{s.apartHint}</p>
				<ul class="models apart">
					{#each apart as x (x.id)}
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
			{#if error}<p class="err small" role="alert">{error}</p>{/if}
			{#if saved}
				<p class="ok small" role="status">{s.saved(saved.name)}</p>
				<div class="row">
					<button type="button" class="btn primary" onclick={onclose}>{s.done}</button>
				</div>
			{:else}
				<div class="row">
					<button
						type="button"
						class="btn primary"
						disabled={busy || chosen.length === 0}
						onclick={tryAndAdd}
					>
						{toTry.length > 0 || chosen.length === 0
							? start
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
	.row {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-3);
		align-items: center;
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
	.limits {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: var(--space-3);
		margin-top: var(--space-3);
	}
	.limits .wide {
		grid-column: 1 / -1;
	}
	.more > .field {
		margin-top: var(--space-3);
	}
	.narrow {
		max-width: 18rem;
	}
	@media (max-width: 560px) {
		.limits {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
