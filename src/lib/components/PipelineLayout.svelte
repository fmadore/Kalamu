<script lang="ts">
	// A step of the pipeline diagram laid out rather than drawn: a table, a document's answers,
	// a link, the way to the provider. Their words are the researcher's own, so they are cut
	// short or wrap as text does. Decoration: the step's words are beside it.
	import type { DiagramSource, LaidOut } from '#lib/pipeline.js';
	import { messages } from '#lib/i18n/index.js';
	import { probability } from '#lib/decisionTable.js';
	import { EXAMPLE_ANSWERS, recordPages, tableRows, tocRows, videoOf } from '#lib/pipeline.js';
	import Icon from './Icon.svelte';

	let {
		kind,
		pages,
		pageNumbers,
		sources,
		videos,
		fieldNames
	}: {
		kind: LaidOut;
		/** The pages the job reads. */
		pages: number;
		/** Their numbers, when they are not all of the document's; empty otherwise. */
		pageNumbers: number[];
		/** The files added, as the diagram names them. */
		sources: DiagramSource[];
		/** Whether the job reads YouTube videos. */
		videos: boolean;
		/** The columns of the table the job makes: a prompt's fields, or closed questions. */
		fieldNames: string[];
	} = $props();

	const m = messages();

	const video = $derived(videoOf(sources[0]));
	const toc = $derived(tocRows(pages, m));
	const rows = $derived(tableRows(sources, m, videos));
</script>

