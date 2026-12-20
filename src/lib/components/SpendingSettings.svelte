<script lang="ts">
	// Settings › Spending (#281): the default ceiling, the monthly ceiling and the pause past an
	// estimate, saved with the settings; and what was spent, month by month, by provider and by
	// project, read from the ledger in the job database, exported as a workbook with a CSV file
	// beside it.
	import type { SpendingReport } from '#lib/bindings/SpendingReport.js';
	import { Action } from '#lib/action.svelte.js';
	import { providerNameOf } from '#lib/catalogText.js';
	import { askForFolders, pickTableSave, tableExported } from '#lib/dialogs.js';
	import { formatDate, formatUsd, messages } from '#lib/i18n/index.js';
	import { byMonth, monthName, parseCeiling, totalOf } from '#lib/spending.js';
	import { app } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { api } from '#lib/tauri.js';

	let { onsave }: { onsave: () => Promise<void> } = $props();
	const m = messages();

	/** The year shown, `null` for every year. */
	let year = $state<number | null>(null);
	let report = $state<SpendingReport | null>(null);
	const months = $derived(report ? byMonth(report.rows) : []);
	const total = $derived(totalOf(months));
	const action = new Action({ report: (message) => toast(message, { kind: 'error' }) });

	async function load() {
		await action.run(
			() => api.spendingReport(year),
			(read) => (report = read)
		);
	}
	$effect(() => {
		void year;
		void load();
	});

	/** The default ceiling as typed: left empty, or nothing, for none. */
	let typed = $state(app.settings?.default_ceiling_usd?.toString() ?? '');
	async function setCeiling() {
		if (!app.settings) return;
		const ceiling = parseCeiling(typed);
		app.settings.default_ceiling_usd = ceiling;
		typed = ceiling?.toString() ?? '';
		await onsave();
	}

	/** The monthly ceiling as typed, likewise. */
	let typedMonth = $state(app.settings?.month_ceiling_usd?.toString() ?? '');
	async function setMonthCeiling() {
		if (!app.settings) return;
		const ceiling = parseCeiling(typedMonth);
		app.settings.month_ceiling_usd = ceiling;
		typedMonth = ceiling?.toString() ?? '';
		await onsave();
	}

	const provider = (id: string) => (app.catalog ? providerNameOf(app.catalog, id) : id);

	async function exportLedger() {
		const name = year === null ? m.spending.exportName : `${m.spending.exportName} ${year}`;
		const path = await pickTableSave(name);
		if (!path) return;
		await action.run(async () => {
			// The CSV goes beside the workbook: in the Mac App Store's build, its folder is asked for.
			if (!(await askForFolders([path]))) return;
			const renamed = await api.exportSpending(year, path);
			toast(tableExported(m.spending.exported, renamed));
		}, null);
	}
</script>

