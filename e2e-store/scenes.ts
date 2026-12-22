// The stores' ten scenes (docs/store-listing.md, *Screenshots*): how each is reached from
// wherever the window stands, and what must be on screen before it is captured. The same scenes
// run on the sample data in CI (`e2e/store-scenes.spec.ts`), so a control renamed or moved is
// noticed there rather than on the day the screenshots are taken.

import { expect, type Locator, type Page } from '@playwright/test';
import type { Material } from './material';
import type { Language, Words } from './messages';

export interface Stage {
	page: Page;
	m: Words;
	language: Language;
	material: Material;
	/** Queues the answer of the next native dialog (`App.answerDialogs`). */
	answer: (path: string) => void;
}

export interface Scene {
	/** The capture's file name, without its extension. */
	name: string;
	set: (stage: Stage) => Promise<void>;
}

const main = (page: Page): Locator => page.getByRole('main');

function sidebar({ page, m }: Stage): Locator {
	return page.getByRole('navigation', { name: m.shell.jobs, exact: true });
}

/** The page of the job named `name`, found in the table of every job: the sidebar lists only
 *  the most recent. */
async function openJob(stage: Stage, name: string): Promise<void> {
	const { page, m } = stage;
	await sidebar(stage)
		.getByRole('button', { name: new RegExp(`^${m.allJobs.title}`) })
		.click();
	await main(page).getByRole('textbox', { name: m.allJobs.search }).fill(name);
	await main(page).getByRole('button', { name, exact: true }).first().click();
	await expect(main(page).getByRole('heading', { level: 1, name })).toBeVisible();
}

/** The review of the first file of the job named `name`. */
async function openReview(stage: Stage, name: string): Promise<void> {
	await openJob(stage, name);
	await main(stage.page)
		.getByRole('button', { name: stage.m.jobs.review, exact: true })
		.first()
		.click();
}

/** The scan drawn beside the text, not still loading. */
async function scanDrawn({ page, m }: Stage): Promise<Locator> {
	const scan = main(page).locator(`canvas[aria-label="${m.review.source}"]`);
	await expect(scan).toBeVisible({ timeout: 30_000 });
	await expect
		.poll(() => scan.evaluate((c: HTMLCanvasElement) => c.width), { timeout: 30_000 })
		.toBeGreaterThan(300);
	return scan;
}

/** Zooms the scan to at least `zoom` percent and scrolls to a place on it. */
async function lookAt(stage: Stage, at: { zoom: number; x: number; y: number }): Promise<void> {
	const { page, m } = stage;
	const scan = await scanDrawn(stage);
	const shown = main(page).locator('.zoom-value');
	const percent = async () => Number((await shown.innerText()).replace(/\D/g, ''));
	const zoomIn = main(page).getByRole('button', { name: m.review.zoomIn, exact: true });
	for (let i = 0; i < 20 && (await percent()) < at.zoom && (await zoomIn.isEnabled()); i++) {
		await zoomIn.click();
	}
	await scanDrawn(stage);
	await scan.evaluate((canvas, { x, y }) => {
		let pane = canvas.parentElement;
		while (pane && getComputedStyle(pane).overflowY !== 'auto') pane = pane.parentElement;
		pane?.scrollTo({
			left: (pane.scrollWidth - pane.clientWidth) * x,
			top: (pane.scrollHeight - pane.clientHeight) * y
		});
	}, at);
}

async function openProject(stage: Stage): Promise<void> {
	await sidebar(stage)
		.getByRole('list', { name: stage.m.nav.projects })
		.getByRole('button', { name: stage.material.project })
		.click();
	await expect(
		main(stage.page).getByRole('heading', { level: 1, name: stage.material.project })
	).toBeVisible();
	// A project opens on the pane it was left on.
	await section(stage, stage.m.projects.allDocuments);
}

async function section({ page, m }: Stage, name: string): Promise<void> {
	await main(page)
		.getByRole('navigation', { name: m.projects.collections })
		.getByRole('button', { name: new RegExp(`^${name}`) })
		.click();
}

