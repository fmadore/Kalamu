// Sample projects for the browser preview (`?mock&view=projects`, `view=project`,
// `view=document`): one project of mission archives whose documents were read by the sample
// jobs. `docs=12`: eight newspapers more, read too, in a collection of their own.
// `?originals-found`: no original is missing. Development builds only.

import type { Collection } from '../bindings/Collection.js';
import type { Described } from '../bindings/Described.js';
import type { DictionaryView } from '../bindings/DictionaryView.js';
import type { Document } from '../bindings/Document.js';
import type { DocumentReference } from '../bindings/DocumentReference.js';
import type { DocumentDetail } from '../bindings/DocumentDetail.js';
import type { DocumentResult } from '../bindings/DocumentResult.js';
import type { Job } from '../bindings/Job.js';
import type { Project } from '../bindings/Project.js';
import type { ProjectSummary } from '../bindings/ProjectSummary.js';
import type { ProjectOutline } from '../bindings/ProjectOutline.js';
import type { ProjectView } from '../bindings/ProjectView.js';
import type { QueueView } from '../bindings/QueueView.js';
import type { SourceFile } from '../bindings/SourceFile.js';
import { FIELDS, kept, type Draft } from '../described.js';
import { decideTags, decisionOfTags } from './mockDecided.js';
import { decisionJob } from './mockDecisions.js';
import { literature, literatureProject } from './mockLiterature.js';
import { dictionaryCommand } from './mockDictionary.js';
import { BULLETIN_TITLE, INTERVIEW_TITLE, say } from './mockNames.js';
import { screeningChoices, screeningCommand } from './mockScreening.js';

export const PROJECT_ID = '00000000-0000-0000-0000-0000000000p1';
export const DOCUMENT_ID = '00000000-0000-0000-0000-0000000000d1';
const LETTERS = '00000000-0000-0000-0000-0000000000c1';
const BULLETINS = '00000000-0000-0000-0000-0000000000c2';
const NEWSPAPERS = '00000000-0000-0000-0000-0000000000c3';

const day = 86_400_000;
const now = Date.now();
/** `?kept`: the mission archives are kept on this computer (#282) from the start. */
const keptAtStart =
	typeof location !== 'undefined' && new URLSearchParams(location.search).has('kept');

let projects: Project[] = [
	{
		id: PROJECT_ID,
		name: say('Missions in French West Africa', 'Missions en Afrique-Occidentale française'),
		description: say(
			'Bulletins, letters and interviews on Catholic and Muslim associations, 1945–1960.',
			'Bulletins, lettres et entretiens sur les associations catholiques et musulmanes, 1945-1960.'
		),
		archived: false,
		source_defaults: { repository: 'Archives nationales du Sénégal', fonds: 'Fonds AOF' },
		created_at: now - 30 * day,
		updated_at: now - day,
		...(keptAtStart ? { kept_here: now - 2 * day } : {})
	},
	{
		id: '00000000-0000-0000-0000-0000000000p2',
		name: 'Ouagadougou interviews 2024',
		description: '',
		archived: true,
		source_defaults: {},
		created_at: now - 90 * day,
		updated_at: now - 60 * day
	}
];
let collections: Collection[] = [
	{
		id: LETTERS,
		project_id: PROJECT_ID,
		name: say('Letters', 'Lettres'),
		created_at: now - 20 * day
	},
	{ id: BULLETINS, project_id: PROJECT_ID, name: 'Bulletins', created_at: now - 20 * day }
];
let documents: Document[] = [];
let members: [string, string][] = [];
/** Document id → the jobs and sources that read it. */
let links: [string, string, string][] = [];
const preferred = new Set<string>();

export interface MockJobs {
	job: Job;
	audioJob: Job;
	analysisJob: Job;
	extras: SourceFile[];
}

let jobs: Job[] = [];

/** The kept project a job's `sources` belong to, as the engine finds it (#282): by a link from
 *  one of its documents, or by the same bytes as one. */
