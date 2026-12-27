// What a chapter adds to its text once loaded: the way from an old address to a section that
// moved, a link beside each heading, where the reader is in the page, screenshots seen whole,
// commands copied. The page reads the same without it.

import { copies } from './copy.ts';

const words = document.getElementById('guide-words')?.dataset ?? {};
const text = document.querySelector('.prose');

/** The section an address names; as it is written when it cannot be decoded (`#100%`). */
function named(hash: string): string {
	const section = hash.slice(1);
	try {
		return decodeURIComponent(section);
	} catch {
		return section;
	}
}

// An address from before the guide was divided: `projects.html#pseudonyms`.
const moved = document.getElementById('moved');
const asked = named(location.hash);
if (moved && asked && !document.getElementById(asked)) {
	const places = new Map<string, string>(JSON.parse(moved.textContent ?? '[]'));
	const place = places.get(asked);
	if (place) location.replace(`${place}#${encodeURIComponent(asked)}`);
}

for (const heading of text?.querySelectorAll<HTMLElement>(':is(h2, h3, h4)[id]') ?? []) {
	const link = document.createElement('a');
	link.className = 'anchor';
	link.href = `#${heading.id}`;
	link.textContent = '#';
	link.setAttribute('aria-label', (words.link ?? '%').replace('%', heading.textContent ?? ''));
	heading.append(link);
}

const sections = [...document.querySelectorAll<HTMLAnchorElement>('.sections a')];
const headings = sections
	.map((link) => document.getElementById(named(link.hash)))
	.filter((heading) => heading !== null);
if (headings.length > 0) {
	const mark = () => {
		// The last heading above the upper third of the window; at the foot of the page, the last.
		const foot = innerHeight + scrollY >= document.documentElement.scrollHeight - 4;
		let at = headings.findLastIndex((h) => h.getBoundingClientRect().top < innerHeight / 3);
		if (foot) at = headings.length - 1;
		sections.forEach((link, i) => {
			if (i === at) link.setAttribute('aria-current', 'true');
			else link.removeAttribute('aria-current');
		});
	};
	let waiting = false;
	addEventListener(
		'scroll',
		() => {
			if (waiting) return;
			waiting = true;
			requestAnimationFrame(() => {
				waiting = false;
				mark();
			});
		},
		{ passive: true }
	);
	mark();
}

// The current chapter in view, in a list longer than the window.
const current = document.querySelector<HTMLElement>('.chapters [aria-current]');
const scroller = current?.closest('.scroll');
if (current && scroller) {
	const { top, height } = current.getBoundingClientRect();
	const over = top - scroller.getBoundingClientRect().top + 3 * height - innerHeight;
	if (over > 0) scroller.scrollTop = over + innerHeight / 4;
	const cut = () => scroller.classList.toggle('cut', scroller.scrollTop > 0);
	scroller.addEventListener('scroll', cut, { passive: true });
	cut();
}

const figures = text?.querySelectorAll<HTMLElement>('figure:has(> img)') ?? [];
if (figures.length > 0) {
	const dialog = document.createElement('dialog');
	dialog.className = 'zoom';
	const whole = new Image();
	const close = document.createElement('button');
	close.setAttribute('aria-label', words.close ?? '');
	dialog.append(whole, close);
	document.body.append(dialog);
	close.addEventListener('click', () => dialog.close());
	for (const figure of figures) {
		const image = figure.querySelector('img')!;
		const open = document.createElement('button');
		open.type = 'button';
		open.setAttribute('aria-label', `${words.enlarge}: ${image.alt}`);
		figure.dataset.zoom = '';
		// As tall as the picture, whose caption stays text to select.
		new ResizeObserver(() => (open.style.height = `${image.offsetHeight}px`)).observe(image);
		open.addEventListener('click', () => {
			whole.alt = image.alt;
			whole.width = image.width;
			whole.height = image.height;
			whole.srcset = image.srcset;
			whole.sizes = '100vw';
			whole.src = image.src;
			dialog.showModal();
		});
		figure.append(open);
	}
}

for (const code of text?.querySelectorAll<HTMLElement>('pre') ?? []) {
	const copy = document.createElement('button');
	copy.type = 'button';
	copy.className = 'copy';
	copy.textContent = words.copy ?? '';
	copies(copy, code.querySelector('code')?.textContent ?? '', words.copied ?? '');
	const frame = document.createElement('div');
	frame.className = 'code';
	code.replaceWith(frame);
	frame.append(code, copy);
}