async function comparison(stage: Stage): Promise<void> {
	const { page, m, material } = stage;
	await openReview(stage, material.comparison.job);
	if (material.comparison.scan) await lookAt(stage, material.comparison.scan);
	else await scanDrawn(stage);
	const next = main(page).getByRole('button', { name: m.review.nextDifference, exact: true });
	const readings = page.getByRole('dialog', { name: m.review.pickReading });
	const wanted = readings.filter({ hasText: material.comparison.reading });
	await expect(next).toBeVisible();
	const seen = new Set<string>();
	while (!(await wanted.isVisible())) {
		await next.click();
		await expect(readings).toBeVisible();
		const place = await readings.locator('.head').innerText();
		if (seen.has(place)) {
			throw new Error(
				`none of the ${seen.size} differences of “${material.comparison.job}” reads “${material.comparison.reading}”`
			);
		}
		seen.add(place);
	}
}

async function project(stage: Stage): Promise<void> {
	await openProject(stage);
	const tick = main(stage.page).getByRole('checkbox', {
		name: stage.m.projects.select(stage.material.ticked),
		exact: true
	});
	await tick.check();
	await expect(main(stage.page).getByRole('toolbar')).toBeVisible();
}

async function handwriting(stage: Stage): Promise<void> {
	await openReview(stage, stage.material.handwriting.job);
	await scanDrawn(stage);
	await expect(
		main(stage.page)
			.getByRole('region', { name: stage.m.review.readingText })
			.locator('.line')
			.first()
	).toBeVisible();
}

async function workflowRun(stage: Stage): Promise<void> {
	const { page, m, material } = stage;
	await sidebar(stage).getByRole('button', { name: m.nav.workflows, exact: true }).click();
	await main(page)
		.getByRole('button', { name: material.run })
		.filter({ hasText: m.workflows.stepState.review })
		.first()
		.click();
	await expect(
		main(page).getByRole('button', { name: m.workflows.continue, exact: true })
	).toBeVisible();
}

async function meaningSearch(stage: Stage): Promise<void> {
	const { page, m, material, language } = stage;
	await openProject(stage);
	await section(stage, m.search.title);
	await main(page).getByRole('button', { name: m.meaning.kinds.meaning, exact: true }).click();
	const question = main(page).getByRole('searchbox', { name: m.meaning.query });
	await expect(question, 'the project is not prepared for the search by meaning').toBeEnabled();
	await question.fill(material.question[language]);
	await main(page)
		.getByRole('search')
		.getByRole('button', { name: m.meaning.go, exact: true })
		.click();
	const failed = main(page).getByRole('alert');
	const found = main(page).locator('ol.documents > li').first();
	await expect(found.or(failed).first()).toBeVisible({ timeout: 60_000 });
	if (await failed.isVisible()) {
		throw new Error(
			`the question could not be asked: ${await failed.innerText()}\nIn the test build only a model on this computer can read it: prepare the project with EmbeddingGemma 2, and set KALAMU_LLAMA_DIR (docs/store-listing.md).`
		);
	}
}

async function transcript(stage: Stage): Promise<void> {
	const { page, m, material } = stage;
	await openReview(stage, material.transcript.job);
	const line = main(page)
		.getByRole('list', { name: m.review.lines })
		.getByRole('button')
		.filter({ hasText: material.transcript.line });
	// Played, then stopped on it: the line stays marked. A slow machine may stop it a line late.
	await expect(async () => {
		await line.click();
		await main(page)
			.getByRole('button', { name: m.review.pausePlayback, exact: true })
			.click({ timeout: 5_000 });
		await expect(line).toHaveAttribute('aria-current', 'true', { timeout: 500 });
	}).toPass({ timeout: 30_000 });
}

