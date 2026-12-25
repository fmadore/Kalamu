// The test build of the app driven against the stand-in provider, flow by flow, as a researcher
// goes: what the Windows test pass did by hand on an installed copy and CI can now do on every
// change to the shell or the engine (docs/windows-test-pass.md marks each step it covers).
// Elements are found by their accessible names, as in e2e/.

import { copyFileSync, readFileSync, writeFileSync } from 'node:fs';
import { userInfo } from 'node:os';
import { join } from 'node:path';
import { expect, test, type Page } from '@playwright/test';
import { App, StandIn, folders, unzipped, written, type Folders } from './app';

let standIn: StandIn;
let app: App | undefined;

test.beforeEach(async () => {
	standIn = await StandIn.start();
});

test.afterEach(async () => {
	await app?.kill();
	app = undefined;
	await standIn.stop();
});

async function launch(dirs: Folders): Promise<Page> {
	app = await App.launch(dirs, standIn);
	return app.page;
}

/** Quits the app as *Quit now* does, checking that it ends cleanly. */
async function quit(): Promise<void> {
	expect(await app?.quit()).toBe(0);
	app = undefined;
}

/** New job → Extract text with `files`, the model each provider proposes first (Gemini),
 *  started. */
async function startExtraction(page: Page, dirs: Folders, files: string[]): Promise<void> {
	await page.getByRole('button', { name: /^New job/ }).click();
	await page.getByRole('button', { name: /^Extract text/ }).click();
	app?.answerDialogs(files.map((f) => join(dirs.work, f)));
	await page.getByRole('button', { name: 'Add files' }).click();
	for (const f of files) {
		await expect(page.getByRole('button', { name: `Remove ${f}` })).toBeVisible();
	}
	await expect(page.getByRole('combobox', { name: 'Provider' })).toHaveValue(/gemini/i);
	await page
		.getByRole('complementary')
		.getByRole('button', { name: /^Start/ })
		.click();
}

/** The job's page, once it says the job is done. */
async function done(page: Page, job: string, timeout = 60_000): Promise<void> {
	const main = page.getByRole('main');
	await expect(main.getByRole('heading', { level: 1, name: job })).toBeVisible();
	await expect(main.getByText('Done', { exact: true })).toBeVisible({ timeout });
}

test('with no key and nothing downloaded, the app opens on its welcome', async () => {
	app = await App.launch(folders([]));
	const main = app.page.getByRole('main');
	await expect(main.getByRole('region', { name: 'Welcome to Kalamu' })).toBeVisible();

	// New job says why nothing can start, and leads back to the welcome.
	await app.page.getByRole('button', { name: /^New job/ }).click();
	const why = main.getByText('Nothing can run yet: add an API key or download an offline model');
	await expect(why).toBeVisible();
	await why.getByRole('button', { name: 'Settings' }).click();
	await expect(main.getByRole('region', { name: 'Welcome to Kalamu' })).toBeVisible();
	await quit();
});

test('a job from New job to its exported files', async () => {
	const dirs = folders(['daily-nebraskan-1911-issue.pdf']);
	const page = await launch(dirs);

	await startExtraction(page, dirs, ['daily-nebraskan-1911-issue.pdf']);
	await done(page, 'daily-nebraskan-1911-issue.pdf');
	const main = page.getByRole('main');
	await expect(main.getByText('4 of 4 pieces')).toBeVisible();

	// The four pages read once each, by the stand-in, and the text written beside the source in
	// the formats New job ticks by default, with its provenance.
	expect(await standIn.pagesAsked(), JSON.stringify(await standIn.log())).toBe(4);
	const files = [
		'daily-nebraskan-1911-issue.docx',
		'daily-nebraskan-1911-issue.json',
		'daily-nebraskan-1911-issue.provenance.json',
		'daily-nebraskan-1911-issue.txt'
	];
	await expect
		.poll(() => written(dirs.work, 'daily-nebraskan-1911-issue.'))
		.toEqual(expect.arrayContaining(files));
	const written_ = page.getByRole('region', { name: /^Written/ });
	for (const f of files) {
		await expect(written_.getByRole('button', { name: f, exact: true })).toBeVisible();
	}
	const text = readFileSync(join(dirs.work, 'daily-nebraskan-1911-issue.txt'), 'utf8');
	expect(text).toContain('Bamako, le 3 mai 1957');
	const provenance = readFileSync(
		join(dirs.work, 'daily-nebraskan-1911-issue.provenance.json'),
		'utf8'
	);
	expect(provenance).toContain('gemini');
	expect(provenance).not.toContain('stand-in-key');
	await quit();
});

