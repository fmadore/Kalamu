// A sample first (#215) in the browser preview. `?long`: New job's first PDF has 40 pages, so
// it suggests trying a few first, and the job started is kept to be opened. `?sample`: a sample
// of three pages spread through a 40-page bulletin, read by Gemini, whose page offers the rest
// and another model; the jobs made from it are listed and opened. What was asked of the engine
// is kept on `window.__kalamuSample` for the tests. And *Compare with another model* from any
// finished job (#361), with or without these: `?letters` lists a finished job of three letters,
// two of them corrected or reviewed, read by Gemini, or by Tesseract with `?letters=tesseract`;
// `?read-again` has two of the earlier pages no longer kept
// and `?retired` the earlier model no longer served. A comparison made is listed and opened, its
// scores measured against the earlier corrections; with `?finishes` it is read as soon as it
// starts, and can be compared in its turn. Development builds only.

import type { CompareAsked } from '../bindings/CompareAsked.js';
import type { CompareRequest } from '../bindings/CompareRequest.js';
import type { Job } from '../bindings/Job.js';
import type { JobScores } from '../bindings/JobScores.js';
import type { JobSummary } from '../bindings/JobSummary.js';
import type { MeasuredAgainst } from '../bindings/MeasuredAgainst.js';
import type { ReviewedSource } from '../bindings/ReviewedSource.js';
import type { NewJob } from '../bindings/NewJob.js';
import type { SourceFile } from '../bindings/SourceFile.js';
import { job, setupA, source, summaries } from './mockJobs.js';
import { jobCommand } from './mockJobCommand.js';

declare global {
	interface Window {
		/** What the sample's page and New job asked of the engine, in order. */
		__kalamuSample?: { cmd: string; args: Record<string, unknown> }[];
	}
}

const SAMPLE_ID = '00000000-0000-0000-0000-0000000000s1';

const bulletin: SourceFile = {
	...source,
	id: '00000000-0000-0000-0000-0000000000f5',
	path: 'C:\\Archives\\Bulletin\\bulletin-1958-01.pdf',
	file_name: 'bulletin-1958-01.pdf',
	page_count: 40
};

const sampleJob: Job = {
	...job,
	id: SAMPLE_ID,
	name: 'Bulletin, January 1958',
	sources: [bulletin],
	setups: [setupA],
	settings: { ...job.settings, sample_pages: 3, sample_spread: true }
};

const LETTERS_ID = '00000000-0000-0000-0000-0000000000l1';
const letter = (n: number, name: string): SourceFile => ({
	...source,
	id: `00000000-0000-0000-0000-0000000000${n}e`,
	path: `C:\\Archives\\Lettres\\${name}`,
	file_name: name,
	sha256: String(n).repeat(64),
	page_count: 4
});
/** `?letters`: three letters read by Gemini a while ago, two of them corrected or reviewed. */
const lettersJob: Job = {
	...job,
	id: LETTERS_ID,
	name: 'Letters 1957',
	created_at: Date.now() - 90 * 86_400_000,
	sources: [
		letter(1, 'lettre-1957-03-02.pdf'),
		letter(2, 'lettre-1957-04-18.pdf'),
		letter(3, 'lettre-1957-06-30.pdf')
	],
	setups: [
		{
			...setupA,
			id: '00000000-0000-0000-0000-0000000000la',
			label: 'gemini-helium',
			model: 'gemini-helium'
		}
	]
};

/** `?letters=tesseract`: the same letters read by Tesseract, which has no prompt or thinking. */
const lettersHere: Job = {
	...lettersJob,
	setups: [
		{
			...lettersJob.setups[0],
			label: 'tesseract-5',
			provider: 'tesseract',
			model: 'tesseract-5'
		}
	]
};
const lettersRead = (): Job =>
	new URLSearchParams(location.search).get('letters') === 'tesseract' ? lettersHere : lettersJob;

/** Each comparison made here, by its id: what its scores are measured against. */
const against = new Map<string, MeasuredAgainst>();

/** What a comparison made of `from` is measured against: `reviewed`, and when `from` is itself a
 * comparison made here, what that one was measured against, with the page corrected in it. */
