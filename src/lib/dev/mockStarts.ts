// `?mock`: the jobs *Analyse this interview* and *Which of these speak of my question?* make of
// what was chosen, standing in for the engine's (`kalamu_engine::interview_job` and
// `screening_job`, held by their fixture tests to what the app sent before). A stand-in only:
// enough for the end-to-end tests to read the set-up, the name and the formats a dialog sends.

import type { Catalog } from '../bindings/Catalog.js';
import type { ExportFormat } from '../bindings/ExportFormat.js';
import type { InterviewAsk } from '../bindings/InterviewAsk.js';
import type { JobSettings } from '../bindings/JobSettings.js';
import type { LanguageChoice } from '../bindings/LanguageChoice.js';
import type { NewJob } from '../bindings/NewJob.js';
import type { ScreeningAsk } from '../bindings/ScreeningAsk.js';
import type { Settings } from '../bindings/Settings.js';
import type { SetupRequest } from '../bindings/SetupRequest.js';
import { mockToRequest } from './mockChoices.js';
import { suggestedName } from '../research.js';

const INTERVIEW_FORMATS: ExportFormat[] = ['markdown', 'json', 'xlsx', 'csv'];

function settingsOf(languages: LanguageChoice): JobSettings {
	return {
		languages:
			languages.mode === 'explicit' && languages.languages.length > 0
				? languages
				: { mode: 'auto' },
		sample_pages: null,
		line_breaks: null,
		pace: 'fast'
	};
}

function withQuestion(request: SetupRequest, question: string, themes = ''): SetupRequest {
	const asked = question.trim();
	const listed = themes.trim();
	return {
		...request,
		options: {
			...request.options,
			...(asked ? { question: asked } : {}),
			...(listed ? { themes: listed } : {})
		}
	};
}

/** Answers `interview_job` and `screening_job`, or `undefined` for any other command. */
export function startsCommand(
	cmd: string,
	a: Record<string, unknown>,
	catalog: Catalog,
	settings: () => Settings
): unknown {
	switch (cmd) {
		case 'interview_job': {
			const ask = a.ask as InterviewAsk;
			const base = mockToRequest(catalog, 'analysis', ask.setup);
			const request = withQuestion(
				{
					...base,
					preset_id: base.preset_id === null ? null : ask.prompt,
					options: {
						...base.options,
						...(ask.counter_reading ? { counter_reading: true } : {})
					}
				},
				ask.question,
				ask.themes
			);
			const file = (ask.sources[0]?.file_name ?? '').replace(/\.txt$/, '');
			const job: NewJob = {
				name: (ask.name ?? 'Interview analysis: {file}').replace('{file}', file),
				task: 'analysis',
				sources: ask.sources,
				setups: [request],
				settings: settingsOf(ask.languages),
				output: {
					formats: [...INTERVIEW_FORMATS, ...settings().text_formats].filter(
						(f, i, all) => all.indexOf(f) === i && f !== 'srt' && f !== 'vtt'
					),
					destination: { kind: 'beside_sources' },
					options: settings().export_options
				}
			};
			return job;
		}
		case 'screening_job': {
			const ask = a.ask as ScreeningAsk;
			const job: NewJob = {
				name: suggestedName(ask.question),
				task: 'analysis',
				sources: ask.sources,
				setups: [withQuestion(mockToRequest(catalog, 'analysis', ask.setup), ask.question)],
				settings: settingsOf(ask.languages),
				output: {
					formats: [...settings().text_formats],
					destination: { kind: 'beside_sources' },
					options: settings().export_options
				}
			};
			return job;
		}
		default:
			return undefined;
	}
}
