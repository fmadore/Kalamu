// What `npm run screenshots:store` (e2e-store/) needs of Windows and of the app, tried without
// the demo data folder, which CI does not have: a data folder in use refused, a copy of it opened
// in another language, and the window sized and captured whole.

import { readFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from '@playwright/test';
import { pngFacts, visibleWords } from '../e2e-store/checks';
import { Library } from '../e2e-store/library';
import { WORDS } from '../e2e-store/messages';
import { captureWindow, sizeWindow } from '../e2e-store/window';
import { App, StandIn, folders } from './app';

test('a copy of a data folder opened in French, its window captured', async ({}, testInfo) => {
	const dirs = folders([]);
	const standIn = await StandIn.start();
	let app: App | undefined;
	let remove: (() => void) | undefined;
	try {
		app = await App.launch(dirs, standIn);
		expect(() => new Library(dirs.data).copy('fr')).toThrow('is open in Kalamu');
		expect(await app.quit()).toBe(0);
		app = undefined;

		const copy = new Library(dirs.data).copy('fr');
		remove = copy.remove;
		app = await App.launch(copy.dirs, standIn, WORDS.fr.shell.jobs);
		// Within the runners' screens, and larger than the window may be made small.
		const size = { width: 960, height: 640 };
		expect(sizeWindow(app.pid, size)).toBeGreaterThanOrEqual(100);
		expect(await visibleWords(app.page)).toContain(WORDS.fr.nav.projects);
		const image = testInfo.outputPath('window.png');
		captureWindow(app.pid, size, image);
		expect(pngFacts(readFileSync(image))).toEqual({ ...size, alpha: false });
		// The title bar is in the picture: the page alone is shorter than the window.
		const page = await app.page.evaluate(() => window.innerHeight * window.devicePixelRatio);
		expect(page).toBeLessThan(size.height - 20);
	} finally {
		await app?.kill();
		await standIn.stop();
		remove?.();
		rmSync(join(dirs.data, '..'), { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
	}
});
