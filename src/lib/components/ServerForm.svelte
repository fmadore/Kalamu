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
		MEMORY_GB,
		memoryProblem,
		typedHere,
		foundWords,
		sizeWords,
		hostOf,
		keptModel,
		keptOnConnect,
		limitsProblem,
		modelDraft,
		MOST_AT_ONCE,
		nameTaken,
		sameAddress,
		serverDraft,
		sideProblem,
		tickAll,
		trialModel,
		typedUnencrypted,
		unencrypted,
		type ModelChoices
	} from '#lib/servers.js';
	import { api } from '#lib/tauri.js';
	import ModelLimits from './ModelLimits.svelte';
	import OllamaDownload from './OllamaDownload.svelte';
	import TrialLine, { type TrialState } from './TrialLine.svelte';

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

	// svelte-ignore state_referenced_locally
	const start = editing;
	// svelte-ignore state_referenced_locally
	const filled = start ? null : prefill;
	let name = $state(start?.name ?? filled?.name ?? '');
	let address = $state(start?.address ?? filled?.address ?? '');
	let asksKey = $state(start?.key ?? false);
	let anotherComputer = $state(start?.another_computer ?? false);
	let memoryGb = $state<number | null>(start?.memory_gb ?? null);
	let memoryField = $state<HTMLInputElement | null>(null);
	let key = $state('');

	let found = $state<FoundServer | null>(null);
	let connecting = $state(false);
	let connectError = $state<string | null>(null);
	/** The key asked for and left empty, said at the field (#388); the shell refuses it too. */
	let keyError = $state<string | null>(null);
	let keyField = $state<HTMLInputElement | null>(null);
	/** The name left empty or another server's, said at the field; the shell refuses both too. */
	let nameError = $state<string | null>(null);
	let nameField = $state<HTMLInputElement | null>(null);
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
	/** An address on this computer by its host: only there does the box mean something. */
	const here = $derived(typedHere(address));
	/** The box as the shell is told it: never for an address on the network. */
	const leadsElsewhere = $derived(here && anotherComputer);
	/** The memory typed, as saving would take it; none while it is refused. */
	const memoryTyped = $derived(
		leadsElsewhere && typeof memoryGb === 'number' && !memoryProblem(memoryGb) ? memoryGb : null
	);
	const memoryRefused = $derived(leadsElsewhere && memoryProblem(memoryGb));

	/** The key typed, sent only while the server is said to ask for one. */
	const typedKey = () => (asksKey && key.trim() ? key.trim() : null);
	const chosen = $derived(found?.models.filter((x) => ticked[x.id] && forWork(x)) ?? []);
	/** Models ticked that must be tried: those without a stored trial that still holds. */
	const toTry = $derived(found ? chosen.filter((x) => !keptModel(start, found!, x.id)) : []);

	/** What the server answered last, kept while typing in the address hides it: connecting again
	 *  keeps the ticks, choices and trials that still hold (`keptOnConnect`). */
	let lastFound: FoundServer | null = null;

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
		const before = lastFound ? { found: lastFound, ticked, choices, trials } : null;
		found = null;
		try {
			const answer = await api.findServer(
				address,
				typedKey(),
				start?.id ?? null,
				asksKey,
				leadsElsewhere
			);
			const kept = keptOnConnect(before, answer, choiceOf);
			ticked = kept.ticked;
			choices = kept.choices;
			trials = kept.trials;
			found = answer;
			lastFound = answer;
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
				answer = await api.findServer(
					address,
					typedKey(),
					start?.id ?? null,
					asksKey,
					leadsElsewhere
				);
			} catch (e) {
				connectError = describeError(e, m);
				return;
			}
			for (const x of answer.models) choices[x.id] ??= choiceOf(x);
			found = answer;
			lastFound = answer;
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

	/** The box changed: where the server is, as found, no longer stands; asked again, what was
	 *  ticked and chosen kept. */
	function boxChanged() {
		if (found !== null && !busy) void connect();
	}

	/** The address changed: what was found there no longer stands. What was ticked and chosen is
	 *  kept for the next Connect, which keeps what still holds there. */
	function addressChanged() {
		found = null;
		connectError = null;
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

	/** Whether `x` is already saved as a speech-only model: no text token limits or picture side
	 *  apply. Multimodal models that also report `audio: true` (such as Gemma 4 on `llama-server`)
	 *  still keep their text and image limits. */
	function isAudioOnly(x: FoundServerModel): boolean {
		const own = start?.models.find((o) => o.id === x.id);
		return own !== undefined && own.transcribes_audio && !own.reads_pages && !own.fills_forms;
	}

	/** The first model ticked whose limits, as typed, saving would refuse: its *More choices*
	 *  opened and the field at fault focused, its sentence already under the two fields. The shell
	 *  checks again on saving. */
	async function limitsRefused(): Promise<boolean> {
		const faulty = chosen.find((x) => {
			if (isAudioOnly(x)) return false;
			return embedsOnly(x)
				? embedContextProblem(choices[x.id])
				: limitsProblem(choices[x.id]) !== null || sideProblem(choices[x.id]);
		});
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
		nameError = null;
		if (!name.trim()) {
			refuseName({ id: 'server.no_name' });
			return;
		}
		// Before any trial, which can take minutes: the shell would refuse it on saving.
		if (nameTaken(name, others)) {
			refuseName({ id: 'server.same_name', params: { name: name.trim() } });
			return;
		}
		if (await limitsRefused()) return;
		if (memoryRefused) {
			memoryField?.focus();
			return;
		}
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
					anotherComputer: leadsElsewhere,
					memoryGb: memoryTyped,
					models: keep.map((x) => modelDraft(x.id, choices[x.id]))
				}),
				typedKey()
			);
			onsaved(saved);
		} catch (e) {
			if (isAppError(e) && (e.id === 'server.same_name' || e.id === 'server.no_name'))
				refuseName(e);
			else error = describeError(e, m);
		} finally {
			running = false;
		}
	}

	/** A name saving refuses, said at the name field, which is focused. */
	function refuseName(e: unknown) {
		nameError = describeError(e, m);
		nameField?.focus();
	}

	function stop(trial: string) {
		void api.cancelServerTrial(trial).catch(() => undefined);
	}

	/** The models that may be tried, and those the server says write no answer, shown apart. */
	const offered = $derived(found?.models.filter((x) => x.apart === null) ?? []);
	const apart = $derived(found?.models.filter((x) => x.apart !== null) ?? []);
	const locked = $derived(connecting || busy || saved !== null);
	/** The models that may be ticked, and how many are: for *Select all the models*. */
	const tickable = $derived(offered.filter(forWork));
	const tickedCount = $derived(tickable.filter((x) => ticked[x.id]).length);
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
				<input
					type="text"
					bind:value={name}
					bind:this={nameField}
					autocomplete="off"
					disabled={locked}
					aria-invalid={nameError !== null || undefined}
					aria-describedby={nameError ? `${id}-name-error` : undefined}
					oninput={() => (nameError = null)}
				/>
				{#if nameError}
					<small class="err" id="{id}-name-error" role="alert">{nameError}</small>
				{/if}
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
			{#if here}
				<label class="inline">
					<input
						type="checkbox"
						bind:checked={anotherComputer}
						disabled={locked}
						aria-describedby="{id}-elsewhere-hint"
						onchange={boxChanged}
					/>
					{s.anotherComputer}
				</label>
				<small class="muted small hint" id="{id}-elsewhere-hint">{s.anotherComputerHint}</small>
				{#if anotherComputer}
					<label class="field narrow">
						<span>{s.memory}</span>
						<input
							type="number"
							min={MEMORY_GB.least}
							max={MEMORY_GB.most}
							step="1"
							bind:value={memoryGb}
							bind:this={memoryField}
							disabled={locked}
							aria-invalid={memoryRefused || undefined}
							aria-describedby="{id}-memory-hint"
						/>
						{#if memoryRefused}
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
				{#if !saved}
					<p class="muted small">{s.modelsHint}</p>
					{#if tickable.length > 1}
						<label class="inline">
							<input
								type="checkbox"
								checked={tickedCount === tickable.length}
								indeterminate={tickedCount > 0 && tickedCount < tickable.length}
								disabled={locked}
								onchange={() => (ticked = tickAll(offered, ticked))}
							/>
							{s.selectAll}
						</label>
					{/if}
				{/if}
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
							{#if ticked[x.id] && x.elsewhere === null && !saved && !isAudioOnly(x)}
								<ModelLimits
									prefix="{id}-{x.id}"
									model={x}
									{locked}
									bind:choice={choices[x.id]}
									bind:open={moreOpen[x.id]}
								/>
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
							<small>{s.atOnceHint(String(MOST_AT_ONCE))}</small>
						</label>
					</details>
				{/if}
			{/if}
			{#if at.dialect === 'ollama' && at.address_here && !saved}
				<OllamaDownload
					address={at.address}
					anotherComputer={at.another_computer}
					memoryGb={memoryTyped}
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
