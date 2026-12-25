// Where the researcher is in a pane of the review: the caret or selection in the text as read,
// where a character of a text box stands, and scrolling a pane to bring words into view.

/** The lines a pane shows `base` in, a table on one however many lines of the text it was written
 * on, and where the words of each start in `base`; null when the pane shows another text. */
export function linesShown(
	pane: ParentNode,
	base: string
): { rows: HTMLElement[]; starts: number[]; lengths: number[] } | null {
	const rows = [...pane.querySelectorAll<HTMLElement>('.text.numbered > .line')];
	const starts: number[] = [];
	const lengths = rows.map((row) => row.querySelector('.t')?.textContent.length ?? 0);
	let at = 0;
	for (const length of lengths) {
		starts.push(at);
		at += length + 1;
	}
	return rows.length > 0 && at - 1 === base.length ? { rows, starts, lengths } : null;
}

/** Where the researcher is in the text as read, as offsets in `base`: the selection or the
 * caret left by a click when it is in view, else the first line in view; with how far below
 * the top of the pane that line stands. `pane` shows `base` one line per `.line`, its words in
 * the line's `.t`; a table's rows are lines too. */
export function placeInText(
	pane: HTMLElement | null,
	base: string
): { start: number; end: number; below: number } | null {
	const shown = pane && linesShown(pane, base);
	if (!pane || !shown) return null;
	const { rows, starts, lengths } = shown;
	const box = pane.getBoundingClientRect();
	const nearest = (node: Node, what: string) =>
		(node instanceof Element ? node : node.parentElement)?.closest<HTMLElement>(what) ?? null;
	const rowOf = (node: Node) => nearest(node, 'tr') ?? nearest(node, '.line');
	const offsetAt = (node: Node, offset: number) => {
		const line = nearest(node, '.line');
		const i = line ? rows.indexOf(line) : -1;
		const words = line?.querySelector('.t');
		if (i < 0 || !words) return null;
		const before = document.createRange();
		before.setStart(words, 0);
		try {
			before.setEnd(node, offset);
		} catch {
			return starts[i];
		}
		return starts[i] + Math.min(before.toString().length, lengths[i]);
	};
	const inView = (row: HTMLElement | null) => {
		const r = row?.getBoundingClientRect();
		return r !== undefined && r.bottom > box.top && r.top < box.bottom;
	};
	const chosen = getSelection();
	const range = chosen && chosen.rangeCount > 0 ? chosen.getRangeAt(0) : null;
	if (range && pane.contains(range.startContainer) && inView(rowOf(range.startContainer))) {
		const start = offsetAt(range.startContainer, range.startOffset);
		const end = offsetAt(range.endContainer, range.endOffset);
		const row = rowOf(range.startContainer);
		if (start !== null && row)
			return {
				start,
				end: end !== null && end >= start ? end : start,
				below: row.getBoundingClientRect().top - box.top
			};
	}
	const showing = (row: HTMLElement) => row.getBoundingClientRect().bottom > box.top + 1;
	const first = rows.findIndex(showing);
	if (first < 0) return null;
	const row = [...rows[first].querySelectorAll('tr')].find(showing);
	const start = (row && offsetAt(row, 0)) ?? starts[first];
	if (start === 0) return null;
	const below = (row ?? rows[first]).getBoundingClientRect().top - box.top;
	return { start, end: start, below };
}

/** How far below the top of a text box its character `at` stands, measured on a copy of the
 * box laid out the same way. */
export function caretTop(area: HTMLTextAreaElement, at: number): number {
	const style = getComputedStyle(area);
	const copy = document.createElement('div');
	for (const p of [
		'boxSizing',
		'width',
		'padding',
		'borderWidth',
		'borderStyle',
		'fontFamily',
		'fontSize',
		'fontWeight',
		'lineHeight',
		'letterSpacing',
		'wordSpacing',
		'tabSize'
	] as const)
		copy.style[p] = style[p];
	Object.assign(copy.style, {
		position: 'absolute',
		visibility: 'hidden',
		top: '0',
		left: '-9999px',
		whiteSpace: 'pre-wrap',
		overflowWrap: 'break-word'
	});
	copy.textContent = area.value.slice(0, at);
	const mark = document.createElement('span');
	mark.textContent = '​';
	copy.append(mark);
	document.body.append(copy);
	const top = mark.offsetTop;
	copy.remove();
	return top;
}

const still = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

/** Scrolls a pane so that an element in it is in view, a third of the way down. */
export function reveal(pane: HTMLElement | null, el: Element | Range | null): void {
	if (!pane || !el) return;
	const box = pane.getBoundingClientRect();
	const r = el.getBoundingClientRect();
	if (r.top >= box.top + 24 && r.bottom <= box.bottom - 24) return;
	pane.scrollTo({
		top: pane.scrollTop + r.top - box.top - box.height / 3,
		behavior: still() ? 'auto' : 'smooth'
	});
}

/** Scrolls a pane so that an element in it stands `height` below the pane's top, kept in
 * view. */
export function level(pane: HTMLElement | null, el: Element | null, height: number): void {
	if (!pane || !el) return;
	const box = pane.getBoundingClientRect();
	const at = Math.max(24, Math.min(height, box.height - 48));
	pane.scrollTo({
		top: pane.scrollTop + el.getBoundingClientRect().top - box.top - at,
		behavior: still() ? 'auto' : 'smooth'
	});
}

/**
 * Makes a text box as tall as its text, for a webview without CSS `field-sizing: content`
 * (WebKit before Safari 26.2, which macOS 14 and 15 ship): the pane around it then scrolls
 * the text, and a caret's place in the box is its place in the pane. Where the webview sizes
 * the box itself, nothing is done. An attachment: `{@attach growWithText}`.
 */
export function growWithText(area: HTMLTextAreaElement): (() => void) | undefined {
	if (typeof CSS !== 'undefined' && CSS.supports('field-sizing', 'content')) return;
	const fit = () => {
		// Shrunk first, so text taken out gives its room back, the panes around it kept where
		// they were scrolled; the borders are added back.
		const scrolled: [Element, number][] = [];
		for (let el = area.parentElement; el; el = el.parentElement) {
			if (el.scrollTop > 0) scrolled.push([el, el.scrollTop]);
		}
		area.style.height = 'auto';
		area.style.height = `${area.scrollHeight + area.offsetHeight - area.clientHeight}px`;
		for (const [el, top] of scrolled) el.scrollTop = top;
	};
	fit();
	area.addEventListener('input', fit);
	// A narrower or wider pane wraps the lines anew.
	let width = area.clientWidth;
	const resized = new ResizeObserver(() => {
		if (area.clientWidth === width) return;
		width = area.clientWidth;
		fit();
	});
	resized.observe(area);
	return () => {
		area.removeEventListener('input', fit);
		resized.disconnect();
	};
}