/** Opens the job named `job` from the sidebar. */
async function openJob(page: Page, job: string): Promise<void> {
	await page
		.getByRole('navigation', { name: 'Jobs' })
		.getByRole('button', { name: new RegExp(`^${job.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}`) })
		.click();
}

test('a correction saved is found after a restart, and written to the files', async () => {
	const dirs = folders(['bulletin-page.jpg']);
	let page = await launch(dirs);
	await startExtraction(page, dirs, ['bulletin-page.jpg']);
	await done(page, 'bulletin-page.jpg');

	await page.getByRole('button', { name: 'Review', exact: true }).click();
	await page.getByRole('button', { name: 'Correct', exact: true }).click();
	const editor = page.getByRole('textbox', { name: /^Correct / });
	await editor.fill('Bamako, le 4 mai 1957\nMonsieur le Gouverneur,');
	await page.getByRole('button', { name: /^Save correction/ }).click();
	const reading = page.getByRole('region', { name: 'Reading text' });
	await expect(reading).toContainText('le 4 mai 1957');
	await quit();
	// The files a correction left out of date are written by the time the app has ended.
	const text = () => readFileSync(join(dirs.work, 'bulletin-page.txt'), 'utf8');
	expect(text()).toContain('le 4 mai 1957');

	page = await launch(dirs);
	await openJob(page, 'bulletin-page.jpg');
	await done(page, 'bulletin-page.jpg');
	await page.getByRole('button', { name: 'Review', exact: true }).click();
	await expect(page.getByRole('region', { name: 'Reading text' })).toContainText('le 4 mai 1957');
	// Nothing was asked of the provider again.
	expect(await standIn.pagesAsked(), JSON.stringify(await standIn.log())).toBe(1);
	await quit();
});

test('a paused job, the app quit and opened again, resumes without reading a page twice', async () => {
	const dirs = folders(['daily-nebraskan-1911-issue.pdf']);
	let page = await launch(dirs);
	// Each page's answer takes a while, so the job can be paused part way.
	await standIn.delay(5_000);
	await startExtraction(page, dirs, ['daily-nebraskan-1911-issue.pdf']);
	const main = page.getByRole('main');
	const job = (state: string) =>
		page
			.getByRole('navigation', { name: 'Jobs' })
			.getByRole('button', { name: new RegExp(`^daily-nebraskan-1911-issue\\.pdf ${state}`) });
	await expect(job('Running · [1-3] of 4 pieces')).toBeVisible({ timeout: 30_000 });
	await main.getByRole('button', { name: 'Pause', exact: true }).click();
	// The page already sent is stored, then the job waits.
	await expect(job('Paused')).toBeVisible({ timeout: 30_000 });
	const before = await standIn.pagesAsked();
	expect(before, JSON.stringify(await standIn.log())).toBeLessThan(4);
	await quit();

	await standIn.delay(0);
	page = await launch(dirs);
	const sidebar = page.getByRole('navigation', { name: 'Jobs' });
	await sidebar
		.getByRole('region', { name: /^To resume/ })
		.getByRole('button', { name: 'Resume “daily-nebraskan-1911-issue.pdf”' })
		.click();
	await openJob(page, 'daily-nebraskan-1911-issue.pdf');
	await done(page, 'daily-nebraskan-1911-issue.pdf');
	await expect(page.getByRole('main').getByText('4 of 4 pieces')).toBeVisible();
	// Each page read once in all: none read before the pause was sent again.
	expect(await standIn.pagesAsked(), JSON.stringify(await standIn.log())).toBe(4);
	await expect
		.poll(() => written(dirs.work, 'daily-nebraskan-1911-issue.'))
		.toContain('daily-nebraskan-1911-issue.txt');
	await quit();
});

