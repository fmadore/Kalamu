// "Analyse this interview": a transcript's text, frozen as the researcher corrected it, read by
// the ready-made interview prompt with their question, in an analysis job of its own. The model
// is the one New job would choose for an analysis (`newDraft`), another one or the language of
// the answers only under "More choices". Start asks what New job's Start asks (consent to send
// to the provider, folders on the Mac App Store), then creates and starts the job as New job
// does (`launch`), tied to the project it was opened from. A description of the research can be
// kept as a prompt of the researcher's own and chosen again (`research.ts`). A transcript too long
// for the model chosen is said where the cost would be, from the same estimate, and Start waits
// for another model (`tooLongOf`). What the job is made of (its set-up, settings, formats and
// name) the engine decides from what was chosen (`interview_job`, `kalamu_engine::interview_job`),
// as `kalamu-cli interview` does; this file only gathers the choices.

import type { Catalog } from './bindings/Catalog.js';
import type { Estimate } from './bindings/Estimate.js';
import type { InterviewAsk } from './bindings/InterviewAsk.js';
import type { KeptProject } from './bindings/KeptProject.js';
import type { NewJob } from './bindings/NewJob.js';
import type { Preset } from './bindings/Preset.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { TaskChoices } from './bindings/TaskChoices.js';
import { modelNameOf, providerNameOf } from './catalogText.js';
import { mayStart } from './dialogs.js';
import { describeError } from './errors.js';
import { messages, type Messages } from './i18n/index.js';
import { isKept } from './keptHere.js';
import { raiseContext, withRaise } from './servers.js';
import { modelInfo, type Draft } from './newJobModels.js';
import { launch } from './newJobStart.svelte.js';
import {
	firstChoice,
	keepChoice,
	keptPrompt,
	lastChoice,
	NEW_RESEARCH,
	researchPrompts,
	suggestedName
} from './research.js';
import { go } from './nav.svelte.js';
import { app, type FromProject } from './state.svelte.js';
import { emptyChoices, emptyDraft, runsNow, whyNot } from './taskChoices.svelte.js';
import { api } from './tauri.js';

/** The ready-made prompt that reads an interview for its themes and quotations. */
export const INTERVIEW_PRESET = 'analysis.interview';

/** Every interview and fieldwork analysis preset offered in "Analyse this interview". */
export const INTERVIEW_PRESETS = [
	'analysis.interview',
	'analysis.interview_emic',
	'analysis.interview_interactional',
	'analysis.interview_life_history',
	'analysis.interview_focus_group',
	'analysis.quasi_identifiers'
] as const;

/** The sentence saying the transcript is too long for a model, when the estimate says so: the
 * engine measured the text it would send, and would refuse the job for it. */
export function tooLongOf(
	estimate: Estimate | null,
	catalog: Catalog,
	m: Messages = messages()
): string | null {
	const row = estimate?.rows.find((r) => r.too_long?.length);
	const long = row?.too_long?.[0];
	if (!row || !long) return null;
	const count = new Intl.NumberFormat(m.locale.tag);
	return withRaise(
		m.interview.tooLong(
			modelNameOf(catalog, row.provider, row.model),
			count.format(long.words),
			count.format(long.most_words)
		),
		raiseContext(m, catalog, row.provider, row.model)
	);
}

export class InterviewAnalysis {
	presetId = $state<string>(INTERVIEW_PRESET);
	/** Explicit non-default preset requested by the caller (e.g. quasi-identifier check), which
	 * kept research descriptions must not override. */
	fixedPreset = $state<string | null>(null);
	/** The kept-on-this-computer project this transcript belongs to, when any. */
	keptProject = $state<KeptProject | null>(null);
	/** Optional second pass looking for tensions, counter-examples and silences against each theme. */
	counterReading = $state(false);
	question = $state('');
	/** The researcher's own themes or interview guide, one per line, under More choices. */
	themes = $state('');
	/** The analysis prompts, read as the dialog opens: the ready-made one, and the researcher's
	 * kept descriptions among them. */
	presets = $state<Preset[]>([]);
	/** A kept description's prompt, or `NEW_RESEARCH` for the box. */
	choice = $state(NEW_RESEARCH);
	/** Keep what is typed as a prompt of the researcher's own, under `keptName`. */
	keep = $state(false);
	keptName = $state('');
	taskChoices = $state<TaskChoices>(emptyChoices(INTERVIEW_PRESET));
	draft = $state<Draft>(emptyDraft(INTERVIEW_PRESET));
	#choicesTicket = 0;
	languageMode = $state<'auto' | 'explicit'>('auto');
	languages = $state<string[]>([]);
	/** The transcript's text, frozen when the dialog opens: what the estimate prices and the job
	 * reads. */
	sources = $state<SourceFile[] | null>(null);
	/** What the job would cost, in dollars, when the engine can tell. */
	cost = $state<number | null>(null);
	/** True when every row of the estimate runs on this computer at no cost. */
	nothingToPay = $state(false);
	/** The transcript is too long for the model chosen, in a sentence; none when it fits. */
	tooLong = $state<string | null>(null);
	/** How many parts a transcript too long to be read at once will be read in; none when it
	 * is read whole. */
	parts = $state<number | null>(null);
	error = $state<string | null>(null);
	busy = $state(false);

