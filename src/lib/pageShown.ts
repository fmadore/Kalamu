// A page of a scan as the review's source pane shows it: the app sends its bytes as they are
// (`piece_preview`), not as text inside JSON, and the pages shown last are kept, so turning
// back and forth does not have the app cut the page out of its file again.

/** A page to draw: a single-page PDF or an image, or why there is none (`mime` is `error`). */
export interface PageShown {
	mime: string;
	bytes: Uint8Array;
	/** Why the page could not be read, in words, when `mime` is `error`. */
	error?: string;
}

/** A page that could not be read, with why. */
export function unreadPage(why: string): PageShown {
	return { mime: 'error', bytes: new Uint8Array(0), error: why };
}

/** The page in `piece_preview`'s answer: one byte counting the media type's bytes, the media
 * type, then the page itself. The bytes come as a buffer, or as a list of numbers where the
 * webview's channel carries no buffer. */
export function readPage(answer: ArrayBuffer | Uint8Array | number[]): PageShown {
	const all = answer instanceof Uint8Array ? answer : new Uint8Array(answer);
	const named = all[0] ?? 0;
	if (all.length < 1 + named) throw new Error('page preview cut short');
	const mime = new TextDecoder().decode(all.subarray(1, 1 + named));
	return { mime, bytes: all.subarray(1 + named) };
}

/** A picture the app sent as text beside its measures (a photograph being prepared),
 * as a page to draw. */
export function pageOfText(preview: { mime: string; data: string }): PageShown {
	const raw = atob(preview.data);
	const bytes = new Uint8Array(raw.length);
	for (let i = 0; i < raw.length; i++) bytes[i] = raw.charCodeAt(i);
	return { mime: preview.mime, bytes };
}

/** How many pages are kept: the one shown, its neighbours read ahead, and a few turned past. */
export const PAGES_KEPT = 8;
/** The most bytes the pages kept may take together: a page larger than this is not kept. */
export const PAGE_BYTES_KEPT = 96 * 1024 * 1024;

/** The pages shown most recently, held to a count and to a size in bytes: past either, the one
 * used longest ago goes. */
export class PagesKept {
	readonly #most: number;
	readonly #mostBytes: number;
	// In the order used: a page read is set again, so the first is the one used longest ago.
	readonly #pages = new Map<string, PageShown>();
	#bytes = 0;

	constructor(most = PAGES_KEPT, mostBytes = PAGE_BYTES_KEPT) {
		this.#most = Math.max(1, Math.floor(most));
		this.#mostBytes = mostBytes;
	}

	get size(): number {
		return this.#pages.size;
	}

	get bytes(): number {
		return this.#bytes;
	}

	get(key: string): PageShown | undefined {
		const page = this.#pages.get(key);
		if (!page) return undefined;
		this.#pages.delete(key);
		this.#pages.set(key, page);
		return page;
	}

	set(key: string, page: PageShown): void {
		this.delete(key);
		if (page.bytes.byteLength > this.#mostBytes) return;
		this.#pages.set(key, page);
		this.#bytes += page.bytes.byteLength;
		while (this.#pages.size > this.#most || this.#bytes > this.#mostBytes) {
			const oldest = this.#pages.keys().next();
			if (oldest.done) break;
			this.delete(oldest.value);
		}
	}

	delete(key: string): void {
		const page = this.#pages.get(key);
		if (!page) return;
		this.#pages.delete(key);
		this.#bytes -= page.bytes.byteLength;
	}

	deletePrefix(prefix: string): void {
		for (const key of [...this.#pages.keys()]) {
			if (key.startsWith(prefix)) this.delete(key);
		}
	}
}

/** A page of a source, as it is asked for. */
export interface PageAsked {
	jobId: string;
	sourceId: string;
	index: number;
}

/** Reads pages through `read`, keeping the last ones: a page kept is answered at once, and one
 * already on its way is asked for once however many wait for it. */
export class PageReader {
	readonly #read: (page: PageAsked) => Promise<PageShown>;
	readonly #kept: PagesKept;
	readonly #coming = new Map<string, Promise<PageShown>>();

	constructor(read: (page: PageAsked) => Promise<PageShown>, kept = new PagesKept()) {
		this.#read = read;
		this.#kept = kept;
	}

	/** The page if it is kept, without asking for it. */
	kept(page: PageAsked): PageShown | undefined {
		return this.#kept.get(keyOf(page));
	}

	page(page: PageAsked): Promise<PageShown> {
		const key = keyOf(page);
		const kept = this.#kept.get(key);
		if (kept) return Promise.resolve(kept);
		const coming = this.#coming.get(key);
		if (coming) return coming;
		const asked = this.#read(page)
			.then((shown) => {
				this.#kept.set(key, shown);
				return shown;
			})
			.finally(() => this.#coming.delete(key));
		this.#coming.set(key, asked);
		return asked;
	}

	/** Reads a page ahead of its being shown; one that cannot be read says so when it is shown. */
	ahead(page: PageAsked): void {
		void this.page(page).catch(() => undefined);
	}

	/** Drops cached previews for a source (e.g. after pairing or changing a scan). */
	forgetSource(jobId: string, sourceId: string): void {
		this.#kept.deletePrefix(`${jobId}/${sourceId}/`);
	}
}

function keyOf(page: PageAsked): string {
	return `${page.jobId}/${page.sourceId}/${page.index}`;
}
