// Opens the search from its button, `/` or Ctrl or Command and K, and lists what Pagefind finds:
// each page with its sections that hold the words.

interface Found {
	title: string;
	url: string;
	excerpt: string;
}

interface Pagefind {
	options(options: { excerptLength: number }): Promise<void>;
	debouncedSearch(
		term: string,
		options: object,
		wait: number
	): Promise<{ results: { data(): Promise<PageFound> }[] } | null>;
}

interface PageFound {
	url: string;
	excerpt: string;
	meta: { title: string };
	sub_results: Found[];
}

const PAGES = 12;
const SECTIONS = 3;

const dialog = document.querySelector<HTMLDialogElement>('#search-dialog')!;
const field = dialog.querySelector('input')!;
const status = dialog.querySelector('p')!;
const list = dialog.querySelector('ol')!;
const button = document.querySelector<HTMLButtonElement>('.site-header button.search');
const words = dialog.dataset;

let engine: Promise<Pagefind> | undefined;
function load(): Promise<Pagefind> {
	// Made by the build, after Astro's: no module the bundler could know.
	const address = '/pagefind/pagefind.js';
	engine ??= import(/* @vite-ignore */ address).then(async (pagefind: Pagefind) => {
		await pagefind.options({ excerptLength: 22 });
		return pagefind;
	});
	engine.catch(() => (engine = undefined));
	return engine;
}

function open() {
	if (dialog.open) return;
	dialog.showModal();
	field.select();
	void load().catch(() => (status.textContent = words.failed!));
}

const plain = (text: string) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

/** The words asked for, cut where Pagefind cuts them: at quotation marks, hyphens and the
 * apostrophe of `l’archive`. A letter alone, as that `l`, is one only when nothing longer was
 * typed: every page holds it. */
function asked(term: string): string[] {
	const all = plain(term).match(/[\p{L}\p{N}]+/gu) ?? [];
	const longer = all.filter((word) => word.length > 1);
	return longer.length > 0 ? longer : all;
}

/** Whether the page holds a word asked for: Pagefind shortens one it does not know until it
 * meets another (`zzx` finds Ctrl Z). */
function holds(page: PageFound, term: string): boolean {
	const wanted = asked(term);
	const marked = [page.excerpt, ...page.sub_results.map((s) => s.excerpt)]
		.flatMap((excerpt) => [...excerpt.matchAll(/<mark>(.*?)<\/mark>/g)])
		.map((match) => plain(match[1]!));
	return marked.some((mark) => wanted.some((word) => mark.includes(word.slice(0, 4))));
}

function entry({ title, url, excerpt }: Found, className?: string): HTMLLIElement {
	const item = document.createElement('li');
	const link = document.createElement('a');
	const name = document.createElement('strong');
	const text = document.createElement('span');
	if (className) item.className = className;
	link.href = url;
	name.textContent = title;
	// Pagefind's excerpt: the page's own words, escaped, with <mark> around those found.
	text.innerHTML = excerpt;
	link.append(name, text);
	item.append(link);
	return item;
}

async function look() {
	const term = field.value.trim();
	if (!term) {
		status.textContent = '';
		list.replaceChildren();
		return;
	}
	try {
		const search = await (await load()).debouncedSearch(term, {}, 120);
		// Null: another letter was typed meanwhile, and its search answers.
		if (!search) return;
		let pages = await Promise.all(search.results.slice(0, PAGES).map((r) => r.data()));
		if (field.value.trim() !== term) return;
		if (!pages.some((page) => holds(page, term))) pages = [];
		const n = pages.length === 0 ? 0 : search.results.length;
		status.textContent =
			n === 0
				? words.none!.replace('%', term)
				: n === 1
					? words.one!
					: words.many!.replace('%', String(n));
		list.replaceChildren(
			...pages.flatMap((page) => {
				const sections = page.sub_results.filter((s) => s.url !== page.url).slice(0, SECTIONS);
				const whole = { title: page.meta.title, url: page.url, excerpt: page.excerpt };
				return [entry(whole), ...sections.map((section) => entry(section, 'section'))];
			})
		);
		list.scrollTop = 0;
	} catch {
		status.textContent = words.failed!;
		list.replaceChildren();
	}
}

button?.addEventListener('click', open);
// The index is on its way before the click that needs it.
button?.addEventListener('pointerenter', () => void load().catch(() => {}), { once: true });
field.addEventListener('input', look);

dialog.querySelector('button')!.addEventListener('click', () => dialog.close());
// A click beside the panel, or on a result of this same page, closes it.
dialog.addEventListener('click', (event) => {
	const target = event.target as Element;
	if (target === dialog || target.closest('a')) dialog.close();
});

dialog.querySelector('form')!.addEventListener('submit', (event) => {
	event.preventDefault();
	list.querySelector('a')?.click();
});

dialog.addEventListener('keydown', (event) => {
	// A search field takes the first Escape to empty itself.
	if (event.key === 'Escape') {
		event.preventDefault();
		dialog.close();
		return;
	}
	if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
	const links = [...list.querySelectorAll('a')];
	if (links.length === 0) return;
	event.preventDefault();
	const at = links.indexOf(document.activeElement as HTMLAnchorElement);
	const next = event.key === 'ArrowDown' ? at + 1 : at - 1;
	if (next < 0) field.focus();
	else links[Math.min(next, links.length - 1)]!.focus();
});

document.addEventListener('keydown', (event) => {
	const typing = (event.target as Element).closest('input, textarea, select, [contenteditable]');
	const shortcut =
		(event.key === 'k' && (event.ctrlKey || event.metaKey) && !event.altKey) ||
		(event.key === '/' && !typing && !event.ctrlKey && !event.metaKey && !event.altKey);
	if (!shortcut || document.querySelector('dialog[open]')) return;
	event.preventDefault();
	open();
});

export {};
