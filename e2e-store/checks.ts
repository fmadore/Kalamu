// What a capture must be before it is kept: the size the store takes, no transparency, and no
// word a store could refuse it for that a machine can recognise. The rest is read by a person,
// word by word (docs/store-listing.md): the words shown are written beside each image for that.

import type { Words } from './messages';
import type { ScenePage } from './page';

/** The words on screen, in the page's order: each line of text some of which shows, and what
 *  the fields hold. What a scan or a photograph says is not among them. */
export function visibleWords(page: ScenePage): Promise<string> {
	return page.evaluate(() => {
		const shows = (rect: DOMRect, owner: Element): boolean => {
			const x = rect.left + rect.width / 2;
			const y = rect.top + rect.height / 2;
			if (rect.width < 1 || rect.height < 1) return false;
			const at = document.elementFromPoint(x, y);
			return at !== null && (owner.contains(at) || at.contains(owner));
		};
		const lines: string[] = [];
		const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
		for (let node = walker.nextNode(); node; node = walker.nextNode()) {
			const text = node.textContent?.replace(/\s+/g, ' ').trim();
			const owner = node.parentElement;
			if (!text || !owner || owner.closest('script, style, option')) continue;
			const range = document.createRange();
			range.selectNodeContents(node);
			if ([...range.getClientRects()].some((r) => shows(r, owner))) lines.push(text);
		}
		for (const field of document.querySelectorAll<
			HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement
		>('input:not([type="checkbox"], [type="radio"], [type="range"]), textarea, select')) {
			if (!shows(field.getBoundingClientRect(), field)) continue;
			const said =
				field instanceof HTMLSelectElement
					? field.selectedOptions[0]?.textContent
					: field.value || field.placeholder;
			if (said?.trim()) lines.push(said.replace(/\s+/g, ' ').trim());
		}
		return lines.join('\n');
	});
}

/** Why the words shown keep a capture out of a listing; none when nothing was recognised. */
export function refusals(words: string, m: Words, user: string, macStore: boolean): string[] {
	const found: string[] = [];
	const folder = /[A-Z]:\\Users\\\S*|\/(?:Users|home)\/\S+/i.exec(words);
	if (folder) found.push(`a personal folder: ${folder[0]}`);
	const name = user.trim().replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
	if (name.length > 2 && new RegExp(`(?<![\\p{L}\\d])${name}(?![\\p{L}\\d])`, 'iu').test(words)) {
		found.push('the name of this computer’s user');
	}
	if (/\bsk-[\w-]{8,}|\bAIza[\w-]{8,}/.test(words)) found.push('what looks like an API key');
	if (words.includes(m.projects.missing)) found.push(`“${m.projects.missing}”`);
	if (words.includes(m.settings.getKey)) found.push(`the API keys tab (“${m.settings.getKey}”)`);
	if (macStore && words.includes(m.support.link)) {
		found.push(`“${m.support.link}”, which the Mac App Store’s build does not show`);
	}
	return found;
}

/** A PNG's size, and whether it can hold transparency, from its header. */
export function pngFacts(png: Buffer): { width: number; height: number; alpha: boolean } {
	if (png.toString('latin1', 1, 4) !== 'PNG') throw new Error('not a PNG image');
	const colour = png[25];
	return {
		width: png.readUInt32BE(16),
		height: png.readUInt32BE(20),
		alpha: colour === 4 || colour === 6
	};
}
