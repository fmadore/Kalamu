// New job's files: those added (or, for videos, their links), those still being read, what the
// last ones added gave that the task does not read, several images read as the pages of one
// document in the order the researcher leaves (#52), and the job's name, which follows the files
// until one of the researcher's own is typed.

import type { ImageDocument } from './bindings/ImageDocument.js';
import type { InspectedFile } from './bindings/InspectedFile.js';
import type { LibraryFetched } from './bindings/LibraryFetched.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { Task } from './bindings/Task.js';
import type { TaskRules } from './bindings/TaskRules.js';
import { describeError } from './errors.js';
import { messages } from './i18n/index.js';
import { type Mode, nameOfFile, readersOf, suggestName, suggestionFits } from './newJob.js';
import type { Addition, NewJobForm, SetAside } from './newJobForm.svelte.js';
import {
	type Grouping,
	imageSources,
	jobSources,
	keepPageNotes,
	offersOneDocument,
	sameImages
} from './pageOrder.js';
import { JobPages, withPagesOffered } from './newJobPages.svelte.js';
import { JobPhotos } from './newJobPhotos.svelte.js';
import { JobSides, pagedSources, saySideways } from './newJobSides.svelte.js';
import { app } from './state.svelte.js';
import { OcrXmlFiles } from './ocrXml.svelte.js';
import { Subtitles } from './subtitles.svelte.js';
import { api } from './tauri.js';
import { splitLinks } from './youtube.js';

/** Where a file is, or the one address of a video whatever the link pasted. */
const placeOf = (file: InspectedFile) => file.source?.path ?? file.path;

/** What New job gives its files: the task and its rules, whether the files are text frozen from
 * results, and where to say what went wrong (null clears it). */
export interface FilesSide {
	mode: () => Mode;
	task: () => Task;
	rule: () => TaskRules;
	/** The sources some pages of which can be read and not others, by their ids, as the engine
	 * says of the task and the prompts chosen. */
	paged: () => ReadonlySet<string>;
	frozen: boolean;
	error: (message: string | null) => void;
}

