<script lang="ts">
	// Settings › Ollama and other servers: the researcher's own servers, each with where it is, whether it
	// holds a key, and its models with what each is offered for and the day it was tried; a model
	// tried again after it was updated on the server; a server changed or removed; and the form
	// that adds one. Until a server is added, two sentences say what this is for. As the list
	// opens, each server that may be asked in passing (one that can tell, on this computer or its
	// network: never one that would be woken, and paid for) is asked quietly what it holds now,
	// and a model whose digest is no longer its trial's is said to have changed, with Try again to
	// try the model there now. A model Try again leaves out is said under the list, with what its
	// trial found.
	import { onMount } from 'svelte';
	import TermLink from './TermLink.svelte';
	import type { ModelTrial } from '#lib/bindings/ModelTrial.js';
	import type { OwnModel } from '#lib/bindings/OwnModel.js';
	import type { OwnServer } from '#lib/bindings/OwnServer.js';
	import { ownOf } from '#lib/catalogText.js';
	import { ask } from '#lib/dialogs.js';
	import { describeError, isAppError } from '#lib/errors.js';
	import { guideUrl } from '#lib/guide.js';
	import { formatDay, messages } from '#lib/i18n/index.js';
	import type { FoundServerModel } from '#lib/bindings/FoundServerModel.js';
	import {
		changedOnServer,
		didSomething,
		draftOfSaved,
		offeredFor,
		trialModel
	} from '#lib/servers.js';
	import { app, refreshKeys, serversChanged } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { api } from '#lib/tauri.js';
	import type { OllamaHere } from '#lib/bindings/OllamaHere.js';
	import ExternalLink from './ExternalLink.svelte';
	import OllamaFound from './OllamaFound.svelte';
	import ServerForm from './ServerForm.svelte';
	import TrialLine, { type TrialState } from './TrialLine.svelte';

	const m = messages();
	const s = m.servers;

	let servers = $state<OwnServer[]>([]);
	let loaded = $state(false);
	/** The form: a server added (`'new'`), or the id of the server changed. */
	let form = $state<string | null>(null);
	/** A model tried again from the list, by server and model. */
	let again = $state<Record<string, TrialState>>({});
	const againKey = (server: OwnServer, model: OwnModel) => JSON.stringify([server.id, model.id]);

	/** What each server holds now, by server id, as it last answered: when the list opened, or a
	 *  model was tried again. */
	let now = $state<Record<string, FoundServerModel[]>>({});
	/** A model tried again that had changed on the server since its trial before, by `againKey`. */
	let wasChanged = $state<Record<string, boolean>>({});
	/** Models Try again left out, by server id, with the trial that did: said under the list,
	 *  since the model's own line is gone (#372). */
	let leftOut = $state<Record<string, { model: string; result: ModelTrial }[]>>({});

	/** Ollama answering on this computer and not added yet (#374), and whether the shell said. */
	let here = $state<OllamaHere | null>(null);
	let hereAsked = $state(false);
	/** The form's name and address, filled from Ollama found here. */
	let prefill = $state<{ name: string; address: string } | null>(null);

	/** Asks once whether Ollama answers at its usual address on this computer. */
	function askHere() {
		void api
			.ollamaHere()
			.then((found) => (here = found))
			.catch(() => (here = null))
			.finally(() => (hereAsked = true));
	}

	async function reread() {
		try {
			servers = await api.listServers();
		} catch (e) {
			toast(describeError(e, m), { kind: 'error' });
		} finally {
			loaded = true;
		}
	}

	/** Asks each server that may be asked in passing what it holds now, quietly: one that does
	 *  not answer shows nothing new. A model whose digest is not its trial's is then said to have
	 *  changed. */
	function lookAgain() {
		for (const server of servers) {
			if (!ownOf(app.catalog, server.id)?.asked_in_passing) continue;
			void api
				.findServer(server.address, null, server.id, server.key, server.another_computer)
				.then((found) => {
					now[server.id] = found.models;
				})
				.catch(() => undefined);
		}
	}

	/** The model under this name on the server is not the one tried. */
	const changedNow = (server: OwnServer, model: OwnModel) =>
		changedOnServer(
			model,
			now[server.id]?.find((x) => x.id === model.id)
		);

	onMount(async () => {
		askHere();
		await reread();
		lookAgain();
	});

	// The servers changed by a command `kalamu-cli` handed to the app: listed again. The
	// catalogue is read again on the app's own word (`catalog-changed`).
	let seen = serversChanged.times;
	$effect(() => {
		if (serversChanged.times === seen) return;
		seen = serversChanged.times;
		// What they answered before may be older than the trials now saved.
		now = {};
		void reread().then(lookAgain);
	});

	/** A server saved or removed: the list, and the catalogue every picker reads, read again. */
	async function changed() {
		await reread();
		askHere();
		await Promise.all([
			refreshKeys().catch(() => undefined),
			(async () => {
				app.catalog = await api.getCatalog();
				app.rules = await api.taskRules();
			})().catch(() => undefined)
		]);
		lookAgain();
	}

	/** Host and port, as the address shows them. */
	function hostOf(address: string): string {
		try {
			return new URL(address).host;
		} catch {
			return address;
		}
	}

	async function remove(server: OwnServer) {
		const agreed = await ask(s.removeAsk(server.name), { ok: s.remove, cancel: m.common.cancel });
		if (!agreed) return;
		try {
			await api.removeServer(server.id);
			toast(s.removed(server.name));
		} catch (e) {
			toast(describeError(e, m), { kind: 'error' });
		}
		await changed();
	}

	/** Tries a model again as the server has it now, then saves what it showed: a model that
	 *  now does neither is left out; one that did not answer keeps its earlier trial. */
	async function tryAgain(server: OwnServer, model: OwnModel) {
		const at = againKey(server, model);
		const trial = crypto.randomUUID();
		again[at] = { stage: 'trying', trial };
		wasChanged[at] = false;
		try {
			// Under the trial's name: Stop ends the search too, long when the server has to start.
			const found = await api.findServer(
				server.address,
				null,
				server.id,
				server.key,
				server.another_computer,
				trial
			);
			now[server.id] = found.models;
			const there = found.models.find((x) => x.id === model.id);
			if (!there) {
				again[at] = { stage: 'failed', error: s.gone(model.id) };
				return;
			}
			const result = await api.tryServerModel(
				trial,
				{
					id: server.id,
					name: server.name,
					address: server.address,
					dialect: server.dialect,
					asks_key: server.key
				},
				trialModel(there),
				null
			);
			wasChanged[at] = changedOnServer(model, there);
			again[at] = { stage: 'done', result };
			if (result.failure) return;
			await api.saveServer(draftOfSaved(server, didSomething(result) ? [] : [model.id]), null);
			if (!didSomething(result)) {
				leftOut[server.id] = [
					...(leftOut[server.id] ?? []).filter((x) => x.model !== model.id),
					{ model: model.id, result }
				];
			}
			await changed();
		} catch (e) {
			again[at] =
				isAppError(e) && (e.id === 'server.trial_stopped' || e.id === 'server.search_stopped')
					? { stage: 'stopped' }
					: { stage: 'failed', error: describeError(e, m) };
		}
	}

	function stop(trial: string) {
		void api.cancelServerTrial(trial).catch(() => undefined);
	}

	/** The names of the servers saved, but the one being changed: a server may not take one. */
	const namesBut = (id: string | null) => servers.filter((x) => x.id !== id).map((x) => x.name);

	const busy = (server: OwnServer) =>
		server.models.some((model) => again[againKey(server, model)]?.stage === 'trying');
