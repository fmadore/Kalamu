<script lang="ts">
	// Inline editor for creating or modifying a named RegisterCheckSet (#678).
	import type { CheckRule } from '#lib/bindings/CheckRule.js';
	import type { CheckView } from '#lib/bindings/CheckView.js';
	import type { Field } from '#lib/bindings/Field.js';
	import type { RegisterCheckSet } from '#lib/bindings/RegisterCheckSet.js';
	import type { RoundingMode } from '#lib/bindings/RoundingMode.js';
	import { messages } from '#lib/i18n/index.js';

	type RuleKind = CheckRule['kind'];
	type RoundingKind = RoundingMode['kind'];

	let {
		initial,
		columns,
		pageBeforeAvailable,
		busy = false,
		onsave,
		oncancel
	}: {
		initial: RegisterCheckSet;
		columns: Field[];
		pageBeforeAvailable: boolean;
		busy?: boolean;
		onsave: (set: RegisterCheckSet) => Promise<void>;
		oncancel: () => void;
	} = $props();

	const m = messages();
	const e = m.registerChecks.editor;
	const v = m.registerChecks.view;

	// Local mutable working copy of the check set being edited.
	// svelte-ignore state_referenced_locally
	let draft = $state<RegisterCheckSet>(structuredClone($state.snapshot(initial)));

	const defaultColumn = $derived(columns[0]?.key ?? '');

	function splitList(raw: string): string[] {
		return raw
			.split(',')
			.map((s) => s.trim())
			.filter(Boolean);
	}

	function makeRule(kind: RuleKind, index: number): CheckRule {
		const col = defaultColumn;
		switch (kind) {
			case 'required':
				return { kind: 'required', id: '', label: `${e.kinds.required} ${index + 1}`, column: col };
			case 'allowed_values':
				return {
					kind: 'allowed_values',
					id: '',
					label: `${e.kinds.allowed_values} ${index + 1}`,
					column: col,
					values: [],
					case_sensitive: false
				};
			case 'unique_key':
				return {
					kind: 'unique_key',
					id: '',
					label: `${e.kinds.unique_key} ${index + 1}`,
					key_columns: col ? [col] : [],
					group_by: [],
					case_sensitive: true
				};
			case 'sequence':
				return {
					kind: 'sequence',
					id: '',
					label: `${e.kinds.sequence} ${index + 1}`,
					column: col,
					group_by: [],
					reset_on: [],
					step: 1,
					flag_gaps: true,
					flag_repeats: true
				};
			case 'subtotal':
				return {
					kind: 'subtotal',
					id: '',
					label: `${e.kinds.subtotal} ${index + 1}`,
					amount_column: col,
					total_column: columns[1]?.key ?? col,
					group_by: [],
					unit: '',
					decimal_places: 2,
					rounding: { kind: 'exact' }
				};
		}
	}

	function addRule() {
		draft.rules = [...draft.rules, makeRule('required', draft.rules.length)];
	}

	function removeRule(at: number) {
		draft.rules = draft.rules.filter((_, i) => i !== at);
	}

	function changeRuleKind(at: number, kind: RuleKind) {
		const current = draft.rules[at];
		const next = makeRule(kind, at);
		if (current?.label) next.label = current.label;
		draft.rules = draft.rules.map((r, i) => (i === at ? next : r));
	}

	function setRounding(at: number, kind: RoundingKind) {
		const rule = draft.rules[at];
		if (!rule || rule.kind !== 'subtotal') return;
		rule.rounding = kind === 'tolerance' ? { kind: 'tolerance', max_diff: '0.01' } : { kind };
	}

	async function submit() {
		await onsave(structuredClone($state.snapshot(draft)));
	}
</script>

<form
	class="editor-box"
	onsubmit={(ev) => {
		ev.preventDefault();
		void submit();
	}}