test('a batch sent in the cheaper mode is collected after a restart', async () => {
	const dirs = folders(['daily-nebraskan-1911-issue.pdf']);
	let page = await launch(dirs);
	await page.getByRole('button', { name: /^Extract text/ }).click();
	app?.answerDialogs([join(dirs.work, 'daily-nebraskan-1911-issue.pdf')]);
	await page.getByRole('button', { name: 'Add files' }).click();
	await page.getByText('Speed and batching', { exact: true }).click();
	await page.getByRole('radio', { name: /^Cheaper/ }).check();
	await page
		.getByRole('complementary')
		.getByRole('button', { name: /^Start/ })
		.click();
	const main = page.getByRole('main');
	await expect(main.getByText(/with the provider’s batch service/)).toBeVisible({
		timeout: 30_000
	});
	await quit();

	// The provider answers while the app is closed.
	await standIn.releaseBatches();
	page = await launch(dirs);
	await openJob(page, 'daily-nebraskan-1911-issue.pdf');
	// Collected at launch; the job ends at the collection's next turn, a minute later at most.
	await done(page, 'daily-nebraskan-1911-issue.pdf', 120_000);
	await expect
		.poll(() => written(dirs.work, 'daily-nebraskan-1911-issue.'))
		.toContain('daily-nebraskan-1911-issue.txt');
	const log = await standIn.log();
	// One batch made, its pages never sent one by one.
	expect(log.filter((r) => r.path.endsWith(':batchGenerateContent'))).toHaveLength(1);
	expect(
		log.filter(
			(r) => r.path.endsWith(':streamGenerateContent') || r.path.endsWith(':generateContent')
		)
	).toHaveLength(0);
	await quit();
});

/** *Projects* → *New project*, named `name`, created and shown. */
async function newProject(page: Page, name: string): Promise<void> {
	const sidebar = page.getByRole('navigation', { name: 'Jobs' });
	await sidebar.getByRole('button', { name: 'Projects', exact: true }).click();
	await page.getByRole('button', { name: 'New project' }).click();
	const form = page.getByRole('form', { name: 'New project' });
	await form.getByRole('textbox', { name: 'Name' }).fill(name);
	await form.getByRole('button', { name: 'Create' }).click();
	await expect(page.getByRole('main').getByRole('heading', { level: 1, name })).toBeVisible();
}

/** The newest job, which read `file`, added to the project shown. */
async function addNewestJob(page: Page, file: string): Promise<void> {
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Add', exact: true }).click();
	await page.getByRole('menuitem', { name: 'Add an existing job' }).click();
	const attach = page.getByRole('dialog', { name: 'Add an existing job' });
	await attach.getByRole('combobox', { name: 'Job' }).selectOption({ index: 1 });
	await expect(attach.getByRole('combobox', { name: file })).toBeVisible();
	await attach.getByRole('button', { name: 'Add', exact: true }).click();
	await expect(main.getByRole('button', { name: /^All documents 1/ })).toBeVisible();
}

