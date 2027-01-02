<script lang="ts">
	// Lists register check findings (#678) with rule, observed/expected values, clickable links to
	// every fragment's original page, and inline Acknowledge (requiring a note), Defer and Reopen
	// controls. Shared between the job page and RecordsReview.
	import type { CheckFinding } from '#lib/bindings/CheckFinding.js';
	import type { CheckRowRef } from '#lib/bindings/CheckRowRef.js';
	import type { FindingDecisionKind } from '#lib/bindings/FindingDecisionKind.js';
	import { messages } from '#lib/i18n/index.js';

	let {
		findings,
		busy = false,
		onopenpage,
		ondecide,
		onreopen
	}: {
		findings: CheckFinding[];
		busy?: boolean;
		onopenpage: (ref: CheckRowRef) => void;
		ondecide: (findingKey: string, decision: FindingDecisionKind, note: string) => Promise<void>;
		onreopen: (findingKey: string) => Promise<void>;
	} = $props();

	const m = messages();
	const f = m.registerChecks.finding;

	let active = $state<{ key: string; kind: FindingDecisionKind } | null>(null);
	let draftNote = $state('');

	function startDecision(key: string, kind: FindingDecisionKind) {
		active = { key, kind };
		draftNote = '';
	}

	async function submitDecision() {
		if (!active) return;
		const { key, kind } = active;
		await ondecide(key, kind, draftNote);
		active = null;
		draftNote = '';
	}

	function rowText(ref: CheckRowRef): string {
		const pageLabel = ref.page_label ?? (ref.piece.kind === 'page' ? String(ref.piece.number) : '');
		return f.rowAt(
			ref.file_name,
			pageLabel || String(ref.piece_index + 1),
			ref.row_index !== undefined && ref.row_index !== null ? ref.row_index + 1 : null
		);
	}
</script>

<ul class="finding-list">
	{#each findings as item (item.key)}
		<li class="finding-card" data-finding-key={item.key} data-finding-status={item.status}>
			<div class="finding-head">
				<strong>{item.rule_label}</strong>
				<span class={['chip', item.category === 'rule_broken' && 'warn-chip']}>
					{item.category === 'rule_broken' ? f.brokenBadge : f.incompleteBadge}
				</span>
				<span class="chip">
					{item.status === 'open'
						? f.open
						: item.status === 'acknowledged'
							? f.acknowledged
							: f.deferred}
				</span>
				<span class="muted mono caption">v{item.rule_version}</span>
			</div>

			<div class="finding-meta caption">
				{#if item.group}
					<span><strong>{f.group}{m.common.colon}</strong> {item.group}</span>
				{/if}
				<span>
					<strong>{f.observed}{m.common.colon}</strong>
					<span class="mono">{item.observed || f.blank}</span>
				</span>
				{#if item.expected}
					<span>
						<strong>{f.expected}{m.common.colon}</strong>
						<span class="mono">{item.expected}</span>
					</span>
				{/if}
			</div>

			{#if item.primary_rows.length > 0}
				<div class="finding-refs caption">
					<strong>{f.pages}{m.common.colon}</strong>
					{#each item.primary_rows as ref (ref.row_id)}
						<button class="btn sm ghost" type="button" onclick={() => onopenpage(ref)}>
							{rowText(ref)}
						</button>
					{/each}
				</div>
			{/if}

			{#if item.related_rows.length > 0}
				<div class="finding-refs caption">
					<strong>{f.related}{m.common.colon}</strong>
					{#each item.related_rows as ref (ref.row_id)}
						<button class="btn sm ghost" type="button" onclick={() => onopenpage(ref)}>
							{rowText(ref)}
						</button>
					{/each}
				</div>
			{/if}

			{#if item.decision?.note}
				<p class="caption muted">{item.decision.note}</p>
			{/if}

			<div class="finding-actions">
				{#if item.status === 'open'}
					{#if active?.key === item.key}
						<form
							class="decision-form"
							onsubmit={(e) => {
								e.preventDefault();
								void submitDecision();
							}}
						>
							<label class="caption">
								<span>{f.noteLabel}</span>
								<input
									type="text"
									bind:value={draftNote}
									placeholder={active.kind === 'acknowledged'
										? f.notePlaceholder
										: f.deferPlaceholder}
									required={active.kind === 'acknowledged'}
								/>
							</label>
							<div class="decision-buttons">
								<button
									class="btn sm primary"
									type="submit"
									disabled={busy ||
										(active.kind === 'acknowledged' && draftNote.trim().length === 0)}
								>
									{f.confirm}
								</button>
								<button
									class="btn sm ghost"
									type="button"
									onclick={() => {
										active = null;
										draftNote = '';
									}}
								>
									{f.cancel}
								</button>
							</div>
						</form>
					{:else}
						<button
							class="btn sm"
							type="button"
							disabled={busy}
							onclick={() => startDecision(item.key, 'acknowledged')}
						>
							{f.acknowledge}
						</button>
						<button
							class="btn sm ghost"
							type="button"
							disabled={busy}
							onclick={() => startDecision(item.key, 'deferred')}
						>
							{f.defer}
						</button>
					{/if}
				{:else}
					<button
						class="btn sm ghost"
						type="button"
						disabled={busy}
						onclick={() => void onreopen(item.key)}
					>
						{f.reopen}
					</button>
				{/if}
			</div>
		</li>
	{/each}
</ul>

<style>
	.finding-list {
		display: grid;
		gap: var(--space-2);
		width: 100%;
	}
	.finding-card {
		display: grid;
		gap: var(--space-2);
		padding: var(--space-3);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		background: var(--surface-1);
	}
	.finding-head,
	.finding-meta,
	.finding-refs,
	.finding-actions,
	.decision-buttons {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	.warn-chip {
		color: var(--warn-text);
	}
	.decision-form {
		display: grid;
		gap: var(--space-2);
		width: 100%;
	}
	.decision-form label {
		display: grid;
		gap: var(--space-1);
	}
</style>