export function keptHolding(
	jobId: string,
	sources: SourceFile[]
): { id: string; name: string } | null {
	for (const project of projects.filter((p) => p.kept_here != null)) {
		const mine = documents.filter((d) => d.project_id === project.id);
		const found = sources.some((s) =>
			mine.some(
				(d) =>
					d.source.sha256 === s.sha256 ||
					links.some(([doc, job, src]) => doc === d.id && job === jobId && src === s.id)
			)
		);
		if (found) return { id: project.id, name: project.name };
	}
	return null;
}

/** A document's description as it stands, as `kalamu-projects` gives it. */
function described(document: Document): Described[] {
	const defaults = projects.find((p) => p.id === document.project_id)?.source_defaults ?? {};
	return FIELDS.flatMap((field): Described[] => {
		const own = document.source_description[field];
		const shared = defaults[field];
		if (own) return [{ field, value: own, by: 'document' }];
		return shared ? [{ field, value: shared, by: 'project' }] : [];
	});
}

/** Fills the sample project from the sample jobs, once. */
export function seedProjects(sample: MockJobs): void {
	if (documents.length > 0) return;
	if (literature()) return seedLiterature();
	const withDecision =
		typeof location !== 'undefined' && new URLSearchParams(location.search).has('projectDecision');
	jobs = withDecision
		? [sample.job, sample.audioJob, sample.analysisJob, decisionJob]
		: [sample.job, sample.audioJob, sample.analysisJob];
	const doc = (id: string, title: string, source: SourceFile, age: number): Document => ({
		id,
		project_id: PROJECT_ID,
		title,
		source,
		created_at: now - age * day,
		tags: [],
		source_description: {}
	});
	documents = [
		doc(DOCUMENT_ID, BULLETIN_TITLE, sample.job.sources[0], 12),
		doc('00000000-0000-0000-0000-0000000000d2', INTERVIEW_TITLE, sample.audioJob.sources[0], 9),
		...sample.extras.map((s, i) =>
			doc(
				`00000000-0000-0000-0000-0000000000e${i}`,
				s.file_name.replace(/\.[^.]+$/, ''),
				s,
				Math.max(1, 5 - i)
			)
		)
	];
	members = [
		[BULLETINS, DOCUMENT_ID],
		[LETTERS, documents[2].id],
		[LETTERS, documents[3].id],
		[BULLETINS, documents[3].id]
	];
	links = [
		[DOCUMENT_ID, sample.job.id, sample.job.sources[0].id],
		[DOCUMENT_ID, sample.analysisJob.id, sample.analysisJob.sources[0].id],
		...(withDecision
			? ([[DOCUMENT_ID, decisionJob.id, decisionJob.sources[0].id]] as [string, string, string][])
			: []),
		[documents[1].id, sample.audioJob.id, sample.audioJob.sources[0].id],
		// The job's other files, whose documents were merged into the bulletin's (`?merged`).
		...sample.job.sources
			.slice(1)
			.map((s): [string, string, string] => [DOCUMENT_ID, sample.job.id, s.id])
	];
	const newspapers = documents.slice(4);
	if (newspapers.length > 0) {
		collections = [
			...collections,
			{
				id: NEWSPAPERS,
				project_id: PROJECT_ID,
				name: say('Newspapers', 'Journaux'),
				created_at: now - 3 * day
			}
		];
		members.push(...newspapers.map((d): [string, string] => [NEWSPAPERS, d.id]));
		links.push(
			...newspapers.map((d): [string, string, string] => [
				d.id,
				sample.job.id,
				sample.job.sources[0].id
			])
		);
	}
	documents[0].tags = ['Dakar', 'Pilgrimage'];
	documents[1].tags = ['Interviews'];
	documents[2].tags = ['Dakar'];
	preferred.add(`${DOCUMENT_ID}/${sample.job.setups[1].id}`);
}

/** The sample project as a literature review (`?literature`). */
function seedLiterature(): void {
	const { name, description, collection, ...held } = literatureProject(PROJECT_ID);
	projects = projects.map((p) => (p.id === PROJECT_ID ? { ...p, name, description } : p));
	collections = [
		{ id: collection.id, project_id: PROJECT_ID, name: collection.name, created_at: now - 40 * day }
	];
	members = collection.members.map((d) => [collection.id, d]);
	({ documents, links, jobs } = held);
}

