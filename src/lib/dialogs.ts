// The native questions and pickers: files and folders to read or write, consent before a
// cloud provider is sent files, the folders the Mac App Store's build must be granted, and
// yes/no questions. Outside the desktop app (a plain `npm run dev`) they answer as a browser can.

import type { Catalog } from './bindings/Catalog.js';
import type { SetupRequest } from './bindings/SetupRequest.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { Task } from './bindings/Task.js';
import { mayResumeChanged, mayUseChanged, usedBy } from './changedModels.js';
import lists from './coreLists.json';
import { listNames, messages } from './i18n/index.js';
import { documentExtensions, taskExtensions } from './newJob.js';
import { baseName, offeredName } from './paths.js';
import { consentMessage } from './servers.js';
import { dialogPlugin } from './dialogPlugin.js';
import { api, isTauri, PRIVACY_URL } from './tauri.js';

/** Files with these extensions, several at once. */
async function pickSources(extensions: string[], task?: Task): Promise<string[]> {
	if (!isTauri()) return [];
	const { open } = await dialogPlugin();
	const m = messages();
	const filters = [{ name: task ? m.task[task] : m.common.sources, extensions }];
	// The initial task is only a default. Let someone starting with a recording
	// choose it here and follow the existing suggestion to switch tasks.
	if (task) filters.push({ name: m.common.allSources, extensions: documentExtensions() });
	const picked = await open({
		multiple: true,
		filters
	});
	return picked === null ? [] : Array.isArray(picked) ? picked : [picked];
}

/** The files a task reads. */
export function pickFiles(task: Task): Promise<string[]> {
	return pickSources(taskExtensions(task), task);
}

/** Files of any kind Kalamu reads, for a project's documents. */
export function pickDocuments(): Promise<string[]> {
	return pickSources(documentExtensions());
}

/** Subtitle files that hold a transcript with its times (#674). */
export async function pickCaptions(): Promise<string[]> {
	if (!isTauri()) return [];
	const { open } = await dialogPlugin();
	const { captions } = messages().projects.kind;
	const picked = await open({
		multiple: true,
		filters: [{ name: captions, extensions: lists.extensions.captions }]
	});
	return picked === null ? [] : Array.isArray(picked) ? picked : [picked];
}

/** The recording or video a transcript was made of. */
export async function pickRecording(): Promise<string | null> {
	if (!isTauri()) return null;
	const { open } = await dialogPlugin();
	const { audio, video } = lists.extensions;
	const picked = await open({
		multiple: false,
		filters: [{ name: messages().projects.kind.audio, extensions: [...audio, ...video] }]
	});
	return typeof picked === 'string' ? picked : null;
}

/** PAGE XML or ALTO XML files holding placed OCR/HTR extractions (#699). */
export async function pickOcrXml(): Promise<string[]> {
	if (!isTauri()) return [];
	const { open } = await dialogPlugin();
	const { ocr_xml } = messages().projects.kind;
	const picked = await open({
		multiple: true,
		filters: [{ name: ocr_xml, extensions: lists.extensions.ocr_xml }]
	});
	return picked === null ? [] : Array.isArray(picked) ? picked : [picked];
}

/** One PDF or one or more page images paired with an imported PAGE/ALTO XML extraction (#699). */
export async function pickScans(): Promise<string[]> {
	if (!isTauri()) return [];
	const { open } = await dialogPlugin();
	const { pdf, image } = lists.extensions;
	const picked = await open({
		multiple: true,
		filters: [{ name: messages().ocrXml.scan, extensions: [...pdf, ...image] }]
	});
	return picked === null ? [] : Array.isArray(picked) ? picked : [picked];
}

export async function pickFolder(): Promise<string | null> {
	if (!isTauri()) return null;
	const { open } = await dialogPlugin();
	const picked = await open({ directory: true, multiple: false });
	return typeof picked === 'string' ? picked : null;
}

/** Where to save a file of one kind, `name` offered with its extension. The names offered are
 *  made of what the researcher, or whoever made the project or the prompt opened here, called
 *  it: offered as a file's name, never as a path (`offeredName`). */
async function pickSave(name: string, fileType: string, extension: string): Promise<string | null> {
	if (!isTauri()) return null;
	const { save } = await dialogPlugin();
	return save({
		defaultPath: `${offeredName(name)}.${extension}`,
		filters: [{ name: fileType, extensions: [extension] }]
	});
}

/** Where to write a JSON file named `name`: a preset, a profile, a dictionary, a project's
 *  descriptions or a pipeline's record, some with a CSV or Markdown twin written beside it. */
export function pickJsonSave(name: string): Promise<string | null> {
	return pickSave(name, 'JSON', 'json');
}

/** Where to write the diagnostics file, `name` (with its extension) offered. */
export async function pickDiagnosticsSave(name: string, fileType: string): Promise<string | null> {
	if (!isTauri()) return null;
	const { save } = await dialogPlugin();
	return save({ defaultPath: name, filters: [{ name: fileType, extensions: ['zip'] }] });
}

