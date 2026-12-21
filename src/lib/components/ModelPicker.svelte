<script lang="ts">
	// A set-up's provider and model. Listed by provider, a provider field chooses whose models the
	// model menu lists, under their tiers; listed by tier, one model menu lists every provider's,
	// the most capable first, each named with its provider, and choosing one chooses its provider
	// too. A provider without a key is offered but cannot be chosen, either way. A server of the
	// researcher's own is a provider like the others, under its name; its models, which no tier
	// describes, are listed under a heading of their own, each saying what serves it and where.
	// An offline model not yet downloaded says so after its name (#379), as Rust's `task_choices`
	// said of it (`choices.cannot_run`).
	import type { Catalog } from '#lib/bindings/Catalog.js';
	import type { ModelInfo } from '#lib/bindings/ModelInfo.js';
	import { modelSummary, ownOf, providerNameOf } from '#lib/catalogText.js';
	import { messages } from '#lib/i18n/index.js';
	import { serverSummary } from '#lib/servers.js';
	import type { TaskChoices } from '#lib/bindings/TaskChoices.js';
	import { hasKey } from '#lib/readiness.js';
	import { toDownload } from '#lib/taskChoices.svelte.js';
	import { acrossProviders, byTier, type ModelGroup, type ModelsBy } from '#lib/tiers.js';
	import ModelMenu from './ModelMenu.svelte';

	let {
		catalog,
		by,
		choices,
		providers,
		models,
		defaultFor,
		provider = $bindable(),
		model = $bindable(),
		suffix = () => ''
	}: {
		catalog: Catalog;
		by: ModelsBy;
		/** What Rust offered, which says of each model whether it can run now. */
		choices: TaskChoices;
		/** The providers offered, in order. */
		providers: string[];
		/** A provider's models for this set-up, in the catalogue's order. */
		models: (provider: string) => ModelInfo[];
		/** The model chosen when the provider is changed. */
		defaultFor: (provider: string) => string;
		provider: string;
		model: string;
		/** What follows a model's name, such as "(preview)". */
		suffix?: (model: ModelInfo) => string;
	} = $props();

	const m = messages();
	/** The provider a set-up names is listed even when it is offered nothing new, so a pipeline
	 * that names it shows its model as it is. */
	const listed = $derived(
		provider && !providers.includes(provider) ? [...providers, provider] : providers
	);
	const all = $derived(listed.flatMap((id) => models(id)));
	const chosen = $derived(all.find((mod) => mod.provider === provider && mod.id === model));
	const headingOf = (group: ModelGroup) =>
		group.tier
			? m.newJob.tiers.group[group.tier]
			: group.key === 'own'
				? m.newJob.tiers.servers
				: m.newJob.tiers.local;
	/** A model's summary; for a server's, which has none, what serves it and where. */
	const summaryOf = (mod: ModelInfo) => {
		const own = ownOf(catalog, mod.provider);
		return own ? serverSummary(m, own) : mod.summary || mod.description ? modelSummary(mod) : '';
	};
	/** A provider's models: a server's under its heading, any other's under their tiers. */
	const groupsOf = (id: string) =>
		ownOf(catalog, id) ? acrossProviders(models(id), catalog.providers) : byTier(models(id));
	/** A model's name in the list: marked when it is not downloaded. Very expensive models are
	 * flagged once chosen by the warning banner under the card rather than in the list itself. */
	const nameOf = (mod: ModelInfo) =>
		`${mod.name}${suffix(mod)}${toDownload(choices, mod.provider, mod.id) ? ` (${m.common.notDownloaded})` : ''}`;
	const isLocal = (mod: ModelInfo) =>
		catalog.providers.some((p) => p.id === mod.provider && p.local);
</script>

{#if by === 'provider'}
	<label class="field">
		<span>{m.newJob.provider}</span>
		<select
			bind:value={provider}
			title={providerNameOf(catalog, provider)}
			onchange={() => (model = defaultFor(provider))}
		>
			{#each providers as id (id)}
				<option value={id} disabled={!hasKey(id)}>{providerNameOf(catalog, id)}</option>
			{/each}
		</select>
	</label>
	<ModelMenu
		label={m.newJob.model}
		groups={groupsOf(provider)}
		{chosen}
		{headingOf}
		{nameOf}
		{summaryOf}
		providerName={(mod) => providerNameOf(catalog, mod.provider)}
		onchoose={(mod) => (model = mod.id)}
	/>
{:else}
	<ModelMenu
		label={m.newJob.model}
		groups={acrossProviders(all, catalog.providers)}
		{chosen}
		{headingOf}
		{nameOf}
		{summaryOf}
		providerName={(mod) => providerNameOf(catalog, mod.provider)}
		providerOf={(mod) => (isLocal(mod) ? null : providerNameOf(catalog, mod.provider))}
		unavailable={(mod) =>
			hasKey(mod.provider) ? null : m.newJob.tiers.noKey(providerNameOf(catalog, mod.provider))}
		onchoose={(mod) => {
			provider = mod.provider;
			model = mod.id;
		}}
	/>
{/if}

<style>
	select {
		width: 100%;
		min-width: 0;
	}
</style>
