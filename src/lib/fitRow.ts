// A bar of a title and buttons kept on one row as the window narrows (#387), by steps: first the
// keyboard shortcuts beside the buttons leave the eye, then the labels of the buttons that have
// an icon, each step only when the one before is not enough. What leaves the eye stays in the
// button's name, so a screen reader and the tests read the same names at every width. Where
// even that is not enough, the last step gives the titles a row of their own.
//
// The steps are the bar's `data-fit` (0 to 3); its stylesheet says what each does. The bar
// fits when its parts share one row and each title it marks with `data-fit-title` shows whole,
// or at least `TITLE_SHOWN` pixels of it: a long title is cut at its end rather than every
// label given up for it.

import type { Attachment } from 'svelte/attachments';

/** The last step: the titles on a row of their own, taken when no other is enough. */
const LAST = 3;

/** How much of a long title is enough, in CSS pixels: about 16rem. */
const TITLE_SHOWN = 256;

/** Whether the bar's children share one row: each starts above where the first ends. */
function oneRow(bar: HTMLElement): boolean {
	const parts = [...bar.children].filter((c) => (c as HTMLElement).offsetParent !== null);
	const first = parts[0]?.getBoundingClientRect();
	if (!first) return true;
	return parts.every((p) => p.getBoundingClientRect().top < first.bottom - 1);
}

/** Whether each title shows whole, or enough of it. */
function titlesShown(bar: HTMLElement): boolean {
	return [...bar.querySelectorAll<HTMLElement>('[data-fit-title]')].every(
		(title) => title.clientWidth + 1 >= Math.min(title.scrollWidth, TITLE_SHOWN)
	);
}

/** Keeps `bar` on one row, by the fewest steps that do it. Runs again when the bar's width
 * changes, when its buttons or their words change, and once the fonts have loaded. */
export const fitRow: Attachment<HTMLElement> = (bar) => {
	const fit = () => {
		for (let step = 0; step < LAST; step++) {
			bar.dataset.fit = String(step);
			// Reading the layout here lays the bar out with this step, before anything is painted.
			if (oneRow(bar) && titlesShown(bar)) return;
		}
		bar.dataset.fit = String(LAST);
	};
	// Only a new width asks for the steps again, and in the next frame: a step changes the bar's
	// height, and so the size of what is below it, which other observers watch (the scan's
	// pane); changed while sizes are being answered, the browser would report a loop. As the
	// window is being resized, the bar is one frame late.
	let width = -1;
	let frame = 0;
	const resized = new ResizeObserver(([entry]) => {
		const now = entry?.contentRect.width ?? 0;
		if (now === width) return;
		width = now;
		cancelAnimationFrame(frame);
		frame = requestAnimationFrame(fit);
	});
	resized.observe(bar);
	// A button that comes or goes, or changes its words ("Mark as reviewed", "Reviewed"); the
	// steps themselves change the bar's attribute, which is not watched.
	const changed = new MutationObserver(fit);
	changed.observe(bar, { childList: true, subtree: true, characterData: true });
	void document.fonts?.ready.then(fit);
	fit();
	return () => {
		cancelAnimationFrame(frame);
		resized.disconnect();
		changed.disconnect();
	};
};
