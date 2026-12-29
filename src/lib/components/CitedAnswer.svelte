<script lang="ts">
	// An answer that quotes the text: one card per entry (`CitedCard`), a theme's name over its
	// description and its quotations, or an answer over the passages that show it. An entry's
	// fields are typed anew, an entry or one quotation removed, an entry confirmed, one the model
	// had no words for put back (`CitedLeftOut`), each in the corrected answers and taken back
	// from its toast or its own button; a quotation's words are never changed. In a comparison
	// each set-up's cards stand under its siglum, not collated. What the engine could not find in
	// the text is said under them.
	import CitedCard from './CitedCard.svelte';
	import CitedEntryForm from './CitedEntryForm.svelte';
	import CitedLeftOut from './CitedLeftOut.svelte';
	import Icon from './Icon.svelte';
	import { siglum } from '#lib/apparatus.js';
	import type { Field } from '#lib/bindings/Field.js';
	import type { FieldAnswer } from '#lib/bindings/FieldAnswer.js';
	import type { Setup } from '#lib/bindings/Setup.js';
	import {
		cardsOf,
		citedOf,
		draftChanges,
		entryDraft,
		leftOutOf,
		ownFields,
		quoteStart,
		wordsNotShown,
		type Card,
		type LeftOut
	} from '#lib/cited.js';
	import type { CitedAnswers } from '#lib/citedAnswers.svelte.js';
	import { messages } from '#lib/i18n/index.js';

	let {
		field,
		setups,
		answersOf,
		modelOf,
		comparing,
		cited
	}: {
		field: Field;
		setups: Setup[];
		/** A set-up's answers as the researcher left them; none before it answered. */
		answersOf: (s: Setup) => FieldAnswer[] | null;
		/** A set-up's own answers, before the researcher corrected them. */
		modelOf: (s: Setup) => FieldAnswer[];
		comparing: boolean;
		cited: CitedAnswers;
	} = $props();
	const m = messages();
	const c = m.cited;

	const own = $derived(ownFields(field));
	/** The entry whose fields are being typed anew. */
	const isEditing = (s: Setup, entry: number) =>
		cited.editing?.setupId === s.id &&
		cited.editing.key === field.key &&
		cited.editing.entry === entry;

	/** The entry of the researcher's own being added to this field. */
	const adding = $derived(cited.adding?.key === field.key ? cited.adding : null);

	/** Whether an entry begins with a sentence (an answer) rather than a name: that field is then
	 * typed in a box, not on one line. */
	const sentences = $derived(field.kind.type === 'cited' && field.kind.answer === true);

	function startAdding(s: Setup) {
		cited.alone(() => {
			const draft = Object.fromEntries(own.map((f) => [f.key, '']));
			cited.adding = { setupId: s.id, key: field.key, draft };
		});
	}

	async function saveAdding(s: Setup, count: number) {
		if (!adding) return;
		const answers: Record<string, string> = {};
		for (const f of own) {
			const v = (adding.draft[f.key] ?? '').trim();
			if (v) answers[f.key] = v;
		}
		if (Object.keys(answers).length === 0) return;
		const title = (own[0] ? answers[own[0].key] : undefined) || field.label;
		const ok = await cited.change(
			s,
			field.key,
			[{ kind: 'add_entry', answers }],
			c.entryAdded(quoteStart(title, 10)),
			{ entry: count },
			null
		);
		if (ok) cited.adding = null;
	}

	function startEditing(s: Setup, entry: number) {
		const value = citedOf(answersOf(s) ?? [], field.key)?.entries[entry];
		if (!value) return;
		cited.alone(() => {
			const draft = entryDraft(value, own);
			cited.editing = { setupId: s.id, key: field.key, entry, draft, before: { ...draft } };
		});
	}

	function stopEditing(s: Setup, entry: number) {
		cited.editing = null;
		void cited.focus(s.id, field.key, { entry }, true);
	}

	async function saveEditing(s: Setup, entry: number) {
		const e = cited.editing;
		if (!e) return;
		const changes = draftChanges(e.draft, e.before).map((d) => ({
			kind: 'answer' as const,
			entry,
			key: d.key,
			value: d.value
		}));
		const at = { entry };
		if (changes.length > 0 && !(await cited.change(s, field.key, changes, m.review.saved, at, at)))
			return;
		// The form goes, and the focus with it to the entry's Edit.
		cited.editing = null;
		await cited.focus(s.id, field.key, at, true);
	}

	function removeEntry(s: Setup, card: Card, entry: number, count: number) {
		const said = card.title ? c.entryRemoved(quoteStart(card.title, 10)) : c.thisRemoved;
		const after = count > 1 ? { entry: Math.min(entry, count - 2) } : null;
		cited.alone(
			() =>
				void cited.change(s, field.key, [{ kind: 'remove_entry', entry }], said, after, { entry })
		);
	}

	function removeQuote(s: Setup, card: Card, entry: number, quotation: number) {
		const left = card.quotes.length - 1;
		const after = { entry, quote: left > 0 ? Math.min(quotation, left - 1) : undefined };
		void cited.change(
			s,
			field.key,
			[{ kind: 'remove_quotation', entry, quotation }],
			c.quoteRemoved,
			after,
			{ entry, quote: quotation }
		);
	}

	/** The researcher's word that an entry's passages support it, or takes it back: the button
	 * keeps the focus, and is what takes it back. */
	function confirm(s: Setup, entry: number, confirmed: boolean) {
		const at = { entry, act: 'confirm' as const };
		void cited.change(s, field.key, [{ kind: 'confirm', entry, confirmed }], null, at, at);
	}

	function putBack(s: Setup, entry: LeftOut, at: number) {
		const said = c.putBackDone(quoteStart(entry.title || field.label, 10));
		const after = { entry: entry.place };
		cited.alone(
			() => void cited.change(s, field.key, [{ kind: 'put_back', left_out: at }], said, after, null)
		);
	}

	function keys(e: KeyboardEvent) {
		if (e.key !== 'Escape' || !cited.editing) return;
		e.stopPropagation();
		const { setupId, entry } = cited.editing;
		cited.editing = null;
		void cited.focus(setupId, field.key, { entry }, true);
	}
