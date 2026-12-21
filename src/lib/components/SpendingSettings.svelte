<script lang="ts">
	// Settings › Spending (#281): the default ceiling, the monthly ceiling and the pause past an
	// estimate, saved with the settings; and what was spent, month by month, by provider and by
	// project, read from the ledger in the job database, exported as a workbook with a CSV file
	// beside it.
	import type { SpendingReport } from '#lib/bindings/SpendingReport.js';
	import { Action } from '#lib/action.svelte.js';
	import { providerNameOf } from '#lib/catalogText.js';
	import { askForFolders, pickTableSave, tableExported } from '#lib/dialogs.js';
	import {
		CURRENCIES,
		currencyLabel,
		currencyOptionLabel,
		exchangeRate,
		formatDate,
		formatDay,
		formatUsd,
		messages
	} from '#lib/i18n/index.js';
	import {
		byMonth,
		formatCeilingInput,
		monthName,
		parseCeilingInCurrency,
		totalOf,
		type Month
	} from '#lib/spending.js';
	import { app, applyCurrency } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { api } from '#lib/tauri.js';

	let { onsave }: { onsave: () => Promise<void> } = $props();
	const m = messages();

	type CurrentMonthState =
		| { kind: 'loading' }
		| { kind: 'unavailable' }
		| { kind: 'ready'; monthKey: string; month: Month | null };

	/** Current calendar month in this computer's local time zone (`YYYY-MM`), matching SQLite's
	 *  `localtime` in the spending ledger. */
	function localMonthNow(): { key: string; year: number } {
		const now = new Date();
		const y = now.getFullYear();
		const mo = String(now.getMonth() + 1).padStart(2, '0');
		return { key: `${String(y).padStart(4, '0')}-${mo}`, year: y };
	}

	/** The year shown, `null` for every year. */
	let year = $state<number | null>(null);
	let report = $state<SpendingReport | null>(null);
	let currentMonthState = $state<CurrentMonthState>({ kind: 'loading' });
	let loadSeq = 0;
	const months = $derived(report ? byMonth(report.rows) : []);
	const total = $derived(totalOf(months));
	const action = new Action({ report: (message) => toast(message, { kind: 'error' }) });

	async function load() {
		const seq = ++loadSeq;
		const requestedYear = year;
		const now = localMonthNow();
		const coversCurrentMonth = requestedYear === null || requestedYear === now.year;
		const ok = await action.run(
			() => api.spendingReport(requestedYear),
			(read) => {
				if (seq !== loadSeq) return;
				report = read;
				if (coversCurrentMonth) {
					const found = byMonth(read.rows).find((entry) => entry.month === now.key) ?? null;
					currentMonthState = { kind: 'ready', monthKey: now.key, month: found };
				}
			}
		);
		if (!ok && seq === loadSeq && coversCurrentMonth && currentMonthState.kind !== 'ready') {
			currentMonthState = { kind: 'unavailable' };
		}
	}
	$effect(() => {
		void year;
		void load();
	});

	const currentMonth = $derived(
		currentMonthState.kind === 'ready' ? currentMonthState.month : null
	);
	const monthCeiling = $derived(
		app.settings?.month_ceiling_usd != null &&
			Number.isFinite(app.settings.month_ceiling_usd) &&
			app.settings.month_ceiling_usd > 0
			? app.settings.month_ceiling_usd
			: null
	);
	const monthCeilingReached = $derived(
		monthCeiling !== null &&
			currentMonth !== null &&
			currentMonth.priced > 0 &&
			currentMonth.cost >= monthCeiling
	);
	const currentMonthLabel = $derived(
		currentMonthState.kind === 'ready'
			? m.settingsSummary.thisMonth(monthName(currentMonthState.monthKey, m.locale.tag))
			: ''
	);
	const currentMonthFigure = $derived.by(() => {
		if (!currentMonth || currentMonth.priced === 0) return null;
		const spent = formatUsd(currentMonth.cost);
		return monthCeiling !== null
			? m.settingsSummary.ofCeiling(spent, formatUsd(monthCeiling))
			: spent;
	});
	const currentMonthExtra = $derived.by(() => {
		if (!currentMonth || currentMonth.priced === 0 || currentMonth.unpriced === 0) return null;
		return m.settingsSummary.plusUnpriced(m.spending.calls(currentMonth.unpriced));
	});
	const currentMonthEmpty = $derived.by(() => {
		if (currentMonth && currentMonth.priced > 0) return null;
		if (currentMonth && currentMonth.unpriced > 0) {
			return m.settingsSummary.unpricedOnly(m.spending.calls(currentMonth.unpriced));
		}
		if (currentMonth && currentMonth.here > 0) {
			return m.settingsSummary.hereOnly(m.spending.calls(currentMonth.here));
		}
		return m.settingsSummary.nothingThisMonth;
	});

	/** The default ceiling as typed (in the active display currency): left empty, or nothing, for none. */
	let typed = $state(formatCeilingInput(app.settings?.default_ceiling_usd, exchangeRate()));
	async function setCeiling() {
		if (!app.settings) return;
		const ceiling = parseCeilingInCurrency(typed, exchangeRate());
		app.settings.default_ceiling_usd = ceiling;
		typed = formatCeilingInput(ceiling, exchangeRate());
		await onsave();
	}

	/** The monthly ceiling as typed, likewise. */
	let typedMonth = $state(formatCeilingInput(app.settings?.month_ceiling_usd, exchangeRate()));
	async function setMonthCeiling() {
		if (!app.settings) return;
		const ceiling = parseCeilingInCurrency(typedMonth, exchangeRate());
		app.settings.month_ceiling_usd = ceiling;
		typedMonth = formatCeilingInput(ceiling, exchangeRate());
		await onsave();
	}

	/** Saved first, then applied: the screen is drawn again in the new display currency. */
	async function changeCurrency() {
		await onsave();
		applyCurrency();
	}

	const codeLabel = currencyLabel();
	const rateNote = $derived(
		app.currency === 'USD'
			? m.spending.currencyHintUsd
			: m.spending.currencyHintConverted(
					app.catalog ? formatDay(app.catalog.updated) : m.common.unknown.toLowerCase(),
					formatUsd(1)
				)
	);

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
	<section class="card block" aria-labelledby="spending-currency-title">
		<h2 id="spending-currency-title">{m.spending.currencyTitle}</h2>
		<label class="field narrow">
			<span>{m.spending.currency}</span>
			<select
				id="spending-currency"
				bind:value={app.settings.currency}
				onchange={() => void changeCurrency()}
			>
				{#each CURRENCIES as code (code)}
					<option value={code}>{currencyOptionLabel(code)}</option>
				{/each}
			</select>
		</label>
		<p class="muted small">{rateNote}</p>
	</section>

	<section class="card block" aria-labelledby="spending-limits">
		<h2 id="spending-limits">{m.spending.limitsTitle}</h2>
		<label class="field narrow">
			<span>{m.spending.defaultCeiling(codeLabel)}</span>
			<input
				type="text"
				inputmode="decimal"
				id="spending-default-ceiling"
				bind:value={typed}
				onchange={setCeiling}
			/>
		</label>
		<p class="muted small">{m.spending.defaultCeilingHint}</p>
		<div class="ceiling-row">
			<label class="field narrow">
				<span>{m.spending.monthCeiling(codeLabel)}</span>
				<input
					type="text"
					inputmode="decimal"
					aria-describedby={currentMonthState.kind !== 'loading'
						? 'month-spending-summary'
						: undefined}
					id="spending-month-ceiling"
					bind:value={typedMonth}
					onchange={setMonthCeiling}
				/>
			</label>
			{#if currentMonthState.kind === 'unavailable'}
				<p id="month-spending-summary" class="muted small ceiling-summary" role="status">
					{m.settingsSummary.monthSpendingUnavailable}
				</p>
			{:else if currentMonthState.kind === 'ready'}
				<p id="month-spending-summary" class="small ceiling-summary" aria-live="polite">
					<span class="summary-label">{currentMonthLabel}{m.common.colon}</span>
					{#if currentMonthFigure !== null}
						<span class="num">{currentMonthFigure}</span>
						{#if currentMonthExtra}
							<span class="muted">{currentMonthExtra}</span>
						{/if}
						{#if monthCeilingReached}
							<span class="chip warn">{m.settingsSummary.ceilingReached}</span>
						{/if}
					{:else if currentMonthEmpty}
						<span class="muted">{currentMonthEmpty}</span>
					{/if}
				</p>
			{/if}
		</div>
		<p class="muted small">{m.spending.monthCeilingHint}</p>
		<label class="inline small">
			<input
				type="checkbox"
				id="spending-past-estimate"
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
	.ceiling-row {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-4);
		align-items: end;
	}
	.ceiling-row > .narrow {
		flex: 0 1 18rem;
		min-width: 0;
		width: 100%;
	}
	.ceiling-summary {
		flex: 1 1 16rem;
		min-width: 0;
		padding: 0.375rem 0;
	}
	.ceiling-summary .chip {
		margin-inline-start: var(--space-2);
		vertical-align: middle;
	}
	.summary-label {
		color: var(--text-secondary);
		font-weight: 500;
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
