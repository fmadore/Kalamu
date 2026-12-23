// New job's form gathered as it stands, to be given back when the researcher comes back to it.

import type { NewJobForm } from './newJob.js';
import type { JobChoices } from './newJobChoices.svelte.js';
import type { JobFiles } from './newJobFiles.svelte.js';
import type { FollowingAnalysis } from './newJobThen.svelte.js';

/** The form as it stands; `from` is where it came from: text frozen from results, a project. */
export function formNow(
	choices: JobChoices,
	files: JobFiles,
	following: FollowingAnalysis,
	from: Pick<NewJobForm, 'frozen' | 'project'>
): NewJobForm {
	return {
		mode: choices.mode,
		youtubeAsk: choices.youtubeAsk,
		files: $state.snapshot(files.list),
		frozen: from.frozen,
		project: from.project,
		languageMode: choices.languageMode,
		languages: $state.snapshot(choices.languages),
		lineBreaks: choices.lineBreaks,
		pace: choices.pace,
		drafts: $state.snapshot(choices.drafts),
		sample: choices.sample,
		samplePages: choices.samplePages,
		sampleSpread: choices.sampleSpread,
		together: choices.together,
		togetherPages: choices.togetherPages,
		formats: $state.snapshot(choices.formats),
		destination: $state.snapshot(choices.destination),
		name: files.name,
		suggested: files.suggested,
		fromFiles: files.fromFiles,
		thenPreset: following.presetId,
		thenCheck: following.check,
		grouping: files.grouping,
		pageDoc: $state.snapshot(files.pageDoc),
		docName: files.docName,
		byHand: files.byHand
	};
}