	readonly catalog = $derived(app.catalog!);
	readonly model = $derived(modelInfo(this.catalog, this.draft));
	readonly providerName = $derived(providerNameOf(this.catalog, this.draft.provider));
	/** Why the model chosen cannot run now, as Rust said of those it offers (`task_choices`). */
	readonly cannot = $derived(whyNot(this.taskChoices, this.draft.provider, this.draft.model));
	/** The provider can be sent the text: its key is saved. */
	readonly keyed = $derived(this.cannot !== 'key_missing');
	/** The model can run: an offline one is downloaded (#379). */
	readonly installed = $derived(this.cannot !== 'not_downloaded');
	/** The model is offered and can run now. */
	readonly runs = $derived(runsNow(this.taskChoices, this.draft.provider, this.draft.model));
	/** The kept descriptions the dialog offers; none on first use. */
	readonly kept = $derived(researchPrompts(this.presets));
	/** The kept description chosen, if one is. */
	readonly chosen = $derived(this.kept.find((p) => p.id === this.choice) ?? null);
	/** The job the engine makes of the choices as they stand, for the estimate; asked again as
	 * they change (`InterviewDialog`). */
	made = $state<NewJob | null>(null);

	/** What was chosen, as the engine makes the job of it: the model, the prompt (a kept
	 * description's, or `kept` just saved from what was typed), the question typed (none with a
	 * kept description, whose prompt holds its own), the themes, the counter-reading, the
	 * language of the answers, and the job's name in the interface's words. */
	ask(sources: SourceFile[], kept: string | null = null): InterviewAsk {
		return {
			sources,
			setup: $state.snapshot(this.draft),
			prompt: kept ?? this.chosen?.id ?? this.presetId,
			question: kept || !this.chosen ? this.question : '',
			themes: this.themes,
			counter_reading: this.counterReading,
			languages:
				this.languageMode === 'explicit'
					? { mode: 'explicit', languages: [...this.languages] }
					: { mode: 'auto' },
			name: messages().interview.jobName('{file}')
		};
	}

	/** Chooses one of the built-in ethnographic/interview presets. */
	choosePreset(id: string): void {
		this.presetId = id;
		this.draft = { ...this.draft, presetId: id };
	}

	/** Loads offered providers, defaults and first choice from Rust (`task_choices`, #498). */
	async refreshChoices(): Promise<void> {
		const mine = ++this.#choicesTicket;
		try {
			const found = await api.taskChoices({
				task: 'analysis',
				sources: [],
				needs: [],
				kept_here: this.keptProject !== null,
				used: [],
				preset_id: this.presetId
			});
			if (mine !== this.#choicesTicket) return;
			this.taskChoices = found;
			if (!this.draft.model || !found.providers.includes(this.draft.provider)) {
				this.draft = { ...found.first_choice, presetId: this.presetId };
			}
		} catch {
			// Leave choices as they stand if the shell cannot answer.
		}
	}

	/** Restricts choices to providers on this computer when the transcript belongs to a kept
	 * project, re-picking the default draft when the current provider leaves this computer. */
	setKeptProject(found: KeptProject | null): void {
		this.keptProject = found;
		void this.refreshChoices();
	}

	#applyKnownKept(project?: FromProject): boolean {
		if (!isKept(app.projects, project?.id)) return false;
		const found = app.projects.find(
			(p) => p.project.id === project?.id && p.project.kept_here != null
		);
		if (!found) return false;
		this.setKeptProject({ id: found.project.id, name: found.project.name });
		return true;
	}