>
	<div class="editor-grid">
		<label>
			<span>{e.name}</span>
			<input type="text" bind:value={draft.name} required />
		</label>
		<label>
			<span>{v.label}</span>
			<select
				value={draft.source_view}
				onchange={(ev) => (draft.source_view = ev.currentTarget.value as CheckView)}
			>
				<option value="original_rows">{v.original_rows}</option>
				{#if pageBeforeAvailable || draft.source_view === 'joined_entries'}
					<option value="joined_entries">{v.joined_entries}</option>
				{/if}
			</select>
		</label>
	</div>

	<label>
		<span>{e.description}</span>
		<input type="text" bind:value={draft.description} />
	</label>

	<div class="rule-list">
		{#each draft.rules as rule, i (i)}
			<fieldset class="rule-card">
				<div class="rule-top">
					<label>
						<span>{e.ruleKind}</span>
						<select
							value={rule.kind}
							onchange={(ev) => changeRuleKind(i, ev.currentTarget.value as RuleKind)}
						>
							<option value="required">{e.kinds.required}</option>
							<option value="allowed_values">{e.kinds.allowed_values}</option>
							<option value="unique_key">{e.kinds.unique_key}</option>
							<option value="sequence">{e.kinds.sequence}</option>
							<option value="subtotal">{e.kinds.subtotal}</option>
						</select>
					</label>
					<label>
						<span>{e.ruleLabel}</span>
						<input type="text" bind:value={rule.label} required />
					</label>
					<button
						class="btn sm ghost"
						type="button"
						disabled={draft.rules.length <= 1}
						onclick={() => removeRule(i)}
					>
						{e.removeRule}
					</button>
				</div>

				{#if rule.kind === 'required'}
					<label>
						<span>{e.column}</span>
						<input type="text" list="register-schema-cols" bind:value={rule.column} required />
					</label>
				{:else if rule.kind === 'allowed_values'}
					<div class="editor-grid">
						<label>
							<span>{e.column}</span>
							<input type="text" list="register-schema-cols" bind:value={rule.column} required />
						</label>
						<label>
							<span>{e.allowedValues}</span>
							<input
								type="text"
								value={rule.values.join(', ')}
								onchange={(ev) => (rule.values = splitList(ev.currentTarget.value))}
								required
							/>
						</label>
					</div>
					<label class="inline">
						<input type="checkbox" bind:checked={rule.case_sensitive} />
						<span>{e.caseSensitive}</span>
					</label>
				{:else if rule.kind === 'unique_key'}
					<div class="editor-grid">
						<label>
							<span>{e.keyColumns}</span>
							<input
								type="text"
								value={rule.key_columns.join(', ')}
								onchange={(ev) => (rule.key_columns = splitList(ev.currentTarget.value))}
								required
							/>
						</label>
						<label>
							<span>{e.groupBy}</span>
							<input
								type="text"
								value={rule.group_by.join(', ')}
								onchange={(ev) => (rule.group_by = splitList(ev.currentTarget.value))}
							/>
						</label>
					</div>
					<label class="inline">
						<input type="checkbox" bind:checked={rule.case_sensitive} />
						<span>{e.caseSensitive}</span>
					</label>
				{:else if rule.kind === 'sequence'}
					<div class="editor-grid">
						<label>
							<span>{e.column}</span>
							<input type="text" list="register-schema-cols" bind:value={rule.column} required />
						</label>
						<label>
							<span>{e.step}</span>
							<input type="number" min="1" bind:value={rule.step} required />
						</label>
						<label>
							<span>{e.groupBy}</span>
							<input
								type="text"
								value={rule.group_by.join(', ')}
								onchange={(ev) => (rule.group_by = splitList(ev.currentTarget.value))}
							/>
						</label>
						<label>
							<span>{e.resetOn}</span>
							<input
								type="text"
								value={rule.reset_on.join(', ')}
								onchange={(ev) => (rule.reset_on = splitList(ev.currentTarget.value))}
							/>
						</label>
					</div>
					<div class="rule-flags">
						<label class="inline">
							<input type="checkbox" bind:checked={rule.flag_gaps} />
							<span>{e.flagGaps}</span>
						</label>
						<label class="inline">
							<input type="checkbox" bind:checked={rule.flag_repeats} />
							<span>{e.flagRepeats}</span>
						</label>
					</div>
				{:else if rule.kind === 'subtotal'}
					<div class="editor-grid">
						<label>
							<span>{e.amountColumn}</span>
							<input
								type="text"
								list="register-schema-cols"
								bind:value={rule.amount_column}
								required
							/>
						</label>
						<label>
							<span>{e.totalColumn}</span>
							<input
								type="text"
								list="register-schema-cols"
								bind:value={rule.total_column}
								required
							/>
						</label>
						<label>
							<span>{e.rowKindColumn}</span>
							<input
								type="text"
								list="register-schema-cols"
								value={rule.row_kind_column ?? ''}
								onchange={(ev) =>
									(rule.row_kind_column = ev.currentTarget.value.trim() || undefined)}
							/>
						</label>
						<label>
							<span>{e.totalMarker}</span>
							<input
								type="text"
								value={rule.total_marker ?? ''}
								onchange={(ev) => (rule.total_marker = ev.currentTarget.value.trim() || undefined)}
							/>
						</label>
						<label>
							<span>{e.groupBy}</span>
							<input
								type="text"
								value={rule.group_by.join(', ')}
								onchange={(ev) => (rule.group_by = splitList(ev.currentTarget.value))}
							/>
						</label>
						<label>
							<span>{e.unit}</span>
							<input type="text" bind:value={rule.unit} required />
						</label>
						<label>
							<span>{e.decimalPlaces}</span>
							<input type="number" min="0" max="9" bind:value={rule.decimal_places} required />
						</label>
						<label>
							<span>{e.rounding}</span>
							<select
								value={rule.rounding.kind}
								onchange={(ev) => setRounding(i, ev.currentTarget.value as RoundingKind)}
							>
								<option value="exact">{e.roundings.exact}</option>
								<option value="half_up">{e.roundings.half_up}</option>
								<option value="half_even">{e.roundings.half_even}</option>
								<option value="truncate">{e.roundings.truncate}</option>
								<option value="tolerance">{e.roundings.tolerance}</option>
							</select>
						</label>
						{#if rule.rounding.kind === 'tolerance'}
							<label>
								<span>{e.tolerance}</span>
								<input type="text" bind:value={rule.rounding.max_diff} required />
							</label>
						{/if}
					</div>
				{/if}
			</fieldset>
		{/each}
	</div>

	<datalist id="register-schema-cols">
		{#each columns as col (col.key)}
			<option value={col.key}>{col.label}</option>
		{/each}
	</datalist>

	<div class="editor-actions">
		<button class="btn sm" type="button" onclick={addRule}>{e.addRule}</button>
		<button class="btn sm primary" type="submit" disabled={busy}>{e.save}</button>
		<button class="btn sm ghost" type="button" onclick={oncancel}>{e.cancel}</button>
	</div>
</form>

<style>
	.editor-box {
		display: grid;
		gap: var(--space-3);
		padding: var(--space-3);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		background: var(--surface-1);
		width: 100%;
	}
	.editor-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(12rem, 1fr));
		gap: var(--space-2);
	}
	.rule-list {
		display: grid;
		gap: var(--space-2);
	}
	.rule-card {
		display: grid;
		gap: var(--space-2);
		padding: var(--space-2);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
	}
	.rule-top,
	.rule-flags,
	.editor-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: end;
		gap: var(--space-2);
	}
	label:not(.inline) {
		display: grid;
		gap: var(--space-1);
		font-size: var(--type-sm);
	}
</style>
