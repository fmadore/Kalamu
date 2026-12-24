// The pictures of the app on the website (site/src/assets/app/), in English and French, in both
// themes, from the interface with sample data (docs/development.md, *Preview in a browser*):
//
//   npm run screenshots:site                      every picture
//   npm run screenshots:site -- --scene new-job   those of one scene
//
// They replace the ones committed: look at them before committing. The site's packages must be
// installed too (`npm ci` in site/). Nothing is sent and no model is asked.

import { createRequire } from 'node:module';
import { join, resolve } from 'node:path';
import { parseArgs } from 'node:util';
import { chromium } from '@playwright/test';
import { createServer } from 'vite';
import catalog from '../crates/catalog/catalog.json' with { type: 'json' };

const repo = resolve(import.meta.dirname, '..');
const sharp = createRequire(join(repo, 'site', 'package.json'))('sharp');

/** Each scene: the window's size, how it is reached, and the part of it that is shown. */
const SCENES = {
	review: { view: 'review', size: [1360, 820] },
	themes: {
		view: 'project',
		size: [1240, 700],
		async arrange(page, language) {
			const themes = language === 'fr' ? 'Thèmes' : 'Themes';
			await page.getByRole('button', { name: themes }).first().click();
		},
		clip: async () => ({ x: 512, y: 68, width: 728, height: 495 })
	},
	'new-job': {
		view: 'new',
		size: [1296, 660],
		async arrange(page, language) {
			const add = language === 'fr' ? 'Ajouter des fichiers' : 'Add files';
			await page.getByRole('button', { name: add, exact: true }).first().click();
			// The estimate comes once the files are read.
			await page
				.getByText(/\b0[.,]05/)
				.filter({ visible: true })
				.first()
				.waitFor();
			// The form starts at the files: the choice of a pipeline above them is for later jobs.
			await page
				.locator('main section')
				.filter({ has: page.locator('h2', { hasText: /pipeline|configuration/i }) })
				.first()
				.evaluate((section) => section.remove());
		},
		async clip(page) {
			const { x } = await page.locator('main').first().boundingBox();
			return { x, y: 0, width: 1296 - x, height: 660 };
		}
	}
};

const { values } = parseArgs({ options: { scene: { type: 'string' } } });
if (values.scene && !(values.scene in SCENES)) {
	console.error(`No scene “${values.scene}”: ${Object.keys(SCENES).join(', ')}.`);
	process.exit(1);
}
const scenes = values.scene ? [values.scene] : Object.keys(SCENES);

const server = await createServer({ root: repo, logLevel: 'warn', server: { port: 5199 } });
await server.listen();
const address = server.resolvedUrls.local[0];

// The sample data's estimate is made up: four pages are priced as Kalamu prices them.
const { hundredPages } = await server.ssrLoadModule(join(repo, 'site/src/data/estimates.ts'));
const model = catalog.models.find(({ id }) => id === 'gemini-helium');
const fourPages = (hundredPages(model) * 4) / 100;
async function priced(route) {
	const response = await route.fetch();
	const body = await response.text();
	const made = /null : 0?\.42\b/;
	if (!made.test(body)) throw new Error('The sample estimate is no longer in src/lib/dev/mock.ts');
	await route.fulfill({ response, body: body.replace(made, `null : ${fourPages}`) });
}

const browser = await chromium.launch();

async function take(name, language, theme) {
	const { view, size, arrange, clip } = SCENES[name];
	const context = await browser.newContext({
		viewport: { width: size[0], height: size[1] },
		deviceScaleFactor: 2,
		locale: language === 'fr' ? 'fr-FR' : 'en-US',
		colorScheme: theme,
		reducedMotion: 'reduce'
	});
	const page = await context.newPage();
	await page.route('**/src/lib/dev/mock.ts*', priced);
	await page.goto(`${address}?mock&idle&view=${view}&lang=${language}`, {
		waitUntil: 'networkidle'
	});
	await arrange?.(page, language);
	// Off every control, and past the last fade.
	await page.mouse.move(2, 2);
	await page.waitForTimeout(700);
	const picture = await page.screenshot({ clip: await clip?.(page) });
	const file = join('site', 'src', 'assets', 'app', `${name}-${language}-${theme}.webp`);
	await sharp(picture).webp({ quality: 88, smartSubsample: true }).toFile(join(repo, file));
	console.log(file);
	await context.close();
}

try {
	for (const name of scenes) {
		await Promise.all(
			['en', 'fr'].flatMap((language) =>
				['light', 'dark'].map((theme) => take(name, language, theme))
			)
		);
	}
} finally {
	await browser.close();
	await server.close();
}
