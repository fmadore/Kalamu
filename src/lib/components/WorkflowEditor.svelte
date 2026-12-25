<script lang="ts">
	// One workflow: its name and steps, each a saved pipeline or a prompt on the model New job
	// would offer, with what it reads and whether to stop for a review after it. A step of one
	// set-up can take another prompt. Saving makes a new version; a saved workflow can be run.
	import { onMount } from 'svelte';
	import Icon from './Icon.svelte';
	import RunStart from './RunStart.svelte';
	import TermLink from './TermLink.svelte';
	import WorkflowDiagram from './WorkflowDiagram.svelte';
	import type { Pipeline } from '#lib/bindings/Pipeline.js';
	import type { Preset } from '#lib/bindings/Preset.js';
	import type { SourceFile } from '#lib/bindings/SourceFile.js';
	import type { StepInput } from '#lib/bindings/StepInput.js';
	import type { Task } from '#lib/bindings/Task.js';
	import type { Workflow } from '#lib/bindings/Workflow.js';
	import { describeError, errorStep } from '#lib/errors.js';
	import { languageLabel, offeredLanguages } from '#lib/languages.js';
	import { MODES, rulesFor, taskOf } from '#lib/newJob.js';
	import { acceptsPrompt, findModel, readsImages, replacedModel } from '#lib/newJobModels.js';
	import { messages, shownName } from '#lib/i18n/index.js';
	import { forget, go, guardDraft, returnTo } from '#lib/nav.svelte.js';
	import { modelsOf } from '#lib/offlineList.js';
	import { app, type FromProject } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { baseName } from '#lib/paths.js';
	import { ask, askForFolders, pickJsonSave } from '#lib/dialogs.js';
	import { api } from '#lib/tauri.js';
	import type { StepEdit } from '#lib/bindings/StepEdit.js';
	import type { StepOffer } from '#lib/bindings/StepOffer.js';
	import { blankWorkflow, type Example } from '#lib/workflows.js';

	let {
		workflowId,
		example,
		paths,
		sources,
		project
	}: {
		workflowId: string;
		example?: Example;
		paths?: string[];
		sources?: SourceFile[];
		project?: FromProject;
	} = $props();

	const m = messages();
	const w = m.workflows;
	let workflow = $state<Workflow>(blankWorkflow());
	/** What each step may read and whether a later step reads it, as the app's rules say
	 * (`edit_workflow`): asked again after each change to the steps, never as one types. */
	let offers = $state<StepOffer[]>([]);
	/** The edits sent, one after another, each to the workflow the one before made. */
	let editing: Promise<void> = Promise.resolve();
	/** The workflow as last saved, to tell whether the form holds changes. */
	let saved = $state<string>('');
	/** The workflow as it was opened or last saved, to tell whether leaving would lose
	 * anything: a new one counts as changed only once something in it was. */
	let openedAs = '';
	/** The workflow as it stood when its changes were discarded on the way out: leaving again
	 * asks nothing while it stands so. Apart from `openedAs`, since leaving can still be
	 * cancelled after that answer, and the changes then undone by hand. */
	let discarded = '';
	let pipelines = $state<Pipeline[]>([]);
	/** The prompts each task offers, as New job lists them. */
	let presets = $state<Preset[]>([]);
	/** The step chosen to add: `pipeline:<id>` or `preset:<id>`. */
	let adding = $state('');
	let error = $state<string | null>(null);
	/** The step the error names, numbered from 1, and that step as it was when refused: the
	 * error goes once the step is changed. */
	let errorAt = $state<{ step: number; was: string } | null>(null);
	let loaded = $state(false);

	const dirty = $derived(JSON.stringify(workflow) !== saved);
	$effect(() => {
		if (errorAt && JSON.stringify(workflow.steps[errorAt.step - 1]) !== errorAt.was) {
			error = null;
			errorAt = null;
		}
	});
	const catalog = $derived(app.catalog!);
	const modelName = (provider: string, model: string) =>
		findModel(catalog, provider, model)?.name ?? model;

	/** A step's set-ups whose model was replaced by a newer one or retired, as New job marks
	 * them, each with its place among the step's set-ups. */
	function replacedIn(pipeline: Pipeline) {
		const rule = rulesFor(app.rules, pipeline.task);
		return pipeline.setups.flatMap((s, at) => {
			const old = replacedModel(catalog, rule.models, findModel(catalog, s.provider, s.model));
			return old ? [{ at, old }] : [];
		});
	}

	// Explain each change once, but keep the choice to switch local to each set-up.
	const changes = $derived(workflow.steps.map((step) => replacedIn(step.pipeline)));
	const notices = $derived.by(() => {
		const groups = new Map<string, { text: string; steps: number[] }>();
		changes.forEach((rows, i) => {
			for (const { old } of rows) {
				const key = JSON.stringify([
					old.model.provider,
					old.model.id,
					old.retired,
					old.replacement?.id
				]);
				const text = old.retired
					? m.newJob.modelRetired(old.model.name)
					: m.newJob.modelReplaced(old.model.name, old.replacement?.name ?? '');
				const group = groups.get(key) ?? { text, steps: [] };
				if (!group.steps.includes(i)) group.steps.push(i);
				groups.set(key, group);
			}
		});
		return [...groups.entries()];
	});

	function stepModel(i: number, at: number): string {
		const s = workflow.steps[i].pipeline.setups[at];
		const old = changes[i].find((r) => r.at === at)?.old;
		const name = modelName(s.provider, s.model);
		if (!old) return name;
		return `${name} (${old.retired ? m.common.retired : m.common.replaced})`;
	}

	/** The tasks, in New job's order; a quick decision asks its questions of files alone, and
	 * is no step of a workflow. */
	const tasks: Task[] = [
		...new Set(MODES.map((mode) => taskOf(mode)).filter((t) => t !== 'quick_decision'))
	];
	const presetsOf = (task: Task) => presets.filter((p) => p.task === task);

	onMount(async () => {
		try {
			const [all, list, offered] = await Promise.all([
				api.listWorkflows(),
				api.listPipelines(),
				Promise.all(tasks.map((t) => api.listPresets(t)))
			]);
			pipelines = list;
			presets = offered.flat();
			const found = all.find((x) => x.id === workflowId);
			let opened = blankWorkflow();
			if (!found && example) {
				const installedLanguages = modelsOf(app.offline, 'tesseract')
					.filter((d) => d.installed)
					.flatMap((d) => d.languages);
				const uiLang = m.locale.tag.slice(0, 2);
				const defaultLanguage =
					installedLanguages.find((code) => code === uiLang) ?? installedLanguages[0] ?? uiLang;
				const words = m.workflows.examples[example];
				opened = await api.exampleWorkflow({
					kind: example,
					name: words.name,
					steps: [...words.steps],
					default_language: defaultLanguage
				});
			}
			if (found) {
				// A name Kalamu wrote (an example's, made in another language) is shown, and
				// saved if the workflow is, in the interface language.
				opened = { ...found, name: shownName(found.name) };
			}
			const edited = await api.editWorkflow(opened, null);
			workflow = edited.workflow;
			offers = edited.steps;
			if (found) saved = JSON.stringify(workflow);
		} catch (e) {
			error = describeError(e, m);
		} finally {
			openedAs = JSON.stringify(workflow);
			loaded = true;
		}
	});

	onMount(() =>
		guardDraft({
			dirty: () => {
				const now = JSON.stringify(workflow);
				return loaded && now !== openedAs && now !== discarded;
			},
			discard: () => (discarded = JSON.stringify(workflow))
		})
	);

	/** One change to the steps, made by the app's rules: what each step reads follows the step
	 * it read, and a step added reads the latest text it can. */
	function change(edit: StepEdit): Promise<void> {
		editing = editing.then(async () => {
			try {
				const edited = await api.editWorkflow($state.snapshot(workflow), edit);
				workflow = edited.workflow;
				offers = edited.steps;
			} catch (e) {
				error = describeError(e, m);
			}
		});
		return editing;
	}

	async function add() {
		const at = adding.indexOf(':');
		const [kind, id] = [adding.slice(0, at), adding.slice(at + 1)];
		const preset = kind === 'preset' ? presets.find((p) => p.id === id) : undefined;
		const pipeline = preset
			? await api.presetPipeline({
					task: preset.task,
					preset_id: preset.id,
					name: preset.name,
					needs: []
				})
			: pipelines.find((p) => kind === 'pipeline' && p.id === id);
		if (!pipeline) return;
		adding = '';
		// A workflow not yet named takes its first step's name.
		void change({ kind: 'add', pipeline });
	}

	/** The prompt of a step of one set-up on a model that takes one, to change; else none. */
	function promptOf(i: number): string | null {
		const setups = workflow.steps[i].pipeline.setups;
		const model = catalog.models.find(
			(x) => x.provider === setups[0]?.provider && x.id === setups[0]?.model
		);
		if (setups.length !== 1 || !acceptsPrompt(model)) return null;
		return setups[0].preset_id ?? '';
	}

	function setPrompt(i: number, id: string) {
		if (!presets.some((p) => p.id === id)) return;
		void change({ kind: 'prompt', step: i, preset_id: id });
	}

	/** Whether the language asked is the one to write in, as a translation's. */
	function asksOutputLanguage(i: number): boolean {
		return rulesFor(app.rules, workflow.steps[i].pipeline.task).needs_language;
	}

	/** Whether a step needs an explicit language chosen: a translation, or a model that cannot
	 * detect the documents' own (Tesseract). */
	function stepNeedsLanguage(i: number): boolean {
		return (
			asksOutputLanguage(i) ||
			workflow.steps[i].pipeline.setups.some(
				(s) => findModel(catalog, s.provider, s.model)?.detects_language === false
			)
		);
	}

	/** Whether a correction step can send each page's image alongside its OCR text (#262). */
	function stepWithPageOffered(i: number): boolean {
		const step = workflow.steps[i];
		return (
			step.pipeline.task === 'text_correction' &&
			step.pipeline.setups.some((s) => readsImages(findModel(catalog, s.provider, s.model)))
		);
	}

	function stepWithPage(i: number): boolean {
		return workflow.steps[i].pipeline.setups.some((s) => s.options.with_page === true);
	}

	function setStepWithPage(i: number, on: boolean) {
		workflow.steps[i].pipeline.setups = workflow.steps[i].pipeline.setups.map((s) => ({
			...s,
			options: {
				...s.options,
				with_page: on && readsImages(findModel(catalog, s.provider, s.model)) ? true : undefined
			}
		}));
	}

	/** The language a step translates into or reads; none chosen yet when its pipeline detects one. */
	function languageOf(i: number): string {
		const chosen = workflow.steps[i].pipeline.settings.languages;
		return chosen.mode === 'explicit' ? (chosen.languages[0] ?? '') : '';
	}

	function setLanguage(i: number, code: string) {
		workflow.steps[i].pipeline.settings.languages = { mode: 'explicit', languages: [code] };
	}

	function inputLabel(input: StepInput): string {
		if (input.kind === 'sources') return w.readsFiles;
		return w.readsStep(input.step + 1, shownName(workflow.steps[input.step]?.pipeline.name ?? ''));
	}

	function setInput(index: number, value: string) {
		const choice = offers[index]?.inputs.find((c) => JSON.stringify(c) === value);
		if (choice) void change({ kind: 'input', step: index, input: choice });
	}

	/** Whether a later step reads step `i`, so a review after it holds something. */
	const isRead = (i: number) => offers[i]?.read ?? false;

	async function save() {
		error = null;
		errorAt = null;
		try {
			const result = await api.saveWorkflow($state.snapshot(workflow));
			workflow = result;
			saved = JSON.stringify(result);
			openedAs = saved;
			toast(w.savedAs(result.name, result.version));
			if (workflowId !== result.id)
				go({ name: 'workflows', workflowId: result.id, paths, sources, project });
		} catch (e) {
			error = describeError(e, m);
			const step = errorStep(e);
			if (step !== null) errorAt = { step, was: JSON.stringify(workflow.steps[step - 1]) };
		}
	}

	async function duplicate() {
		try {
			const copy = await api.duplicateWorkflow(workflow.id, w.copyName(workflow.name));
			go({ name: 'workflows', workflowId: copy.id });
		} catch (e) {
			error = describeError(e, m);
		}
	}

	async function exportFile() {
		const path = await pickJsonSave(workflow.name);
		if (!path) return;
		try {
			// The Markdown goes beside the JSON: in the Mac App Store's build, its folder is asked for.
			if (!(await askForFolders([path]))) return;
			const markdown = await api.exportWorkflow(workflow.id, path);
			const md = baseName(markdown) || markdown;
			const expected = `${(baseName(path) || path).replace(/\.json$/i, '')}.md`;
			toast(
				md === expected ? w.exported(path) : `${w.exported(path)} ${m.common.markdownBeside(md)}`
			);
		} catch (e) {
			error = describeError(e, m);
		}
	}

	async function remove() {
		if (!(await ask(w.deleteConfirm(workflow.name)))) return;
		try {
			await api.deleteWorkflow(workflow.id);
			// Deleted on purpose: nothing left to ask about.
			openedAs = JSON.stringify(workflow);
			forget((v) => v.name === 'workflows' && v.workflowId === workflow.id, { name: 'workflows' });
		} catch (e) {
			error = describeError(e, m);
		}
	}