export class JobFiles {
	readonly #side: FilesSide;
	readonly #m = messages();
	list = $state<InspectedFile[]>([]);
	/** What is being added: more can be while the rest is read. A folder of thousands takes a
	 * while, so it is kept with the form: one left meanwhile lists the files once it is back. */
	adding = $state.raw<readonly Addition[]>([]);
	readonly inspecting = $derived(this.adding.length > 0);
	/** The videos' links as typed, until they are added. */
	typedLinks = $state('');
	/** What the last files added gave that the task does not read, and where else it goes. */
	setAside = $state<SetAside | null>(null);
	/** The subtitle files among them, which no task reads: transcripts to import (#674). */
	readonly subtitles = new Subtitles();
	/** PAGE/ALTO XML files among them, which no task reads: placed extractions to import (#699). */
	readonly ocrXml = new OcrXmlFiles();
	/** Several images: each a document of its own, or the pages of one document (#52). */
	grouping = $state<Grouping>('separate');
	/** The document the engine made of the images, in the order the researcher left. */
	pageDoc = $state<ImageDocument | null>(null);
	docName = $state('');
	/** A page was moved by hand since the engine last put the pages in order. */
	byHand = $state(false);
	sorting = $state(false);
	name = $state('');
	/** The name Kalamu suggested, as long as the field still holds it. */
	suggested = $state('');
	/** The name the files suggest, kept while the document's name stands in for it. */
	fromFiles = $state('');
	readonly images = $derived(imageSources(this.list));
	readonly oneOffered = $derived.by(() => offersOneDocument(this.#side.rule(), this.images));
	/** The job's sources: the files, or the images as one document. Pages chosen in a file are
	 * left aside while the prompts chosen read it whole. */
	readonly sources = $derived.by(() => {
		const grouping = this.oneOffered ? this.grouping : 'separate';
		const all = jobSources(this.list, grouping, this.pageDoc, this.docName);
		return all.some((s) => s.chosen_pages) ? withPagesOffered(all, this.#side.paged()) : all;
	});
	/** The same, as plain values to send to the app: copied once when the files change, not at
	 * each change of the form. */
	readonly plain = $derived($state.snapshot(this.sources) as SourceFile[]);
	/** The files, and the document made of the images, as plain values to keep with the form:
	 * copied when they change, never as the job's name is typed (#584). */
	readonly keptList = $derived($state.snapshot(this.list) as InspectedFile[]);
	readonly keptDoc = $derived($state.snapshot(this.pageDoc) as ImageDocument | null);
	/** The photographs in the order they are read: the document's pages', or the files'. */
	readonly photoOrder = $derived.by(() => {
		const images = this.images;
		const doc = this.pageDoc;
		if (!this.oneOffered || this.grouping !== 'one' || !doc || !sameImages(doc, images)) {
			return images;
		}
		const byPath = new Map(images.map((s) => [s.path, s]));
		return (doc.source.pages ?? []).flatMap((p) => byPath.get(p.path) ?? []);
	});
	/** The photographs checked against each other: the same page twice, a blurred one (#216). */
	readonly photos = new JobPhotos(
		() => this.photoOrder,
		(asked, found) => saySideways(this.list, asked, found)
	);
	/** The pages chosen in the files, those of their bibliographies looked for (#664). */
	readonly pages = new JobPages(
		() => this.list,
		() => this.#side.paged()
	);
	/** The other files looked at for pages lying on their side (#607). */
	readonly sides = new JobSides(
		() => pagedSources(this.list),
		// The photographs first, and nothing for a task that reads a PDF's text, not its pages.
		() => this.photos.checking || this.#side.rule().reads_text_layer,
		(asked, found) => saySideways(this.list, asked, found)
	);

	/** Called while New job is set up, so its effects end with it. */
	constructor(side: FilesSide, kept: NewJobForm | null) {
		this.#side = side;
		this.list = kept?.files ?? [];
		this.name = kept?.name ?? '';
		this.suggested = kept?.suggested ?? '';
		this.fromFiles = kept?.fromFiles ?? kept?.suggested ?? '';
		this.grouping = kept?.grouping ?? 'separate';
		this.pageDoc = kept?.pageDoc ?? null;
		this.docName = kept?.docName ?? '';
		this.byHand = kept?.byHand ?? false;
		this.setAside = kept?.setAside ?? null;
		this.subtitles.aside = kept?.subtitles ?? [];
		this.ocrXml.aside = kept?.ocrXml ?? [];
		this.typedLinks = kept?.typedLinks ?? '';
		for (const addition of kept?.adding ?? []) void this.#take(addition);

		// A suggested name follows the files: once the file or folder it came from is removed, the
		// first file left names the job, and no file leaves the field empty again. Images read as
		// the pages of one document name the job after the document.
		$effect(() => {
			if (!this.suggested || this.name !== this.suggested) return;
			if (!suggestionFits(this.fromFiles, this.list, side.frozen)) {
				this.fromFiles = this.list[0] ? nameOfFile(this.list[0], side.frozen) : '';
			}
			const next =
				(this.oneOffered && this.grouping === 'one' && this.docName.trim()) || this.fromFiles;
			if (next === this.suggested) return;
			this.name = next;
			this.suggested = next;
		});
		$effect(() => {
			if (this.oneOffered && this.grouping === 'one' && !sameImages(this.pageDoc, this.images))
				void this.orderPages();
		});
	}

	/** Takes the photograph `sourceId` out of this job's list (never off the disk), and out of
	 * the order of the pages when the researcher set it by hand; what puts both back. */
	leaveOut(sourceId: string): (() => void) | null {
		const at = this.list.findIndex((f) => f.source?.id === sourceId);
		if (at < 0) return null;
		const file = this.list[at];
		const doc = this.pageDoc;
		const pages = doc?.source.pages ?? [];
		// An order set by hand is kept without the page; otherwise the engine orders the pages left.
		const pageAt = doc && this.byHand ? pages.findIndex((p) => p.path === file.path) : -1;
		const page = pageAt >= 0 ? pages[pageAt] : null;
		if (doc && page) {
			this.pageDoc = { ...doc, source: { ...doc.source, pages: pages.filter((p) => p !== page) } };
		}
		this.list = this.list.filter((_, i) => i !== at);
		return () => {
			if (this.list.some((f) => f.path === file.path)) return;
			const list = [...this.list];
			list.splice(Math.min(at, list.length), 0, file);
			const now = this.pageDoc;
			if (page && now) {
				const back = [...(now.source.pages ?? [])];
				back.splice(Math.min(pageAt, back.length), 0, page);
				this.pageDoc = { ...now, source: { ...now.source, pages: back } };
			}
			this.list = list;
		};
	}

	/** Fills the name from the files, unless the researcher typed one of their own. */
	suggest(value: string) {
		this.fromFiles = value;
		if (this.name && this.name !== this.suggested) return;
		this.name = value;
		this.suggested = value;
	}

	/** Asks the engine for the document of these images, in the natural order of their names:
	 * when they are first read as one, when the images change, or to undo the researcher's order. */
	async orderPages(again = false) {
		const wanted = $state.snapshot(this.images);
		if (!again && sameImages(this.pageDoc, wanted)) return;
		this.sorting = true;
		try {
			const made = await api.imageDocument(this.docName, wanted);
			// Images changed while the engine sorted: the newer call settles it.
			if (!sameImages(made, imageSources(this.list))) return;
			// Labels and where a page came from (a library's canvas) stay with the page.
			this.pageDoc = keepPageNotes(this.pageDoc, made);
			this.byHand = false;
			if (!this.docName.trim()) this.docName = made.source.file_name;
		} catch (e) {
			this.#side.error(describeError(e, this.#m));
		} finally {
			this.sorting = false;
		}
	}

	/** A library's pages, fetched and made one document in the manifest's order (#286): added
	 * to the files and read as that document, in that order, unless the researcher moves them. */
	addLibrary(fetched: LibraryFetched) {
		const doc = fetched.document;
		if (!doc) return;
		this.#side.error(null);
		const known = new Set(this.list.map((f) => f.path));
		this.list = [...this.list, ...fetched.files.filter((f) => !known.has(f.path))];
		this.docName = doc.source.file_name;
		this.pageDoc = doc;
		this.byHand = true;
		this.grouping = 'one';
		this.suggest(doc.source.file_name);
	}

	/** Adds sources there is nothing to look at in: text frozen from a job's corrected results,
	 * or an item's pages cut out of its document. */
	addRead(sources: SourceFile[]) {
		const [first] = this.#list(
			sources.map((source) => ({
				path: source.path,
				source,
				warnings: [],
				error: null,
				pieces: null
			}))
		);
		if (first) this.suggest(nameOfFile(first, this.#side.frozen));
	}

	/** Adds files, and those in folders, once they are read. */
	async add(paths: string[]): Promise<void> {
		if (paths.length === 0) return;
		this.#side.error(null);
		this.setAside = null;
		this.subtitles.aside = [];
		this.ocrXml.aside = [];
		const expanded = api.expandPaths(paths, this.#side.task());
		await this.#take({ paths, expanded, inspected: null });
	}

	/** Adds the videos whose links are typed, once they are checked; what was listed, `null` when
	 * nothing was typed or the check failed. */
	async addLinks(): Promise<InspectedFile[] | null> {
		const links = splitLinks(this.typedLinks);
		if (links.length === 0) return null;
		this.#side.error(null);
		this.typedLinks = '';
		return this.#take({ links, checked: api.inspectLinks(links) });
	}

	/** Lists what is being added once it is read, and gives it back; `null` when it failed. */
	async #take(addition: Addition): Promise<InspectedFile[] | null> {
		this.adding = [...this.adding, addition];
		try {
			return await ('links' in addition ? this.#takeLinks(addition) : this.#takeFiles(addition));
		} catch (e) {
			// Links that could not be checked are typed again, to be tried again.
			if ('links' in addition) {
				this.typedLinks = [...addition.links, this.typedLinks].join('\n').trim();
			}
			this.#side.error(describeError(e, this.#m));
			return null;
		} finally {
			this.adding = this.adding.filter((a) => a !== addition);
		}
	}

	async #takeFiles(addition: Extract<Addition, { paths: string[] }>): Promise<InspectedFile[]> {
		const expanded = await addition.expanded;
		this.subtitles.take(addition.paths, expanded);
		this.ocrXml.take(addition.paths, expanded);
		if (this.subtitles.importing || this.ocrXml.importing) return [];
		// Videos are added by their link: recordings and videos dropped here are offered to
		// Transcribe audio, which reads them.
		if (this.#side.mode() === 'youtube') {
			const move = expanded.paths;
			this.setAside = {
				refused: [],
				readers: move.length > 0 ? ['audio_transcription'] : [],
				move,
				youtube: true
			};
			return [];
		}
		if (expanded.refused.length > 0) {
			this.setAside = {
				refused: expanded.refused,
				readers: readersOf(app.rules, expanded.refused, this.#side.mode()),
				move: expanded.refused.filter((r) => r.kind).map((r) => r.path),
				youtube: false
			};
		}
		if (expanded.paths.length === 0) return [];
		const listed = new Set(this.list.map(placeOf));
		addition.inspected ??= api.inspectFiles(expanded.paths.filter((p) => !listed.has(p)));
		const added = this.#list(await addition.inspected);
		this.suggest(suggestName(addition.paths, expanded.paths));
		return added;
	}

	async #takeLinks(addition: Extract<Addition, { links: string[] }>): Promise<InspectedFile[]> {
		const added = this.#list(await addition.checked);
		const titled = added.find((l) => l.source?.title)?.source?.title;
		if (titled) this.suggest(titled);
		return added;
	}

	/** Lists what is not listed yet, and gives it back: the same file added again while it was
	 * read, or a video pasted under two forms of its link, is listed once. */
	#list(read: InspectedFile[]): InspectedFile[] {
		const known = new Set(this.list.map(placeOf));
		const added = read.filter((f) => {
			if (known.has(placeOf(f))) return false;
			known.add(placeOf(f));
			return true;
		});
		this.list = [...this.list, ...added];
		return added;
	}
}