test('a project saved to a file is opened again as a project of its own', async () => {
	const dirs = folders(['bulletin-page.jpg']);
	const page = await launch(dirs);
	await startExtraction(page, dirs, ['bulletin-page.jpg']);
	await done(page, 'bulletin-page.jpg');

	const sidebar = page.getByRole('navigation', { name: 'Jobs' });
	await newProject(page, 'Bulletins');
	const main = page.getByRole('main');
	// Empty, it says what to do first, and its sections what will come there (the pass's A9).
	await expect(main.getByRole('region', { name: 'Start by adding your documents' })).toBeVisible();
	const sections = main.getByRole('navigation', { name: 'Collections' });
	await sections.getByRole('button', { name: 'Search' }).click();
	await expect(main).toContainText('Nothing has been read in this project yet.');
	await sections.getByRole('button', { name: 'To check' }).click();
	await expect(main).toContainText('Nothing has been read here yet. Once a job has read');
	await sections.getByRole('button', { name: /^All documents/ }).click();
	await addNewestJob(page, 'bulletin-page.jpg');

	const file = join(dirs.work, 'Bulletins.kalamu');
	await main.getByRole('button', { name: 'Project', exact: true }).click();
	await page.getByRole('menuitem', { name: 'Save to a file…' }).click();
	const save = page.getByRole('dialog', { name: 'Save this project to a file' });
	app?.answerDialogs(file);
	await save.getByRole('button', { name: 'Save…' }).click();
	await expect.poll(() => written(dirs.work, 'Bulletins.kalamu')).toEqual(['Bulletins.kalamu']);
	await save.getByRole('button', { name: 'Close', exact: true }).click();

	// Checked without being opened, then a copy with a few bytes changed (the pass's G11).
	await sidebar.getByRole('button', { name: 'Projects', exact: true }).click();
	const projects = page.getByRole('list', { name: 'Projects' });
	const check = page.getByRole('dialog', { name: 'Check a project file' });
	app?.answerDialogs(file);
	await main.getByRole('button', { name: 'Check a project file…' }).click();
	await expect(check).toContainText('This file is whole: everything in it can be opened.');
	// The document whose file did not travel with it, by its title.
	await expect(check).toContainText('bulletin-page');
	await check.getByRole('button', { name: 'Close', exact: true }).click();
	const bytes = readFileSync(file);
	// The head of each of its database's pages but the first, which names the file's kind.
	for (let at = 4096; at + 64 <= bytes.length; at += 4096) bytes.fill(0x5a, at, at + 64);
	const altered = join(dirs.work, 'altered.kalamu');
	writeFileSync(altered, bytes);
	app?.answerDialogs(altered);
	await main.getByRole('button', { name: 'Check a project file…' }).click();
	await expect(check).toContainText(/damaged/);
	await expect(check).not.toContainText('This file is whole');
	await check.getByRole('button', { name: 'Close', exact: true }).click();
	await expect(projects.getByRole('button', { name: /^Bulletins/ })).toHaveCount(1);

	app?.answerDialogs(file);
	await main.getByRole('button', { name: 'Open a project file…' }).click();
	// Opened beside the first, under a name of its own.
	await expect(
		page.getByText(/^“Bulletins \(.+\)” is open, with 1 document and 1 job\./)
	).toBeVisible();
	await expect(projects.getByRole('button', { name: /^Bulletins/ })).toHaveCount(2);
	await quit();
});

test('a job stopped at its ceiling stays paused after a restart, and pays no page twice', async () => {
	const dirs = folders(['daily-nebraskan-1911-issue.pdf']);
	let page = await launch(dirs);
	await page.getByRole('button', { name: /^New job/ }).click();
	await page.getByRole('button', { name: /^Extract text/ }).click();
	app?.answerDialogs([join(dirs.work, 'daily-nebraskan-1911-issue.pdf')]);
	await page.getByRole('button', { name: 'Add files' }).click();
	// The smallest ceiling, a cent, which one page now costs more than.
	await standIn.usage(10);
	await page.getByRole('textbox', { name: 'Stop at (USD)' }).fill('0.01');
	await page
		.getByRole('complementary')
		.getByRole('button', { name: /^Start/ })
		.click();
	const main = page.getByRole('main');
	const notice = /Paused by Kalamu: this job has cost .+, which reached its ceiling of/;
	await expect(main).toContainText(notice, { timeout: 60_000 });
	const before = await standIn.pagesAsked();
	expect(before, JSON.stringify(await standIn.log())).toBeLessThan(4);
	await quit();

	page = await launch(dirs);
	await openJob(page, 'daily-nebraskan-1911-issue.pdf');
	await expect(page.getByRole('main')).toContainText(notice);
	expect(await standIn.pagesAsked(), 'nothing sent while paused').toBe(before);
	// A ceiling under what was spent is refused where it is typed.
	await page.getByRole('textbox', { name: 'New ceiling (USD)' }).fill('0.01');
	await expect(page.getByRole('main')).toContainText('Set a ceiling above');
	await expect(page.getByRole('button', { name: 'Resume with this ceiling' })).toBeDisabled();
	await standIn.usage(1);
	await page.getByRole('button', { name: 'Resume without a ceiling' }).click();
	await done(page, 'daily-nebraskan-1911-issue.pdf');
	expect(await standIn.pagesAsked(), JSON.stringify(await standIn.log())).toBe(4);
	await quit();
});

