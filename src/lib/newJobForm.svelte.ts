// New job's form as the researcher leaves it: gathered as it stands, kept while they step away,
// and given back when they come back to it with nothing new to start from.

import type { Expanded } from './bindings/Expanded.js';
import type { ExportFormat } from './bindings/ExportFormat.js';
import type { ImageDocument } from './bindings/ImageDocument.js';
import type { InspectedFile } from './bindings/InspectedFile.js';
import type { LineBreaks } from './bindings/LineBreaks.js';
import type { OutputDestination } from './bindings/OutputDestination.js';
import type { Pace } from './bindings/Pace.js';
import type { Refused } from './bindings/Refused.js';
import type { Mode, Together, YoutubeAsk } from './newJob.js';
import type { JobChoices } from './newJobChoices.svelte.js';
import type { JobCost } from './newJobCost.svelte.js';
import type { JobFiles } from './newJobFiles.svelte.js';
import type { Draft } from './newJobModels.js';
import type { FollowingAnalysis } from './newJobThen.svelte.js';
import type { Grouping } from './pageOrder.js';
import type { FromProject } from './state.svelte.js';

/** What is being added to New job, from the moment it is picked until it is listed: files and
 * folders, or videos by their links. */
export type Addition =
	| {
			paths: string[];
			/** The files in what was picked, and what the task does not read. */
			expanded: Promise<Expanded>;
			/** What the checks found in the files not listed yet, once asked for. */
			inspected: Promise<InspectedFile[]> | null;
	  }
	| { links: string[]; checked: Promise<InspectedFile[]> };

/**
 * What the last files added gave that the task does not read, the tasks that read it, and
 * the files to move there; on YouTube, the recordings and videos dropped.
 */
export interface SetAside {
	refused: Refused[];
	readers: Mode[];
	move: string[];
	youtube: boolean;
}

/**
 * The New job form as the researcher left it: kept while they step away (to Settings for a
 * key, say) and given back when they come back to New job with nothing new to start from.
 */
export interface NewJobForm {
	mode: Mode;
	/** What a YouTube video is asked for (#476). */
	youtubeAsk?: YoutubeAsk;
	files: InspectedFile[];
	/** The files and links still being read, listed once they are, the form left or not. */
	adding?: readonly Addition[];
	/** The videos' links typed and not added yet. */
	typedLinks?: string;
	/** What the last files added gave that the task does not read. */
	setAside?: SetAside | null;
	/** The subtitle files among them, to import instead. */
	subtitles?: string[];
	/** PAGE/ALTO XML files among them, to import instead. */
	ocrXml?: string[];
	/** The files were text frozen from earlier results, not files to read. */
	frozen: boolean;
	/** The project the form was opened from, which the job joins. */
	project: FromProject | undefined;
	languageMode: 'auto' | 'explicit';
	languages: string[];
	lineBreaks: LineBreaks;
	pace: Pace;
	drafts: Draft[];
	sample: boolean;
	samplePages: number;
	/** The sample's pages are spread through each document (#215). */
	sampleSpread?: boolean;
	together: Together;
	togetherPages: number;
	formats: ExportFormat[];
	destination: OutputDestination;
	name: string;
	suggested: string;
	/** The name the files suggest, while the document's name stands in for it. */
	fromFiles?: string;
	thenPreset: string | null;
	thenCheck: boolean;
	/** Several images: each its own document, or the pages of one (#52). */
	grouping?: Grouping;
	pageDoc?: ImageDocument | null;
	docName?: string;
	/** A page was moved by hand since the engine last put the pages in order. */
	byHand?: boolean;
	/** Stop at…, in US dollars as typed at Start, `null` for none; absent while the default from
	 * Settings › Spending stands (#281). */
	ceiling?: number | null;
}

let keptForm: NewJobForm | null = null;

/** Keeps the form as it stands, for the next time New job opens. */
export function keepForm(form: NewJobForm): void {
	keptForm = form;
}

/** Forgets the form kept: the job was started, or the researcher asked for a blank one. */
export function forgetForm(): void {
	keptForm = null;
}

/**
 * The form to open with: the one kept when New job opens plainly, none when it opens on
 * something to start from (a task, files, results or a project), which also forgets the one
 * kept so it cannot come back over the new start.
 */
export function formToOpen(opening: {
	task?: Mode;
	paths?: string[];
	sources?: unknown[];
	project?: FromProject;
}): NewJobForm | null {
	const fresh =
		opening.task !== undefined ||
		opening.paths !== undefined ||
		opening.sources !== undefined ||
		opening.project !== undefined;
	if (fresh) keptForm = null;
	return keptForm;
}

/** The form as it stands; `from` is where it came from: text frozen from results, a project. */
export function formNow(
	choices: JobChoices,
	files: JobFiles,
	following: FollowingAnalysis,
	cost: JobCost,
	from: Pick<NewJobForm, 'frozen' | 'project'>
): NewJobForm {
	return {
		mode: choices.mode,
		youtubeAsk: choices.youtubeAsk,
		files: files.keptList,
		adding: files.adding,
		typedLinks: files.typedLinks,
		setAside: $state.snapshot(files.setAside),
		subtitles: files.subtitles.aside,
		ocrXml: files.ocrXml.aside,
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
		pageDoc: files.keptDoc,
		docName: files.docName,
		byHand: files.byHand,
		ceiling: cost.ownCeiling
	};
}
