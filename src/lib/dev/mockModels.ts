// The sample project's models side by side (#588), for the browser preview: four that read its
// scans and two that read its interview, over the whole project; the letters, where no two read
// the same pages; the documents tagged *Pilgrimage*, where two did on a few; and those tagged
// *Interviews*, where one alone was checked. Development builds only.

import type { AskedWith } from '../bindings/AskedWith.js';
import type { ModelScore } from '../bindings/ModelScore.js';
import type { ModelScores } from '../bindings/ModelScores.js';
import type { SamePages } from '../bindings/SamePages.js';
import type { TaskScores } from '../bindings/TaskScores.js';
import { audioJob, job } from './mockJobs.js';
import { say } from './mockNames.js';
import { collectionNamed, PROJECT_ID } from './mockProjects.js';

const day = 86_400_000;
const now = Date.now();

const PLAIN: AskedWith = {
	reasoning: null,
	temperature: null,
	line_breaks: 'running_text',
	several_pages: false,
	with_page: false,
	names_given: false,
	speakers: false,
	timestamps: false
};
const SPOKEN: AskedWith = { ...PLAIN, line_breaks: null, speakers: true, timestamps: true };

function model(
	id: string,
	[provider, name]: [string, string],
	[checked, cer, wer]: [number, number, number] | [0, null, null],
	over: Partial<ModelScore> = {}
): ModelScore {
	return {
		id,
		provider,
		model: name,
		preset_id: 'text_extraction.newspaper',
		prompt: 'Newspaper or magazine',
		prompt_since: null,
		asked_with: PLAIN,
		checked,
		cer,
		wer,
		unscored: 0,
		cost_usd: 0.0021,
		last_job: job.id,
		last_job_name: job.name,
		last_used: now - 12 * day,
		reads_best: false,
		...over
	};
}

type Read = [id: string, cer: number, wer: number];
const pair = (
	pages: number,
	[f, fCer, fWer]: Read,
	[o, oCer, oWer]: Read,
	even = false
): SamePages => ({
	pages,
	fewer: { id: f, cer: fCer, wer: fWer },
	more: { id: o, cer: oCer, wer: oWer },
	even
});

const HELIUM = model('helium', ['gemini', 'gemini-helium'], [64, 0.021, 0.064]);
const CLAUDE = model('claude', ['anthropic', 'claude-sonnet-5-6'], [24, 0.012, 0.041], {
	cost_usd: 0.014,
	last_used: now - 3 * day,
	reads_best: true
});
const THOUGHT = model('thought', ['gemini', 'gemini-helium'], [8, 0.009, 0.03], {
	asked_with: { ...PLAIN, reasoning: 'high' },
	cost_usd: 0.0067,
	last_used: now - 2 * day
});
const TESSERACT = model('tesseract', ['tesseract', 'tesseract-5'], [24, 0.094, 0.233], {
	preset_id: null,
	prompt: '',
	asked_with: { ...PLAIN, line_breaks: null },
	cost_usd: null
});

const SCANS: TaskScores = {
	task: 'text_extraction',
	models: [HELIUM, CLAUDE, TESSERACT, THOUGHT],
	same_pages: [
		pair(24, ['claude', 0.012, 0.041], ['helium', 0.029, 0.082]),
		pair(24, ['helium', 0.029, 0.082], ['tesseract', 0.094, 0.233]),
		pair(24, ['claude', 0.012, 0.041], ['tesseract', 0.094, 0.233]),
		pair(8, ['thought', 0.009, 0.03], ['helium', 0.017, 0.052])
	]
};

const TRANSCRIBE = model('transcribe', ['gemini', 'gemini-transcribe-1'], [12, 0.031, 0.058], {
	preset_id: null,
	prompt: '',
	asked_with: SPOKEN,
	cost_usd: 0.31,
	last_job: audioJob.id,
	last_job_name: audioJob.name,
	last_used: now - 9 * day,
	reads_best: true
});
const WHISPER = model('whisper', ['whisper', 'whisper-large-v3-turbo'], [12, 0.031, 0.058], {
	...TRANSCRIBE,
	id: 'whisper',
	provider: 'whisper',
	model: 'whisper-large-v3-turbo',
	unscored: 3,
	cost_usd: null
});
const INTERVIEW: TaskScores = {
	task: 'audio_transcription',
	models: [TRANSCRIBE, WHISPER],
	same_pages: [pair(12, ['transcribe', 0.031, 0.058], ['whisper', 0.031, 0.058], true)]
};

function scores(collection: string | null, tag: string | null): TaskScores[] {
	if (collection !== null && collectionNamed(collection) === say('Letters', 'Lettres')) {
		const written = { preset_id: 'text_extraction.handwritten', prompt: 'Handwritten document' };
		return [
			{
				task: 'text_extraction',
				models: [
					{ ...HELIUM, ...written, checked: 40, cer: 0.062, wer: 0.171 },
					{ ...CLAUDE, ...written, checked: 11, cer: 0.034, wer: 0.102, reads_best: false }
				],
				same_pages: []
			}
		];
	}
	if (tag === 'Interviews') return [{ ...INTERVIEW, models: [TRANSCRIBE], same_pages: [] }];
	if (tag === 'Pilgrimage') {
		return [{ ...SCANS, models: [HELIUM, THOUGHT], same_pages: SCANS.same_pages.slice(3) }];
	}
	return collection === null && tag === null ? [SCANS, INTERVIEW] : [SCANS];
}

export function modelsCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'project_models': {
			const { collection, tag } = a as { collection: string | null; tag: string | null };
			const tasks = a.project === PROJECT_ID ? scores(collection, tag) : [];
			return { tasks, enough_pages: 10 } satisfies ModelScores;
		}
		case 'export_project_models':
			return [];
	}
	return undefined;
}
