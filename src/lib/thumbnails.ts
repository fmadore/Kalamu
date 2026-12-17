// The review's thumbnails of pages, drawn by the app and kept for the session, so paging through
// a long scan does not draw them again.

import type { PagePreview } from './bindings/PagePreview.js';
import { Recent } from './recent.js';

/** How many thumbnails are kept: a 400-page strip and then some, a few kilobytes each (a few
 * megabytes in all), so a long session through many scans does not keep every page it showed.
 * One that went is drawn again when its page comes into view. */
export const THUMBNAILS_KEPT = 600;

/** A page of a source, as its thumbnail is asked for. */
export interface ThumbPage {
	jobId: string;
	sourceId: string;
	index: number;
	/** A size other than the review strip's, in CSS pixels: *Sort and decide*'s cards. */
	width?: number;
}

/** The key a page's thumbnail is kept under, each size apart. */
export function thumbKey(page: ThumbPage): string {
	const key = `${page.jobId}/${page.sourceId}/${page.index}`;
	return page.width ? `${key}@${page.width}` : key;
}

/** The thumbnails drawn, as `data:` addresses, by `thumbKey`. */
export const thumbnails = new Recent<string, string>(THUMBNAILS_KEPT);

/** Draws `page`'s thumbnail with `read` and keeps it under that page's own key, whatever the
 * component that asked shows by the time the answer comes: the address, or null when the page
 * cannot be drawn. */
export async function drawThumbnail(
	page: ThumbPage,
	read: (page: ThumbPage) => Promise<PagePreview>,
	kept: Recent<string, string> = thumbnails
): Promise<string | null> {
	const small = await read(page);
	const url = small.mime.startsWith('image/') ? `data:${small.mime};base64,${small.data}` : null;
	if (url) kept.set(thumbKey(page), url);
	return url;
}
