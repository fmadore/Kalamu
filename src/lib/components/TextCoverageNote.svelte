<script lang="ts">
	// What a concordance or a check of quotations read, so that a count is not taken for the
	// whole project's, nor nothing found for absence.
	import type { TextCoverage } from '#lib/bindings/TextCoverage.js';
	import { messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';

	let { projectId, coverage }: { projectId: string; coverage: TextCoverage } = $props();
	const m = messages();
</script>

<ul class="coverage muted num">
	<li>{m.coverage.read(coverage.read, coverage.documents)}</li>
	{#if coverage.without_text > 0}<li>{m.coverage.withoutText(coverage.without_text)}</li>{/if}
	{#if coverage.pieces_unread > 0}<li>{m.coverage.piecesUnread(coverage.pieces_unread)}</li>{/if}
	{#if coverage.undecided.length > 0}
		<li>
			<details>
				<summary>{m.coverage.undecided(coverage.undecided.length)}</summary>
				<ul>
					{#each coverage.undecided as d (d.document_id)}
						<li>
							<button
								type="button"
								class="link"
								onclick={() => go({ name: 'projects', projectId, documentId: d.document_id })}
							>
								{d.title}
							</button>
						</li>
					{/each}
				</ul>
			</details>
		</li>
	{/if}
</ul>

<style>
	.coverage {
		margin: 0;
		padding-left: 1.1rem;
		max-width: 44rem;
		font-size: var(--type-sm);
	}
	summary {
		cursor: pointer;
	}
	.link {
		padding: 0;
		border: 0;
		background: none;
		color: var(--text-bright);
		font: inherit;
		text-align: left;
		text-decoration: underline;
		text-underline-offset: 0.18em;
		cursor: pointer;
	}
</style>
