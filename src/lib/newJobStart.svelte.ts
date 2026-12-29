// New job's Start: once the researcher agrees to what each cloud provider is sent, the job is
// created and started, or, with an analysis to follow, the two-step run that reads the text and
// analyses it; a job started from a project joins it, and the job's page opens.

import type { Pace } from './bindings/Pace.js';
import type { Preset } from './bindings/Preset.js';
import { mayStart } from './dialogs.js';
import { messages } from './i18n/index.js';
import type { JobChoices } from './newJobChoices.svelte.js';
import type { JobFiles } from './newJobFiles.svelte.js';
import type { FollowingAnalysis } from './newJobThen.svelte.js';
import { go } from './nav.svelte.js';
import { liveJob } from './progress.svelte.js';
import { app, refreshJobs, type FromProject } from './state.svelte.js';
import { toast } from './toast.svelte.js';
import { api } from './tauri.js';

/** The form as Start reads it: its choices, files and the analysis after, the pace chosen, the
 * project it was opened from, and what to do once the job has started. */
export interface Starting {
	choices: JobChoices;
	files: JobFiles;
	following: FollowingAnalysis;
	pace: () => Pace;
	project: FromProject | undefined;
	/** Stop at…: the job's ceiling in US dollars, `null` for none (#281). */
	ceiling: () => number | null;
	started: () => void;
}

/** Starts the job, or the run with its analysis after; nothing when the researcher declines
 * what would be sent. Throws what the engine refuses. */
export async function startJob(s: Starting): Promise<void> {
	const { choices, files, following } = s;
	const catalog = choices.catalog;
	const sources = files.sources;
	const preset = following.chosen();
	const resolved = await choices.resolve(sources);
	// Asked once for each cloud provider the job, or its analysis after, sends files to.
	const followPipeline = preset
		? await following.pipeline(preset, s.pace(), $state.snapshot(choices.destination))
		: null;
	const setups = [...resolved.requests, ...(followPipeline ? followPipeline.setups : [])];
	const beside = choices.destination.kind === 'beside_sources';
	if (!(await mayStart(setups, catalog, $state.snapshot(sources), beside))) return;
	if (preset) {
		await startWithAnalysis(s, preset);
		return;
	}
	const m = messages();
	const task = choices.task;
	const job = await api.createJob(
		{
			name: files.name.trim() || sources[0]?.file_name || m.newJob.title,
			task,
			sources: $state.snapshot(sources),
			setups: resolved.requests,
			settings: choices.settings(s.pace()),
			output: {
				formats: choices.formats.filter((f) => resolved.offered_formats.includes(f)),
				destination: $state.snapshot(choices.destination),
				options: $state.snapshot(app.settings!.export_options)
			}
		},
		s.project?.id ?? null
	);
	// Recorded before the first start, none included, so the default does not replace it.
	await api.setJobCeiling(job.id, s.ceiling());
	await launch(job.id, s.project);
	s.started();
	go({ name: 'jobs', jobId: job.id });
}

/** Puts a job just made in the project it was made from, its files the project's documents. The
 * job stays when that fails, which is said, and can be added from the project later. */
export async function join(jobId: string, project: FromProject | undefined): Promise<void> {
	if (!project) return;
	await api
		.linkJob(project.id, jobId, project.collectionId ?? null)
		.catch(() => toast(messages().projects.linkFailed(project.name), { kind: 'error' }));
}

/** Starts a job just created, its progress followed; started from a project, it joins it (its
 * files are the project's documents). The job runs even if joining fails, and can be added
 * from the project later. Also what "Analyse this interview" starts its job with. */
export async function launch(jobId: string, project: FromProject | undefined): Promise<void> {
	liveJob(jobId);
	await join(jobId, project);
	await api.startJob(jobId);
	await refreshJobs();
}

/** Reads the text, then analyses it: a two-step workflow, unsaved, run on these files. */
async function startWithAnalysis(s: Starting, preset: Preset) {
	const { choices, files, following } = s;
	const m = messages();
	const task = choices.task;
	const sources = files.sources;
	const jobName = files.name.trim() || sources[0]?.file_name || m.newJob.title;
	const readPipeline = await choices.pipeline(m.task[task], s.pace(), true);
	const view = await api.startRun({
		workflow: await following.workflow(
			readPipeline,
			preset,
			s.pace(),
			$state.snapshot(choices.destination)
		),
		name: jobName,
		sources: $state.snapshot(sources),
		project: s.project?.id ?? null,
		collection: s.project?.collectionId ?? null
	});
	const first = view.steps[0]?.job?.id;
	if (first) liveJob(first);
	await refreshJobs();
	s.started();
	go(first ? { name: 'jobs', jobId: first } : { name: 'workflows', runId: view.run.id });
}