/** Gives a document a tag it does not carry, as when the sample selection begins. */
export function tagDocument(id: string, tag: string): void {
	documents = documents.map((d) =>
		d.id === id && !d.tags.includes(tag) ? { ...d, tags: [...d.tags, tag] } : d
	);
}

/** A project's name, and whether it is kept on this computer. */
export function projectNamed(id: string): { name: string; kept: boolean } {
	const project = projects.find((p) => p.id === id);
	return { name: project?.name ?? '', kept: project?.kept_here != null };
}

export const collectionNamed = (id: string): string =>
	collections.find((c) => c.id === id)?.name ?? '';

/** The collections a document is in, in the order they were joined. */
export function collectionsOf(id: string): string[] {
	return members.filter(([, d]) => d === id).map(([c]) => c);
}

/**
 * The sample project's documents a search or a list of what to check covers: every one, those
 * of a collection, those with a tag (whatever its capitals) or those chosen.
 */
export function documentsIn(scope: {
	collection?: string | null;
	tag?: string | null;
	ids?: string[];
}): Document[] {
	const tag = scope.tag?.toLowerCase();
	return documents.filter(
		(d) =>
			d.project_id === PROJECT_ID &&
			(!scope.collection || members.some(([c, id]) => c === scope.collection && id === d.id)) &&
			(!tag || d.tags.some((t) => t.toLowerCase() === tag)) &&
			(!scope.ids || scope.ids.includes(d.id))
	);
}

/** The tags of some documents, counted, as the store counts them. */
function tagsOf(of: Document[]): { name: string; documents: number }[] {
	const counts = new Map<string, number>();
	for (const tag of of.flatMap((d) => d.tags)) counts.set(tag, (counts.get(tag) ?? 0) + 1);
	return [...counts]
		.map(([name, n]) => ({ name, documents: n }))
		.sort((a, b) => a.name.localeCompare(b.name, undefined, { sensitivity: 'base' }));
}

/** What the sample jobs made of a document. */
export function results(documentId: string): DocumentResult[] {
	return links
		.filter(([d]) => d === documentId)
		.flatMap(([, jobId, sourceId]) => {
			const job = jobs.find((j) => j.id === jobId);
			if (!job) return [];
			if (job.task === 'quick_decision') {
				return job.setups.map((setup) => ({
					job_id: job.id,
					job_name: job.name,
					job_status: job.status,
					task: job.task,
					created_at: job.created_at,
					source_id: sourceId,
					file_name: job.sources.find((s) => s.id === sourceId)?.file_name ?? '',
					setup_id: setup.id,
					setup_label: setup.label,
					provider: setup.provider,
					model: setup.model,
					pieces: 3,
					finished: 2,
					failed: 1,
					reviewed: 0,
					corrected: 0,
					cost_usd: 0.0004,
					preferred: false
				}));
			}
			return job.setups.map((setup, i) => ({
				job_id: job.id,
				job_name: job.name,
				job_status: job.status,
				task: job.task,
				created_at: job.created_at,
				source_id: sourceId,
				file_name: job.sources.find((s) => s.id === sourceId)?.file_name ?? '',
				setup_id: setup.id,
				setup_label: setup.label,
				provider: setup.provider,
				model: setup.model,
				pieces: 3,
				finished: 3,
				failed: 0,
				reviewed: i === 1 ? 3 : 1,
				corrected: i === 1 ? 1 : 0,
				cost_usd: 0.004 + i * 0.03,
				preferred: preferred.has(`${documentId}/${setup.id}`)
			}));
		});
}

/** The paths of missing originals found again and used (#213): no longer missing. */
export const relinkedPaths = new Set<string>();

/** The sample letter of 1912 has lost its file, until it is found again. */
export function missingOriginal(document: Document): boolean {
	return (
		document.source.file_name.startsWith('lettre-1912') &&
		!relinkedPaths.has(document.source.path) &&
		!new URLSearchParams(location.search).has('originals-found')
	);
}

/** The original files a project opened from a file had copied into the data folder, by
 *  project: deleting the project says it removes them. */
