// The app's own window, asked of Windows (`window.ps1`): its size, and its picture.

import { execFileSync } from 'node:child_process';
import { join } from 'node:path';

export interface Size {
	width: number;
	height: number;
}

function ask(action: 'size' | 'capture', pid: number, size: Size, more: string[] = []): number {
	const said = execFileSync(
		'powershell',
		[
			...['-NoProfile', '-ExecutionPolicy', 'Bypass'],
			...['-File', join(import.meta.dirname, 'window.ps1'), '-Action', action],
			...['-ProcessId', String(pid), '-Width', String(size.width), '-Height', String(size.height)],
			...more
		],
		{ encoding: 'utf8', timeout: 60_000 }
	);
	return Number(said.trim());
}

/** Gives the window its size, in the screen's pixels; the display's scaling, in percent. */
export function sizeWindow(pid: number, size: Size): number {
	return ask('size', pid, size);
}

/** Captures the whole window, title bar included, as a PNG without transparency. */
export function captureWindow(pid: number, size: Size, out: string): void {
	ask('capture', pid, size, ['-Out', out]);
}
