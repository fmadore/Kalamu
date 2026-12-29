<script lang="ts">
	// The fields of an analysis: what to find in each document. Each field is a name, the kind of
	// answer it takes and, in the researcher's words, what belongs in it. Common fields are one
	// click away; keys are given by the core when the analysis is saved. An analysis can instead
	// give one row per entry (#171): its fields become the columns of a repeating group, its only
	// field, and each page is read on its own. An answer can come with the passages that show it
	// (#670), one or several with a limit; the entries of a ready-made prompt that quote the text
	// keep the fields it gave them. The core checks the fields when they are saved.
	import { tick } from 'svelte';
	import Icon from './Icon.svelte';
	import type { AnalysisSchema } from '#lib/bindings/AnalysisSchema.js';
	import type { Field } from '#lib/bindings/Field.js';
	import type { FieldKind } from '#lib/bindings/FieldKind.js';
	import { messages } from '#lib/i18n/index.js';
	import { moved } from '#lib/profiles.js';
	import { groupOf } from '#lib/records.js';

	let {
		schema = $bindable(),
		groups = false
	}: {
		schema: AnalysisSchema;
		/** Whether one row per entry is offered: for an analysis, not a table of contents. */
		groups?: boolean;
	} = $props();
	const m = messages();

	/** The kinds a researcher picks from; a repeating group is chosen by the switch above, and
	 * entries with several fields of their own that cite the text come with a preset. */
	type Kind = Exclude<FieldKind['type'], 'entries' | 'cited'> | 'supported';
	const kinds: Kind[] = ['text', 'list', 'choice', 'choices'];
	/** The kind as the list shows it; null for one that comes with a ready-made prompt. */
	function pickable(kind: FieldKind): Kind | null {
		if (kind.type === 'entries') return null;
		if (kind.type !== 'cited') return kind.type;
		const alone = kind.fields.length === 1 && kind.fields[0].kind.type === 'text';
		return kind.answer && alone ? 'supported' : null;
	}

	/** The repeating group, when the analysis gives one row per entry. */
	const group = $derived(groups ? groupOf(schema) : null);
	/** The fields edited: the group's columns, or the analysis's own fields. */
	const list = $derived(group?.kind.type === 'entries' ? group.kind.fields : schema.fields);
	/** An answer quotes the document's text: never a table of contents' entry, nor a column. */
	const offered = $derived<Kind[]>(groups && !group ? [...kinds, 'supported'] : kinds);
	/** Passages quoted from the text sit beside other fields, never in rows. */
	const quoting = $derived(schema.fields.some((f) => f.kind.type === 'cited'));

	const values = (kind: FieldKind) =>
		kind.type === 'choice' || kind.type === 'choices' ? kind.values : [];

	/** An answer over the passages that show it: one, until several are asked for. */
	const supported = (): FieldKind => ({
		type: 'cited',
		fields: [
			{
				key: '',
				label: m.fields.answerLabel,
				instructions: m.fields.answerInstructions,
				kind: { type: 'text' },
				reason: false
			}
		],
		max: 1,
		answer: true
	});
	/** How many answers at most, when several are first asked for. */
	const SEVERAL = 5;

	function kindOf(type: Kind, previous: FieldKind): FieldKind {
		if (type === 'supported') return supported();
		if (type === 'text') return { type };
		if (type === 'list') return { type, max: previous.type === 'list' ? previous.max : null };
		if (type === 'choice') return { type, values: values(previous) };
		return { type, values: values(previous) };
	}

	/** Puts the fields edited back where they belong. */
	function setList(fields: Field[]) {
		if (group) schema.fields = [{ ...group, kind: { type: 'entries', fields } }];
		else schema.fields = fields;
	}

	function update(i: number, change: Partial<Field>) {
		setList(list.map((f, j) => (j === i ? { ...f, ...change } : f)));
	}

	function move(i: number, by: number) {
		setList(moved(list, i, by));
	}

	function updateGroup(change: Partial<Field>) {
		if (group) schema.fields = [{ ...group, ...change }];
	}

	/** One row per entry, or one answer per document: the fields become the group's columns, or
	 * its columns the fields again. A column asks for no reason. */
	function toggleRows(on: boolean) {
		if (on && !group) {
			const columns: Field[] = schema.fields
				.filter((f) => f.kind.type !== 'entries')
				.map((f) => ({ ...f, reason: false }));
			if (columns.length === 0) {
				columns.push({
					key: '',
					label: m.fields.firstColumn,
					instructions: '',
					kind: { type: 'text' },
					reason: false
				});
			}
			schema.fields = [
				{
					key: '',
					label: m.fields.rowsLabel,
					instructions: m.fields.rowsInstructions,
					kind: { type: 'entries', fields: columns },
					reason: false
				}
			];
		} else if (!on && group?.kind.type === 'entries') {
			schema.fields = group.kind.fields;
		}
	}

	type Template = keyof typeof m.fields.templates;
	const templates: Template[] = [
		'summary',
		'people',
		'places',
		'organisations',
		'keywords',
		'tone',
		'supported',
		'custom'
	];
	const shown = $derived(groups ? templates : templates.filter((t) => t !== 'supported'));

	let rows = $state<HTMLOListElement>();
	/** The new field is the last one: its name is typed at once when it has none. */
	async function append(field: Field) {
		setList([...list, field]);
		if (field.label !== '') return;
		await tick();
		rows?.querySelector<HTMLInputElement>('li:last-child input')?.focus();
	}

	function add(template: Template) {
		const { label, instructions } = m.fields.templates[template];
		const kind: FieldKind =
			template === 'supported'
				? supported()
				: template === 'summary' || template === 'custom'
					? { type: 'text' }
					: template === 'tone'
						? { type: 'choice', values: [...m.fields.toneValues] }
						: { type: 'list', max: null };
		void append({
			key: '',
			// What these two are about is the researcher's to name.
			label: template === 'custom' || template === 'supported' ? '' : label,
			instructions,
			kind,
			reason: template === 'tone'
		});
	}

	function addColumn() {
		void append({
			key: '',
			label: '',
			instructions: '',
			kind: { type: 'text' },
			reason: false
		});
	}