export const copiedOriginals = new Map<string, number>();

/** What a document's page shows of its project (`ProjectOutline`). */
function outline(id: string): ProjectOutline {
	const project = projects.find((p) => p.id === id) ?? projects[0];
	return {
		project,
		collections: collections
			.filter((c) => c.project_id === project.id)
			.sort((a, b) => a.name.localeCompare(b.name)),
		tags: tagsOf(documents.filter((d) => d.project_id === project.id)).map((t) => t.name)
	};
}

function view(id: string): ProjectView {
	const { project, collections: held } = outline(id);
	const mine = documents.filter((d) => d.project_id === project.id);
	return {
		project,
		collections: held.map((collection) => ({
			collection,
			documents: members.filter(([c]) => c === collection.id).length
		})),
		documents: mine.map((document) => {
			const rs = results(document.id);
			const tasks = [...new Set(rs.map((r) => r.task))].map((task) => {
				const of = rs.filter((r) => r.task === task);
				return {
					task,
					results: of.length,
					finished: of.filter((r) => r.finished === r.pieces).length,
					reviewed: of.filter((r) => r.reviewed === r.pieces).length,
					preferred: of.some((r) => r.preferred)
				};
			});
			return {
				document,
				collections: members.filter(([, d]) => d === document.id).map(([c]) => c),
				tasks,
				missing: missingOriginal(document),
				same_content: 0,
				last_run: rs.length > 0 ? Math.max(...rs.map((r) => r.created_at)) : null,
				decision: decisionOfTags(document.tags)
			};
		}),
		tags: tagsOf(mine),
		jobs: [...new Set(links.filter(([d]) => mine.some((m) => m.id === d)).map(([, j]) => j))],
		choices: screeningChoices(mine),
		copied_originals: copiedOriginals.get(project.id) ?? 0
	};
}

/** A project other than the sample one with no documents: a new project, whose list of what to
 *  check and dictionary are empty, as the store answers them. */
function isEmpty(project: unknown): boolean {
	return project !== PROJECT_ID && !documents.some((d) => d.project_id === project);
}

const emptyQueue: QueueView = {
	queue: {
		counts: {
			documents: 0,
			documents_read: 0,
			results: 0,
			pieces: 0,
			processed: 0,
			failed: 0,
			not_read: 0,
			reviewed: 0,
			flagged: 0,
			unresolved: 0,
			reasons: {
				failed: 0,
				not_read: 0,
				truncated: 0,
				wordless: 0,
				passages: 0,
				references: 0,
				translation: 0,
				register_checks: 0,
				disagrees: 0,
				stale: 0,
				not_reviewed: 0
			}
		},
		items: [],
		sample: null
	},
	choices: [],
	preferred: 0
};
const emptyDictionary: DictionaryView = {
	namespaces: [],
	rows: [],
	documents_read: 0,
	documents: 0
};

/** Answers a project command, or `undefined` for any other. */
/** A document's reference kept or forgotten, as `fill_references` and `forget_reference` do. */
export function setReference(id: string, reference: DocumentReference | undefined): void {
	documents = documents.map((d) => (d.id === id ? { ...d, reference } : d));
}

