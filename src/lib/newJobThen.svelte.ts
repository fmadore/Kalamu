// The analysis New job can run on the text once it is read (and checked), when the task's
// results are a text: the prompt chosen, whether the text is checked first, the model that
// analyses it, and the two-step workflow that reads the text, then analyses it.

import type { OutputDestination } from './bindings/OutputDestination.js';
import type { Pace } from './bindings/Pace.js';
import type { Pipeline } from './bindings/Pipeline.js';
import type { Preset } from './bindings/Preset.js';
import type { TaskChoices } from './bindings/TaskChoices.js';
import type { Workflow } from './bindings/Workflow.js';
import { messages } from './i18n/index.js';
import { followingAnalysis, rulesFor } from './newJob.js';
import type { NewJobForm } from './newJobForm.svelte.js';
import type { JobChoices } from './newJobChoices.svelte.js';
import type { Draft } from './newJobModels.js';
import { app } from './state.svelte.js';
import { emptyChoices, whyNot } from './taskChoices.svelte.js';
import { api } from './tauri.js';

export class FollowingAnalysis {
	readonly #choices: JobChoices;
	readonly #m = messages();
	/** An analysis to run on the text once it is read (and checked), or none. */
	presetId = $state<string | null>(null);
	check = $state(true);
	presets = $state<Preset[]>([]);
	#analysisChoices = $state<TaskChoices>(emptyChoices());
	#ticket = 0;
	readonly rule = $derived(rulesFor(app.rules, 'analysis'));
	/** Whether an analysis can follow: the task's results are a text. */
	readonly offered = $derived.by(() => this.#choices.rule.yields_text);
	/** The model that analyses the text: the reading provider's, when it has one and a key. */
	readonly draft = $derived.by<Draft>(() => {
		const base: Draft = { ...this.#analysisChoices.first_choice, presetId: this.presetId };
		const provider = this.#choices.drafts[0]?.provider;
		const usual = provider ? (this.#analysisChoices.provider_defaults[provider] ?? '') : '';
		const keyed = usual && whyNot(this.#analysisChoices, provider!, usual) !== 'key_missing';
		return keyed ? { ...base, provider: provider!, model: usual } : base;
	});

	constructor(choices: JobChoices, kept: NewJobForm | null) {
		this.#choices = choices;
		this.presetId = kept?.thenPreset ?? null;
		this.check = kept?.thenCheck ?? true;
		$effect(() => {
			const keptHere = this.#choices.kept;
			void [app.keys, app.offline, app.catalog];
			const mine = ++this.#ticket;
			api
				.taskChoices({
					task: 'analysis',
					sources: [],
					needs: [],
					kept_here: keptHere,
					used: []
				})
				.then((found) => {
					if (mine === this.#ticket) this.#analysisChoices = found;
				})
				.catch(() => undefined);
		});
	}

	/** Reads the analyses that can follow. */
	load() {
		api
			.listPresets('analysis')
			.then((p) => (this.presets = p))
			.catch(() => undefined);
	}

	/** The analysis chosen to follow, when one is offered. */
	chosen(): Preset | undefined {
		return this.offered ? this.presets.find((p) => p.id === this.presetId) : undefined;
	}

	/** The analysis that follows, as a pipeline: the researcher's usual formats for it. */
	async pipeline(preset: Preset, pace: Pace, destination: OutputDestination): Promise<Pipeline> {
		const res = await api.resolveSetups({
			task: 'analysis',
			setups: [$state.snapshot(this.draft)],
			needs: [],
			kept_here: this.#choices.kept
		});
		return followingAnalysis(
			preset,
			res.requests[0],
			this.rule,
			app.settings!.text_formats,
			pace,
			destination
		);
	}

	/** Reads the text, then analyses it: a two-step workflow, unsaved, the reading run as `read`
	 * gives it. */
	async workflow(
		read: Pipeline,
		preset: Preset,
		pace: Pace,
		destination: OutputDestination
	): Promise<Workflow> {
		const task = this.#choices.task;
		return {
			id: '',
			name: this.#m.newJob.then.workflowName(this.#m.task[task], preset.name),
			version: 0,
			steps: [
				{ pipeline: read, input: { kind: 'sources' }, review: this.check },
				{
					pipeline: await this.pipeline(preset, pace, destination),
					input: { kind: 'step', step: 0 },
					review: false
				}
			],
			updated_at: 0
		};
	}
}