/** Where to write a table named `name`: an Excel workbook, its CSV twin written beside it. */
export function pickTableSave(name: string): Promise<string | null> {
	return pickSave(name, 'Excel', 'xlsx');
}

/** Where to write a plain text file named `name`: a document's pseudonymised copy (#214). */
export function pickTextSave(name: string): Promise<string | null> {
	return pickSave(name, messages().pseudonyms.textFile, 'txt');
}

/** Where to write a Markdown file named `name` (analytic memos export). */
export function pickMarkdownSave(name: string): Promise<string | null> {
	return pickSave(name, 'Markdown', 'md');
}

/** Where to write a CSV file named `name` (e.g. a blind calibration sample sheet). */
export function pickCsvSave(name: string): Promise<string | null> {
	return pickSave(name, 'CSV', 'csv');
}

/** A colleague’s CSV or TSV decisions file for a calibration sample (#494). */
export async function pickCsvOpen(): Promise<string | null> {
	if (!isTauri()) return null;
	const { open } = await dialogPlugin();
	const picked = await open({
		multiple: false,
		filters: [{ name: 'CSV / TSV', extensions: ['csv', 'tsv', 'txt'] }]
	});
	return typeof picked === 'string' ? picked : null;
}

/** A researcher's draft, to check its quotations (#478). */
export async function pickDraft(): Promise<string | null> {
	if (!isTauri()) return null;
	const { open } = await dialogPlugin();
	const picked = await open({
		multiple: false,
		filters: [{ name: messages().quotations.fileType, extensions: lists.draft_extensions }]
	});
	return typeof picked === 'string' ? picked : null;
}

/** Where to write a REFI-QDA project named `name`, for NVivo, MAXQDA and ATLAS.ti (#285). */
export function pickQdaSave(name: string): Promise<string | null> {
	return pickSave(name, 'REFI-QDA', 'qdpx');
}

/** How each file a job's references are written to is named, and its ending (#664). A CSL JSON
 *  file ends as Zotero looks for one, in `.json`. */
const REFERENCE_FILES = {
	bibtex: ['BibTeX', 'bib'],
	ris: ['RIS', 'ris'],
	csl_json: ['CSL JSON', 'json'],
	xlsx: ['Excel', 'xlsx']
} as const;
export type ReferencesFormat = keyof typeof REFERENCE_FILES;

/** Where to write the works a job's documents cite, in one of the formats they are written in. */
export function pickReferencesSave(name: string, format: ReferencesFormat): Promise<string | null> {
	const [fileType, extension] = REFERENCE_FILES[format];
	return pickSave(name, fileType, extension);
}

/** What to say once a table export is written: `message`, and the files beside the chosen one
 *  written under another name (`renamed`, as the export returns them), since a file of the
 *  researcher's had theirs. */
export function tableExported(message: string, renamed: string[] | null | undefined): string {
	if (!renamed || renamed.length === 0) return message;
	const m = messages();
	const names = listNames(renamed.map((path) => m.common.quoted(baseName(path) || path)));
	return `${message} ${m.common.tableBeside(names, renamed.length)}`;
}

/** A file of shared question sets to import, as Prompts › Question sets › Export writes it. */
export async function pickQuestionsFile(): Promise<string | null> {
	if (!isTauri()) return null;
	const { open } = await dialogPlugin();
	const picked = await open({
		multiple: false,
		filters: [{ name: messages().questions.fileType, extensions: ['json'] }]
	});
	return typeof picked === 'string' ? picked : null;
}

/** Where to write the question set named `name`, to share. */
export function pickQuestionsSave(name: string): Promise<string | null> {
	return pickSave(name, messages().questions.fileType, 'json');
}

export async function pickPresetFile(): Promise<string | null> {
	if (!isTauri()) return null;
	const { open } = await dialogPlugin();
	const picked = await open({ multiple: false, filters: [{ name: 'JSON', extensions: ['json'] }] });
	return typeof picked === 'string' ? picked : null;
}

/** A bibliography file exported from Zotero, BibTeX, RIS or CSL JSON (#217). */
export async function pickReferencesFile(): Promise<string | null> {
	if (!isTauri()) return null;
	const { open } = await dialogPlugin();
	const picked = await open({
		multiple: false,
		filters: [{ name: messages().references.fileType, extensions: ['bib', 'ris', 'json'] }]
	});
	return typeof picked === 'string' ? picked : null;
}

/** A copy of the job database kept in another folder (#304). Any file may be picked: a copy
 *  a service renamed is still checked by the shell, and refused if it is not one. */
export async function pickDatabaseCopy(): Promise<string | null> {
	if (!isTauri()) return null;
	const { open } = await dialogPlugin();
	const picked = await open({
		multiple: false,
		filters: [{ name: 'SQLite', extensions: ['sqlite'] }]
	});
	return typeof picked === 'string' ? picked : null;
}

