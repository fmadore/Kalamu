// The app timed on this computer: its start, on an empty data folder, on one holding a long
// job and on one holding offline models too, when it is told where some are; its screens while
// that job runs; and a long document's review, page after page. The provider is the stand-in,
// which answers at once, so what is timed is Kalamu. The figures are printed as a table to keep
// in a decision entry (#551).

import { cpus, totalmem } from 'node:os';
import {
	copyFileSync,
	linkSync,
	mkdirSync,
	readFileSync,
	readdirSync,
	statSync,
	writeFileSync
} from 'node:fs';
import { join } from 'node:path';
import { test } from '@playwright/test';
import type { ScenePage } from '../e2e-store/page';
import { open } from '../e2e-store/window';
import { StandIn, folders } from './app';

const repo = join(import.meta.dirname, '..');
/** The document's pages, each the sample's scan: `KALAMU_TIME_PAGES`, else 100. */
const PAGES = Number(process.env.KALAMU_TIME_PAGES ?? 100);
/** A data folder whose offline models the app is also started with. */
const MODELS = process.env.KALAMU_TIME_MODELS;
/** How often a screen is opened, and how many pages are turned. */
const TIMES = 10;
const DOCUMENT = 'long-document.pdf';
/** The page's picture in the review. */
const SCAN = 'main .page-sheet canvas';

/** A PDF of `pages` pages showing one JPEG, held once in the file. */
function scans(jpeg: Buffer, pages: number): Buffer {
	const [width, height] = jpegSize(jpeg);
	const parts: Buffer[] = [];
	const offsets: number[] = [];
	let length = 0;
	const add = (piece: Buffer | string) => {
		const bytes = Buffer.from(piece as string);
		parts.push(bytes);
		length += bytes.length;
	};
	const object = (id: number, dictionary: string, stream?: Buffer) => {
		offsets[id] = length;
		add(`${id} 0 obj\n${dictionary}\n`);
		if (stream) {
			add('stream\n');
			add(stream);
			add('\nendstream\n');
		}
		add('endobj\n');
	};
	const page = (n: number) => 5 + n;
	add('%PDF-1.4\n');
	object(1, '<< /Type /Catalog /Pages 2 0 R >>');
	const kids = Array.from({ length: pages }, (_, n) => `${page(n)} 0 R`).join(' ');
	object(2, `<< /Type /Pages /Count ${pages} /Kids [${kids}] >>`);
	object(
		3,
		`<< /Type /XObject /Subtype /Image /Width ${width} /Height ${height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length ${jpeg.length} >>`,
		jpeg
	);
	const drawn = Buffer.from('q 595 0 0 842 0 0 cm /Scan Do Q');
	object(4, `<< /Length ${drawn.length} >>`, drawn);
	for (let n = 0; n < pages; n++) {
		object(
			page(n),
			'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R /Resources << /XObject << /Scan 3 0 R >> >> >>'
		);
	}
	const table = length;
	add(`xref\n0 ${offsets.length}\n0000000000 65535 f \n`);
	for (const offset of offsets.slice(1)) add(`${String(offset).padStart(10, '0')} 00000 n \n`);
	add(`trailer\n<< /Size ${offsets.length} /Root 1 0 R >>\nstartxref\n${table}\n%%EOF\n`);
	return Buffer.concat(parts);
}

/** A JPEG's width and height, from its frame header. */
function jpegSize(jpeg: Buffer): [number, number] {
	let at = 2;
	while (at < jpeg.length) {
		const marker = jpeg[at + 1] ?? 0;
		if (marker >= 0xc0 && marker <= 0xc3)
			return [jpeg.readUInt16BE(at + 7), jpeg.readUInt16BE(at + 5)];
		at += 2 + jpeg.readUInt16BE(at + 2);
	}
	throw new Error('no frame header in the JPEG');
}

/** Clicks the first button named `click` inside `within`, and waits, in the page itself, until what
 *  `shown` finds has changed and a frame has drawn it: the milliseconds between the two, without
 *  the driver's own delays. A text has changed when it reads otherwise; a page's canvas, when a
 *  mark left on it before the click is gone and a picture is there, since every page is the same
 *  scan. */
function timed(page: ScenePage, within: string, click: string, shown: string): Promise<number> {
	return page.locator('body').evaluate(
		async (_, ask) => {
			const drawn = () => new Promise((done) => requestAnimationFrame(done));
			const state = (): string | null => {
				const found = document.querySelector<HTMLElement>(ask.shown);
				if (!found || found.getClientRects().length === 0) return null;
				if (!(found instanceof HTMLCanvasElement)) return found.innerText;
				const [red, green, , opaque] = found.getContext('2d')?.getImageData(3, 3, 1, 1).data ?? [];
				return !opaque || (red === 255 && green === 0) ? null : 'drawn';
			};
			const old = document.querySelector(ask.shown);
			if (old instanceof HTMLCanvasElement) {
				const pen = old.getContext('2d');
				if (pen) pen.fillStyle = '#f00';
				pen?.resetTransform();
				pen?.fillRect(0, 0, 8, 8);
			}
			const before = state();
			const named = (b: HTMLElement) =>
				(b.getAttribute('aria-label') ?? b.innerText).trim().startsWith(ask.click);
			const button = [...document.querySelectorAll<HTMLElement>(`${ask.within} button`)].find(
				named
			);
			if (!button) throw new Error(`no button named ${ask.click}`);
			const started = performance.now();
			button.click();
			for (;;) {
				await drawn();
				const now = state();
				if (now !== null && now !== before) break;
				if (performance.now() - started > 20_000)
					throw new Error(`${ask.click}: nothing new shown`);
			}
			await drawn();
			return performance.now() - started;
		},
		{ within, click, shown }
	);
}

