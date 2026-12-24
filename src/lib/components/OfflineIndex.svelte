<script lang="ts">
	// Top-of-page navigation, download activity (active and interrupted), authoritative per-task
	// suggestions and installed/available/interrupted filters for Settings › Offline models.
	import Icon from './Icon.svelte';
	import ProgressBar from './ProgressBar.svelte';
	import { messages } from '#lib/i18n/index.js';
	import {
		HARDWARE_ANCHOR,
		OLLAMA_ANCHOR,
		type DownloadActivityItem,
		type OfflineFilter,
		type OfflineTaskEntry,
		type OfflineTaskKey,
		type SuggestedLimit,
		type SuggestedModelInfo,
		type SuggestedSize,
		type SuggestedSpeed
	} from '#lib/offlineIndex.js';

	let {
		tasks,
		activeDownloads,
		interruptedDownloads,
		filter = $bindable<OfflineFilter>('all'),
		installedCount,
		interruptedCount,
		hasGraphics = false,
		hasOllama = false,
		allFilterButton = $bindable<HTMLButtonElement | null>(null),
		onjump,
		oncancel
	}: {
		tasks: OfflineTaskEntry[];
		activeDownloads: DownloadActivityItem[];
		interruptedDownloads: DownloadActivityItem[];
		filter?: OfflineFilter;
		installedCount: number;
		interruptedCount: number;
		hasGraphics?: boolean;
		hasOllama?: boolean;
		allFilterButton?: HTMLButtonElement | null;
		onjump: (anchor: string, task?: OfflineTaskKey) => void;
		oncancel: () => void;
	} = $props();

	const m = messages();
	const numberFormat = new Intl.NumberFormat(m.locale.tag);

	function taskIcon(
		key: OfflineTaskKey
	): 'audio_transcription' | 'text_extraction' | 'analysis' | 'quick_decision' | 'map' {
		return key === 'meaning' ? 'map' : key;
	}

	function formatSize(size: SuggestedSize): string {
		if (size.kind === 'bytes') return m.settings.size(size.bytes);
		return m.offlineIndex.sizeRange(m.settings.size(size.minBytes), m.settings.size(size.maxBytes));
	}

	function formatSpeed(speed: SuggestedSpeed): string {
		const graphics = speed.device === 'graphics';
		switch (speed.kind) {
			case 'timed':
				return m.offlineIndex.speedTimed(speed.seconds, graphics);
			case 'untimed':
				return m.offlineIndex.speedUntimed(graphics);
			case 'device':
				return m.offlineIndex.device[speed.device];
		}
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

	function suggestedSpecs(suggested: SuggestedModelInfo): string[] {
		const parts: string[] = [];
		if (suggested.size) parts.push(formatSize(suggested.size));
		if (suggested.speed) parts.push(formatSpeed(suggested.speed));
		for (const limit of suggested.limits) parts.push(formatLimit(limit));
		return parts;
	}

	function statusLabel(suggested: SuggestedModelInfo): string {
		switch (suggested.state) {
			case 'starting':
				return m.settings.modelStarting;
			case 'downloading':
				return m.settings.modelDownloading(suggested.percent);
			case 'installed':
				return suggested.status?.in_use ? m.settings.modelInUse : m.settings.modelInstalled;
			case 'interrupted':
				return m.settings.modelStopped(suggested.percent);
			case 'available':
				return m.settings.modelMissing;
		}
	}
</script>

{#if activeDownloads.length > 0 || interruptedDownloads.length > 0}
	<div class="downloads" role="region" aria-label={m.offlineIndex.downloadsLabel}>
		<div class="downloads-head">
			<span class="label">{m.offlineIndex.downloadsTitle}</span>
			{#if interruptedDownloads.length > 0}
				<span class="chip warn">
					{m.offlineIndex.interruptedCount(interruptedDownloads.length)}
				</span>
			{/if}
		</div>

		{#each activeDownloads as item (item.id)}
			<div class="download-item">
				<div class="download-top">
					<strong id="dl-name-{item.id}">{item.name}</strong>
					<span class="chip">
						{item.state === 'starting'
							? m.settings.modelStarting
							: m.settings.modelDownloading(item.percent)}
					</span>
					<span class="muted small num">
						{#if item.state === 'downloading'}
							{m.offlineIndex.bytesOf(
								m.settings.size(item.receivedBytes),
								m.settings.size(item.totalBytes)
							)}
						{:else}
							{m.settings.size(item.totalBytes)}
						{/if}
					</span>
				</div>
				{#if item.state === 'downloading'}
					<ProgressBar done={item.receivedBytes} total={item.totalBytes} label={item.name} />
				{/if}
				<div class="download-actions">
					{#if item.state === 'downloading'}
						<button
							type="button"
							class="btn sm"
							aria-describedby="dl-name-{item.id}"
							onclick={oncancel}
						>
							{m.settings.cancelDownload}
						</button>
					{/if}
					<button
						type="button"
						class="btn sm ghost"
						aria-label={m.offlineIndex.showInListLabel(item.name)}
						onclick={() => onjump(item.anchor, item.task)}
					>
						{m.offlineIndex.showInList}
					</button>
				</div>
			</div>
		{/each}

		{#each interruptedDownloads as item (item.id)}
			<div class="interrupted-item">
				<div class="download-top">
					<strong id="dl-name-{item.id}">{item.name}</strong>
					<span class="chip warn">{m.settings.modelStopped(item.percent)}</span>
					<span class="muted small num">
						{m.offlineIndex.bytesOf(
							m.settings.size(item.receivedBytes),
							m.settings.size(item.totalBytes)
						)}
					</span>
				</div>
				<div class="download-actions">
					<button
						type="button"
						class="btn sm ghost"
						aria-label={m.offlineIndex.showInListLabel(item.name)}
						onclick={() => onjump(item.anchor, item.task)}
					>
						{m.offlineIndex.showInList}
					</button>
				</div>
			</div>
		{/each}
	</div>
{/if}

{#if tasks.length > 0}
	<nav class="task-index" aria-label={m.offlineIndex.navLabel}>
		<div class="index-head">
			<span class="label">{m.offlineIndex.indexTitle}</span>
			{#if hasGraphics || hasOllama}
				<div class="extras">
					{#if hasGraphics}
						<button type="button" class="btn sm ghost" onclick={() => onjump(HARDWARE_ANCHOR)}>
							{m.offlineIndex.hardwareLink}
						</button>
					{/if}
					{#if hasOllama}
						<button type="button" class="btn sm ghost" onclick={() => onjump(OLLAMA_ANCHOR)}>
							{m.offlineIndex.ollamaLink}
						</button>
					{/if}
				</div>
			{/if}
		</div>

		<ul class="task-list">
			{#each tasks as task (task.key)}
				<li class="task-row">
					<button type="button" class="task-jump" onclick={() => onjump(task.anchor, task.key)}>
						<Icon name={taskIcon(task.key)} size={15} />
						<span class="task-title">{m.offlineIndex.tasks[task.key]}</span>
						{#if task.installed > 0}
							<span class="task-meta ok num">{m.offlineIndex.installedCount(task.installed)}</span>
						{/if}
						{#if task.interrupted > 0}
							<span class="task-meta warn num">
								{m.offlineIndex.interruptedShort(task.interrupted)}
							</span>
						{/if}
					</button>
					{#if task.suggested}
						{const specs = $derived(suggestedSpecs(task.suggested))}
						<div class="suggested">
							<div class="suggested-head">
								<span class="muted small">{m.offlineIndex.suggested}{m.common.colon}</span>
								<strong class="small">{task.suggested.name}</strong>
								<span
									class={[
										'chip',
										{
											ok: task.suggested.state === 'installed',
											warn: task.suggested.state === 'interrupted'
										}
									]}
								>
									{statusLabel(task.suggested)}
								</span>
							</div>
							{#if specs.length > 0}
								<p class="specs muted num">{specs.join(' · ')}</p>
							{/if}
						</div>
					{/if}
				</li>
			{/each}
		</ul>
	</nav>

	<div class="filters" role="group" aria-label={m.offlineIndex.filterLabel}>
		<button
			bind:this={allFilterButton}
			type="button"
			class="btn sm filter-btn"
			aria-pressed={filter === 'all'}
			onclick={() => (filter = 'all')}
		>
			{m.offlineIndex.filters.all}
		</button>
		<button
			type="button"
			class="btn sm filter-btn"
			aria-pressed={filter === 'installed'}
			onclick={() => (filter = 'installed')}
		>
			<span>{m.offlineIndex.filters.installed}</span>
			<span class="count num">{installedCount}</span>
		</button>
		<button
			type="button"
			class="btn sm filter-btn"
			aria-pressed={filter === 'available'}
			onclick={() => (filter = 'available')}
		>
			{m.offlineIndex.filters.available}
		</button>
		{#if interruptedCount > 0 || filter === 'interrupted'}
			<button
				type="button"
				class="btn sm filter-btn"
				aria-pressed={filter === 'interrupted'}
				onclick={() => (filter = 'interrupted')}
			>
				<span>{m.offlineIndex.filters.interrupted}</span>
				<span class="count num">{interruptedCount}</span>
			</button>
		{/if}
	</div>
{/if}

<style>
	.small {
		font-size: var(--type-sm);
	}
	.downloads {
		display: grid;
		gap: var(--space-1);
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-card);
		background: var(--surface-1);
		min-width: 0;
	}
	.downloads-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	.download-item {
		display: grid;
		gap: var(--space-2);
		padding-top: var(--space-2);
		border-top: 1px solid var(--line);
		min-width: 0;
	}
	.interrupted-item {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		justify-content: space-between;
		flex-wrap: wrap;
	}
	.download-top {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: var(--space-1) var(--space-2);
	}
	.download-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	.task-index {
		display: grid;
		gap: var(--space-2);
		padding-top: var(--space-2);
		min-width: 0;
	}
	.index-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-2);
	}
	.extras {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1);
	}
	.task-list {
		list-style: none;
		margin: 0;
		padding: 0;
		border-top: 1px solid var(--line);
		border-bottom: 1px solid var(--line);
	}
	.task-row {
		display: grid;
		grid-template-columns: minmax(12rem, 16rem) minmax(0, 1fr);
		gap: var(--space-1) var(--space-4);
		align-items: start;
		padding: var(--space-2) 0;
		border-top: 1px solid var(--line-soft);
		min-width: 0;
	}
	.task-row:first-child {
		border-top: 0;
	}
	.task-jump {
		display: grid;
		grid-template-columns: 15px auto 1fr;
		align-items: center;
		gap: var(--space-1) var(--space-2);
		padding: var(--space-1) var(--space-2);
		margin-left: calc(-1 * var(--space-2));
		border: 0;
		border-radius: var(--radius-control);
		background: transparent;
		color: var(--text-bright);
		font-size: var(--type-sm);
		font-weight: 500;
		text-align: left;
		cursor: pointer;
		min-width: 0;
	}
	.task-jump:hover {
		background: var(--wash);
	}
	.task-title {
		grid-column: 2 / -1;
		text-decoration: underline;
		text-decoration-color: var(--line-hover);
		text-underline-offset: 0.18em;
	}
	.task-jump:hover .task-title {
		text-decoration-color: currentColor;
	}
	.task-meta {
		font-size: var(--type-xs);
		font-weight: 500;
	}
	.task-meta:first-of-type,
	.task-title + .task-meta {
		grid-column: 2;
	}
	.task-meta.ok {
		color: var(--ok-text);
	}
	.task-meta.warn {
		color: var(--warn-text);
	}
	.suggested {
		display: grid;
		gap: 0.125rem;
		padding-top: var(--space-1);
		min-width: 0;
	}
	.suggested-head {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: var(--space-1) var(--space-2);
	}
	.specs {
		font-size: var(--type-xs);
		overflow-wrap: anywhere;
	}
	.filters {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
		padding-top: var(--space-1);
	}
	.filter-btn[aria-pressed='true'] {
		background: var(--wash);
		border-color: var(--control-line-hover);
		font-weight: 600;
	}
	.count {
		color: var(--text-muted);
		font-weight: 400;
	}
	.filter-btn[aria-pressed='true'] .count {
		color: var(--text-secondary);
	}
	@media (max-width: 720px) {
		.task-row {
			grid-template-columns: minmax(0, 1fr);
		}
		.suggested {
			padding-top: 0;
		}
	}
</style>