{#if kind === 'toc'}
	{const columns = $derived(fieldNames.slice(0, 1))}
	<table class="table toc">
		<thead>
			<tr>
				<th>{m.review.entryTitle}</th>
				<th>{m.review.entryPages}</th>
				{#each columns as name, j (j)}<th>{name}</th>{/each}
			</tr>
		</thead>
		<tbody>
			{#each toc as entry, r (r)}
				<tr class="grow-row" style="--j: {r}">
					<td>{entry.title}</td>
					<td class="mono">{entry.pages}</td>
					{#each columns as _, j (j)}<td><span class="value"></span></td>{/each}
				</tr>
			{/each}
		</tbody>
	</table>
{:else if kind === 'fields'}
	<!-- One document's answers, under its name: one row of the table to come. -->
	<div class="card">
		<p class={['card-head', { mono: sources.length > 0 }]}>{rows[0]}</p>
		<dl>
			{#each fieldNames.slice(0, 3) as name, j (j)}
				<div class="field">
					<dt>{name}</dt>
					<dd>
						{#if j === 0}
							<span class="value grow" style="--j: {j}; width: 90%"></span>
						{:else}
							{#each { length: j % 2 === 1 ? 2 : 1 } as _, k (k)}
								<span class="chip-stub grow" style="--j: {j + k * 0.4}"></span>
							{/each}
						{/if}
					</dd>
				</div>
			{/each}
		</dl>
	</div>
{:else if kind === 'table' || kind === 'answers'}
	{const columns = $derived(fieldNames.slice(0, 3))}
	<table class="table" style="--cols: {columns.length}">
		<thead>
			<tr>
				<th></th>
				{#each columns as name, j (j)}<th>{name}</th>{/each}
			</tr>
		</thead>
		<tbody>
			{#each rows as name, r (r)}
				<tr class="grow-row" style="--j: {r}">
					<td class={{ mono: sources.length > 0 }}>{name}</td>
					{#each columns as _, j (j)}
						<td>
							{#if kind === 'answers'}<span class="mono">
									{probability(EXAMPLE_ANSWERS[r]?.[j] ?? 0.5, m.locale.tag)}
								</span>
							{:else if j === 0}<span class="value"></span>
							{:else}<span class="chips">
									{#each { length: j % 2 === 1 ? 2 : 1 } as _, k (k)}<span class="chip-stub"
										></span>{/each}
								</span>{/if}
						</td>
					{/each}
				</tr>
			{/each}
			{#if sources.length > 3}
				<tr>
					<td class="mono" colspan={columns.length + 1}>+{sources.length - 2}</td>
				</tr>
			{/if}
		</tbody>
	</table>
{:else if kind === 'rows'}
	<!-- Records: a row per entry, under the page it is on, its columns filled in. -->
	{const columns = $derived(fieldNames.slice(0, 2))}
	<table class="table rows">
		<thead>
			<tr>
				<th>{m.pipeline.recordsPage}</th>
				{#each columns as name, j (j)}<th>{name}</th>{/each}
			</tr>
		</thead>
		<tbody>
			{#each recordPages(pages, pageNumbers) as page, r (r)}
				<tr class="grow-row" style="--j: {r}">
					<td class="mono">{page}</td>
					{#each columns as _, j (j)}<td><span class="value"></span></td>{/each}
				</tr>
			{/each}
		</tbody>
	</table>
{:else if kind === 'link'}
	<div class="address"><Icon name="link" size={14} /><span class="mono">{video}</span></div>
{:else if kind === 'send'}
	<!-- The two icons and the wire share the first row, the names the second, so a name that
	     wraps (This computer, Cet ordinateur) never moves an icon off the wire's line. -->
	<div class="send">
		<span class="end-icon"><Icon name="laptop" size={20} /></span>
		<span class="wire"><span class="dot"></span></span>
		<span class="end-icon"><Icon name="cloud" size={20} /></span>
		<span class="end-name">{m.pipeline.thisPc}</span>
		<span class="end-name last">{m.pipeline.google}</span>
	</div>
{/if}

<style>
	/* A records table's first column holds only page numbers. */
	.table.rows th:first-child,
	.table.rows td:first-child {
		width: 25%;
	}

	.toc td:first-child {
		color: var(--text-body);
	}

	.card {
		display: grid;
		gap: 4px;
		width: 100%;
		max-width: 10rem;
		line-height: 1.3;
		margin: 0;
		padding: 6px 8px;
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-control);
		background: var(--surface-2);
	}

	.card dl {
		display: grid;
		gap: 4px;
		margin: 0;
	}

	.card-head {
		margin: 0;
		overflow: hidden;
		padding-bottom: 4px;
		border-bottom: 1px solid var(--line);
		font-size: 0.75rem;
		color: var(--text-body);
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.field {
		display: grid;
		grid-template-columns: 3.75rem minmax(0, 1fr);
		align-items: center;
		gap: var(--space-2);
	}

	.field dt {
		overflow: hidden;
		font-size: 0.75rem;
		font-weight: 500;
		color: var(--text-secondary);
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.field dd {
		display: flex;
		gap: 3px;
		margin: 0;
	}

	.value,
	.chip-stub {
		display: block;
		height: 5px;
		border-radius: 3px;
		background: var(--line-hover);
	}

	.chip-stub {
		width: 1.25rem;
		height: 7px;
		border-radius: 2px;
		background: var(--chrome);
		box-shadow: inset 0 0 0 1px var(--line-strong);
	}

	.table {
		width: 100%;
		max-width: 18rem;
		border-collapse: collapse;
		table-layout: fixed;
		border: 1px solid var(--line-strong);
		background: var(--surface-2);
		font-size: 0.75rem;
		line-height: 1.3;
	}

	.table th,
	.table td {
		overflow: hidden;
		padding: 2px 5px;
		border: 1px solid var(--line);
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.table th {
		font-weight: 500;
		color: var(--text-secondary);
		text-align: left;
		background: var(--surface-1);
	}

	.table th:first-child,
	.table td:first-child {
		width: 40%;
	}

	.chips {
		display: flex;
		gap: 3px;
	}

	.table td.mono {
		color: var(--text-body);
	}

	.table .value {
		width: 80%;
	}

	.address {
		display: inline-flex;
		align-items: center;
		gap: var(--space-1);
		max-width: 100%;
		padding: 3px 8px;
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-tag);
		background: var(--surface-2);
		color: var(--text-secondary);
		font-size: 0.75rem;
	}

	.address span {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.send {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(1.25rem, 0.75fr) minmax(0, 1fr);
		grid-template-rows: 20px auto;
		align-items: center;
		column-gap: var(--space-1);
		row-gap: 2px;
		width: 100%;
		max-width: 10rem;
	}

	.end-icon {
		display: flex;
		justify-content: center;
		color: var(--text-secondary);
	}

	.end-name {
		grid-row: 2;
		grid-column: 1;
		align-self: start;
		justify-self: center;
		max-width: 100%;
		font-size: 0.75rem;
		line-height: 1.3;
		text-align: center;
		color: var(--text-secondary);
	}

	.end-name.last {
		grid-column: 3;
	}

	.wire {
		position: relative;
		height: 1px;
		background: var(--line-hover);
	}

	.dot {
		position: absolute;
		top: -3px;
		right: 0;
		width: 7px;
		height: 7px;
		border-radius: 50%;
		background: var(--ink);
	}

	:global(.playing) .grow {
		transform-box: fill-box;
		transform-origin: left center;
		animation: grow 260ms ease-out calc(var(--at) + 180ms + var(--j) * 120ms) both;
	}

	:global(.playing) .grow-row {
		animation: appear 260ms ease-out calc(var(--at) + 180ms + var(--j) * 160ms) both;
	}

	:global(.playing) .dot {
		animation: travel 700ms ease-in-out calc(var(--at) + 150ms) both;
	}

	@keyframes appear {
		from {
			opacity: 0;
			transform: translateY(3px);
		}
	}

	@keyframes grow {
		from {
			transform: scaleX(0);
		}
	}

	@keyframes travel {
		from {
			right: calc(100% - 7px);
		}
	}
</style>