/** Where results go beside these sources: each file's folder, or, for text frozen from an
 *  earlier result, its original's. YouTube videos have none. */
export function besidePlaces(sources: SourceFile[]): string[] {
	return sources
		.filter((s) => s.kind !== 'youtube')
		.map((s) => s.derived_from?.original_path ?? s.path);
}

/** In the Mac App Store's build, asks the researcher for each folder results will be written to
 *  beside these files, since macOS grants a picked file but not its folder. False when they
 *  decline; throws when another folder was chosen. Elsewhere there is nothing to ask. */
export async function askForFolders(paths: string[]): Promise<boolean> {
	if (!isTauri() || paths.length === 0) return true;
	const m = messages();
	const { ask, open } = await dialogPlugin();
	const nameOf = (folder: string) => baseName(folder) || folder;
	for (const folder of await api.foldersToAsk(paths)) {
		const go = await ask(m.access.ask(nameOf(folder)), {
			kind: 'info',
			okLabel: m.access.choose,
			cancelLabel: m.common.cancel
		});
		if (!go) return false;
		const picked = await open({ directory: true, multiple: false, defaultPath: folder });
		if (typeof picked !== 'string') return false;
		await api.keepAccess([picked]);
	}
	const missing = await api.foldersToAsk(paths);
	if (missing.length > 0) {
		throw new Error(m.access.missing(nameOf(missing[0])));
	}
	return true;
}

/** The providers a job's set-ups send to, the step that combines included. */
export function providersOf(setups: SetupRequest[]): string[] {
	return [...new Set(setups.flatMap((s) => [s.provider, ...(s.merge ? [s.merge.provider] : [])]))];
}

/**
 * Asks, once for each cloud provider or server on the network, before the first job, run or
 * proposal sends the researcher's files to it (App Review Guideline 5.1.2(i), and plain courtesy
 * on Windows too): which provider or server, what is sent, and where the privacy policy is.
 * Offline engines and servers on this computer are never asked about. False when the researcher declines; Rust refuses the work until they agree.
 */
export async function askConsent(providers: string[], catalog: Catalog | null): Promise<boolean> {
	if (providers.length === 0) return true;
	const needed = await api.providersToConsent(providers);
	if (needed.length === 0) return true;
	const m = messages();
	const { title, message } = consentMessage(needed, catalog, m, PRIVACY_URL);
	let go: boolean;
	if (isTauri()) {
		const { ask } = await dialogPlugin();
		go = await ask(message, {
			title,
			kind: 'warning',
			okLabel: m.consent.send,
			cancelLabel: m.common.cancel
		});
	} else {
		go = window.confirm(message);
	}
	if (!go) return false;
	await api.consentProviders(needed);
	return true;
}

/** What a job or a workflow run asks before it starts: whether to go on with a model changed on
 *  its server since its trial, consent for each cloud provider its set-ups send to, then, in
 *  the Mac App Store's build, the folders beside the sources that results go to. False when the
 *  researcher declines any. */
export async function mayStart(
	setups: SetupRequest[],
	catalog: Catalog | null,
	sources: SourceFile[],
	beside: boolean
): Promise<boolean> {
	if (!(await mayUseChanged(usedBy(setups)))) return false;
	if (!(await askConsent(providersOf(setups), catalog))) return false;
	return !beside || askForFolders(besidePlaces(sources));
}

/** What a job asks before it is started again, resumed or its failed pieces retried: whether to
 *  go on with a model changed on its server since its trial, and consent for each provider it
 *  sends to, and those of the workflow steps it may start, as New job asks
 *  before a new one. A server's consent is withdrawn when its address changes, and a job brought
 *  in a project file was never asked. False when the researcher declines; Rust refuses the job
 *  until they agree. */
export async function mayResume(job: string, catalog: Catalog | null): Promise<boolean> {
	if (!(await mayResumeChanged(job))) return false;
	return askConsent(await api.providersAhead(job), catalog);
}

/** What approving a workflow step asks: consent for each provider the steps it may start send
 *  to. False when the researcher declines, and the step is not approved. */
export async function mayGoOn(run: string, catalog: Catalog | null): Promise<boolean> {
	return askConsent(await api.runProvidersAhead(run), catalog);
}

/** A yes/no question in a native dialog, its buttons named by `labels` when given. */
export async function ask(
	message: string,
	labels?: { ok: string; cancel: string }
): Promise<boolean> {
	if (!isTauri()) return window.confirm(message);
	const { ask } = await dialogPlugin();
	// Yes and No in the interface's language: the system's would answer in its own.
	const common = messages().common;
	const { ok, cancel } = labels ?? { ok: common.yes, cancel: common.no };
	return ask(message, { kind: 'warning', okLabel: ok, cancelLabel: cancel });
}