async function screening(stage: Stage): Promise<void> {
	const { page, m, material, language } = stage;
	await openProject(stage);
	const filter = main(page).getByRole('combobox', { name: m.screening.filter });
	const answer = material.screening.answer[language];
	const option = filter.locator('option').filter({ hasText: new RegExp(`^\\s*${answer} \\(`) });
	const value = await option.first().getAttribute('value');
	await filter.selectOption(value);
	await expect(main(page).locator('tbody .answer').first()).toBeVisible();
	await filter.evaluate((el) => el.scrollIntoView({ block: 'start' }));
}

async function newJob(stage: Stage): Promise<void> {
	const { page, m, material, answer } = stage;
	await sidebar(stage)
		.getByRole('button', { name: new RegExp(`^${m.nav.newJob}`) })
		.click();
	await main(page)
		.getByRole('button', { name: new RegExp(`^${m.task.text_extraction}`) })
		.click();
	answer(material.newJob.folder);
	await main(page).getByRole('button', { name: m.newJob.addFolder, exact: true }).click();
	await expect(
		main(page)
			.getByRole('button', { name: new RegExp(`^${m.newJob.remove} `) })
			.first()
	).toBeVisible({ timeout: 60_000 });
	const models = main(page).getByRole('region', { name: m.newJob.setupsTitle });
	await models.getByText(m.newJob.compareDisclosure, { exact: true }).click();
	await models.getByRole('button', { name: m.newJob.compareAdd, exact: true }).click();
	for (const [i, setUp] of material.newJob.setups.entries()) {
		await models
			.getByRole('combobox', { name: m.newJob.provider, exact: true })
			.nth(i)
			.selectOption(setUp.provider);
		await models
			.getByRole('combobox', { name: new RegExp(`^${m.newJob.model}`) })
			.nth(i)
			.click();
		await page
			.getByRole('option', { name: new RegExp(`^${setUp.model}`) })
			.first()
			.click();
	}
	await main(page).locator(`input[type="radio"][value="${material.newJob.preset}"]`).check();
	const summary = page.getByRole('complementary');
	await expect(summary.getByRole('button', { name: new RegExp(`^${m.newJob.start}`) })).toBeEnabled(
		{ timeout: 30_000 }
	);
	await models.evaluate((el) => el.scrollIntoView({ block: 'start' }));
}

async function contents(stage: Stage): Promise<void> {
	await openReview(stage, stage.material.contents.job);
	await scanDrawn(stage);
	await expect(main(stage.page).locator('.entry-pages').first()).toBeVisible();
}

async function offline(stage: Stage): Promise<void> {
	const { page, m } = stage;
	await sidebar(stage).getByRole('button', { name: m.nav.settings, exact: true }).click();
	await main(page).getByRole('tab', { name: m.settings.tabs.offline, exact: true }).click();
	const whisper = main(page).getByRole('heading', { name: m.settings.whisperTitle, exact: true });
	await expect(whisper).toBeVisible();
	await whisper.evaluate((el) => el.scrollIntoView({ block: 'start' }));
}

export const SCENES: Scene[] = [
	{ name: '01-comparison', set: comparison },
	{ name: '02-project', set: project },
	{ name: '03-handwriting', set: handwriting },
	{ name: '04-workflow', set: workflowRun },
	{ name: '05-search', set: meaningSearch },
	{ name: '06-transcript', set: transcript },
	{ name: '07-screening', set: screening },
	{ name: '08-new-job', set: newJob },
	{ name: '09-contents', set: contents },
	{ name: '10-offline', set: offline }
];

/** Leaves the window as a capture wants it: nothing focused or pointed at, no message passing,
 *  fonts read, and every animation ended. */
export async function settle(page: Page): Promise<void> {
	await page.mouse.move(0, 0);
	await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
	await expect(page.locator('.toasts .toast')).toHaveCount(0, { timeout: 30_000 });
	await page.evaluate(async () => {
		await document.fonts.ready;
		const ending = document
			.getAnimations()
			.filter((a) => a.effect?.getComputedTiming().iterations !== Infinity)
			.map((a) => a.finished.catch(() => undefined));
		await Promise.all(ending);
		await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
	});
}