</script>

<header class="masthead">
	<div class="title">
		<button
			class="btn ghost sm"
			onclick={() => returnTo({ name: 'workflows', paths, sources, project })}
		>
			<Icon name="back" />{w.back}
		</button>
		<!-- The page's heading, for a screen reader: the name field under it shows it. -->
		<h1 class="sr-only">{workflow.name || w.title}</h1>
		<label class="field name">
			<span>{w.name}</span>
			<input type="text" bind:value={workflow.name} />
		</label>
		{#if workflow.version > 0}<p class="muted num">{w.version(workflow.version)}</p>{/if}
	</div>
	<div class="buttons">
		{#if workflow.id}
			<button class="btn ghost" onclick={duplicate}>{w.duplicate}</button>
			<button class="btn ghost" onclick={exportFile}><Icon name="download" />{w.export}</button>
			<button class="btn ghost danger" onclick={remove}>{w.delete}</button>
		{/if}
		<button
			class="btn primary"
			onclick={save}
			disabled={!dirty || workflow.steps.length === 0}
			title={workflow.steps.length === 0 ? w.saveNeedsStep : undefined}
		>
			<Icon name="check" />{w.save}
		</button>
	</div>
</header>

<div class="sheet">
	{#if error}<p class="chip danger" role="alert">{error}</p>{/if}

	<section aria-labelledby="workflow-steps">
		<h2 id="workflow-steps">{w.stepsTitle}<TermLink term="workflow" /></h2>
		{#if workflow.steps.length > 0}
			<WorkflowDiagram
				steps={workflow.steps.map((s, i) => ({
					task: s.pipeline.task,
					name: s.pipeline.name,
					review: s.review && isRead(i)
				}))}
			/>
		{/if}
		{#if loaded && workflow.steps.length === 0}
			<p class="muted">{w.noSteps}</p>
		{/if}
		{#each notices as [key, notice] (key)}
			<p class="warning small">
				<strong>{notice.steps.map((index) => w.stepNumber(index + 1)).join(' · ')}</strong>
				{notice.text}
			</p>
		{/each}
		<ol class="steps">
			{#each workflow.steps as step, i (i)}
				{const choices = $derived(offers[i]?.inputs ?? [])}
				{const prompt = $derived(promptOf(i))}
				{const offered = $derived(presetsOf(step.pipeline.task))}
				<li class="card step">
					<div class="head">
						<span class="what">
							<Icon name={step.pipeline.task} size={16} />
							<strong>{shownName(step.pipeline.name)}</strong>
							<span class="muted">{m.task[step.pipeline.task]}</span>
						</span>
						<span class="moves">
							<button
								class="btn ghost sm icon"
								aria-label={w.moveUp(i + 1)}
								title={w.moveUp(i + 1)}
								disabled={i === 0}
								onclick={() => change({ kind: 'move', from: i, to: i - 1 })}
							>
								<Icon name="up" />
							</button>
							<button
								class="btn ghost sm icon"
								aria-label={w.moveDown(i + 1)}
								title={w.moveDown(i + 1)}
								disabled={i === workflow.steps.length - 1}
								onclick={() => change({ kind: 'move', from: i, to: i + 1 })}
							>
								<Icon name="down" />
							</button>
							<button
								class="btn ghost sm icon danger"
								aria-label={w.remove(i + 1)}
								title={w.remove(i + 1)}
								onclick={() => change({ kind: 'remove', step: i })}
							>
								<Icon name="close" />
							</button>
						</span>
					</div>
					<div class="models">
						{#each step.pipeline.setups as _, at (at)}
							{const next = $derived(changes[i].find((row) => row.at === at)?.old.replacement)}
							<span>{stepModel(i, at)}</span>
							{#if next}
								<button
									class="btn sm"
									aria-label={`${m.newJob.useModel(next.name)} · ${w.stepNumber(i + 1)} · ${stepModel(i, at)}`}
									onclick={() => (workflow.steps[i].pipeline.setups[at].model = next.id)}
								>
									{m.newJob.useModel(next.name)}
								</button>
							{/if}
						{/each}
					</div>
					{#if prompt !== null && offered.length > 0}
						<label class="field">
							<span>{w.prompt}</span>
							<select value={prompt} onchange={(e) => setPrompt(i, e.currentTarget.value)}>
								{#if !offered.some((p) => p.id === prompt)}
									<option value={prompt} disabled>{w.promptMissing}</option>
								{/if}
								{#each offered as p (p.id)}
									<option value={p.id}>{p.name}</option>
								{/each}
							</select>
						</label>
					{/if}
					{#if stepNeedsLanguage(i)}
						{const language = $derived(languageOf(i))}
						<label class="field">
							<span>{asksOutputLanguage(i) ? w.language : m.newJob.languageTitle}</span>
							<select value={language} onchange={(e) => setLanguage(i, e.currentTarget.value)}>
								{#if !language}
									<option value="" disabled>{w.languageNone}</option>
								{/if}
								{#each offeredLanguages( catalog, step.pipeline.setups.map( (s) => findModel(catalog, s.provider, s.model) ) ) as l (l.code)}
									<option value={l.code}>{languageLabel(catalog, l.code)}</option>
								{/each}
							</select>
						</label>
					{/if}
					{#if stepWithPageOffered(i)}
						<label class="check">
							<input
								type="checkbox"
								checked={stepWithPage(i)}
								onchange={(e) => setStepWithPage(i, e.currentTarget.checked)}
							/>
							<span>{m.newJob.withPageLabel}<span class="hint">{m.newJob.withPageHint}</span></span>
						</label>
					{/if}
					{#if choices.length < 2}
						<p class="reads">
							<span class="label">{w.reads}{m.common.colon}</span>
							{inputLabel(step.input)}
						</p>
					{:else}
						<label class="field">
							<span>{w.reads}</span>
							<select
								value={JSON.stringify(step.input)}
								onchange={(e) => setInput(i, e.currentTarget.value)}
							>
								{#each choices as choice (JSON.stringify(choice))}
									<option
										value={JSON.stringify(choice)}
										selected={JSON.stringify(choice) === JSON.stringify(step.input)}
									>
										{inputLabel(choice)}
									</option>
								{/each}
							</select>
						</label>
					{/if}
					{#if isRead(i)}
						<label class="check">
							<input type="checkbox" bind:checked={workflow.steps[i].review} />
							<span>{w.review}<span class="hint">{w.reviewHint}</span></span>
						</label>
					{/if}
				</li>
			{/each}
		</ol>
		{#if pipelines.length > 0 || presets.length > 0}
			<div class="add">
				<label class="field">
					<span>{w.addStep}</span>
					<select bind:value={adding}>
						<option value="" disabled>{w.addStepHint}</option>
						{#if pipelines.length > 0}
							<optgroup label={w.fromPipelines}>
								{#each pipelines as p (p.id)}
									<option value="pipeline:{p.id}">{p.name} · {m.task[p.task]}</option>
								{/each}
							</optgroup>
						{/if}
						{#each tasks as t (t)}
							{#if presetsOf(t).length > 0}
								<optgroup label={w.fromPrompts(m.task[t])}>
									{#each presetsOf(t) as p (p.id)}
										<option value="preset:{p.id}">{p.name}</option>
									{/each}
								</optgroup>
							{/if}
						{/each}
					</select>
				</label>
				<button class="btn" onclick={add} disabled={!adding}>
					<Icon name="plus" />{w.addStep}
				</button>
			</div>
		{/if}
		{#if workflow.id}<p class="muted note">{w.savedNote}</p>{/if}
	</section>

	{#if workflow.id && workflow.steps.length > 0}
		{#if dirty}
			<p class="notice">{w.unsaved}</p>
		{:else}
			<RunStart {workflow} {paths} {sources} {project} />
		{/if}
	{/if}
</div>

<style>
	.title {
		display: grid;
		gap: var(--space-2);
		justify-items: start;
		min-width: min(28rem, 100%);
	}
	.name {
		width: 100%;
	}
	.buttons {
		display: flex;
		gap: var(--space-2);
		flex-wrap: wrap;
		align-items: flex-start;
	}
	section {
		display: grid;
		gap: var(--space-3);
	}
	.steps {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-3);
	}
	.step {
		display: grid;
		gap: var(--space-2);
	}
	.head {
		display: flex;
		align-items: center;
		gap: var(--space-3);
	}
	.what {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		flex: 1;
		min-width: 0;
		flex-wrap: wrap;
	}
	.moves {
		display: flex;
		gap: var(--space-1);
	}
	.reads {
		margin: 0;
		font-size: var(--type-sm);
	}
	.models {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-3);
		overflow-wrap: anywhere;
		margin: 0;
		color: var(--text-secondary);
		font-size: var(--type-sm);
	}
	/* A model replaced or retired, as New job marks it, with the newer one offered. */
	.warning {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-3);
		align-items: center;
		margin: 0;
		padding: var(--space-2) var(--space-3);
		border-radius: var(--radius-control);
		background: var(--warn-wash);
		color: var(--warn-text);
	}
	.check {
		display: flex;
		gap: var(--space-2);
		align-items: flex-start;
		font-size: var(--type-sm);
	}
	.hint {
		display: block;
		color: var(--text-muted);
		font-size: var(--type-xs);
	}
	.add {
		display: flex;
		gap: var(--space-2);
		align-items: flex-end;
		flex-wrap: wrap;
	}
	.add .field {
		flex: 1;
		min-width: 16rem;
	}
	.note {
		font-size: var(--type-sm);
		margin: 0;
	}
</style>
