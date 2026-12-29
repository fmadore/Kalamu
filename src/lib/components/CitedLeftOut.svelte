<script lang="ts">
	// The model's answers set apart since no passage of the text shows them, under the entries
	// kept: what each says, and the words the model gave as the text's, which are not, or that it
	// gave none. Put back takes one among the answers again, where the researcher corrects it and
	// gives it a passage.
	import Icon from './Icon.svelte';
	import { quoteStart, type LeftOut } from '#lib/cited.js';
	import { messages } from '#lib/i18n/index.js';

	let {
		entries,
		busy,
		onputback
	}: {
		entries: LeftOut[];
		busy: boolean;
		onputback: (at: number) => void;
	} = $props();
	const m = messages();
	const c = m.cited;
</script>

<section class="left-out" aria-label={c.leftOutTitle(entries.length)} data-left-out>
	<p class="title">{c.leftOutTitle(entries.length)}</p>
	<p>{c.leftOutHint(entries.length)}</p>
	<ul class="entries">
		{#each entries as entry, i (i)}
			<li>
				<div class="own-direction">
					<p class="what">{entry.title}</p>
					{#each entry.notes as note (note.key)}<p>{note.value}</p>{/each}
				</div>
				{#if entry.rejected.length > 0}
					<div>
						<p>{c.notInText}</p>
						<ul class="rejected">
							{#each entry.rejected as words, n (n)}
								<li class="own-direction" lang="">{words}</li>
							{/each}
						</ul>
					</div>
				{:else}
					<p>{c.nothingQuoted}</p>
				{/if}
				<button
					class="btn sm"
					aria-label={entry.title ? c.putBackOne(quoteStart(entry.title, 10)) : undefined}
					disabled={busy}
					onclick={() => onputback(i)}
				>
					<Icon name="restore" size={12} />{c.putBack}
				</button>
			</li>
		{/each}
	</ul>
</section>

<style>
	.left-out {
		display: grid;
		gap: var(--space-2);
		padding: var(--space-3) var(--space-4);
		border: 1px dashed var(--line-strong);
		border-radius: var(--radius-card);
		font-family: var(--font-ui);
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	p {
		margin: 0;
	}
	.title {
		font-weight: 600;
		color: var(--text-bright);
	}
	.entries {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-3);
	}
	.entries > li {
		display: grid;
		gap: var(--space-1);
		justify-items: start;
		padding-top: var(--space-3);
		border-top: 1px solid var(--line-soft);
	}
	.what {
		font-size: var(--type-md);
		color: var(--text-body);
	}
	.rejected {
		margin: var(--space-1) 0 0;
		padding-inline-start: var(--space-4);
	}
	.btn {
		margin-top: var(--space-1);
	}
</style>
