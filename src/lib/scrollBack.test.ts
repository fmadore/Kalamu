import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { scrollBack } from './scrollBack.js';

/** What the frames to come will do. */
let waiting: (() => void)[] = [];
const frame = () => waiting.splice(0).forEach((run) => run());

/** A work area `view` tall that holds `tall` of content, as far as the scroll is concerned. */
function area(tall: number, view = 700) {
	const events = new EventTarget();
	let at = 0;
	const el = {
		scrollHeight: tall,
		get scrollTop() {
			return at;
		},
		set scrollTop(to: number) {
			at = Math.max(0, Math.min(to, el.scrollHeight - view));
		},
		addEventListener: events.addEventListener.bind(events),
		removeEventListener: events.removeEventListener.bind(events),
		dispatchEvent: events.dispatchEvent.bind(events)
	};
	return el;
}
const back = (el: ReturnType<typeof area>, top: number, frames?: number) =>
	scrollBack(el as unknown as HTMLElement, top, frames);

beforeEach(() => {
	waiting = [];
	vi.stubGlobal('requestAnimationFrame', (run: () => void) => waiting.push(run));
});
afterEach(() => {
	vi.unstubAllGlobals();
});

test('the place is reached once the screen is tall enough for it', () => {
	const el = area(700);
	back(el, 500);
	frame();
	expect(el.scrollTop).toBe(0);
	el.scrollHeight = 2000;
	frame();
	expect(el.scrollTop).toBe(500);
});

test('a row drawn above it a frame later does not move it', () => {
	const el = area(2000);
	back(el, 500);
	frame();
	// Chromium keeps the words in view where they are by moving the scroll.
	el.scrollHeight += 46;
	el.scrollTop += 46;
	frame();
	expect(el.scrollTop).toBe(500);
	frame();
	expect(el.scrollTop).toBe(500);
});

test('the screen, the researcher and another screen each have the last word', () => {
	const shown = area(2000);
	back(shown, 500);
	frame();
	// Nothing was added: the screen brought something into view.
	shown.scrollTop = 900;
	frame();
	expect(shown.scrollTop).toBe(900);
	expect(waiting).toEqual([]);

	const scrolled = area(2000);
	back(scrolled, 500);
	frame();
	scrolled.dispatchEvent(new Event('wheel'));
	scrolled.scrollHeight += 46;
	scrolled.scrollTop = 620;
	frame();
	expect(scrolled.scrollTop).toBe(620);
	expect(waiting).toEqual([]);

	const left = area(2000);
	const letGo = back(left, 500);
	frame();
	letGo();
	left.scrollHeight = 3000;
	left.scrollTop = 0;
	frame();
	expect(left.scrollTop).toBe(0);
	expect(waiting).toEqual([]);
});

test('it is kept for a while only', () => {
	const el = area(2000);
	back(el, 500, 3);
	for (let i = 0; i < 3; i++) frame();
	expect(el.scrollTop).toBe(500);
	expect(waiting).toEqual([]);
});
