// The stores' ten screenshots (docs/store-listing.md, *Screenshots*), in English, French and German:
//
//   npm run screenshots:store                          every scene, in all languages
//   npm run screenshots:store -- --lang de --scene 1,8 some of them
//   npm run screenshots:store -- --keep                the drafts, once read, into docs/store/
//
// Taken on Windows for the Microsoft Store and on a Mac for the Mac App Store, from the test build
// (docs/development.md, *The store's screenshots*; on a Mac, scripts/app-driven/build-store-app.sh
// makes it), opened on a copy of the demo data folder (--library, or KALAMU_STORE_LIBRARY); scene 8 adds the folder
// of the nine issues (--issues, or KALAMU_STORE_ISSUES). No model is asked and nothing is spent.
// The drafts, each image with the words it shows beside it, go to test-results/, which git
// ignores: they are read before they are kept.

import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, statSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join, relative, resolve } from 'node:path';
import { parseArgs } from 'node:util';

const repo = resolve(import.meta.dirname, '..');
const LANGUAGES = ['en', 'fr', 'de'];
/** The files' names in the listing's order; `e2e-store/scenes.ts` says how each is reached. */
const SCENES = [
	'01-comparison',
	'02-project',
	'03-handwriting',
	'04-workflow',
	'05-search',
	'06-transcript',
	'07-screening',
	'08-new-job',
	'09-contents',
	'10-offline'
];
/** What each store's pictures are taken on, and the window's sizes, the first that fits being
 *  taken: pixels on Windows; points on a Mac, whose Retina screens give twice as many pixels.
 *  App Store Connect takes these two and their doubles. */
const SYSTEMS = {
	win32: { folder: 'windows', sizes: '1920x1080' },
	darwin: { folder: 'macos', sizes: '1440x900,1280x800' }
};

function stop(message) {
	console.error(message);
	process.exit(1);
}

const system = SYSTEMS[process.platform];
if (!system) stop('The stores’ screenshots are taken on Windows and on a Mac.');
// Beside Playwright's own `test-results/store`, which each run empties.
const drafts = join(repo, 'test-results', 'store-screenshots', system.folder);
const kept = join(repo, 'docs', 'store', 'screenshots', system.folder);

function options() {
	try {
		return parseArgs({
			options: {
				lang: { type: 'string' },
				scene: { type: 'string' },
				library: { type: 'string', default: process.env.KALAMU_STORE_LIBRARY },
				issues: { type: 'string', default: process.env.KALAMU_STORE_ISSUES },
				keep: { type: 'boolean', default: false }
			}
		}).values;
	} catch (e) {
		return stop(e.message);
	}
}

/** What a comma-separated option names among `all`; all of them when it is left out. */
function chosen(given, all, find, what) {
	if (given === undefined) return all;
	return given.split(',').map((one) => {
		const found = all.find((item) => find(item, one.trim()));
		return found ?? stop(`no ${what} “${one}”: ${all.join(', ')}`);
	});
}

function folder(path, name, what) {
	if (!path) stop(`--${name} is missing: ${what} (docs/store-listing.md, *Screenshots*)`);
	const full = resolve(path);
	if (!existsSync(full) || !statSync(full).isDirectory()) stop(`${full} is not a folder: ${what}`);
	return full;
}

const { lang, scene, library, issues, keep } = options();
const languages = chosen(lang, LANGUAGES, (l, one) => l === one, 'language');
const scenes = chosen(
	scene,
	SCENES,
	(s, one) => s === one || Number(s.slice(0, 2)) === Number(one),
	'scene'
);

if (keep) {
	const images = languages
		.flatMap((l) => scenes.map((s) => join(l, `${s}.png`)))
		.filter((image) => existsSync(join(drafts, image)));
	if (images.length === 0) stop(`no draft to keep in ${drafts}`);
	for (const image of images) {
		mkdirSync(dirname(join(kept, image)), { recursive: true });
		copyFileSync(join(drafts, image), join(kept, image));
		console.log(`kept ${relative(repo, join(kept, image))}`);
	}
	process.exit(0);
}

const env = {
	...process.env,
	KALAMU_STORE_LIBRARY: folder(library, 'library', 'the demo data folder'),
	KALAMU_STORE_ISSUES: scenes.includes('08-new-job')
		? folder(issues, 'issues', 'the folder of the nine issues, for scene 8')
		: '',
	KALAMU_STORE_LANGUAGES: languages.join(','),
	KALAMU_STORE_SCENES: scenes.join(','),
	KALAMU_STORE_DRAFTS: drafts,
	KALAMU_STORE_SIZES: system.sizes
};
const playwright = join(
	dirname(createRequire(import.meta.url).resolve('@playwright/test/package.json')),
	'cli.js'
);
const { status } = spawnSync(
	process.execPath,
	[playwright, 'test', '-c', 'playwright.store.config.ts'],
	{ cwd: repo, env, stdio: 'inherit' }
);
console.log(
	`\nDrafts in ${relative(repo, drafts)}: open each at full size and read it word by word (the .txt beside it holds the interface’s words, not a scan’s), then keep them with\n  npm run screenshots:store -- --keep`
);
process.exit(status ?? 1);
