// The Microsoft Store's ten screenshots, in English and French, of the app itself on Windows: the
// test build (docs/development.md, *The store's screenshots*) opened on a copy of the demo data
// folder, each scene reached as a researcher reaches it, and the window captured. Started by
// `npm run screenshots:store` (scripts/store-screenshots.mjs), which passes its options here.

import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { userInfo } from 'node:os';
import { join } from 'node:path';
import { expect, test } from '@playwright/test';
import { App, StandIn } from '../e2e-app/app';
import { pngFacts, refusals, visibleWords } from './checks';
import { Library } from './library';
import { nebraskan } from './material';
import { LANGUAGES, WORDS } from './messages';
import { SCENES, settle } from './scenes';
import { captureWindow, sizeWindow } from './window';

function option(name: string): string {
	const value = process.env[name];
	if (!value) throw new Error(`${name} is not set: start this with npm run screenshots:store`);
	return value;
}

const drafts = option('KALAMU_STORE_DRAFTS');
const width = Number(option('KALAMU_STORE_WIDTH'));
const height = Number(option('KALAMU_STORE_HEIGHT'));
const languages = option('KALAMU_STORE_LANGUAGES').split(',');
const scenes = option('KALAMU_STORE_SCENES').split(',');

const size = { width, height };

for (const language of LANGUAGES.filter((l) => languages.includes(l))) {
	test.describe(language, () => {
		let standIn: StandIn | undefined;
		let app: App | undefined;
		let remove: (() => void) | undefined;

		test.beforeAll(async () => {
			const copy = new Library(option('KALAMU_STORE_LIBRARY')).copy(language);
			remove = copy.remove;
			// No scene asks a model: the stand-in is there so that the providers have a key, and so
			// that nothing could reach a real service.
			standIn = await StandIn.start();
			app = await App.launch(copy.dirs, standIn, WORDS[language].shell.jobs);
			const scaling = sizeWindow(app.pid, size);
			await app.page.waitForTimeout(500);
			console.log(
				`${language}: ${width} × ${height}, the display at ${scaling} %: laid out as ${Math.round((width * 100) / scaling)} × ${Math.round((height * 100) / scaling)}`
			);
		});

		test.afterAll(async () => {
			await app?.kill();
			await standIn?.stop();
			remove?.();
		});

		for (const scene of SCENES.filter((s) => scenes.includes(s.name))) {
			test(scene.name, async () => {
				if (!app) throw new Error('the app is not open');
				const { page, pid } = app;
				const m = WORDS[language];
				const folder = join(drafts, language);
				const image = join(folder, `${scene.name}.png`);
				mkdirSync(folder, { recursive: true });
				// A scene that fails leaves no image of an earlier run to be taken for this one's.
				rmSync(image, { force: true });

				await scene.set({
					page,
					m,
					language,
					material: nebraskan(process.env.KALAMU_STORE_ISSUES ?? ''),
					answer: (path) => app?.answerDialogs(path)
				});
				await settle(page);
				const words = await visibleWords(page);
				writeFileSync(join(folder, `${scene.name}.txt`), `${words}\n`);
				expect(refusals(words, m, userInfo().username, false)).toEqual([]);

				captureWindow(pid, size, image);
				const facts = pngFacts(readFileSync(image));
				if (facts.width !== width || facts.height !== height || facts.alpha) {
					rmSync(image);
					throw new Error(`the capture is not ${width} × ${height} without transparency`);
				}
			});
		}
	});
}
