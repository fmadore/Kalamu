<script lang="ts">
	// Prompts › Question sets: the closed questions a quick decision asks of each file, saved
	// under a name. The list of saved sets, and one open in the editor: its name, its questions,
	// Save, Duplicate, Delete, Export and Import. Each change but typing is an edit made in Rust
	// (`edit_question_set`), which also says what keeps the set from being saved; nothing here
	// decides what a set may hold. Nothing is sent anywhere: the sets stay on this computer.
	import { onMount, tick } from 'svelte';
	import Icon from './Icon.svelte';
	import QuestionCard from './QuestionCard.svelte';
	import type { EditedQuestions } from '#lib/bindings/EditedQuestions.js';
	import type { QuestionEdit } from '#lib/bindings/QuestionEdit.js';
	import type { QuestionProblem } from '#lib/bindings/QuestionProblem.js';
	import type { SavedQuestions } from '#lib/bindings/SavedQuestions.js';
	import { Action } from '#lib/action.svelte.js';
	import { ask, askForFolders, pickQuestionsFile, pickQuestionsSave } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { blankQuestion, blankSet, controlOf, problemAt, problemText } from '#lib/questionSets.js';
	import { api } from '#lib/tauri.js';
	import { guardDraft, leaveThen } from '#lib/nav.svelte.js';
	import { toast } from '#lib/toast.svelte.js';

	let { setId }: { setId?: string } = $props();

	const m = messages();
	const q = m.questions;

	let sets = $state<SavedQuestions[]>([]);
	let selectedId = $state<string | null>(null);
	let draft = $state<SavedQuestions | null>(null);
	/** The draft as it was opened, to tell whether leaving it would lose anything. */
	let openedAs = $state('null');
	/** The keys saving would give, as Rust last said. */
	let keys = $state<string[]>([]);
	/** What each question held in the kinds of answer it had before, as Rust last said. */
	let held = $state.raw<EditedQuestions['held']>([]);
	/** What keeps the draft from being saved, as Rust last said. */
	let problem = $state<QuestionProblem | null>(null);
	/** Whether Save was tried: problems are shown from then on, not while a set is being written. */
	let tried = $state(false);
	const action = new Action();
	/** The edits and checks sent, one after another, so each starts from the set the last left. */
	let pending: Promise<unknown> = Promise.resolve();

	const selected = $derived(sets.find((s) => s.id === selectedId) ?? null);
	const isNew = $derived(draft?.id === '');
	const dirty = $derived(!!draft && (isNew || JSON.stringify(draft) !== openedAs));
	const shown = $derived(tried ? problem : null);

	async function load(keep?: string | null) {
		sets = await api.listQuestionSets();
		open(keep ?? selectedId ?? setId ?? sets[0]?.id ?? null);
	}

	function open(id: string | null) {
		selectedId = id;
		const s = sets.find((x) => x.id === id);
		show(s ? structuredClone($state.snapshot(s)) : null);
	}

	function show(set: SavedQuestions | null) {
		draft = set;
		openedAs = JSON.stringify(set);
		tried = false;
		problem = null;
		keys = [];
		held = [];
		if (set) void send(null);
	}

	/**
	 * Sends an edit (none: a check of the set as typed), after those already sent. An edit's set
	 * replaces the draft; a check's only says the keys and the problem, so typing is never undone.
	 * `focus` names the control to move to once the set is shown.
	 */
	function send(edit: QuestionEdit | null, focus?: string) {
		pending = pending.then(async () => {
			if (!draft) return;
			const from = draft;
			try {
				const edited = await api.editQuestionSet($state.snapshot(from), edit, held);
				// Another set was opened meanwhile: this answer is not about it.
				if (draft !== from) return;
				if (edit) draft = edited.saved;
				held = edited.held;
				keys = edited.keys;
				problem = edited.problem ?? null;
				action.error = null;
			} catch (e) {
				action.fail(e);
			}
			if (focus) {
				await tick();
				document.getElementById(focus)?.focus();
			}
		});
		return pending;
	}

	let typing: ReturnType<typeof setTimeout> | undefined;
	/** A text typed: checked again once the typing pauses. */
	function typed() {
		clearTimeout(typing);
		typing = setTimeout(() => void send(null), 250);
	}

	function create() {
		selectedId = null;
		action.error = null;
		show(blankSet(q.newName));
		void tick().then(() => document.getElementById('questions-name')?.focus());
	}

	async function save() {
		clearTimeout(typing);
		await send(null);
		if (!draft) return;
		if (problem) {
			// Shown from now on, and the control it concerns focused, so its sentence is read.
			tried = true;
			const control = controlOf(problem);
			await tick();
			if (control) document.getElementById(control)?.focus();
			return;
		}
		const snapshot = $state.snapshot(draft);
		await action.run(
			() => api.saveQuestionSet(snapshot),
			async (stored) => {
				toast(q.saved);
				await load(stored.id);
			}
		);
	}

	/** Runs a change of the list, then reads the sets again, the one it names open. */
	const run = (work: () => Promise<string | null | undefined | void>) =>
		action.run(work, (keep) => load(keep ?? undefined));

	onMount(() => {
		void action.run(() => load());
		return guardDraft({
			dirty: () => dirty,
			discard: () => open(selectedId)
		});
	});