test('a project kept on this computer sends nothing, from wherever its files are added', async () => {
	const dirs = folders(['bulletin-page.jpg']);
	const page = await launch(dirs);
	await startExtraction(page, dirs, ['bulletin-page.jpg']);
	await done(page, 'bulletin-page.jpg');
	const asked = await standIn.pagesAsked();

	await newProject(page, 'Kept');
	await addNewestJob(page, 'bulletin-page.jpg');
	const main = page.getByRole('main');
	// Its text is found by the project's search, marked where it is (the pass's B3).
	const sections = main.getByRole('navigation', { name: 'Collections' });
	await sections.getByRole('button', { name: 'Search' }).click();
	await main.getByRole('searchbox').first().fill('Gouverneur OR Omaha');
	await main.getByRole('search').getByRole('button', { name: 'Search', exact: true }).click();
	await expect(main.locator('mark', { hasText: 'Gouverneur' }).first()).toBeVisible();

	await main.getByRole('button', { name: 'Project', exact: true }).click();
	await page.getByRole('menuitem', { name: 'Keep on this computer' }).click();
	await expect(main).toContainText('Kept on this computer since');

	// The same page under another name, from New job rather than from the project.
	copyFileSync(join(dirs.work, 'bulletin-page.jpg'), join(dirs.work, 'renamed.jpg'));
	await page.getByRole('button', { name: /^New job/ }).click();
	await page.getByRole('button', { name: /^Extract text/ }).click();
	app?.answerDialogs([join(dirs.work, 'renamed.jpg')]);
	await page.getByRole('button', { name: 'Add files' }).click();
	await expect(main).toContainText('a project kept on this computer');
	await expect(
		page.getByRole('combobox', { name: 'Provider' }).locator('option', { hasText: /gemini/i })
	).toHaveCount(0);

	// Lifting the lock asks first, and a refusal leaves it.
	const sidebar = page.getByRole('navigation', { name: 'Jobs' });
	await sidebar.getByRole('button', { name: 'Projects', exact: true }).click();
	await main.getByRole('button', { name: /^Kept\b.*On this computer only/s }).click();
	const lift = async (answer: boolean) => {
		app?.answerDialogs(answer);
		await main.getByRole('button', { name: 'Project', exact: true }).click();
		await page.getByRole('menuitem', { name: 'Lift the lock' }).click();
		await expect.poll(() => app?.dialogsLeft()).toEqual([]);
	};
	await lift(false);
	await expect(main).toContainText('Kept on this computer since');
	await lift(true);
	await expect(main).not.toContainText('Kept on this computer since');
	expect(await standIn.pagesAsked(), JSON.stringify(await standIn.log())).toBe(asked);
	await quit();
});

test('the diagnostics file holds the logs and none of the researcher’s names or text', async () => {
	const dirs = folders(['bulletin-page.jpg']);
	const page = await launch(dirs);
	await startExtraction(page, dirs, ['bulletin-page.jpg']);
	await done(page, 'bulletin-page.jpg');

	const sidebar = page.getByRole('navigation', { name: 'Jobs' });
	await sidebar.getByRole('button', { name: 'Settings' }).click();
	const main = page.getByRole('main');
	await main.getByRole('tab', { name: 'About' }).click();
	await main.getByRole('button', { name: 'Save a diagnostics file…' }).click();
	const dialog = page.getByRole('dialog', { name: 'Save a diagnostics file' });
	const file = join(dirs.work, 'diagnostics.zip');
	app?.answerDialogs(file);
	await dialog.getByRole('button', { name: 'Save…' }).click();
	await expect(dialog).toContainText('Saved to');
	await quit();

	const held = unzipped(file);
	const names = Object.keys(held);
	expect(names).toContain('about.json');
	expect(names.some((n) => n.startsWith('logs/'))).toBe(true);
	expect(held['about.json']).toMatch(/windows/i);
	for (const [name, text] of Object.entries(held)) {
		expect(text.toLowerCase(), name).not.toContain(userInfo().username.toLowerCase());
		expect(text, name).not.toContain('stand-in-key');
		expect(text, name).not.toContain('Monsieur le Gouverneur');
	}
});
