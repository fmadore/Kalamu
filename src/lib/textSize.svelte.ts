// The size of the interface and, on its own, of the text being read, both remembered on this
// computer. The interface is sized by the webview's zoom (Ctrl or ⌘ with + and −, 0 for the
// usual size, and Settings), so every layout steps through the widths it was drawn for; the
// text being read by a factor on `--type-reading` (`app.css`). See
// docs/decisions/2026-11-28-text-size.md.

import { primary } from './platform.js';
import { keep, recall } from './stored.js';

/** The interface's sizes, as the webview's zoom, smallest first. The largest is the one the
 * layouts were checked at from a 640-pixel window (`e2e/text-size.spec.ts`). */
export const INTERFACE_SIZES = [0.8, 0.9, 1, 1.1, 1.25, 1.5] as const;
/** The text being read's sizes, on top of the interface's. */
export const READING_SIZES = [0.85, 1, 1.15, 1.3, 1.5, 1.75] as const;
/** The largest interface size, which the tests check every screen at. */
export const LARGEST_INTERFACE = INTERFACE_SIZES[INTERFACE_SIZES.length - 1];

const INTERFACE_KEY = 'kalamu.size.interface';
const READING_KEY = 'kalamu.size.reading';

/** A size read back from storage, if it is one of `sizes`; an older or edited value is not. */
export function sizeIn(sizes: readonly number[], stored: unknown): number | null {
	return typeof stored === 'number' && sizes.includes(stored) ? stored : null;
}

/** The size one step larger (`1`) or smaller (`-1`) than `now`, staying at either end. A size
 * between two steps goes to the nearer step in that direction. */
export function stepSize(sizes: readonly number[], now: number, direction: 1 | -1): number {
	if (direction > 0) return sizes.find((s) => s > now + 1e-9) ?? sizes[sizes.length - 1];
	return [...sizes].reverse().find((s) => s < now - 1e-9) ?? sizes[0];
}

/** What a key does to the interface's size: larger, smaller, the usual size, or nothing. With
 * Ctrl (⌘ on a Mac) and +, = (the + key without Shift), − or 0, from the row of digits or the
 * number pad, with Shift or not, where + needs it; Alt, or the other of Ctrl and ⌘, leaves the
 * key alone. */
export function sizeKey(
	e: Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'metaKey' | 'altKey' | 'shiftKey'>,
	mac?: boolean
): 'larger' | 'smaller' | 'usual' | null {
	if (!primary(e, mac, 'either')) return null;
	switch (e.key) {
		case '+':
		case '=':
			return 'larger';
		case '-':
		case '_':
			return 'smaller';
		case '0':
			return 'usual';
		default:
			return null;
	}
}

/** The sizes in use, read once from this computer and kept there when changed. */
/** The offered size nearest a scale the system asks for, never past the largest: 1.3 gives
 * 1.25, 2 gives 1.5, and anything not a positive number the usual size. */
export function nearestSize(sizes: readonly number[], scale: number): number {
	if (!Number.isFinite(scale) || scale <= 0) return 1;
	return sizes.reduce((best, s) => (Math.abs(s - scale) < Math.abs(best - scale) ? s : best), 1);
}

/** The text scale the webview reports from the system, `env(preferred-text-scale)`, which
 * Chromium (and so WebView2) offers; 1 where it is not offered (WebKit) or cannot be read. Read
 * by laying out a hidden box a thousand pixels times the scale. */
export function systemTextScale(): number {
	if (typeof document === 'undefined' || !document.body) return 1;
	try {
		const probe = document.createElement('div');
		probe.style.cssText =
			'position:absolute;visibility:hidden;height:0;width:calc(1000px * env(preferred-text-scale, 1))';
		document.body.append(probe);
		const width = probe.getBoundingClientRect().width;
		probe.remove();
		return width > 0 ? width / 1000 : 1;
	} catch {
		return 1;
	}
}

/** The sizes in use, read once from this computer and kept there when changed. Until the
 * researcher chooses one, the interface follows the system's text size where the webview
 * reports it (Windows' Accessibility › Text size, if WebView2 passes it on). */
export const textSize = $state({
	interface: recall(INTERFACE_KEY, (v) => sizeIn(INTERFACE_SIZES, v), null) ?? 1,
	reading: recall(READING_KEY, (v) => sizeIn(READING_SIZES, v), 1)
});

/** Whether the interface's size was chosen here, rather than followed from the system. */
let chosen = recall(INTERFACE_KEY, (v) => sizeIn(INTERFACE_SIZES, v), null) !== null;

/** Follows the system's text size, once the page exists, unless a size was chosen. */
export function followSystemSize(): void {
	if (!chosen) textSize.interface = nearestSize(INTERFACE_SIZES, systemTextScale());
}

/** Sets the interface's size, kept on this computer. */
export function setInterfaceSize(size: number): void {
	const valid = sizeIn(INTERFACE_SIZES, size) ?? 1;
	textSize.interface = valid;
	chosen = true;
	keep(INTERFACE_KEY, valid);
}

/** Sets the size of the text being read, kept on this computer. */
export function setReadingSize(size: number): void {
	const valid = sizeIn(READING_SIZES, size) ?? 1;
	textSize.reading = valid;
	keep(READING_KEY, valid);
}

/** Changes the interface's size as a key asks; returns the new size, or null when it was
 * already there (the largest, the smallest, or the usual size). */
export function changeInterfaceSize(how: 'larger' | 'smaller' | 'usual'): number | null {
	const now = textSize.interface;
	const next = how === 'usual' ? 1 : stepSize(INTERFACE_SIZES, now, how === 'larger' ? 1 : -1);
	if (next === now) return null;
	setInterfaceSize(next);
	return next;
}

/** A size as a percentage written for the interface's language ("110%", "110 %"). */
export function percent(size: number, locale: string): string {
	return new Intl.NumberFormat(locale, { style: 'percent', maximumFractionDigits: 0 }).format(size);
}