</script>

<section class="fields" aria-labelledby="fields-title">
	<h2 id="fields-title">{group ? m.fields.columns : m.fields.title}</h2>
	{#if groups}
		<div class="rows-switch">
			<label class="inline">
				<input
					type="checkbox"
					checked={group !== null}
					disabled={quoting}
					aria-describedby="fields-rows-hint"
					onchange={(e) => toggleRows(e.currentTarget.checked)}
				/>
				{m.fields.rowsToggle}
			</label>
			<p class="muted small" id="fields-rows-hint">
				{quoting ? m.fields.rowsNotQuoting : m.fields.rowsHint}
			</p>
		</div>
	{/if}
	{#if group}
		<label class="field">
			<span>{m.fields.rowsWhich}</span>
			<textarea
				rows="2"
				value={group.instructions}
				oninput={(e) => updateGroup({ instructions: e.currentTarget.value })}></textarea>
		</label>
		<p class="muted small">{m.fields.columnsHint}</p>
	{:else}
		<p class="muted small">{m.fields.hint}</p>
	{/if}

	<ol bind:this={rows}>
		{#each list as field, i (i)}
			{const picked = $derived(pickable(field.kind))}
			<li class="field-row">
				<div class="top">
					<label class="field name">
						<span>{m.fields.name}</span>
						<input
							type="text"
							value={field.label}
							oninput={(e) => update(i, { label: e.currentTarget.value })}
						/>
					</label>
					{#if picked === null}
						<p class="field">
							<span>{m.fields.kind}</span>
							<span class="fixed">
								{field.kind.type === 'cited' && field.kind.answer
									? m.fields.kinds.supported
									: m.fields.kinds.cited}
							</span>
						</p>
					{:else}<label class="field kind">
							<span>{m.fields.kind}</span>
							<select
								value={picked}
								onchange={(e) => {
									const reason = field.reason && e.currentTarget.value !== 'supported';
									update(i, {
										kind: kindOf(e.currentTarget.value as Kind, field.kind),
										reason
									});
								}}
							>
								{#each offered as kind (kind)}
									<option value={kind}>{m.fields.kinds[kind]}</option>
								{/each}
							</select>
						</label>{/if}
					{#if field.kind.type === 'cited' && field.kind.answer}
						{const kind = $derived(field.kind)}
						<label class="field">
							<span>{m.fields.howMany}</span>
							<select
								value={kind.max === 1 ? 'one' : 'several'}
								onchange={(e) =>
									update(i, {
										kind: { ...kind, max: e.currentTarget.value === 'one' ? 1 : SEVERAL }
									})}
							>
								<option value="one">{m.fields.oneAnswer}</option>
								<option value="several">{m.fields.severalAnswers}</option>
							</select>
						</label>
					{/if}
					{#if field.kind.type === 'list' || (field.kind.type === 'cited' && field.kind.max !== 1)}
						{const kind = $derived(field.kind)}
						{const least = $derived(kind.type === 'cited' && kind.answer ? 2 : 1)}
						<label class="field max">
							<span>{m.fields.max}</span>
							<input
								type="number"
								min={least}
								max="200"
								value={kind.max ?? ''}
								oninput={(e) => {
									// A 1 on its way to 12 would close the box: it is one answer, chosen beside.
									const n = Number.parseInt(e.currentTarget.value, 10);
									update(i, { kind: { ...kind, max: n >= least ? n : null } });
								}}
							/>
						</label>
					{/if}
					<div class="order">
						<button
							class="btn sm icon"
							disabled={i === 0}
							aria-label={m.fields.up}
							title={m.fields.up}
							onclick={() => move(i, -1)}
						>
							<Icon name="up" />
						</button>
						<button
							class="btn sm icon"
							disabled={i === list.length - 1}
							aria-label={m.fields.down}
							title={m.fields.down}
							onclick={() => move(i, 1)}
						>
							<Icon name="down" />
						</button>
						<button
							class="btn sm icon ghost"
							aria-label={group ? m.fields.removeColumn(field.label) : m.fields.remove(field.label)}
							title={group ? m.fields.removeColumn(field.label) : m.fields.remove(field.label)}
							onclick={() => setList(list.filter((_, j) => j !== i))}
						>
							<Icon name="close" />
						</button>
					</div>
				</div>
				{#if field.kind.type === 'cited'}
					{const own = $derived(field.kind.fields)}
					<p class="muted small">
						{picked === null ? m.fields.citedNote : m.fields.supportedNote}
						{#if picked === null && own.length > 0}
							{m.fields.entryHolds(own.map((f) => f.label).join(', '))}
						{/if}
					</p>
					<p class="muted small">{m.fields.readsText}</p>
				{/if}
				{#if field.kind.type === 'choice' || field.kind.type === 'choices'}
					{const kind = $derived(field.kind)}
					<label class="field">
						<span>{m.fields.values}</span>
						<input
							type="text"
							placeholder={m.fields.valuesPlaceholder}
							value={kind.values.join(', ')}
							onchange={(e) =>
								update(i, {
									kind: {
										...kind,
										values: e.currentTarget.value
											.split(',')
											.map((v) => v.trim())
											.filter(Boolean)
									}
								})}
						/>
					</label>
				{/if}
				<label class="field">
					<span>{picked === 'supported' ? m.fields.whatCounts : m.fields.instructions}</span>
					<textarea
						rows="2"
						placeholder={picked === 'supported'
							? m.fields.whatCountsPlaceholder
							: m.fields.instructionsPlaceholder}
						value={field.instructions}
						oninput={(e) => update(i, { instructions: e.currentTarget.value })}></textarea>
				</label>
				{#if !group && field.kind.type !== 'cited'}
					<label class="inline">
						<input
							type="checkbox"
							checked={field.reason}
							onchange={(e) => update(i, { reason: e.currentTarget.checked })}
						/>
						{m.fields.reason}
					</label>
				{/if}
			</li>
		{/each}
	</ol>

	<div class="add">
		{#if group}
			<button class="btn sm" onclick={addColumn}>
				<Icon name="plus" size={14} />{m.fields.addColumn}
			</button>
		{:else}
			<span class="label">{m.fields.add}</span>
			{#each shown as template (template)}
				<button class="btn sm" onclick={() => add(template)}>
					<Icon name="plus" size={14} />{m.fields.templates[template].label}
				</button>
			{/each}
		{/if}
	</div>
</section>

<style>
	.fields {
		display: grid;
		gap: var(--space-2);
		padding-top: var(--space-3);
		border-top: 1px solid var(--line);
	}
	.rows-switch {
		display: grid;
		gap: var(--space-1);
	}
	ol {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
	}
	.field-row {
		display: grid;
		gap: var(--space-2);
		padding: var(--space-3) 0;
		border-bottom: 1px solid var(--line);
	}
	.top {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-3);
		align-items: end;
	}
	.name {
		flex: 1 1 12rem;
	}
	.fixed {
		display: flex;
		align-items: center;
		min-height: var(--control-md);
		font-size: var(--type-sm);
		color: var(--text-body);
	}
	/* As wide as the answer chosen, not as the longest there is, so a list's "At most" keeps its
	   place on the line. */
	.kind select {
		min-width: 12.375rem;
		field-sizing: content;
	}
	.max input {
		width: 5rem;
	}
	.order {
		display: flex;
		gap: var(--space-1);
		margin-left: auto;
	}
	.btn.icon {
		width: var(--control-sm);
		padding: 0;
	}
	textarea {
		font-size: var(--type-sm);
		min-height: 3.25rem;
	}
	.add {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
		align-items: center;
		padding-top: var(--space-2);
	}
</style>
