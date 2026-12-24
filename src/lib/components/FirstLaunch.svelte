<script lang="ts">
	// First-launch welcome shown while no API key is saved and no offline model is installed.
	// Starts from the researcher's material (recording, scan, existing text, or supported YouTube
	// link) and surfaces compatible local (from A5's task index) and online routes with actual
	// download sizes where known, data destinations, and cost caveats. Never makes external calls
	// or starts downloads on its own.
	import { tick } from 'svelte';
	import type { Task } from '#lib/bindings/Task.js';
	import { providerName } from '#lib/catalogText.js';
	import { guideUrl } from '#lib/guide.js';
	import { listNames, messages } from '#lib/i18n/index.js';
	import { api } from '#lib/tauri.js';
	import { sayFailure } from '#lib/toast.svelte.js';
	import {
		buildTaskIndex,
		type OfflineTaskKey,
		type SuggestedLimit,
		type SuggestedSize
	} from '#lib/offlineIndex.js';
	import { app } from '#lib/state.svelte.js';
	import { YOUTUBE_LINK } from '#lib/youtube.js';
	import ExternalLink from './ExternalLink.svelte';
	import Icon from './Icon.svelte';

	type FirstLaunchIntent = 'recording' | 'scan' | 'text' | 'youtube';
	type LocalIntent = Exclude<FirstLaunchIntent, 'youtube'>;

	interface IntentSpec {
		id: FirstLaunchIntent;
		icon: 'audio_transcription' | 'text_extraction' | 'analysis' | 'link';
		offlineTask: OfflineTaskKey | null;
		onlineTask: Task;
		onlineInput?: string[];
	}

	const INTENTS: readonly IntentSpec[] = [
		{
			id: 'recording',
			icon: 'audio_transcription',
			offlineTask: 'audio_transcription',
			onlineTask: 'audio_transcription'
		},
		{
			id: 'scan',
			icon: 'text_extraction',
			offlineTask: 'text_extraction',
			onlineTask: 'text_extraction'
		},
		{
			id: 'text',
			icon: 'analysis',
			offlineTask: 'analysis',
			onlineTask: 'analysis'
		},
		{
			id: 'youtube',
			icon: 'link',
			offlineTask: null,
			onlineTask: 'audio_transcription',
			onlineInput: [YOUTUBE_LINK]
		}
	];

	let {
		onoffline,
		onkeys,
		onsettings
	}: {
		/** Opens Settings › Offline models, jumping to the selected intent's task section. */
		onoffline: (task?: OfflineTaskKey) => void;
		/** Opens Settings › API keys with key forms exposed for the compatible providers. */
		onkeys: (providerIds?: string[]) => void;
		/** Goes straight to the Settings tabs without exposing key forms. */
		onsettings: () => void;
	} = $props();

	const m = messages();
	const w = m.settings.welcome;
	const numberFormat = new Intl.NumberFormat(m.locale.tag);

	let intent = $state<FirstLaunchIntent>('recording');
	const current = $derived(INTENTS.find((item) => item.id === intent) ?? INTENTS[0]);

	const taskIndex = $derived(
		app.catalog && app.offline
			? buildTaskIndex(app.catalog, app.offline, null, {
					diarisationName: m.settings.diarisationName,
					embeddingName: m.settings.embeddingName,
					embeddingMediaName: m.settings.embeddingMediaName,
					languageName: (id: string) => id
				})
			: []
	);
	const localEntry = $derived(
		current.offlineTask ? (taskIndex.find((t) => t.key === current.offlineTask) ?? null) : null
	);
	const suggested = $derived(localEntry?.suggested ?? null);

	// Ask the same local catalogue as New job. A slower response for an earlier
	// choice must never offer that choice's providers for the current material.
	let offered = $state<string[] | null>(null);
	$effect(() => {
		const { onlineTask, onlineInput } = current;
		if (!app.catalog) return;
		let cancelled = false;
		offered = null;
		void api
			.taskChoices({
				task: onlineTask,
				sources: [],
				needs: onlineInput ?? [],
				kept_here: false,
				used: []
			})
			.then((choices) => {
				if (!cancelled) offered = choices.providers;
			})
			.catch((error) => {
				if (!cancelled) {
					offered = [];
					sayFailure(error);
				}
			});
		return () => {
			cancelled = true;
		};
	});
	const compatibleOnline = $derived(
		app.catalog?.providers.filter((p) => !p.local && !p.own && offered?.includes(p.id)) ?? []
	);
	const onlineNames = $derived(compatibleOnline.map((p) => providerName(p)));

	function formatKnownSize(size: SuggestedSize | null): string | null {
		if (!size) return null;
		if (size.kind === 'bytes') return size.bytes > 0 ? m.settings.size(size.bytes) : null;
		if (size.minBytes > 0 && size.maxBytes > 0) {
			return m.offlineIndex.sizeRange(
				m.settings.size(size.minBytes),
				m.settings.size(size.maxBytes)
			);
		}
		return null;
	}

	function formatLimit(limit: SuggestedLimit): string {
		const l = m.offlineIndex.limits;
		switch (limit.kind) {
			case 'languages':
				return l.languages(limit.count);
			case 'multilingual':
				return l.multilingual;
			case 'max_words':
				return l.maxWords(numberFormat.format(limit.words));
			case 'max_chars':
				return l.maxChars(numberFormat.format(limit.chars));
			case 'max_questions':
				return l.maxQuestions(limit.count);
			case 'max_audio_minutes':
				return l.maxAudioMinutes(limit.minutes);
			case 'max_pages':
				return l.maxPages(limit.pages);
			case 'no_pdf':
				return l.noPdf;
			case 'no_language_detect':
				return l.noLanguageDetect;
			case 'licence':
				return l.licence(limit.name);
			case 'blocked_cpu':
				return l.blockedCpu(limit.missing.join(', '));
			case 'blocked_engine':
				return l.blockedEngine;
		}
	}

	const suggestedSize = $derived(formatKnownSize(suggested?.size ?? null));
	const blockingLimits = $derived(
		(suggested?.limits ?? []).filter((l) => l.kind === 'blocked_cpu' || l.kind === 'blocked_engine')
	);
	const infoLimits = $derived(
		(suggested?.limits ?? []).filter((l) => l.kind !== 'blocked_cpu' && l.kind !== 'blocked_engine')
	);

	function onIntentKey(event: KeyboardEvent, index: number) {
		const next =
			event.key === 'ArrowRight'
				? INTENTS[(index + 1) % INTENTS.length]
				: event.key === 'ArrowLeft'
					? INTENTS[(index + INTENTS.length - 1) % INTENTS.length]
					: event.key === 'Home'
						? INTENTS[0]
						: event.key === 'End'
							? INTENTS[INTENTS.length - 1]
							: null;
		if (!next) return;
		event.preventDefault();
		intent = next.id;
		document.getElementById(`welcome-intent-${next.id}`)?.focus();
	}

	async function switchToRecording() {
		intent = 'recording';
		await tick();
		document.getElementById('welcome-intent-recording')?.focus();
	}