function measured(from: Job, reviewed: ReviewedSource[]): MeasuredAgainst {
	const total = {
		pages: reviewed.reduce((n, r) => n + r.pages, 0),
		corrected_pages: reviewed.reduce((n, r) => n + r.corrected_pages, 0),
		documents: reviewed.length
	};
	const carried = against.get(from.id)?.from ?? [];
	const own = {
		job_id: from.id,
		job_name: from.name,
		frozen_at: Date.now(),
		...(carried.length > 0 ? { pages: 1, corrected_pages: 1, documents: 1 } : total)
	};
	const all = [...carried, own];
	return { ...all[0], ...total, from: all };
}

/** The documents of a finished job with a reference, as the engine counts them. */
function reviewedOf(j: Job | undefined): ReviewedSource[] {
	if (!j) return [];
	// A comparison made here: what it is measured against, and a page corrected in it since.
	const by = against.get(j.id);
	if (by) {
		const pages = Math.ceil((by.pages + 1) / by.documents);
		return j.sources.slice(0, by.documents).map((s) => ({
			source_id: s.id,
			file_name: s.file_name,
			pages,
			corrected_pages: Math.ceil((by.corrected_pages + 1) / by.documents),
			of_pages: pages
		}));
	}
	if (j.id === LETTERS_ID) {
		return j.sources.slice(0, 2).map((s, i) => ({
			source_id: s.id,
			file_name: s.file_name,
			pages: 4 - i,
			corrected_pages: 2 - i,
			of_pages: 4
		}));
	}
	// The bulletin's first page is corrected; a sample's pages are not.
	if (j.id === job.id) {
		return [
			{
				source_id: source.id,
				file_name: source.file_name,
				pages: 1,
				corrected_pages: 1,
				of_pages: 3
			}
		];
	}
	return [];
}

/** The request the engine makes of the dialog's choices (`Engine::compare_request`), as this
 * preview stands in for it: the documents chosen (those reviewed, when asked and there are any),
 * another prompt than the earlier one, the earlier first options with the thinking chosen. */
function requestOf(choice: CompareAsked, from: Job | undefined): CompareRequest {
	const earlierPreset = from?.setups.find((s) => s.prompt.preset_id)?.prompt.preset_id ?? null;
	const reviewed = reviewedOf(from);
	const documents = choice.documents;
	const sources =
		documents.kind === 'chosen'
			? documents.sources
			: documents.kind === 'reviewed' && reviewed.length > 0
				? reviewed.map((r) => r.source_id)
				: undefined;
	const first = from?.setups[0]?.options;
	return {
		job: choice.job,
		provider: choice.provider,
		model: choice.model,
		...(choice.preset_id && choice.preset_id !== earlierPreset
			? { preset_id: choice.preset_id }
			: {}),
		...(choice.reasoning !== null && first
			? { options: { ...first, reasoning: choice.reasoning } }
			: {}),
		...(sources ? { sources } : {}),
		name: choice.name
	};
}

/** Whether the comparison asked would hold a model already in the job, asked the same, as the
 * engine says with the price and refuses it (`CompareEstimate.same_setup`). */
function alreadyIn(from: Job | undefined, request: CompareRequest): boolean {
	return (
		!request.preset_id &&
		!request.options &&
		(from?.setups ?? []).some((s) => s.provider === request.provider && s.model === request.model)
	);
}

/** A comparison's scores against the earlier corrections: the earlier set-ups, then the new one,
 * which could not be scored on one page and cut one document otherwise. */
function comparisonScores(j: Job, by: MeasuredAgainst): JobScores {
	const total = j.setups.map((s, i) => {
		const added = i === j.setups.length - 1;
		return {
			setup_id: s.id,
			label: s.label,
			cer: added ? 0.021 : 0.043,
			wer: added ? 0.06 : 0.11,
			scored_pages: added ? by.pages - 1 : by.pages,
			cost_usd: added ? 0.04 : null,
			unscored_pages: added ? 1 : 0,
			whole_documents: added ? 1 : 0
		};
	});
	return {
		total,
		sources: j.sources.slice(0, by.documents).map((s) => ({ source_id: s.id, scores: total })),
		against: by
	};
}

