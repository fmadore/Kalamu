// A project's next interview being prepared: what was typed (the research question, the guide,
// the leads) and the brief made from it. Kept by project while Kalamu is open, so leaving the
// themes to read an interview loses neither, and a brief that arrives meanwhile is there on
// coming back. Nothing of it is written anywhere: closing the window asks first about what was
// typed and not sent.

import { SvelteMap } from 'svelte/reactivity';
import type { NextInterviewBrief } from './bindings/NextInterviewBrief.js';
import { wasStopped } from './errors.js';
import { guardDraft } from './nav.svelte.js';
import { citedApi } from './tauriCited.js';

export class InterviewBrief {
	researchQuestion = $state('');
	/** The interview guide, a theme to a line. */
	guide = $state('');
	/** The field notes to follow up, one to a line. */
	leads = $state('');
	result = $state.raw<NextInterviewBrief | null>(null);
	/** What the brief being made is stopped by. */
	#asking = $state<string | null>(null);
	/** The researcher stopped waiting for the last one asked. */
	stopped = $state(false);
	/** What was typed when a brief was last made from it. */
	#sent = $state('');

	/** What was typed, as one value to compare. */
	get #typed(): string {
		const all = [this.researchQuestion, this.guide, this.leads].map((s) => s.trim());
		return all.some((s) => s !== '') ? JSON.stringify(all) : '';
	}

	/** Whether what was typed has not been sent for a brief. */
	get unsent(): boolean {
		return this.#typed !== '' && this.#typed !== this.#sent;
	}

	/** Whether a brief is being made. */
	get running(): boolean {
		return this.#asking !== null;
	}

	/** Makes a brief by `ask`, which gives none when the researcher declined; what was typed is
	 * then sent. */
	async make(ask: (id: string) => Promise<NextInterviewBrief | null>): Promise<void> {
		if (this.running) return;
		const typed = this.#typed;
		const id = crypto.randomUUID();
		this.#asking = id;
		this.stopped = false;
		try {
			const made = await ask(id);
			if (!made) return;
			this.result = made;
			this.#sent = typed;
		} catch (e) {
			if (!wasStopped(e)) throw e;
			this.stopped = true;
		} finally {
			this.#asking = null;
		}
	}

	/** Stops waiting for the brief being made. */
	stop(): void {
		if (this.#asking) void citedApi.cancelCrossInterview(this.#asking);
	}
}

/** The briefs of the projects opened since Kalamu was. Reactive, so that what is typed in one
 * opened later is followed too. */
const briefs = new SvelteMap<string, InterviewBrief>();

// Nothing but the window's closing loses them, and it takes them all.
guardDraft({
	dirty: () => [...briefs.values()].some((b) => b.unsent),
	discard: () => undefined,
	lostBy: 'window'
});

/** A project's brief, as it was left: for a component to take as it is made. */
export function briefOf(projectId: string): InterviewBrief {
	const left = briefs.get(projectId);
	if (left) return left;
	const brief = new InterviewBrief();
	briefs.set(projectId, brief);
	return brief;
}

/** Forgets the brief of a project deleted: nothing can be done with it any more. */
export function forgetBrief(projectId: string): void {
	briefs.delete(projectId);
}
