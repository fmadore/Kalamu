<script lang="ts">
	import { onMount } from 'svelte';
	import FieldsEditor from './FieldsEditor.svelte';
	import Icon from './Icon.svelte';
	import QuestionSets from './QuestionSets.svelte';
	import type { Preset } from '#lib/bindings/Preset.js';
	import type { Task } from '#lib/bindings/Task.js';
	import { Action } from '#lib/action.svelte.js';
	import { messages, promptTranslation, translatedCopy } from '#lib/i18n/index.js';
	import { ask, askForFolders, pickPresetFile, pickJsonSave } from '#lib/dialogs.js';
	import { quotesText } from '#lib/research.js';
	import { api } from '#lib/tauri.js';
	import { backShortcut } from '#lib/platform.js';
	import { back, canGoBack, guardDraft, leaveThen, previousView } from '#lib/nav.svelte.js';
	import { toast } from '#lib/toast.svelte.js';

	let {
		presetId,
		tab: opening,
		questionSetId
	}: { presetId?: string; tab?: 'prompts' | 'questions'; questionSetId?: string } = $props();

	const m = messages();
	/** The dictionary's prompt: listed apart, its answer's fields fixed. */
	const DICTIONARY = 'dictionary.merges';

	let presets = $state<Preset[]>([]);
	let selectedId = $state<string | null>(null);
	let draft = $state<Preset | null>(null);
	/** The draft as it was opened, to tell whether leaving it would lose anything. */
	let openedAs = 'null';
	const action = new Action();
	/** Prompts, or the question sets kept beside them (a quick decision's), each its own tab. */
	type Tab = 'prompts' | 'questions';
	const TABS: Tab[] = ['prompts', 'questions'];
	// The tab the screen was opened at; the researcher's own choice afterwards.
	// svelte-ignore state_referenced_locally
	let tab = $state<Tab>(opening ?? 'prompts');

	/** Another tab, once a draft that would be lost is asked about. */
	function chooseTab(next: Tab, focus = false) {
		if (next === tab) return;
		leaveThen(() => {
			tab = next;
			if (focus) document.getElementById(`prompts-tab-${next}`)?.focus();
		});
	}

	function onTabKey(event: KeyboardEvent) {
		const i = TABS.indexOf(tab);
		const next =
			event.key === 'ArrowRight' || event.key === 'ArrowLeft'
				? TABS[(i + 1) % TABS.length]
				: event.key === 'Home'
					? TABS[0]
					: event.key === 'End'
						? TABS[TABS.length - 1]
						: null;
		if (!next) return;
		event.preventDefault();
		chooseTab(next, true);
	}
	/** The original English shown in place of a default's translation, until asked again. */
	let showOriginal = $state(false);

	const selected = $derived(presets.find((p) => p.id === selectedId) ?? null);
	/** A prompt being written from nothing, not yet saved: it has no id until it is. */
	const isNew = $derived(draft?.id === '');
	const dirty = $derived(
		isNew ||
			(!!draft &&
				!!selected &&
				(draft.name !== selected.name ||
					draft.description !== selected.description ||
					draft.instructions !== selected.instructions ||
					draft.user_prompt !== selected.user_prompt ||
					(draft.merge_instructions ?? null) !== (selected.merge_instructions ?? null) ||
					(draft.question ?? '') !== (selected.question ?? '') ||
					(draft.themes ?? '') !== (selected.themes ?? '') ||
					!!draft.dense !== !!selected.dense ||
					JSON.stringify(draft.schema) !== JSON.stringify(selected.schema)))
	);

	/**
	 * An unmodified default's text in the interface language, to read only (#435): the model is
	 * sent the English, which is what is edited and saved. None once the text is edited, for the
	 * researcher's own prompts, and in English.
	 */
	const translation = $derived(draft ? promptTranslation(draft) : null);
	/** The translation, while it is shown in place of the English. */
	const reading = $derived(showOriginal ? null : translation);

	async function load(keep?: string) {
		presets = await api.listPresets();
		select(keep ?? selectedId ?? presetId ?? presets[0]?.id ?? null);
	}

	/** A new prompt for a task: its instructions empty for the researcher's own, the rest (the
	 * request, and an analysis's or a table of contents' fields) from the task's default prompt,
	 * which a new one of those tasks cannot be saved without. */
	function blank(task: Task): Preset {
		const base = presets.find((p) => p.task === task && p.builtin && p.id !== DICTIONARY);
		const copy = base ? structuredClone($state.snapshot(base)) : null;
		return {
			id: '',
			task,
			name: draft?.id === '' ? draft.name : m.prompts.newName,
			description: '',
			instructions: draft?.id === '' ? draft.instructions : '',
			user_prompt: copy?.user_prompt ?? '',
			builtin: false,
			modified: false,
			dense: false,
			...(copy?.schema ? { schema: copy.schema } : {}),
			...(copy?.merge_instructions ? { merge_instructions: copy.merge_instructions } : {})
		};
	}

	function create() {
		action.error = null;
		selectedId = null;
		draft = blank(selected?.task ?? 'text_extraction');
		openedAs = JSON.stringify(draft);
	}

	function select(id: string | null) {
		selectedId = id;
		const p = presets.find((x) => x.id === id);
		draft = p ? structuredClone($state.snapshot(p)) : null;
		openedAs = JSON.stringify(draft);
	}

	/** Runs a change, then reads the prompts again, the one it names chosen. */
	const run = (work: () => Promise<string | undefined | void>) =>
		action.run(work, (keep) => load(keep ?? undefined));

	const tasks: Task[] = [
		'text_extraction',
		'text_correction',
		'translation',
		'audio_transcription',
		'analysis',
		'contents'
	];

	onMount(() => {
		void action.run(() => load());
		return guardDraft({
			dirty: () => JSON.stringify(draft) !== openedAs,
			discard: () => select(selectedId)
		});
	});
