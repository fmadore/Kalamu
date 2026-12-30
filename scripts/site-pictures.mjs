// The pictures of the app taken from its interface with sample data (docs/development.md,
// *Preview in a browser*), in English and French:
//
//   npm run screenshots:site                            every picture
//   npm run screenshots:site -- --scene guide/map       those of one scene
//   npm run screenshots:site -- --scene guide           those of every scene of the guide
//
// The website's own pages show theirs in both themes. The guide's (docs/guide/images/) and the
// store's New job are the whole window, light, as a Windows screen at 150% shows it. They replace
// the ones committed: look at them before committing. The site's packages must be installed too
// (`npm ci` in site/). Nothing is sent and no model is asked.

import { createRequire } from 'node:module';
import { join, resolve } from 'node:path';
import { parseArgs } from 'node:util';
import { chromium } from '@playwright/test';
import { createServer } from 'vite';

const repo = resolve(import.meta.dirname, '..');
const sharp = createRequire(join(repo, 'site', 'package.json'))('sharp');

/** Where each kind of picture is kept, how large its window is drawn, and in which themes. */
const KINDS = {
	site: {
		scale: 2,
		themes: ['light', 'dark'],
		file: (name, language, theme) => `site/src/assets/app/${name}-${language}-${theme}.webp`
	},
	guide: {
		scale: 1.5,
		themes: ['light'],
		window: [1280, 720],
		file: (name, language) => `docs/guide/images/${language}/${name}.png`
	},
	store: {
		scale: 1.5,
		themes: ['light'],
		window: [1280, 720],
		file: (name, language) => `docs/store/screenshots/windows/${language}/${name}.png`
	}
};

/** The day the pictures show, always the same, so that a picture taken again differs, but for a
 *  few faint pixels, only where the interface does. */
const TAKEN = new Date('2026-12-22T10:30:00Z');

const button = (within, name) => within.getByRole('button', { name, exact: true }).first();

/** The estimate comes once the files are read, and about then their pages are looked at: the note
 *  that says so has come and gone, before the estimate or after it. */
async function priced(page, m) {
	const estimate = page
		.getByRole('main')
		.getByText(/\d[.,]\d{2,3}/)
		.filter({ visible: true })
		.first();
	const looking = page.getByRole('status').filter({ hasText: m.warning.sidewaysChecking });
	const looked = looking.waitFor().then(() => looking.waitFor({ state: 'detached' }));
	await Promise.all([estimate.waitFor(), looked]);
}

/** *Sort and decide*, from its title down. */
async function sortedPages(page, m) {
	const main = page.getByRole('main');
	await main.getByRole('radio', { name: m.decisions.looks.sort.label }).check();
	const title = main.getByRole('heading', { name: m.decisions.sortTitle, exact: true });
	await main.getByRole('list', { name: m.decisions.files }).waitFor();
	await title.evaluate((heading) => heading.scrollIntoView({ block: 'start' }));
}

/** Each scene: how it is reached (the preview's address, then what is clicked) and, for the
 *  website's, the window's size and the part of it that is shown. `m` is the catalog of the
 *  interface's words, so that a label renamed there is found here too. */