</script>

<section class="intro" aria-labelledby="questions-title">
	<h2 id="questions-title">{q.title}</h2>
	<p class="lede">{q.hint}</p>
</section>

<div class="layout">
	<section class="list" aria-labelledby="questions-title">
		<div class="row">
			<button class="btn sm primary" onclick={() => leaveThen(create)}>
				<Icon name="plus" size={14} />{q.newSet}
			</button>
			<button
				class="btn sm"
				onclick={() =>
					run(async () => {
						const path = await pickQuestionsFile();
						if (!path) return;
						const imported = await api.importQuestionSets(path);
						toast(q.imported(imported.length));
						return imported[0]?.id;
					})}
			>
				{q.import}
			</button>
			<button
				class="btn sm"
				disabled={!selected}
				onclick={() =>
					run(async () => {
						if (!selected) return;
						const path = await pickQuestionsSave(selected.name);
						// The file is written beside itself first: in the Mac App Store's build, its
						// folder is asked for.
						if (path && (await askForFolders([path]))) {
							await api.exportQuestionSets([selected.id], path);
						}
						return selected.id;
					})}
			>
				{q.export}
			</button>
		</div>
		{#if action.error && !draft}<p class="chip danger" role="alert">{action.error}</p>{/if}
		{#if sets.length === 0}
			<p class="muted small">{q.empty}</p>
		{:else}
			<ul>
				{#each sets as s (s.id)}
					<li>
						<button
							class={['item', { active: s.id === selectedId }]}
							aria-current={s.id === selectedId ? 'true' : undefined}
							onclick={() => leaveThen(() => open(s.id))}
						>
							<span>{s.name}</span>
							<span class="chip">{q.count(s.questions.length)}</span>
						</button>
					</li>
				{/each}
			</ul>
		{/if}
	</section>

	{#if draft}
		{const nameProblem = $derived(problemAt(shown, 'name'))}
		{const listProblem = $derived(problemAt(shown, 'questions'))}
		{const setProblem = $derived(problemAt(shown, 'set'))}
		<section class="editor card" aria-label={draft.name || q.newSet}>
			<div class="field">
				<label class="label" for="questions-name">{q.name}</label>
				<input
					id="questions-name"
					type="text"
					bind:value={draft.name}
					aria-invalid={nameProblem ? true : undefined}
					aria-describedby={nameProblem ? 'questions-name-problem' : undefined}
					oninput={typed}
				/>
				{#if nameProblem}
					<small class="problem" id="questions-name-problem">{problemText(nameProblem, m)}</small>
				{/if}
			</div>
			<div class="field">
				<label class="label" for="questions-description">{q.description}</label>
				<input
					id="questions-description"
					type="text"
					bind:value={draft.description}
					aria-describedby="questions-description-hint"
				/>
				<small class="muted" id="questions-description-hint">{q.descriptionHint}</small>
			</div>

			<h3 class="label">{q.questionsTitle}</h3>
			<p class="muted small">{q.questionsHint}</p>
			<ol class="questions">
				{#each draft.questions as _, i (i)}
					<li>
						<QuestionCard
							bind:question={draft.questions[i]}
							index={i}
							count={draft.questions.length}
							given={keys[i] ?? ''}
							problem={shown}
							onedit={send}
							ontyped={typed}
						/>
					</li>
				{/each}
			</ol>
			{#if listProblem}
				<small class="problem">{problemText(listProblem, m)}</small>
			{/if}
			<div>
				<button
					id="add-question"
					class="btn sm"
					onclick={() =>
						send(
							{ edit: 'add', question: blankQuestion() },
							`question-${draft?.questions.length ?? 0}-text`
						)}
				>
					<Icon name="plus" size={14} />{q.addQuestion}
				</button>
			</div>

			{#if setProblem}<p class="chip danger">{problemText(setProblem, m)}</p>{/if}
			{#if action.error}<p class="chip danger" role="alert">{action.error}</p>{/if}
			<div class="actions">
				<button class="btn primary" disabled={!dirty || action.busy} onclick={save}>
					{q.save}
				</button>
				{#if isNew || !selected}
					<button class="btn ghost" onclick={() => open(sets[0]?.id ?? null)}>{q.discard}</button>
				{:else}
					<button
						class="btn"
						onclick={() =>
							leaveThen(
								() =>
									void run(
										async () =>
											(await api.duplicateQuestionSet(selected.id, q.copyName(selected.name))).id
									)
							)}
					>
						{q.duplicate}
					</button>
					<button
						class="btn danger"
						onclick={() =>
							run(async () => {
								if (
									!(await ask(q.deleteConfirm(selected.name), {
										ok: q.delete,
										cancel: m.common.cancel
									}))
								)
									return selected.id;
								await api.deleteQuestionSet(selected.id);
								selectedId = null;
								openedAs = 'null';
								draft = null;
								return null;
							})}
					>
						{q.delete}
					</button>
				{/if}
				{#if dirty && !isNew}<span class="muted small">{q.unsaved}</span>{/if}
			</div>
		</section>
	{/if}
</div>

<style>
	.intro {
		padding: var(--space-4) var(--space-5) 0;
	}
	.intro h2 {
		margin: 0;
	}
	.intro .lede {
		max-width: 48rem;
	}
	.layout {
		display: grid;
		grid-template-columns: minmax(16rem, 22rem) 1fr;
		gap: var(--space-6);
		align-items: start;
		padding: var(--space-4) var(--space-5) 0;
	}
	.list {
		display: grid;
		gap: var(--space-2);
		align-content: start;
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
	.small {
		font-size: var(--type-sm);
	}
	ul,
	ol {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: 2px;
	}
	.questions {
		gap: var(--space-3);
	}
	.item {
		width: 100%;
		display: flex;
		justify-content: space-between;
		gap: var(--space-2);
		align-items: center;
		text-align: left;
		padding: var(--space-2) var(--space-3);
		border: 0;
		border-radius: var(--radius-control);
		background: transparent;
		font-size: var(--type-sm);
		cursor: pointer;
	}
	.item:hover {
		background: var(--wash);
	}
	.item.active {
		background: var(--surface-2);
		box-shadow: var(--shadow-raised);
		color: var(--text-bright);
		font-weight: 500;
	}
	.editor {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
		padding: var(--space-4) 0 var(--space-5);
		min-width: 0;
	}
	.editor h3 {
		margin: var(--space-2) 0 0;
	}
	.problem {
		display: block;
		color: var(--danger-text);
		font-size: var(--type-sm);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
		align-items: center;
	}
	@media (max-width: 1000px) {
		.layout {
			grid-template-columns: 1fr;
		}
	}
	@media (max-width: 820px) {
		.layout,
		.intro {
			padding-inline: var(--space-4);
		}
	}
</style>
