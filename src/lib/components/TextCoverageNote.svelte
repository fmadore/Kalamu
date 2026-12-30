<script lang="ts">
	// What a concordance, a check of quotations or a search for reused passages read, so that a
	// count is not taken for the whole project's, nor nothing found for absence.
	import type { TextCoverage } from '#lib/bindings/TextCoverage.js';
	import { messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';

	let { projectId, coverage }: { projectId: string; coverage: TextCoverage } = $props();
	const m = messages();
</script>

<ul class="coverage muted num">
	<li>{m.coverage.read(coverage.read, coverage.documents)}</li>
	{#if coverage.undated > 0}<li>{m.coverage.undated(coverage.undated)}</li>{/if}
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
								class="text-link"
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
	summary,
	summary:hover {
		color: inherit;
	}
	.text-link {
		font-weight: inherit;
	}
</style>