const SCENES = {
	'site/review': { at: 'view=review', window: [1360, 820] },
	'site/themes': {
		at: 'view=project',
		window: [1240, 700],
		arrange: (page, m) => button(page, m.themes.tab).click(),
		clip: async () => ({ x: 512, y: 68, width: 728, height: 495 })
	},
	'site/comparison': {
		at: 'view=matrix&literature',
		window: [1560, 900],
		// The table alone, with the two kinds of answer that tell most, and one of them opened.
		async arrange(page, m) {
			const main = page.getByRole('main');
			const chosen = main.getByRole('button', { name: m.matrix.columns(5, 5) });
			await chosen.click();
			const columns = main.getByRole('group', { name: m.matrix.columnsLegend });
			for (const at of [1, 3, 4]) await columns.getByRole('checkbox').nth(at).uncheck();
			await main.getByRole('button', { name: m.matrix.columns(2, 5) }).click();
			const row = main.locator('tr[data-row]').first();
			await row.locator('button[data-opens*="sources_and_data"]').click();
			await page.locator('#comparison-opened').waitFor();
			await page.locator('table').evaluate((table) => table.scrollIntoView({ block: 'start' }));
		},
		async clip(page) {
			const { x, y, width } = await page.locator('table').boundingBox();
			const opened = await page.locator('#comparison-opened').boundingBox();
			return { x, y, width, height: opened.y + opened.height - y };
		}
	},
	'site/new-job': {
		at: 'view=new',
		window: [1296, 660],
		async arrange(page, m) {
			await button(page, m.newJob.addFiles).click();
			await priced(page, m);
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
	},
	'store/08-new-job': {
		at: 'view=new',
		async arrange(page, m) {
			await button(page.getByRole('main'), m.newJob.addFiles).click();
			await priced(page, m);
		}
	},
	'guide/sample-first': {
		at: 'view=new&long',
		async arrange(page, m) {
			await button(page.getByRole('main'), m.newJob.addFiles).click();
			await priced(page, m);
		}
	},
	'guide/quick-decision-questions': {
		at: 'view=prompts',
		async arrange(page, m) {
			const main = page.getByRole('main');
			await main.getByRole('tab', { name: m.questions.tab }).click();
			await main.getByRole('list').getByRole('button').first().click();
			await main.getByLabel(m.questions.name, { exact: true }).waitFor();
		}
	},
	'guide/quick-decision-table': {
		at: 'view=jobs-decision',
		async arrange(page, m) {
			const looks = page.getByRole('radiogroup', { name: m.decisions.lookTitle });
			await looks.evaluate((choice) => choice.scrollIntoView({ block: 'start' }));
		}
	},
	'guide/quick-decision-sort': {
		at: 'view=jobs-decision&decisionProject',
		window: [1280, 800],
		arrange: sortedPages
	},
	'guide/quick-decision-several': {
		at: 'view=jobs-decision&decisionProject',
		window: [1280, 960],
		async arrange(page, m) {
			await sortedPages(page, m);
			await button(page.getByRole('main'), m.decisions.anotherQuestion).click();
			await page.getByRole('main').getByText(m.decisions.valueNumbered(2, '')).first().waitFor();
		}
	},
	'guide/empty-project': {
		at: 'view=projects',
		async arrange(page, m, language) {
			const main = page.getByRole('main');
			await button(main, m.projects.newProject).click();
			const [name, description] = {
				en: ['Letters from Kayes', 'Letters sent from Kayes to families in Bamako, 1912–1934.'],
				fr: ['Lettres de Kayes', 'Lettres envoyées de Kayes à des familles de Bamako, 1912-1934.']
			}[language];
			await main.getByRole('textbox', { name: m.projects.name }).fill(name);
			await main.getByRole('textbox', { name: m.projects.description }).fill(description);
			await button(main, m.projects.create).click();
		}
	},
	'guide/library': {
		at: 'view=project&originals-found',
		async arrange(page, m) {
			const main = page.getByRole('main');
			await button(main, m.projects.addMenu).click();
			await page.getByRole('menuitem', { name: m.library.open }).click();
			const dialog = page.getByRole('dialog');
			await dialog
				.getByRole('textbox', { name: m.library.addressLabel })
				.fill('https://iiif.example.org/register-1904/manifest.json');
			await button(dialog, m.library.read).click();
			await dialog.locator('img').first().waitFor();
		}
	},
	'guide/project-file': {
		at: 'view=project&originals-found',
		async arrange(page, m) {
			await button(page.getByRole('main'), m.projects.projectMenu).click();
			await page.getByRole('menuitem', { name: m.projectFile.save }).click();
		}
	},
	'guide/screening-dialog': {
		at: 'view=project&docs=12&originals-found',
		async arrange(page, m, language) {
			const main = page.getByRole('main');
			await main.getByRole('checkbox', { name: m.projects.selectAll }).check();
			await button(main.getByRole('toolbar'), m.projects.moreActions).click();
			await page.getByRole('menuitem', { name: m.screening.action }).click();
			await page.getByRole('textbox', { name: m.screening.question }).fill(
				{
					en: 'How did Catholic and Muslim associations deal with the colonial administration?',
					fr: 'Quels rapports les associations catholiques et musulmanes avaient-elles avec l’administration coloniale ?'
				}[language]
			);
		}
	},
	'guide/reviewed-selection': {
		at: 'view=project&docs=12&reviewed',
		async arrange(page, m) {
			const main = page.getByRole('main');
			await button(main, m.handoff.tab).click();
			const pipeline = main.getByRole('combobox', { name: m.handoff.pipeline });
			await pipeline.selectOption({ index: 2 });
			await main.locator('[data-group="reads"] summary').click();
		}
	},
	'guide/comparison-table': {
		at: 'view=matrix&literature',
		window: [1280, 960],
		// An answer opened with its passage, under the settings of the table.
		async arrange(page, m) {
			const main = page.getByRole('main');
			await main.getByRole('combobox', { name: m.projects.sortBy }).selectOption('year');
			// The rows come in their new order a moment later, the earliest of these first.
			const row = main.locator('tr[data-row]').first();
			await row.filter({ hasText: 'Fall 2012' }).waitFor();
			await row.locator('button[data-opens*="central_argument"]').click();
			await page.locator('#comparison-opened').waitFor();
		}
	},
	'guide/models': { at: 'view=models' },
	'guide/translation': {
		at: 'view=review-translation',
		// A number changed, marked in both texts under the passages to read again.
		arrange: (page) => page.getByRole('main').getByRole('button', { name: /1957/ }).click()
	},
	'guide/references-pages': {
		at: 'view=new&publications',
		// The pages of each publication's bibliography, beside its name.
		async arrange(page, m) {
			const main = page.getByRole('main');
			await button(main, m.newJob.addFiles).click();
			await main.getByRole('button', { name: m.task.references }).click();
			const offer = main.getByRole('region', { name: m.newJob.bibliographies.title });
			await offer.getByRole('button').first().click();
			await offer.getByRole('button', { name: m.newJob.bibliographies.every }).waitFor();
		}
	},
	'guide/references': {
		at: 'view=review-references',
		window: [1280, 800],
		// The first reference to check, its reason beside it.
		async arrange(page) {
			await page.locator('[data-ref]').first().waitFor();
			await page.keyboard.press('f');
			await page.waitForTimeout(600);
		}
	},
	'guide/dictionary': {
		at: 'view=project',
		async arrange(page, m) {
			const main = page.getByRole('main');
			await button(main, m.dictionary.title).click();
			await button(main, m.dictionary.proposals.ask).click();
			await button(page, m.dictionary.proposals.start).click();
			await button(main, m.dictionary.proposals.forget).waitFor();
		}
	},
	'guide/reused-passages': {
		at: 'view=search&docs=8',
		window: [1280, 935],
		// A bulletin and the newspaper that printed it, and what was said of it.
		async arrange(page, m) {
			const main = page.getByRole('main');
			await button(main, m.meaning.kinds.reuse).click();
			await main.getByRole('searchbox', { name: m.reuse.document }).fill('bulletin');
			await page.keyboard.press('Enter');
			await button(main, m.reuse.verdicts.likely_reuse).click();
			await page.evaluate(() => document.activeElement?.blur());
		}
	},
	'guide/map': {
		at: 'view=map&docs=12&meaning=ready',
		async arrange(page, m) {
			const main = page.getByRole('main');
			await main.getByRole('combobox', { name: m.meaning.map.groupBy }).selectOption('collection');
			await main
				.getByRole('region', { name: m.meaning.map.documents })
				.getByRole('button')
				.first()
				.click();
		}
	},
	'guide/themes': {
		at: 'view=project',
		arrange: (page, m) => button(page.getByRole('main'), m.themes.tab).click()
	}
};

const { values } = parseArgs({ options: { scene: { type: 'string' } } });
const wanted = values.scene ?? '';
const scenes = Object.keys(SCENES).filter(
	(name) => !wanted || name === wanted || name.startsWith(`${wanted}/`)
);
if (scenes.length === 0) {
	console.error(`No scene “${wanted}”: ${Object.keys(SCENES).join(', ')}.`);
	process.exit(1);
}

const server = await createServer({ root: repo, logLevel: 'warn', server: { port: 5199 } });
await server.listen();
const address = server.resolvedUrls.local[0];
const words = async (language) =>
	(await server.ssrLoadModule(join(repo, `src/lib/i18n/${language}/index.ts`)))[language];
const catalogs = { en: await words('en'), fr: await words('fr') };

const browser = await chromium.launch();

async function take(scene, language, theme) {
	const [kind, name] = scene.split('/');
	const { scale, file, ...rest } = KINDS[kind];
	const { at, window: size = rest.window, arrange, clip } = SCENES[scene];
	const context = await browser.newContext({
		viewport: { width: size[0], height: size[1] },
		deviceScaleFactor: scale,
		locale: language === 'fr' ? 'fr-FR' : 'en-US',
		timezoneId: 'UTC',
		colorScheme: theme,
		reducedMotion: 'reduce'
	});
	// The guide's window has its sidebar folded, for the work to have the width.
	if (rest.window)
		await context.addInitScript(() => localStorage.setItem('kalamu.sidebar.collapsed', '1'));
	const page = await context.newPage();
	await page.clock.setFixedTime(TAKEN);
	await page.goto(`${address}?mock&idle&${at}&lang=${language}&names=${language}`, {
		waitUntil: 'networkidle'
	});
	await arrange?.(page, catalogs[language], language);
	// Off every control, and past the last fade.
	await page.mouse.move(2, 2);
	await page.waitForTimeout(700);
	const picture = sharp(await page.screenshot({ clip: await clip?.(page) }));
	const path = file(name, language, theme);
	await (
		path.endsWith('.webp')
			? picture.webp({ quality: 88, smartSubsample: true })
			: picture.png({ compressionLevel: 9 })
	).toFile(join(repo, path));
	console.log(path);
	await context.close();
}

try {
	for (const scene of scenes) {
		const { themes } = KINDS[scene.split('/')[0]];
		await Promise.all(
			['en', 'fr'].flatMap((language) => themes.map((theme) => take(scene, language, theme)))
		);
	}
} finally {
	await browser.close();
	await server.close();
}