</script>

<header class="masthead">
	<div>
		<!-- Back to the screen Prompts was opened from, New job's form as it was left; an unsaved
		     prompt is asked about first (`back` goes through `leaveThen`). -->
		{#if canGoBack()}
			{const keys = $derived(backShortcut())}
			{const label = $derived(previousView()?.name === 'new' ? m.prompts.backToNewJob : m.nav.back)}
			<button class="back" title={keys ? `${label} (${keys})` : undefined} onclick={back}>
				<Icon name="back" size={14} />{label}
			</button>
		{/if}
		<h1 id="prompts-title">{m.prompts.title}</h1>
		{#if tab === 'prompts'}<p class="lede">{m.prompts.hint}</p>{/if}
	</div>
</header>

<!-- The question sets sit beside the prompts, one tab away: someone who never uses them sees
     Prompts as it always was. -->
<div
	class="tabs"
	role="tablist"
	aria-label={m.questions.tabsLabel}
	tabindex="-1"
	onkeydown={onTabKey}
>
	{#each TABS as t (t)}
		<button
			id="prompts-tab-{t}"
			class="tab"
			role="tab"
			aria-selected={tab === t}
			aria-controls="prompts-panel"
			tabindex={tab === t ? 0 : -1}
			onclick={() => chooseTab(t)}
		>
			{t === 'prompts' ? m.questions.promptsTab : m.questions.tab}
		</button>
	{/each}
</div>

<div id="prompts-panel" role="tabpanel" aria-labelledby="prompts-tab-{tab}">
	{#if tab === 'questions'}
		<QuestionSets setId={questionSetId} />
	{:else}
		<div class="layout">
			<section class="list" aria-labelledby="prompts-title">
				<div class="row">
					<button class="btn sm" onclick={() => leaveThen(create)}>
						<Icon name="plus" size={14} />{m.prompts.newPrompt}
					</button>
					<button
						class="btn sm"
						onclick={() =>
							run(async () => {
								const path = await pickPresetFile();
								if (!path) return;
								const imported = await api.importPresets(path);
								toast(m.prompts.imported(imported.length));
								return imported[0]?.id;
							})}
					>
						{m.prompts.import}
					</button>
					<button
						class="btn sm"
						disabled={!selected}
						onclick={() =>
							run(async () => {
								if (!selected) return;
								const path = await pickJsonSave(selected.name);
								// The file is written beside itself first: in the Mac App Store's
								// build, its folder is asked for.
								if (!path || !(await askForFolders([path]))) return;
								await api.exportPresets([selected.id], path);
							})}
					>
						{m.prompts.export}
					</button>
				</div>
				<!-- The prompts could not be read: said here, where the list would be. -->
				{#if action.error && !draft}<p class="chip danger" role="alert">{action.error}</p>{/if}
				{#each tasks as task (task)}
					<h2 class="label group">{m.task[task]}</h2>
					{#if task === 'analysis'}<p class="muted small">{m.prompts.analysisHint}</p>{/if}
					{#if task === 'contents'}<p class="muted small">{m.prompts.contentsHint}</p>{/if}
					<ul>
						{#each presets.filter((p) => p.task === task && p.id !== DICTIONARY) as p (p.id)}
							<li>
								<button
									class={['item', { active: p.id === selectedId }]}
									onclick={() => leaveThen(() => select(p.id))}
								>
									<span>{p.name}</span>
									<span class="chip">
										{p.modified
											? m.prompts.modified
											: p.builtin
												? m.prompts.builtin
												: m.prompts.own}
									</span>
								</button>
							</li>
						{/each}
					</ul>
				{/each}
				{#each presets.filter((p) => p.id === DICTIONARY) as p (p.id)}
					<h2 class="label group">{m.prompts.dictionary}</h2>
					<p class="muted small">{m.prompts.dictionaryHint}</p>
					<ul>
						<li>
							<button
								class={['item', { active: p.id === selectedId }]}
								onclick={() => leaveThen(() => select(p.id))}
							>
								<span>{p.name}</span>
								<span class="chip">{p.modified ? m.prompts.modified : m.prompts.builtin}</span>
							</button>
						</li>
					</ul>
				{/each}
			</section>

			{#if draft && (selected || isNew)}
				<section class="editor card" aria-label={draft.name}>
					{#if draft.id !== DICTIONARY}
						<!-- The task a prompt belongs to, which New job offers it for: chosen while it is new. -->
						<div class="field">
							{#if isNew}
								<label class="label" for="prompt-task">{m.prompts.task}</label>
								<select
									id="prompt-task"
									value={draft.task}
									onchange={(e) => (draft = blank(e.currentTarget.value as Task))}
								>
									{#each tasks as task (task)}
										<option value={task}>{m.task[task]}</option>
									{/each}
								</select>
								<p class="muted small">{m.prompts.newHint}</p>
							{:else}
								<span>{m.prompts.task}</span>
								<p class="task-of"><Icon name={draft.task} size={14} />{m.task[draft.task]}</p>
							{/if}
							<p class="muted small">{m.prompts.taskHint}</p>
						</div>
					{/if}
					<label class="field">
						<span>{m.prompts.name}</span>
						<input type="text" bind:value={draft.name} />
					</label>
					<label class="field">
						<span>{m.prompts.description}</span>
						<input type="text" bind:value={draft.description} />
					</label>
					{#if translation}
						<!-- A default's text in the interface language, for reading; the English is what is
				     sent, edited and saved, one click away (#435). -->
						<div class="translated" role="note">
							<p>
								<Icon name="translation" size={14} />
								<span>{m.prompts.translated} {m.prompts.translatedMarks}</span>
							</p>
							<div class="row">
								<button
									class="btn sm"
									aria-pressed={showOriginal}
									onclick={() => (showOriginal = !showOriginal)}
								>
									{showOriginal ? m.prompts.showTranslation : m.prompts.showOriginal}
								</button>
								{#if selected && selected.id !== DICTIONARY}
									<button
										class="btn sm"
										aria-describedby="prompt-translated-copy"
										onclick={() =>
											run(async () => {
												const copy = translatedCopy(
													$state.snapshot(selected),
													m.prompts.copyName(selected.name)
												);
												return copy ? (await api.savePreset(copy)).id : selected.id;
											})}
									>
										{m.prompts.duplicateTranslated}
									</button>
								{/if}
							</div>
							{#if selected && selected.id !== DICTIONARY}
								<small class="muted" id="prompt-translated-copy">
									{m.prompts.duplicateTranslatedHint}
								</small>
							{/if}
						</div>
					{/if}
					<label class={['field', { grow: !draft.schema }]}>
						<span>{m.prompts.instructions}</span>
						{#if reading}
							<textarea
								class={['mono', { tall: !!draft.schema }]}
								readonly
								lang={m.locale.tag}
								value={reading.instructions}></textarea>
						{:else}
							<textarea
								class={['mono', { tall: !!draft.schema }]}
								lang={translation ? 'en' : undefined}
								bind:value={draft.instructions}
								placeholder={isNew ? m.prompts.instructionsPlaceholder : undefined}></textarea>
						{/if}
					</label>
					<label class="field">
						<span>
							{draft.schema && draft.task === 'analysis'
								? m.prompts.userPromptDocument
								: m.prompts.userPrompt}
						</span>
						{#if reading}
							<textarea class="short mono" readonly lang={m.locale.tag} value={reading.request}
							></textarea>
						{:else}
							<textarea
								class="short mono"
								lang={translation ? 'en' : undefined}
								bind:value={draft.user_prompt}></textarea>
						{/if}
					</label>
					{#if draft.task === 'analysis' && quotesText(draft.schema)}
						<!-- What the research is about, sent with each document as "Analyse this interview"
				     sends the description typed there; kept here for many interviews. -->
						<label class="field">
							<span>{m.prompts.question}</span>
							<textarea
								class="short"
								value={draft.question ?? ''}
								aria-describedby="prompt-question-hint"
								oninput={(e) => {
									if (draft) draft.question = e.currentTarget.value;
								}}></textarea>
							<small class="muted" id="prompt-question-hint">{m.prompts.questionHint}</small>
						</label>
						<label class="field">
							<span>{m.prompts.themes}</span>
							<textarea
								class="short"
								value={draft.themes ?? ''}
								aria-describedby="prompt-themes-hint"
								oninput={(e) => {
									if (draft) draft.themes = e.currentTarget.value;
								}}></textarea>
							<small class="muted" id="prompt-themes-hint">{m.prompts.themesHint}</small>
						</label>
					{/if}
					{#if draft.task === 'text_extraction'}
						<!-- How much text a page carries, which sizes the pages sent together in one call. -->
						<div class="field">
							<label class="inline">
								<input
									type="checkbox"
									checked={!!draft.dense}
									aria-describedby="prompt-dense-hint"
									onchange={(e) => {
										if (draft) draft.dense = e.currentTarget.checked;
									}}
								/>
								{m.prompts.dense}
							</label>
							<p class="muted small" id="prompt-dense-hint">{m.prompts.denseHint}</p>
						</div>
					{/if}
					{#if draft.task === 'contents'}
						<!-- The second step: how the pages' readings are combined into entries. -->
						<label class="field">
							<span>{m.prompts.mergeInstructions}</span>
							{#if reading?.merge}
								<textarea class="mono tall" readonly lang={m.locale.tag} value={reading.merge}
								></textarea>
							{:else}
								<textarea
									class="mono tall"
									lang={translation ? 'en' : undefined}
									value={draft.merge_instructions ?? ''}
									oninput={(e) => {
										if (draft) draft.merge_instructions = e.currentTarget.value;
									}}></textarea>
							{/if}
						</label>
					{/if}
					{#if draft.id === DICTIONARY}
						<p class="muted small">{m.prompts.dictionaryFields}</p>
					{:else if draft.schema}
						<FieldsEditor bind:schema={draft.schema} groups={draft.task === 'analysis'} />
					{/if}
					{#if action.error}<p class="chip danger">{action.error}</p>{/if}
					<div class="actions">
						<button
							class="btn primary"
							disabled={!dirty}
							onclick={() => run(async () => (await api.savePreset($state.snapshot(draft)!)).id)}
						>
							{m.prompts.save}
						</button>
						{#if isNew || !selected}
							<button class="btn ghost" onclick={() => select(presets[0]?.id ?? null)}>
								{m.prompts.discard}
							</button>
						{:else if selected.id !== DICTIONARY}
							<button
								class="btn"
								onclick={() =>
									run(
										async () =>
											(await api.duplicatePreset(selected.id, m.prompts.copyName(selected.name))).id
									)}
							>
								{m.prompts.duplicate}
							</button>
						{/if}
						{#if selected?.modified}
							<button
								class="btn"
								onclick={() =>
									run(async () => {
										if (
											!(await ask(m.prompts.resetConfirm(selected.name), {
												ok: m.prompts.reset,
												cancel: m.common.cancel
											}))
										)
											return selected.id;
										await api.deletePreset(selected.id);
										return selected.id;
									})}
							>
								{m.prompts.reset}
							</button>
						{:else if selected && !selected.builtin}
							<button
								class="btn danger"
								onclick={() =>
									run(async () => {
										if (
											!(await ask(m.prompts.deleteConfirm(selected.name), {
												ok: m.prompts.delete,
												cancel: m.common.cancel
											}))
										)
											return selected.id;
										await api.deletePreset(selected.id);
										selectedId = null;
										return undefined;
									})}
							>
								{m.prompts.delete}
							</button>
						{/if}
						{#if dirty && !isNew}<span class="muted small">{m.prompts.unsaved}</span>{/if}
					</div>
				</section>
			{/if}
		</div>
	{/if}
</div>

<style>
	.tabs {
		display: flex;
		gap: 0.125rem;
		border-bottom: 1px solid var(--line);
		padding: 0 var(--space-5);
	}
	.tab {
		padding: var(--space-2) 0.625rem;
		border: 0;
		border-bottom: 2px solid transparent;
		margin-bottom: -1px;
		background: none;
		color: var(--text-muted);
		font: inherit;
		font-size: var(--type-sm);
		white-space: nowrap;
		cursor: pointer;
	}
	.tab:hover {
		color: var(--text-bright);
	}
	.tab[aria-selected='true'] {
		color: var(--text-bright);
		border-bottom-color: var(--ink);
		font-weight: 600;
	}
	.tab:focus-visible {
		outline: var(--focus-width) solid var(--focus);
		outline-offset: -2px;
	}
	.layout {
		display: grid;
		grid-template-columns: minmax(16rem, 22rem) 1fr;
		gap: var(--space-6);
		align-items: start;
		padding: var(--space-5) var(--space-5) 0;
		height: calc(100vh - 6rem);
	}
	.list {
		display: grid;
		gap: var(--space-2);
		align-content: start;
		overflow: auto;
		max-height: 100%;
	}
	.small {
		font-size: var(--type-sm);
	}
	.inline {
		display: inline-flex;
		gap: var(--space-2);
		align-items: center;
		font-size: var(--type-sm);
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
	.task-of {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		color: var(--text-bright);
		font-weight: 500;
	}
	#prompt-task {
		max-width: 22rem;
	}
	.group {
		margin-top: var(--space-3);
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: 2px;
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
		height: 100%;
		min-height: 0;
		overflow: auto;
	}
	.editor > * {
		flex-shrink: 0;
	}
	.tall {
		min-height: 12rem;
	}
	.grow {
		flex: 1 0 auto;
		min-height: 12rem;
		display: flex;
		flex-direction: column;
	}
	.grow textarea {
		flex: 1;
		min-height: 10rem;
	}
	textarea {
		font-size: var(--type-sm);
	}
	.short {
		min-height: 4rem;
	}
	.translated {
		display: grid;
		gap: var(--space-2);
		padding: var(--space-3) var(--space-4);
		border-radius: var(--radius-control);
		background: var(--wash);
		font-size: var(--type-sm);
	}
	.translated p {
		display: flex;
		gap: var(--space-2);
		align-items: baseline;
		margin: 0;
	}
	.actions {
		display: flex;
		gap: var(--space-2);
		align-items: center;
	}
	@media (max-width: 1000px) {
		.layout {
			grid-template-columns: 1fr;
			height: auto;
		}
		.list {
			max-height: none;
		}
	}
	@media (max-width: 820px) {
		.layout {
			padding: var(--space-4);
		}
	}
</style>
