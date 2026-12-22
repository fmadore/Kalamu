<script lang="ts">
	// Settings › About: the version and a newer one, the data folder, the guide, how to cite
	// Kalamu, what it is made with, reporting a problem with the diagnostics file beside it, and
	// the support link last.
	import DiagnosticsDialog from './DiagnosticsDialog.svelte';
	import ExternalLink from './ExternalLink.svelte';
	import Icon from './Icon.svelte';
	import ReportLink from './ReportLink.svelte';
	import SupportLink from './SupportLink.svelte';
	import { doiUrl } from '#lib/citation.js';
	import { AUTHOR_URL, CREDIT_URLS } from '#lib/credits.js';
	import { guideUrl } from '#lib/guide.js';
	import { messages, placeholders } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { app } from '#lib/state.svelte.js';

	const m = messages();

	/** Kalamu's DOI as a link; `null` until it has one. */
	const citeUrl = doiUrl();
	/** Whether Save a diagnostics file… is open. */
	let diagnosticsOpen = $state(false);
</script>

<section class="card block" aria-labelledby="about">
	<h2 id="about">{m.settings.aboutTitle}</h2>
	<p>{m.settings.version(app.info?.version ?? '')}</p>
	{#if app.release}
		<p class="small">
			{m.settings.newerRelease(app.release.version)}
			<ExternalLink href={app.release.url}>{m.settings.releasePage}</ExternalLink>
		</p>
	{/if}
	<p class="small">
		{m.settings.dataFolder}{m.common.colon} <span class="path">{app.info?.data_dir}</span>
	</p>
	<p class="small">
		{m.settings.aboutGuide}
		<ExternalLink href={guideUrl()}>{m.shell.guideLink}</ExternalLink>
		<button class="btn ghost sm" onclick={() => go({ name: 'glossary', term: 'keyboard' })}>
			{m.glossary.keysTitle}
		</button>
	</p>
	<!-- Nothing until Kalamu has a DOI (#291): never a placeholder. -->
	{#if citeUrl}
		<p class="small">
			{m.settings.aboutCite}
			<ExternalLink href={citeUrl}>{citeUrl}</ExternalLink>
		</p>
	{/if}
	<p class="muted small">{m.settings.privacy}</p>
	<p class="muted small">
		{#each placeholders(m.settings.credits) as part, i (i)}{#if 'name' in part}<ExternalLink
					href={CREDIT_URLS[part.name] ?? ''}
				>
					{m.settings.creditNames[part.name as keyof typeof m.settings.creditNames] ?? part.name}
				</ExternalLink>{:else}{part.text}{/if}{/each}
	</p>
	<p class="muted small">{m.report.note}</p>
	<!-- The diagnostics file beside it, in every build, the Mac App Store's too: it is
     saved where the researcher chooses and sent by nobody. -->
	<div class="report">
		<ReportLink />
		<button
			type="button"
			id="settings-diagnostics"
			class="btn sm"
			onclick={() => (diagnosticsOpen = true)}
		>
			<Icon name="download" size={14} />{m.diagnostics.button}
		</button>
	</div>
	{#if diagnosticsOpen}
		<DiagnosticsDialog onclose={() => (diagnosticsOpen = false)} />
	{/if}
</section>

<!-- Last, so it is there for anyone who looks and in the way of nobody. Not in the
			     Mac App Store's build, whose rules allow tips only through Apple's payments. -->
{#if !app.info?.app_store}
	<section class="card block" aria-labelledby="support">
		<h2 id="support">{m.support.title}</h2>
		<p class="muted small">
			{#each placeholders(m.support.note) as part, i (i)}{#if 'name' in part}<ExternalLink
						href={AUTHOR_URL}
					>
						Frédérick Madore
					</ExternalLink>{:else}{part.text}{/if}{/each}
		</p>
		<SupportLink />
	</section>
{/if}

<style>
	.block {
		padding: var(--space-4) 0 var(--space-5);
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
	}
	.small {
		font-size: var(--type-sm);
	}
	.path {
		overflow-wrap: anywhere;
	}
	/* Report a problem and the diagnostics file beside it, wrapping in a narrow window. */
	.report {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
</style>