</script>

<section class="card block" aria-labelledby="servers-title">
	<h2 id="servers-title">{s.title}<TermLink term="ownServer" /></h2>
	<p class="muted small intro">
		{s.intro}
		<ExternalLink href={guideUrl('other-servers')}>{s.guide}</ExternalLink>
	</p>

	{#if loaded && servers.length === 0 && form === null}
		<p class="small">{s.empty}</p>
	{/if}

	{#if form === null}
		<OllamaFound
			{here}
			asked={hereAsked && loaded}
			empty={servers.length === 0}
			onadd={(name, address) => {
				prefill = { name, address };
				form = 'new';
			}}
		/>
	{/if}

	{#if servers.length > 0}
		<h3 class="list-title">{s.listTitle}</h3>
		<ul class="servers">
			{#each servers as server (server.id)}
				{#if form === server.id}
					<li>
						<ServerForm
							editing={server}
							others={namesBut(server.id)}
							onsaved={() => {
								// Its models may have been tried again since it last answered here.
								delete now[server.id];
								void changed();
							}}
							onclose={() => (form = null)}
						/>
					</li>
				{:else}
					{const own = $derived(ownOf(app.catalog, server.id))}
					<li class="server" aria-labelledby="server-{server.id}">
						<div class="head">
							<h4 id="server-{server.id}">{server.name}</h4>
							{#if own}
								<span class="chip">
									{own.this_computer
										? s.onThisComputer
										: own.another_computer
											? s.onAnotherComputer
											: s.onNetwork}
								</span>
							{/if}
							{#if server.key}<span class="chip ok">{s.keySaved}</span>{/if}
						</div>
						<p class="muted small mono host">{hostOf(server.address)}</p>
						<ul class="models">
							{#each server.models as model (model.id)}
								{const state = $derived(again[againKey(server, model)])}
								<li class="model">
									<div class="line">
										<span class="mono id">{model.id}</span>
										<button
											type="button"
											class="btn sm ghost"
											aria-label={s.tryAgainLabel(model.id)}
											disabled={busy(server) || form !== null}
											onclick={() => void tryAgain(server, model)}
										>
											{s.tryAgain}
										</button>
									</div>
									<p class="muted small">
										{s.offeredFor(offeredFor(m, model))}{model.tried_at
											? ` · ${s.triedOn(formatDay(model.tried_at))}`
											: ''}
									</p>
									{#if changedNow(server, model) && state?.stage !== 'trying' && state?.stage !== 'done'}
										<p class="notice" role="note">
											{s.changedList(model.tried_at ? formatDay(model.tried_at) : null)}
										</p>
									{/if}
									{#if state?.stage === 'done' && wasChanged[againKey(server, model)]}
										<p class="small">{s.wasChanged}</p>
									{/if}
									{#if state}
										<TrialLine {state} model={model.id} onstop={stop} />
									{/if}
								</li>
							{/each}
						</ul>
						{#each leftOut[server.id] ?? [] as gone (gone.model)}
							<div class="left-out">
								<p class="small">{s.removedAfterTrial(gone.model)}</p>
								<TrialLine
									state={{ stage: 'done', result: gone.result }}
									model={gone.model}
									onstop={stop}
								/>
							</div>
						{/each}
						<div class="actions">
							<button
								type="button"
								class="btn sm"
								disabled={form !== null || busy(server)}
								onclick={() => (form = server.id)}
							>
								{s.edit}
							</button>
							<button
								type="button"
								class="btn sm ghost danger"
								disabled={form !== null || busy(server)}
								onclick={() => void remove(server)}
							>
								{s.remove}
							</button>
						</div>
					</li>
				{/if}
			{/each}
		</ul>
	{/if}

	{#if form === 'new'}
		<ServerForm
			{prefill}
			others={namesBut(null)}
			onsaved={() => void changed()}
			onclose={() => {
				form = null;
				prefill = null;
			}}
		/>
	{:else if form === null}
		<div>
			<button
				type="button"
				class={['btn', { primary: servers.length === 0 && here === null }]}
				id="servers-add"
				onclick={() => {
					prefill = null;
					form = 'new';
				}}
			>
				{s.add}
			</button>
		</div>
	{/if}
</section>

<style>
	.block {
		padding: var(--space-4) 0 var(--space-5);
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
	}
	.block > p {
		margin: 0;
	}
	.small {
		font-size: var(--type-sm);
	}
	.intro {
		max-width: 44rem;
	}
	.list-title {
		margin: var(--space-2) 0 0;
		font-size: var(--type-md);
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	.servers {
		display: grid;
	}
	.server {
		display: grid;
		gap: var(--space-2);
		padding: var(--space-4) 0;
		border-top: 1px solid var(--line);
		min-width: 0;
	}
	.server p {
		margin: 0;
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: var(--space-2);
	}
	h4 {
		margin: 0;
		font-size: var(--type-md);
		font-weight: 600;
		overflow-wrap: anywhere;
	}
	.host {
		overflow-wrap: anywhere;
	}
	.left-out {
		display: grid;
		gap: var(--space-1);
		max-width: 44rem;
	}
	.models {
		display: grid;
		gap: var(--space-1);
		max-width: 44rem;
		padding-left: var(--space-3);
		border-left: 2px solid var(--line);
	}
	.model {
		display: grid;
		gap: var(--space-1);
		padding: var(--space-2) 0;
		min-width: 0;
	}
	.model p {
		margin: 0;
	}
	.line {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: var(--space-2) var(--space-3);
		min-width: 0;
	}
	/* A model's name on the server can be long: it wraps anywhere. */
	.id {
		min-width: 0;
		overflow-wrap: anywhere;
		color: var(--text-bright);
		font-weight: 500;
	}
	.line .btn {
		flex: none;
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
		margin-top: var(--space-1);
	}
</style>