</script>

<section class="welcome" aria-labelledby="welcome-title">
	<div class="welcome-head">
		<h2 id="welcome-title" tabindex="-1">{m.settings.welcomeTitle}</h2>
		<p class="muted small">{m.settings.welcomeLede}</p>
	</div>

	<div class="intent-block">
		<span class="label" id="welcome-intent-label">{w.startWith}</span>
		<div class="intents" role="group" aria-labelledby="welcome-intent-label">
			{#each INTENTS as item, i (item.id)}
				<button
					type="button"
					id="welcome-intent-{item.id}"
					class="intent-btn"
					aria-pressed={intent === item.id}
					onclick={() => (intent = item.id)}
					onkeydown={(e) => onIntentKey(e, i)}
				>
					<Icon name={item.icon} size={15} />
					<span>{w.intents[item.id]}</span>
				</button>
			{/each}
		</div>
		<p class="muted small">{w.formats[intent]}</p>
	</div>

	<div class="routes">
		<div class="route">
			<h3 class="route-title">
				<Icon name="laptop" size={15} />
				<span>{w.localTitle}</span>
			</h3>

			{#if current.offlineTask}
				{const localIntent = $derived(intent as LocalIntent)}
				{#if suggested}
					<div class="route-model">
						<span class="muted small">{m.offlineIndex.suggested}{m.common.colon}</span>
						<strong class="small">{suggested.name}</strong>
						{#if suggestedSize}
							<span class="mono muted small num">{suggestedSize}</span>
						{/if}
						{#if suggested.state === 'downloading'}
							<span class="chip">{m.settings.modelDownloading(suggested.percent)}</span>
						{:else if suggested.state === 'interrupted'}
							<span class="chip warn">{m.settings.modelStopped(suggested.percent)}</span>
						{/if}
					</div>
					{#if infoLimits.length > 0}
						<p class="specs muted num">{infoLimits.map(formatLimit).join(' · ')}</p>
					{/if}
					{#if blockingLimits.length > 0}
						<p class="warn-note small">{blockingLimits.map(formatLimit).join(' · ')}</p>
					{/if}
				{/if}

				<dl class="facts small">
					<dt>{w.filesLabel}</dt>
					<dd>{w.localDestination}</dd>
					<dt>{w.costLabel}</dt>
					<dd>{w.localCost}</dd>
					<dt>{w.caveatLabel}</dt>
					<dd>{w.localCaveats[localIntent]}</dd>
				</dl>

				<div class="route-action">
					<button
						type="button"
						class="btn"
						onclick={() => onoffline(current.offlineTask ?? undefined)}
					>
						{m.settings.welcomeOffline}
					</button>
				</div>
			{:else}
				<p class="small">{w.localUnavailableYoutube}</p>
				<p class="muted small">{w.localYoutubeHint}</p>
				<div class="route-action">
					<button type="button" class="btn sm" onclick={() => void switchToRecording()}>
						{w.switchToRecording}
					</button>
				</div>
			{/if}
		</div>

		<div class="route">
			<h3 class="route-title">
				<Icon name="cloud" size={15} />
				<span>{w.onlineTitle}</span>
			</h3>

			{#if onlineNames.length > 0}
				<p class="small">
					<strong>{w.onlineProviders(listNames(onlineNames), onlineNames.length)}</strong>
				</p>
			{/if}

			<dl class="facts small">
				<dt>{w.filesLabel}</dt>
				<dd>{intent === 'youtube' ? w.onlineDestinationYoutube : w.onlineDestination}</dd>
				<dt>{w.costLabel}</dt>
				<dd>{intent === 'youtube' ? w.onlineCostYoutube : w.onlineCost}</dd>
				<dt>{w.caveatLabel}</dt>
				<dd>
					{intent === 'youtube' ? w.onlineCaveatYoutube : w.onlineCaveats[intent]}
				</dd>
			</dl>

			<div class="route-action">
				<button
					type="button"
					class="btn"
					disabled={offered === null}
					onclick={() => onkeys(compatibleOnline.map((p) => p.id))}
				>
					{m.settings.welcomeKey}
				</button>
			</div>
		</div>
	</div>

	<div class="welcome-foot">
		<p class="small muted">
			{m.settings.welcomeGuide}
			<ExternalLink href={guideUrl()}>{m.shell.guideLink}</ExternalLink>
		</p>
		<button type="button" class="btn sm ghost" onclick={onsettings}>
			{w.openSettings}
		</button>
	</div>
</section>

<style>
	.welcome {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-4);
		max-width: 60rem;
		min-width: 0;
	}
	.welcome-head {
		display: grid;
		gap: var(--space-1);
		min-width: 0;
	}
	.intent-block {
		display: grid;
		gap: var(--space-2);
		min-width: 0;
	}
	.intents {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 9.5rem), 1fr));
		gap: var(--space-2);
		min-width: 0;
	}
	.intent-btn {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		min-height: var(--control-md);
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--control-line);
		border-radius: var(--radius-control);
		background: var(--surface-1);
		color: var(--text-body);
		font-size: var(--type-sm);
		font-weight: 500;
		text-align: left;
		white-space: normal;
		overflow-wrap: anywhere;
		cursor: pointer;
		min-width: 0;
		transition:
			background-color 120ms ease-out,
			border-color 120ms ease-out;
	}
	.intent-btn:hover {
		border-color: var(--control-line-hover);
		background: var(--surface-2);
		color: var(--text-bright);
	}
	.intent-btn[aria-pressed='true'] {
		background: var(--surface-2);
		border-color: var(--ink);
		box-shadow: inset 0 0 0 1px var(--ink);
		color: var(--text-bright);
		font-weight: 600;
	}
	.routes {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 17rem), 1fr));
		gap: var(--space-4) var(--space-5);
		min-width: 0;
	}
	.route {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
		padding-top: var(--space-3);
		border-top: 1px solid var(--line);
		min-width: 0;
	}
	.route-title {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--type-md);
	}
	.route-model {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: var(--space-1) var(--space-2);
		min-width: 0;
	}
	.specs {
		font-size: var(--type-xs);
		overflow-wrap: anywhere;
	}
	.warn-note {
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--warn-border);
		border-radius: var(--radius-control);
		background: var(--warn-wash);
		color: var(--warn-text);
	}
	.facts {
		display: grid;
		grid-template-columns: max-content minmax(0, 1fr);
		gap: var(--space-1) var(--space-3);
		margin: var(--space-1) 0 0;
		min-width: 0;
	}
	.facts dt {
		color: var(--text-muted);
		font-weight: 500;
	}
	.facts dd {
		margin: 0;
		color: var(--text-body);
		min-width: 0;
		overflow-wrap: anywhere;
	}
	.route-action {
		margin-top: auto;
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
		padding-top: var(--space-2);
	}
	.route-action .btn,
	.welcome-foot .btn {
		white-space: normal;
		text-align: left;
	}
	.welcome-foot {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-2) var(--space-4);
		padding-top: var(--space-3);
		border-top: 1px solid var(--line);
		min-width: 0;
	}
	.small {
		font-size: var(--type-sm);
	}
	@media (max-width: 480px) {
		.facts {
			grid-template-columns: minmax(0, 1fr);
			gap: 0.125rem;
		}
		.facts dt {
			margin-top: var(--space-1);
		}
		.facts dt:first-child {
			margin-top: 0;
		}
	}
	@media (forced-colors: active) {
		.intent-btn[aria-pressed='true'] {
			box-shadow: none;
			outline: 2px solid Highlight;
			outline-offset: -2px;
		}
	}
</style>