</script>

{#each setups as s, i (s.id)}
	{const answers = $derived(answersOf(s))}
	{const value = $derived(answers ? citedOf(answers, field.key) : null)}
	{const cards = $derived(cardsOf(value, field, citedOf(modelOf(s), field.key)))}
	{const leftOut = $derived(leftOutOf(value, field))}
	{const first = $derived(!comparing && s.id === setups[0]?.id)}
	{#if answers}
		<div
			class="cited"
			data-cited="{s.id}/{field.key}"
			tabindex="-1"
			aria-label={comparing ? `${field.label} · ${s.label}` : field.label}
			role="group"
		>
			{#if comparing}
				<p class="who"><i class="siglum">{siglum(i)}</i> <span class="mono">{s.label}</span></p>
			{/if}
			{#if cards.length === 0}
				<p class="muted none">{m.review.noneFound}</p>
			{/if}
			<ol class="cards">
				{#each cards as card, e (e)}
					<li class="card" data-entry={e}>
						{#if isEditing(s, e) && cited.editing}
							{const edit = $derived(cited.editing)}
							<!-- svelte-ignore a11y_no_static_element_interactions -->
							<div class="edit" onkeydown={keys}>
								<CitedEntryForm
									fields={own}
									bind:draft={edit.draft}
									{sentences}
									save={m.common.save}
									busy={cited.busy}
									onsave={() => saveEditing(s, e)}
									oncancel={() => stopEditing(s, e)}
								/>
							</div>
						{:else}
							<CitedCard
								{card}
								{own}
								{cited}
								quotable={first}
								onedit={() => startEditing(s, e)}
								onremove={() => removeEntry(s, card, e, cards.length)}
								onremovequote={(n) => removeQuote(s, card, e, n)}
								onconfirm={(confirmed) => confirm(s, e, confirmed)}
							/>
						{/if}
					</li>
				{/each}
			</ol>
			{#if first}
				{#if adding?.setupId === s.id}
					<div class="card edit">
						<CitedEntryForm
							fields={own}
							bind:draft={adding.draft}
							{sentences}
							save={c.addEntry}
							busy={cited.busy}
							onsave={() => saveAdding(s, cards.length)}
							oncancel={() => (cited.adding = null)}
						/>
					</div>
				{:else}
					<div class="add-row">
						<button
							class="btn ghost sm"
							disabled={cited.busy}
							onclick={() => startAdding(s)}
							aria-label={c.addEntryTo(field.label)}
						>
							<Icon name="plus" size={12} />{c.addEntry}
						</button>
					</div>
				{/if}
			{/if}
			{#if leftOut.length > 0}
				<CitedLeftOut
					entries={leftOut}
					busy={cited.busy}
					onputback={(at) => putBack(s, leftOut[at], at)}
				/>
			{/if}
			{#if value}
				<!-- What an answer kept before Kalamu kept these words and entries only counts. -->
				{const words = $derived(wordsNotShown(value))}
				{const entries = $derived(value.dropped - leftOut.length)}
				{#if words > 0}<p class="muted none">{c.leftOut(words)}</p>{/if}
				{#if entries > 0}<p class="muted none">{c.dropped(entries)}</p>{/if}
			{/if}
		</div>
	{/if}
{/each}

<style>
	.cited {
		display: grid;
		gap: var(--space-3);
	}
	.cited + .cited {
		margin-top: var(--space-4);
	}
	.cited:focus-visible {
		outline: var(--focus-width) solid var(--focus);
		outline-offset: 2px;
	}
	.who {
		font-family: var(--font-ui);
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	.who .siglum {
		margin-right: 0.35em;
	}
	.cards {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-3);
	}
	.card {
		display: grid;
		gap: var(--space-2);
		padding: var(--space-3) var(--space-4);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		background: var(--surface-1);
	}
	.add-row {
		display: flex;
		font-family: var(--font-ui);
	}
	.edit {
		display: grid;
		gap: var(--space-2);
		font-family: var(--font-ui);
	}
	.none {
		margin: 0;
		font-family: var(--font-ui);
		font-size: var(--type-sm);
	}
</style>