/** A job as the list shows it, `pieces` of them read. */
function summaryOf(j: Job, pieces: number, status: JobSummary['status']): JobSummary {
	return {
		...summaries[0],
		id: j.id,
		name: j.name,
		status,
		setup_count: j.setups.length,
		pieces_total: pieces * j.setups.length,
		pieces_finished: status === 'completed' ? pieces * j.setups.length : 0,
		pieces_truncated: 0,
		cost_usd: status === 'completed' ? 0.0011 : null,
		models: j.setups.map((s) => s.model),
		workflow: null
	};
}

/** The jobs made here, and how the list shows them. */
const made: Job[] = [];
const madeSummaries: JobSummary[] = [];

function keep(j: Job): Job {
	made.push(j);
	const pages = j.settings.sample_pages ?? j.sources[0]?.page_count ?? 1;
	madeSummaries.push(summaryOf(j, pages, 'pending'));
	return j;
}

function asked(cmd: string, args: Record<string, unknown>): void {
	(window.__kalamuSample ??= []).push({ cmd, args });
}

export function sampleCommand(cmd: string, a: Record<string, unknown>): unknown {
	const params = new URLSearchParams(location.search);
	const sample = params.has('sample');
	const long = params.has('long');
	const letters = params.has('letters');
	const comparing = ['compare_estimate', 'reviewed_sources', 'compare_job'].includes(cmd);
	if (!sample && !long && !letters && !comparing && made.length === 0) return undefined;
	const mine = (id: unknown) => made.find((j) => j.id === id);
	/** The earlier job a comparison is made from: the sample, the letters, one made here, or one
	 * of the sample jobs. */
	const earlier = (id: unknown): Job | undefined =>
		id === SAMPLE_ID
			? sampleJob
			: id === LETTERS_ID
				? lettersRead()
				: (mine(id) ?? (jobCommand('get_job', { id }) as Job | undefined));
	switch (cmd) {
		case 'inspect_files': {
			if (!long) return undefined;
			// Every PDF a bulletin of 40 pages, every photograph one page.
			return (a.paths as string[]).map((path, i) => {
				const image = /\.(jpg|png)$/i.test(path);
				return {
					path,
					source: {
						...source,
						id: `00000000-0000-0000-0000-0000000001${i}0`,
						path,
						file_name: path.split('\\').pop() ?? path,
						sha256: String(i).repeat(64),
						kind: image ? 'image' : 'pdf',
						page_count: image ? 1 : 40
					},
					warnings: [],
					error: null,
					pieces: null
				};
			});
		}
		case 'create_job': {
			if (!long) return undefined;
			asked(cmd, a);
			const request = a.job as NewJob;
			return keep({
				...job,
				id: `00000000-0000-0000-0000-0000000000n${made.length}`,
				name: request.name,
				sources: request.sources,
				settings: request.settings,
				status: 'pending'
			});
		}
		case 'list_jobs': {
			const listed = jobCommand(cmd, a) as JobSummary[];
			return [
				...madeSummaries,
				...(sample ? [summaryOf(sampleJob, 3, 'completed')] : []),
				...(letters ? [{ ...summaryOf(lettersRead(), 12, 'completed'), cost_usd: 0.05 }] : []),
				...listed
			];
		}
		case 'get_job':
			if (sample && a.id === SAMPLE_ID) return sampleJob;
			if (letters && a.id === LETTERS_ID) return lettersRead();
			return mine(a.id);
		case 'job_scores': {
			const made = mine(a.jobId);
			const by = against.get(String(a.jobId));
			return made && by ? comparisonScores(made, by) : undefined;
		}
		case 'compare_source': {
			const made = mine(a.jobId);
			const by = against.get(String(a.jobId));
			if (!made || !by) return undefined;
			return { scores: comparisonScores(made, by).total, pages: [], whole: [], against: by };
		}
		case 'start_job': {
			const summary = madeSummaries.find((s) => s.id === a.id);
			if (!summary) return undefined;
			if (params.has('finishes')) {
				Object.assign(summary, { status: 'completed', pieces_finished: summary.pieces_total });
			} else {
				summary.status = 'running';
			}
			return null;
		}
		case 'rest_estimate': {
			asked(cmd, a);
			const from = a.job === SAMPLE_ID ? sampleJob : mine(a.job);
			const setup = from?.setups.find((s) => s.id === a.setup);
			const usd = setup?.provider === 'anthropic' ? 0.52 : 0.04;
			return {
				estimate: {
					rows: [
						{
							provider: setup?.provider ?? 'gemini',
							model: setup?.model ?? '',
							pages: 37,
							merge: false,
							nothing_to_pay: false,
							estimate: { usd, economy_usd: null }
						}
					],
					total_usd: usd,
					total_economy_usd: usd
				},
				cached_pages: 3
			};
		}
		case 'rest_of_sample': {
			asked(cmd, a);
			const from = a.job === SAMPLE_ID ? sampleJob : mine(a.job);
			if (!from) throw { id: 'job.not_found' };
			const setup = from.setups.find((s) => s.id === a.setup);
			if (!setup) throw { id: 'job.not_found' };
			return keep({
				...from,
				id: `00000000-0000-0000-0000-0000000000r${made.length}`,
				name: String(a.name),
				setups: [{ ...setup, id: `00000000-0000-0000-0000-00000000r${made.length}a0` }],
				settings: { ...from.settings, sample_pages: null, sample_spread: undefined },
				status: 'pending'
			});
		}
		// From finished work (#361): the new model alone priced, the earlier pages from the cache.
		case 'compare_estimate': {
			asked(cmd, a);
			const choice = a.asked as CompareAsked;
			const from = earlier(choice.job);
			const request = requestOf(choice, from);
			const chosen = (from?.sources ?? []).filter(
				(s) => !request.sources || request.sources.includes(s.id)
			);
			const pages = chosen.reduce(
				(n, s) => n + (from?.settings.sample_pages ?? s.page_count ?? 1),
				0
			);
			const usd = (request.provider === 'anthropic' ? 0.17 : 0.013) * pages;
			const again = params.has('read-again') ? 2 : 0;
			return {
				estimate: {
					rows: [
						{
							provider: request.provider,
							model: request.model,
							pages,
							merge: false,
							nothing_to_pay: false,
							estimate: { usd, economy_usd: null }
						}
					],
					total_usd: usd,
					total_economy_usd: usd
				},
				cached_pieces: pages * (from?.setups.length ?? 1) - again,
				read_again_pieces: again,
				retired: params.has('retired') ? ['Gemini Helium'] : [],
				same_setup: alreadyIn(from, request)
			};
		}
		case 'reviewed_sources':
			asked(cmd, a);
			return reviewedOf(earlier(a.job));
		case 'compare_job': {
			asked(cmd, a);
			const choice = a.asked as CompareAsked;
			const from = earlier(choice.job);
			if (!from) throw { id: 'job.not_found' };
			const request = requestOf(choice, from);
			// The same model asked the same: compared with itself, as the engine refuses it.
			if (alreadyIn(from, request)) throw { id: 'job.same_setup', detail: request.model };
			const added = {
				...setupA,
				id: `00000000-0000-0000-0000-00000000c${made.length}b0`,
				label: request.model,
				provider: request.provider,
				model: request.model,
				options: request.options ?? setupA.options
			};
			const chosen = request.sources;
			const sources = chosen ? from.sources.filter((s) => chosen.includes(s.id)) : from.sources;
			const comparison = keep({
				...from,
				id: `00000000-0000-0000-0000-0000000000c${made.length}`,
				name: request.name,
				sources,
				setups: [...from.setups, added],
				status: 'pending'
			});
			const reference = reviewedOf(from).filter((r) => sources.some((s) => s.id === r.source_id));
			if (reference.length > 0) against.set(comparison.id, measured(from, reference));
			return comparison;
		}
		default:
			return undefined;
	}
}