{#if app.settings}
	<section class="card block" aria-labelledby="spending-limits">
		<h2 id="spending-limits">{m.spending.limitsTitle}</h2>
		<label class="field narrow">
			<span>{m.spending.defaultCeiling}</span>
			<input type="text" inputmode="decimal" bind:value={typed} onchange={setCeiling} />
		</label>
		<p class="muted small">{m.spending.defaultCeilingHint}</p>
		<label class="field narrow">
			<span>{m.spending.monthCeiling}</span>
			<input type="text" inputmode="decimal" bind:value={typedMonth} onchange={setMonthCeiling} />
		</label>
		<p class="muted small">{m.spending.monthCeilingHint}</p>
		<label class="inline small">
			<input
				type="checkbox"
				bind:checked={app.settings.pause_past_estimate}
				onchange={() => void onsave()}
			/>
			{m.spending.pastEstimate}
		</label>
		<p class="muted small">{m.spending.pastEstimateHint}</p>
	</section>
{/if}

<section class="card block" aria-labelledby="spending-report">
	<h2 id="spending-report">{m.spending.reportTitle}</h2>
	<p class="muted small">{m.spending.lede}</p>
	<div class="row">
		<select bind:value={year} aria-label={m.spending.year}>
			<option value={null}>{m.spending.allYears}</option>
			{#each report?.years ?? [] as y (y)}
				<option value={y}>{y}</option>
			{/each}
		</select>
		<button
			class="btn sm"
			disabled={months.length === 0 || action.busy}
			title={m.spending.exportTitle}
			onclick={exportLedger}
		>
			{m.spending.export}
		</button>
		{#if months.length > 0}
			<strong class="num" aria-live="polite">{m.spending.total(formatUsd(total.cost))}</strong>
		{/if}
	</div>
	{#if report && months.length === 0}
		<p class="muted small">{m.spending.nothing}</p>
	{/if}
	{#if months.length > 0}
		<table class="months">
			<thead>
				<tr>
					<th scope="col">{m.spending.month}</th>
					<th scope="col" class="amount">{m.spending.cost}</th>
					<th scope="col" class="amount">{m.spending.here}</th>
					<th scope="col" class="amount">{m.spending.notPriced}</th>
				</tr>
			</thead>
			{#each months as month (month.month)}
				<tbody>
					<tr class="month">
						<th scope="row">{monthName(month.month, m.locale.tag)}</th>
						<td class="amount num">{formatUsd(month.cost)}</td>
						<td class="amount num muted">
							{month.here > 0 ? m.spending.calls(month.here) : ''}
						</td>
						<td class="amount num muted">
							{month.unpriced > 0 ? m.spending.calls(month.unpriced) : ''}
						</td>
					</tr>
					<tr>
						<td colspan="4">
							<details>
								<summary class="small">{m.spending.byProvider} · {m.spending.byProject}</summary>
								<div class="shares">
									<ul aria-label={m.spending.byProvider}>
										{#each month.providers as share (share.key)}
											<li>
												<span>{provider(share.key ?? '')}</span>
												<span class="num">
													{share.priced > 0 ? formatUsd(share.cost) : ''}
													{#if share.here > 0}
														<span class="muted">
															{m.spending.hereShare}{m.common.colon}
															{m.spending.calls(share.here)}
														</span>
													{/if}
													{#if share.unpriced > 0}
														<span class="muted">
															{m.spending.notPriced}{m.common.colon}
															{m.spending.calls(share.unpriced)}
														</span>
													{/if}
												</span>
											</li>
										{/each}
									</ul>
									<ul aria-label={m.spending.byProject}>
										{#each month.projects as share (share.key)}
											<li>
												<span>{share.name ?? m.spending.noProject}</span>
												<span class="num">{formatUsd(share.cost)}</span>
											</li>
										{/each}
									</ul>
								</div>
							</details>
						</td>
					</tr>
				</tbody>
			{/each}
		</table>
		{#if total.unpriced > 0 || total.here > 0}
			<p class="muted small">{m.spending.unpricedNote}</p>
		{/if}
	{/if}
	{#if report?.earlier && report.since !== null}
		<p class="muted small">{m.spending.earlierNote(formatDate(report.since))}</p>
	{/if}
</section>

<style>
	/* Sections like the others in Settings: a heading, a line of text, a short table. */
	.block {
		padding: var(--space-4) 0 var(--space-5);
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
	}
	.block > * {
		margin: 0;
	}
	.small {
		font-size: var(--type-sm);
	}
	.narrow {
		max-width: 18rem;
	}
	.inline {
		display: inline-flex;
		gap: var(--space-2);
		align-items: center;
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-3);
		align-items: center;
	}
	.months {
		border-collapse: collapse;
		width: 100%;
		max-width: 40rem;
		font-size: var(--type-sm);
	}
	.months th,
	.months td {
		padding: var(--space-1) var(--space-2);
		text-align: left;
		vertical-align: top;
	}
	.months thead th {
		color: var(--text-secondary);
		font-weight: 500;
		border-bottom: 1px solid var(--line);
	}
	.month th {
		font-weight: 600;
	}
	.amount {
		text-align: right;
		white-space: nowrap;
	}
	.months tbody {
		border-bottom: 1px solid var(--line);
	}
	.shares {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr));
		gap: var(--space-2) var(--space-5);
		padding: var(--space-2) 0;
	}
	.shares ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-1);
	}
	.shares li {
		display: flex;
		justify-content: space-between;
		gap: var(--space-3);
	}
	.shares li > :first-child {
		min-width: 0;
		overflow-wrap: anywhere;
	}
</style>