export function projectCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'list_projects':
			return projects.map((project): ProjectSummary => ({
				project,
				documents: documents.filter((d) => d.project_id === project.id).length,
				collections: collections.filter((c) => c.project_id === project.id).length,
				jobs: project.id === PROJECT_ID ? 3 : 0
			}));
		case 'create_project': {
			const project: Project = {
				id: `00000000-0000-0000-0000-0000000000p${projects.length + 1}`,
				name: String(a.name).trim(),
				description: String(a.description ?? '').trim(),
				archived: false,
				source_defaults: {},
				created_at: Date.now(),
				updated_at: Date.now()
			};
			projects = [project, ...projects];
			return project;
		}
		case 'update_project':
		case 'archive_project': {
			projects = projects.map((p) =>
				p.id !== a.id
					? p
					: cmd === 'archive_project'
						? { ...p, archived: Boolean(a.archived) }
						: { ...p, name: String(a.name), description: String(a.description) }
			);
			return projects.find((p) => p.id === a.id);
		}
		case 'set_project_kept_here':
			projects = projects.map((p) =>
				p.id !== a.id ? p : { ...p, kept_here: a.kept ? (p.kept_here ?? Date.now()) : undefined }
			);
			return projects.find((p) => p.id === a.id);
		case 'delete_project':
			projects = projects.filter((p) => p.id !== a.id);
			return null;
		case 'project_view':
			return view(String(a.id));
		// The sample project's go on to the queue's and the dictionary's own samples.
		case 'review_queue':
			return isEmpty(a.project) ? emptyQueue : undefined;
		case 'dictionary_view':
			return isEmpty(a.project) ? emptyDictionary : dictionaryCommand(cmd, a);
		case 'create_collection': {
			const c: Collection = {
				id: `00000000-0000-0000-0000-0000000000c${collections.length + 1}`,
				project_id: String(a.project),
				name: String(a.name),
				created_at: Date.now()
			};
			collections = [...collections, c];
			return c;
		}
		case 'rename_collection':
			collections = collections.map((c) => (c.id === a.id ? { ...c, name: String(a.name) } : c));
			return null;
		case 'delete_collection':
			collections = collections.filter((c) => c.id !== a.id);
			members = members.filter(([c]) => c !== a.id);
			return null;
		case 'add_documents': {
			const added = (a.sources as SourceFile[]).map((source, i) => {
				const document: Document = {
					id: `00000000-0000-0000-0000-00000000${String(documents.length + i).padStart(4, '0')}`,
					project_id: String(a.project),
					title: source.file_name.replace(/\.[^.]+$/, ''),
					source,
					created_at: Date.now(),
					tags: [],
					source_description: {}
				};
				return document;
			});
			documents = [...documents, ...added];
			if (a.collection)
				members.push(...added.map((d) => [String(a.collection), d.id] as [string, string]));
			return added.map((d) => d.id);
		}
		case 'add_to_collection':
			// As the store: a document is in a collection once.
			for (const id of a.ids as string[])
				if (!members.some(([c, d]) => c === a.collection && d === id))
					members.push([String(a.collection), id]);
			return null;
		case 'remove_from_collection':
			members = members.filter(
				([c, d]) => !(c === a.collection && (a.ids as string[]).includes(d))
			);
			return null;
		case 'tag_documents': {
			const typed = String(a.tag).trim().replace(/\s+/g, ' ');
			if (!typed) throw { id: 'project.no_tag', detail: '' };
			const spelled =
				documents.flatMap((d) => d.tags).find((t) => t.toLowerCase() === typed.toLowerCase()) ??
				typed;
			documents = documents.map((d) =>
				(a.ids as string[]).includes(d.id) && !d.tags.includes(spelled)
					? { ...d, tags: [...d.tags, spelled].sort((x, y) => x.localeCompare(y)) }
					: d
			);
			return null;
		}
		case 'untag_documents':
			documents = documents.map((d) =>
				(a.ids as string[]).includes(d.id)
					? { ...d, tags: d.tags.filter((t) => t.toLowerCase() !== String(a.tag).toLowerCase()) }
					: d
			);
			return null;
		case 'decide_documents': {
			const ids = a.ids as string[];
			const spelled = (word: string) =>
				documents.flatMap((d) => d.tags).find((t) => t.toLowerCase() === word.toLowerCase()) ??
				word;
			let given: string | null = null;
			const off: string[] = [];
			let changed = 0;
			documents = documents.map((d) => {
				if (!ids.includes(d.id)) return d;
				const after = decideTags(d.tags, a.decision as never, String(a.language), spelled);
				given = after.given;
				for (const t of after.off) if (!off.includes(t)) off.push(t);
				if (after.tags.join('\n') === d.tags.join('\n')) return d;
				changed++;
				return { ...d, tags: after.tags };
			});
			return { given, taken_off: off, changed };
		}
		case 'delete_documents':
			documents = documents.filter((d) => !(a.ids as string[]).includes(d.id));
			return null;
		case 'rename_document':
			documents = documents.map((d) => (d.id === a.id ? { ...d, title: String(a.title) } : d));
			return null;
		case 'document_detail': {
			const document = documents.find((d) => d.id === a.id) ?? documents[0];
			const detail: DocumentDetail = {
				document,
				collections: members.filter(([, d]) => d === document.id).map(([c]) => c),
				missing: missingOriginal(document),
				same_content: [],
				results: results(document.id),
				described: described(document),
				project: outline(document.project_id)
			};
			return detail;
		}
		case 'describe_document':
			documents = documents.map((d) =>
				d.id === a.id ? { ...d, source_description: kept(a.description as Draft) } : d
			);
			return null;
		case 'forget_reference': {
			const had = documents.some((d) => d.id === a.document && d.reference);
			setReference(String(a.document), undefined);
			return had;
		}
		case 'set_source_defaults': {
			projects = projects.map((p) =>
				p.id === a.id ? { ...p, source_defaults: kept(a.defaults as Draft) } : p
			);
			return projects.find((p) => p.id === a.id);
		}
		case 'rename_tag': {
			// As `Projects::rename_tag`: spaces tidied, a tag in use keeping its spelling.
			const from = String(a.from).toLowerCase();
			const typed = String(a.to).split(/\s+/).filter(Boolean).join(' ');
			if (!typed) throw { id: 'project.no_tag' };
			const inUse = documents
				.flatMap((d) => d.tags)
				.find((t) => t.toLowerCase() === typed.toLowerCase());
			const to = typed.toLowerCase() === from ? typed : (inUse ?? typed);
			let changed = 0;
			documents = documents.map((d) => {
				if (!d.tags.some((t) => t.toLowerCase() === from)) return d;
				changed += 1;
				const rest = d.tags.filter((t) => ![from, to.toLowerCase()].includes(t.toLowerCase()));
				return { ...d, tags: [...rest, to].sort((x, y) => x.localeCompare(y)) };
			});
			return { changed, name: to };
		}
		case 'export_descriptions':
			return [];
		// Whether the documents chosen were read into text by one job (#361), as the project
		// finds it: by the jobs that read them, text tasks only.
		case 'selection_comparison': {
			const chosen = documents.filter((d) => (a.documents as string[]).includes(d.id));
			const read = chosen.map((d) => {
				const link = links.find(
					([doc, jobId]) =>
						doc === d.id &&
						['text_extraction', 'text_correction', 'audio_transcription'].includes(
							jobs.find((j) => j.id === jobId)?.task ?? ''
						)
				);
				return { d, link };
			});
			const none = read.filter((r) => !r.link).map((r) => r.d.title);
			if (none.length > 0) return { kind: 'no_text', titles: none };
			const ids = [...new Set(read.map((r) => r.link?.[1]))];
			if (ids.length > 1) return { kind: 'several_jobs' };
			const job = jobs.find((j) => j.id === ids[0]);
			return {
				kind: 'one_job',
				job_id: ids[0],
				sources: (job?.sources ?? [])
					.map((s) => s.id)
					.filter((id) => read.some((r) => r.link?.[2] === id))
			};
		}
		case 'set_preferred':
			for (const key of [...preferred]) if (key.startsWith(`${a.document}/`)) preferred.delete(key);
			if (a.setup) preferred.add(`${a.document}/${a.setup}`);
			return null;
		case 'attach_plan': {
			const job = jobs.find((j) => j.id === a.job);
			return (job?.sources ?? []).map((s) => {
				const linked = links.find(([, j, src]) => j === a.job && src === s.id)?.[0] ?? null;
				const proposed = documents.find((d) => d.source.path === s.path)?.id ?? null;
				return {
					source_id: s.id,
					file_name: s.file_name,
					path: s.path,
					linked,
					proposed,
					same_content: []
				};
			});
		}
		case 'attach_job':
		case 'link_job':
		case 'link_jobs':
		case 'detach_job':
		case 'merge_documents':
			return [];
		default: {
			const screened = screeningCommand(
				cmd,
				a,
				documents,
				(id) => links.some(([d]) => d === id),
				() => jobs[2]
			);
			return screened === undefined ? dictionaryCommand(cmd, a) : screened;
		}
	}
}
