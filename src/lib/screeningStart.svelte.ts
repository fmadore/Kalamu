// "Which of these speak of my question?": the chosen documents of a project, each in the text it
// was read in (frozen as *Use this text* freezes it, or a text file's own words), read by the
// ready-made screening prompt with the researcher's question, in one analysis job tied to the
// project. The model is the one New job would choose for an analysis; another one or the
// language of the answers only under "More choices". Start asks what New job's Start asks
// (consent to send to the provider, folders on the Mac App Store), then creates and starts the
// job as New job does (`launch`), and its page opens. Asked again of the documents added since,
// it starts from the question, the prompt, the model and the languages it was asked with. What
// the job is made of (its set-up, settings, formats and name) the engine decides from what was
// chosen (`screening_job`, `kalamu_engine::screening_job`), as `kalamu-cli projects screen` does.

import type { LanguageChoice } from './bindings/LanguageChoice.js';
import type { NewJob } from './bindings/NewJob.js';
import type { ScreeningAsk } from './bindings/ScreeningAsk.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { TaskChoices } from './bindings/TaskChoices.js';
import { providerNameOf } from './catalogText.js';
import { mayStart } from './dialogs.js';
import { draftOf, dropDraft, keepDraft } from './drafts.js';
import { describeError } from './errors.js';
import { messages } from './i18n/index.js';
import { isKept } from './keptHere.js';
import { modelInfo, type Draft } from './newJobModels.js';
import { launch } from './newJobStart.svelte.js';
import { SCREENING_PRESET } from './screening.js';
import { go } from './nav.svelte.js';
import { app, type FromProject } from './state.svelte.js';
import { emptyChoices, emptyDraft, runsNow, whyNot } from './taskChoices.svelte.js';
import { api } from './tauri.js';

/** A question kept with the project, to be asked again as it was asked. */
export interface Again {
	question: string;
	presetId: string | null;
	provider: string;
	model: string;
	languages: LanguageChoice;
	/** The fingerprint of the prompt it was asked with, for the dialog to say when the prompt
	 * has changed since. */
	prompt: string;
}