/** Gives the data folder `data` the offline models of `from`, and says what they weigh. A model is
 *  the same file under a second name, which needs the same disk and leaves the original as it is;
 *  the records beside it, which Kalamu rewrites, are copies. */
function lendModels(from: string, data: string): string {
	let bytes = 0;
	for (const folder of readdirSync(from).filter((name) => name.endsWith('-models'))) {
		mkdirSync(join(data, folder), { recursive: true });
		for (const file of readdirSync(join(from, folder), { withFileTypes: true })) {
			if (!file.isFile()) continue;
			const [there, here] = [join(from, folder, file.name), join(data, folder, file.name)];
			if (file.name.endsWith('.json')) copyFileSync(there, here);
			else linkSync(there, here);
			bytes += statSync(here).size;
		}
	}
	if (bytes === 0) throw new Error(`no offline model in ${from}`);
	return `${(bytes / 1e9).toFixed(1)} GB of offline models`;
}

const middle = (values: number[]) => values.toSorted((a, b) => a - b)[values.length >> 1] ?? NaN;

test('the app’s start, its screens during a long job, a long document’s pages', async () => {
	const dirs = folders([]);
	const standIn = await StandIn.start();
	const rows: [string, string][] = [];
	const say = (what: string, values: number[]) => {
		const [low, high] = [Math.min(...values), Math.max(...values)].map(Math.round);
		const range = values.length > 1 ? ` (${low} to ${high})` : '';
		rows.push([what, `${Math.round(middle(values))} ms${range}`]);
	};
	const scan = readFileSync(join(repo, 'samples', 'bulletin-page.jpg'));
	writeFileSync(join(dirs.work, DOCUMENT), scans(scan, PAGES));
	let app = await open(dirs, standIn);
	try {
		say('Start, an empty data folder', [app.openedAfter]);
		// The first start makes the database and the webview's own folder.
		await app.quit();
		app = await open(dirs, standIn);
		say('Start, the second time', [app.openedAfter]);

		const page = app.page as ScenePage;
		await page.getByRole('button', { name: /^New job/ }).click();
		await page.getByRole('button', { name: /^Extract text/ }).click();
		app.answerDialogs([join(dirs.work, DOCUMENT)]);
		await page.getByRole('button', { name: 'Add files' }).click();
		await page.getByRole('button', { name: `Remove ${DOCUMENT}` }).innerText();
		// Slow enough that the job outlasts the screens timed beside it.
		await standIn.delay(400);
		await page
			.getByRole('complementary')
			.getByRole('button', { name: /^Start/ })
			.click();
		await page.getByRole('main').getByRole('button', { name: 'Pause' }).innerText();
		const screens = ['Settings', 'Projects', 'Prompts', DOCUMENT];
		const during = new Map<string, number[]>(screens.map((name) => [name, []]));
		for (let i = 0; i < TIMES; i++) {
			for (const name of screens) {
				during.get(name)?.push(await timed(page, 'nav.side', name, 'main h1'));
			}
		}
		for (const name of screens) {
			const what = name === DOCUMENT ? 'The job’s own page' : name;
			say(`${what}, while the job runs`, during.get(name) ?? []);
		}
		await standIn.delay(0);
		const done = page.getByRole('main').getByText('Done', { exact: true });
		for (let i = 0; !(await done.isVisible()); i++) {
			if (i > 600) throw new Error('the job did not end within ten minutes');
			await new Promise((r) => setTimeout(r, 1000));
		}

		say('The review opened', [await timed(page, 'main', 'Review', SCAN)]);
		const turned: number[] = [];
		for (let i = 0; i < TIMES; i++) {
			turned.push(await timed(page, 'main', 'Next', SCAN));
			await new Promise((r) => setTimeout(r, 300));
		}
		say('The next page', turned);
		await app.quit();
		app = await open(dirs, standIn);
		say(`Start, with a job of ${PAGES} pages`, [app.openedAfter]);
		if (MODELS) {
			await app.quit();
			const models = lendModels(MODELS, dirs.data);
			app = await open(dirs, standIn);
			say(`Start, with ${models} too`, [app.openedAfter]);
			await timed(app.page as ScenePage, 'nav.side', 'Settings', 'main h1');
			say('Settings › Offline models opened', [
				await timed(app.page as ScenePage, 'main', 'Offline models', '#settings-panel')
			]);
		}
	} finally {
		await app.kill();
		await standIn.stop();
	}
	const machine = `${process.platform} ${process.arch}, ${cpus()[0]?.model.trim()}, ${Math.round(totalmem() / 2 ** 30)} GB`;
	const table = ['| Timed | Median |', '| --- | --- |', ...rows.map(([a, b]) => `| ${a} | ${b} |`)];
	console.log(
		`\n${machine}, ${PAGES} pages, ${new Date().toISOString().slice(0, 10)}\n\n${table.join('\n')}\n`
	);
});