	/** Freezes the transcript's text, every source's or one source's, as the other choices of
	 * "Use this text" do. */
	async prepare(
		jobId: string,
		setupId: string,
		sourceId: string | null,
		initialPreset?: string,
		project?: FromProject
	): Promise<void> {
		if (initialPreset) {
			if (initialPreset !== INTERVIEW_PRESET) this.fixedPreset = initialPreset;
			this.choosePreset(initialPreset);
		}
		if (!this.#applyKnownKept(project)) {
			void this.refreshChoices();
			void api
				.jobKeptHere(jobId, sourceId)
				.then((found) => {
					if (found) this.setKeptProject(found);
				})
				.catch(() => undefined);
		}
		void this.readPrompts();
		try {
			this.sources = await api.snapshotJob(jobId, setupId, sourceId);
		} catch (e) {
			this.error = describeError(e, messages());
		}
	}

	/** Starts directly from already-frozen sources (such as a pseudonymised copy snapshot). */
	prepareSources(sources: SourceFile[], initialPreset?: string, project?: FromProject): void {
		if (initialPreset) {
			if (initialPreset !== INTERVIEW_PRESET) this.fixedPreset = initialPreset;
			this.choosePreset(initialPreset);
		}
		this.sources = sources;
		if (!this.#applyKnownKept(project)) {
			void this.refreshChoices();
			void api
				.sourcesKeptHere(sources)
				.then((found) => {
					if (found) this.setKeptProject(found);
				})
				.catch(() => undefined);
		}
		void this.readPrompts();
	}

	/** Reads the analysis prompts and opens on the description used last. Without them the
	 * dialog is as on first use: one box. */
	async readPrompts(): Promise<void> {
		try {
			this.presets = await api.listPresets('analysis');
		} catch {
			this.presets = [];
		}
		if (this.fixedPreset) {
			this.choice = NEW_RESEARCH;
			this.themes = '';
			return;
		}
		this.choice = firstChoice(this.kept, lastChoice());
		this.themes = this.chosen?.themes ?? '';
	}

	/** Chooses a kept description, or a new one: the box of themes shows the kept themes, to
	 * change for this interview. */
	choose(choice: string): void {
		this.choice = choice;
		this.themes = this.chosen?.themes ?? '';
	}

	/** Ticks "Keep this…", with a name to start from when none is written yet. */
	setKeep(on: boolean, project: string | undefined): void {
		this.keep = on;
		if (on && !this.keptName.trim()) this.keptName = suggestedName(this.question, project);
	}

	/** Saves what was typed as a prompt of the researcher's own, when they asked to keep it;
	 * its id, which the job to start then names, or none. */
	async keepTyped(project: string | undefined): Promise<string | null> {
		const base =
			this.presets.find((p) => p.id === this.presetId) ??
			this.presets.find((p) => p.id === INTERVIEW_PRESET);
		if (this.chosen || !this.keep || !this.question.trim() || !base) return null;
		const name = this.keptName.trim() || suggestedName(this.question, project);
		const saved = await api.savePreset(
			keptPrompt($state.snapshot(base), name, this.question, this.themes)
		);
		this.presets = [...this.presets, saved];
		this.choice = saved.id;
		return saved.id;
	}

	/** Creates and starts the analysis, then opens its page; false when the researcher declined
	 * to send the text, or the engine refused (the reason in `error`). */
	async start(project: FromProject | undefined): Promise<boolean> {
		const sources = $state.snapshot(this.sources);
		if (!sources || this.busy || this.tooLong) return false;
		this.busy = true;
		this.error = null;
		try {
			const asked = await api.interviewJob(this.ask(sources));
			if (!(await mayStart(asked.setups, this.catalog, sources, true))) return false;
			const kept = await this.keepTyped(project?.name);
			keepChoice(this.choice);
			const made = kept ? await api.interviewJob(this.ask(sources, kept)) : asked;
			const job = await api.createJob(made, project?.id ?? null);
			await launch(job.id, project);
			go({ name: 'jobs', jobId: job.id });
			return true;
		} catch (e) {
			this.error = describeError(e, messages());
			return false;
		} finally {
			this.busy = false;
		}
	}
}