export class Screening {
	question = $state('');
	taskChoices = $state<TaskChoices>(emptyChoices(SCREENING_PRESET));
	draft = $state<Draft>(emptyDraft(SCREENING_PRESET));
	languageMode = $state<'auto' | 'explicit'>('auto');
	languages = $state<string[]>([]);
	/** Where the question typed waits when the dialog closes without starting (`drafts.ts`):
	 * one for each project, apart from a question asked again. */
	readonly #draftKey: string;
	/** Set once the job is made: the question typed is then spent, and kept no longer. */
	#started = false;
	/** The project its documents are; kept on this computer, only the engines on it are
	 * offered. */
	readonly #projectId: string = '';
	readonly #again: Again | undefined;
	#choicesTicket = 0;
	constructor(again?: Again, projectId = '') {
		this.#projectId = projectId;
		this.#again = again;
		this.#draftKey = `screening:${projectId}:${again ? 'again' : 'new'}`;
		const typed = draftOf<string>(this.#draftKey);
		if (typed !== null) this.question = typed;
		if (again) {
			this.question = typed ?? again.question;
			if (again.languages.mode === 'explicit') {
				this.languageMode = 'explicit';
				this.languages = [...again.languages.languages];
			}
		}
		void this.refreshChoices();
	}

	async refreshChoices(): Promise<void> {
		const mine = ++this.#choicesTicket;
		const presetId = this.#again?.presetId ?? SCREENING_PRESET;
		try {
			const found = await api.taskChoices({
				task: 'analysis',
				sources: [],
				needs: [],
				kept_here: isKept(app.projects, this.#projectId),
				used: [],
				preset_id: presetId
			});
			if (mine !== this.#choicesTicket) return;
			this.taskChoices = found;
			if (!this.draft.model || !found.providers.includes(this.draft.provider)) {
				const again = this.#again;
				if (again && found.providers.includes(again.provider)) {
					this.draft = {
						...found.first_choice,
						presetId,
						provider: again.provider,
						model: again.model
					};
				} else {
					this.draft = { ...found.first_choice, presetId };
				}
			}
		} catch {
			// Leave choices as they stand if the shell cannot answer.
		}
	}

	/** The documents' texts, frozen when the dialog opens: what the estimate prices and the job
	 * reads. */
	sources = $state<SourceFile[] | null>(null);
	/** Documents left out, by title: nothing read into text yet, or several readings and none
	 * preferred. */
	noText = $state<string[]>([]);
	undecided = $state<string[]>([]);
	/** What the job would cost, in dollars, when the engine can tell. */
	cost = $state<number | null>(null);
	/** Nothing to pay on this computer, as the engine decides it (#412). */
	nothingToPay = $state(false);
	/** The documents the model chosen cannot read even in parts, left out of the job, and the
	 * sentence that names them; none when all can be read. */
	tooLong = $state<{ sources: string[]; said: string } | null>(null);
	error = $state<string | null>(null);
	busy = $state(false);
	/** Asked again, the prompt would not be the one the question was asked with: its preset
	 * was edited since, or the language of the answers changed, so the answers will stand apart. */
	promptChanged = $state(false);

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
	/** The texts the job will read: those the model chosen can read. */
	readonly readable: SourceFile[] = $derived(
		(this.sources ?? []).filter((s) => !this.tooLong?.sources.includes(s.id))
	);
	/** The job the engine makes of the choices as they stand, for the estimate; asked again as
	 * they change (`ScreeningDialog`). */
	made = $state<NewJob | null>(null);
	/** Start can be pressed: a question, texts to read, a model the provider can be sent to. */
	readonly ready = $derived(
		!!this.question.trim() && this.readable.length > 0 && this.runs && !!this.model && !this.busy
	);

	/** Keeps the question typed for the dialog's next opening, as it closes without starting;
	 * a question left as it opened keeps nothing. */
	saveDraft(again?: Again): void {
		if (this.#started) return;
		const typed = this.question.trim() !== '' && this.question !== (again?.question ?? '');
		keepDraft(this.#draftKey, typed ? this.question : null);
	}

	/** Freezes the chosen documents' texts. */
	async prepare(projectId: string, documents: string[]): Promise<void> {
		try {
			const found = await api.documentSources(projectId, documents);
			this.noText = found.no_text;
			this.undecided = found.undecided;
			this.sources = found.sources;
		} catch (e) {
			this.error = describeError(e, messages());
		}
	}

	/** Asked again, whether the prompt the job would freeze differs from the one the question
	 * was first asked with (`promptChanged`). Only for the same question: another one is another
	 * group anyway. Read synchronously up to the call, so an effect follows the choices. */
	async checkPrompt(again?: Again): Promise<void> {
		if (!again || this.question.trim() !== again.question.trim()) {
			this.promptChanged = false;
			return;
		}
		const ask = this.ask([]);
		try {
			const [frozen] = await api.promptFingerprints(await api.screeningJob(ask));
			this.promptChanged = frozen !== undefined && frozen !== again.prompt;
		} catch {
			// A model or prompt the engine refuses: Start says why; nothing to compare.
			this.promptChanged = false;
		}
	}

	/** What was chosen, as the engine makes the job of it: the documents' texts, the model, the
	 * question and the language of the answers. */
	ask(sources: SourceFile[]): ScreeningAsk {
		return {
			sources,
			setup: $state.snapshot(this.draft),
			question: this.question,
			languages:
				this.languageMode === 'explicit'
					? { mode: 'explicit', languages: [...this.languages] }
					: { mode: 'auto' }
		};
	}

	/** Creates and starts the job, tied to the project, then opens its page; false when the
	 * researcher declined to send the texts, or the engine refused (the reason in `error`). */
	async start(project: FromProject): Promise<boolean> {
		const sources = $state.snapshot(this.readable);
		if (sources.length === 0 || !this.ready) return false;
		this.busy = true;
		this.error = null;
		try {
			const made = await api.screeningJob(this.ask(sources));
			if (!(await mayStart(made.setups, this.catalog, sources, true))) return false;
			const job = await api.createJob(made, project?.id ?? null);
			this.#started = true;
			dropDraft(this.#draftKey);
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
