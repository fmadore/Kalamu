<script lang="ts">
	// The readings an analysis made of one document, to choose the one a comparison table takes:
	// each by its model, its day and its job, told from the others by its prompt too where that
	// changed, and a step from its review. The one chosen becomes the project's preferred result,
	// as from the document's own page.
	import type { MatrixAnalysis } from '#lib/bindings/MatrixAnalysis.js';
	import type { MatrixSource } from '#lib/bindings/MatrixSource.js';
	import { formatDate, messages } from '#lib/i18n/index.js';
	import { modelWords, promptWords } from '#lib/matrix.js';
	import { go } from '#lib/nav.svelte.js';
	import { app } from '#lib/state.svelte.js';

	let {
		title,
		analysis,
		readings,
		standing = null,
		busy,
		onchoose
	}: {
		/** The document's, naming its buttons for a screen reader. */
		title: string;
		analysis: MatrixAnalysis;
		readings: MatrixSource[];
		/** The one in the table, listed first. */
		standing?: MatrixSource | null;
		busy: boolean;
		onchoose: (of: MatrixSource) => void;
	} = $props();
	const m = messages();
	const t = m.matrix;
	const listed = $derived(standing ? [standing, ...readings] : readings);
	/** The prompt is said of each only where it tells them apart. */
	const prompts = $derived(new Set(listed.map((of) => of.version)).size > 1);

	const words = (of: MatrixSource) =>
		[
			t.readBy(modelWords(of, app.catalog), formatDate(of.made_at)),
			prompts ? promptWords(analysis, of.version, m) : '',
			m.common.quoted(of.job_name)
		]
			.filter(Boolean)
			.join(' · ');
</script>

{#if !standing}<p>{t.why.to_choose(readings.length)}</p>{/if}
<ul>
	{#each listed as of (`${of.job_id}/${of.setup_id}/${of.source_id}`)}
		<li>
			<span class="which" dir="auto">{words(of)}</span>
			{#if of === standing}<span class="chip">{t.inTable}</span>{/if}
			{#if of.preferred}<span class="chip">{t.preferred}</span>{/if}
			{#if of.reviewed}<span class="chip ok">{t.states.reviewed}</span>{/if}
			<span class="acts">
				{#if !of.preferred}
					<button
						type="button"
						class="btn sm"
						title={t.chosenHint}
						aria-label="{m.projects.document.prefer}{m.common.colon} {words(of)}"
						disabled={busy}
						onclick={() => onchoose(of)}
					>
						{m.projects.document.prefer}
					</button>
				{/if}
				<button
					type="button"
					class="link"
					aria-label="{t.openReviewOf(title)}{m.common.colon} {words(of)}"
					onclick={() =>
						go({
							name: 'review',
							jobId: of.job_id,
							sourceId: of.source_id,
							setupId: of.setup_id
						})}
				>
					{t.openReview}
				</button>
			</span>
		</li>
	{/each}
</ul>
<p class="hint">{t.chosenHint}</p>

<style>
	p {
		margin: 0;
	}
	ul {
		display: grid;
		gap: var(--space-2);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1) var(--space-2);
		font-size: var(--type-sm);
	}
	.which {
		color: var(--text-body);
	}
	/* Together on a line of their own where the reading's words leave them no room. */
	.acts {
		display: inline-flex;
		align-items: center;
		gap: var(--space-3);
	}
</style>
