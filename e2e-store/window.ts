// The app opened for the screenshots and its own window: sized, and pictured whole. Each system
// has its own way: Windows is asked about the window (`window.ps1`); on a Mac the app sizes it
// (`stage.ts`) and macOS captures it (`window.swift`).

import { execFileSync } from 'node:child_process';
import { join } from 'node:path';
import { App, type Folders, type StandIn } from '../e2e-app/app';
import { MacApp } from './stage';

export interface Size {
	width: number;
	height: number;
}

/** Starts the test build as each system can drive it; both have the same members. Linux's
 *  webview has no driver either, and is reached as the Mac's is (`npm run time:app`). */
export function open(dirs: Folders, standIn: StandIn, sidebar?: string): Promise<App | MacApp> {
	return process.platform === 'win32'
		? App.launch(dirs, standIn, sidebar)
		: MacApp.launch(dirs, standIn, sidebar);
}

function powershell(
	action: 'size' | 'capture',
	pid: number,
	size: Size,
	more: string[] = []
): number {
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

/** Gives the window the first of `sizes` its screen has room for. On Windows a size is in the
 *  screen's pixels; on a Mac in points, and a Retina screen's picture is twice as large. Gives
 *  the picture's size in pixels, and the display's scaling in percent. */
export async function sizeWindow(
	app: App | MacApp,
	sizes: Size[]
): Promise<Size & { scaling: number }> {
	const [size] = sizes;
	if (!size) throw new Error('no size is given');
	if (app instanceof App) return { ...size, scaling: powershell('size', app.pid, size) };
	const { room } = await app.measure();
	const fits = sizes.find((s) => s.width <= room[0] && s.height <= room[1]);
	if (!fits) {
		throw new Error(
			`the screen leaves ${room.join(' × ')} points beside the menu bar and the Dock: hide the Dock or choose “More Space” in System Settings › Displays`
		);
	}
	const { scale } = await app.resize(fits.width, fits.height);
	return { width: fits.width * scale, height: fits.height * scale, scaling: scale * 100 };
}

/** Captures the whole window, title bar included, as a PNG of `size` without transparency. */
export function captureWindow(pid: number, size: Size, out: string): void {
	if (process.platform !== 'darwin') {
		powershell('capture', pid, size, ['-Out', out]);
		return;
	}
	const script = join(import.meta.dirname, 'window.swift');
	execFileSync('swift', [script, String(pid), String(size.width), String(size.height), out], {
		stdio: ['ignore', 'inherit', 'inherit'],
		timeout: 60_000
	});
}
