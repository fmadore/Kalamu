// *Read a YouTube video* (#476), against the sample data (`?mock`): the task found by its English
// label, a choice of what to ask of the video that picks the task and its ready-made prompt, and
// the diagram's second drawing with the laptop, the wire and the cloud on one line whatever the
// length of their names, in English and French, at rest, while the diagram plays, and with
// reduced motion.

import { expect, test, type Page } from '@playwright/test';
import { openView } from './helpers.js';

/** The vertical middle of an element, in pixels. */
async function middle(page: Page, selector: string): Promise<number> {
	const box = await page.locator(selector).first().boundingBox();
	expect(box, selector).not.toBeNull();
	return box!.y + box!.height / 2;
}

/** The laptop, the wire and the cloud share one line: their middles within a pixel. */
async function onOneLine(page: Page) {
	const laptop = await middle(page, '.send .end-icon >> nth=0');
	const cloud = await middle(page, '.send .end-icon >> nth=1');
	const wire = await middle(page, '.send .wire');
	expect(Math.abs(laptop - cloud)).toBeLessThanOrEqual(1);
	expect(Math.abs(wire - laptop)).toBeLessThanOrEqual(1.5);
	// Each name sits under its icon, whatever its length.
	const names = page.locator('.send .end-name');
	for (const i of [0, 1]) {
		const name = await names.nth(i).boundingBox();
		const icon = await page.locator('.send .end-icon').nth(i).boundingBox();
		expect(name!.y).toBeGreaterThanOrEqual(icon!.y + icon!.height - 1);
	}
}

test('a video is asked for a transcript, notes of what is seen, a description or a summary', async ({
	page
}) => {
	const main = await openView(page, 'new');
	await main.getByRole('button', { name: /^Read a YouTube video/ }).click();
	const ask = main.getByRole('region', { name: 'What to ask of the video' });
	await expect(ask).toContainText('Google reads the video itself from its link');
	await expect(ask.getByRole('radio', { name: /^Transcript What is said/ })).toBeChecked();
	const prompt = main.getByRole('radiogroup', { name: 'Which prompt should the model follow?' });
	await expect(
		prompt.getByRole('radio', { name: /^Interview or recording, transcribed/ })
	).toBeChecked();

	await ask.getByRole('radio', { name: /^Transcript with visual notes/ }).check();
	await expect(prompt.getByRole('radio', { name: /^Transcript with visual notes/ })).toBeChecked();
	await expect(main.getByRole('figure')).toContainText(
		'A transcript with timestamps and notes of what is seen'
	);

	// A summary is an analysis: its prompt is the video's summary, its fields drawn last.
	await ask.getByRole('radio', { name: /^Summary/ }).check();
	const analysis = main.getByRole('radiogroup', {
		name: /^Which analysis should the model make\?/
	});
	await expect(
		analysis.getByRole('radio', { name: /^Video summary, with its main parts/ })
	).toBeChecked();
	await expect(main).toContainText('Fills in Summary · Main parts · Keywords');
	await expect(main.getByRole('figure')).toContainText('A summary, its main parts with timestamps');
	await expect(main.getByRole('figure')).toContainText('sound and picture');
	await ask.getByRole('radio', { name: /^Visual description/ }).check();
	await expect(
		analysis.getByRole('radio', { name: /^Visual description, scene by scene/ })
	).toBeChecked();
});

test('the diagram’s laptop, wire and cloud are on one line, playing or at rest', async ({
	page
}) => {
	const main = await openView(page, 'new');
	await main.getByRole('button', { name: /^Read a YouTube video/ }).click();
	// While it plays: the step has appeared and is still settling.
	await page.waitForTimeout(800);
	await onOneLine(page);
	await page.waitForTimeout(2500);
	await onOneLine(page);
});

test.describe('in French', () => {
	test.use({ locale: 'fr-FR' });

	test('the longer names keep the icons on one line', async ({ page }) => {
		await openView(page, 'new');
		const main = page.getByRole('main');
		await main.getByRole('button', { name: /^Lire une vidéo YouTube/ }).click();
		await expect(main.locator('.send')).toContainText('Cet ordinateur');
		await page.waitForTimeout(3000);
		await onOneLine(page);
		await expect(
			main.getByRole('region', { name: 'Ce que vous demandez à la vidéo' })
		).toBeVisible();
	});
});

test.describe('with reduced motion', () => {
	test.use({ reducedMotion: 'reduce' });

	test('the last frame keeps them on one line', async ({ page }) => {
		const main = await openView(page, 'new');
		await main.getByRole('button', { name: /^Read a YouTube video/ }).click();
		await onOneLine(page);
	});
});

test('closed questions of a video: a table of answers drawn, and a level of detail said for videos', async ({
	page
}) => {
	const main = await openView(page, 'new');
	await main.getByRole('button', { name: /^Read a YouTube video/ }).click();
	await main.getByRole('radio', { name: /^Closed questions/ }).check();
	// The questions of the saved set are the table's columns, a probability in each cell.
	const table = main.getByRole('figure').locator('table');
	await expect(table.locator('th').nth(1)).toHaveText(/^Is this page/);
	await expect(table.locator('tbody tr').first()).toContainText(/Video 1\s*0\.96/);
	await main.getByText('More options').click();
	await expect(main.getByLabel('Level of detail')).toBeVisible();
	await expect(main).toContainText('Low and medium are the same for a video.');
	await expect(main).not.toContainText('each picture or PDF page');
});

test('a job of videos is listed under the name it was asked by, with a camera', async ({
	page
}) => {
	const main = await openView(page, 'all-jobs');
	const row = main.getByRole('row', { name: /Conférences Ramadan 2023/ });
	await expect(row).toContainText('Read a YouTube video');
	await expect(row).toContainText('3 videos');
	await expect(row.locator('svg.lucide-video')).toBeVisible();
	await expect(row.locator('svg.lucide-mic')).toHaveCount(0);
	// The filter tells it from the recordings, as the list does.
	const task = main.getByRole('combobox', { name: 'Task' });
	await task.selectOption({ label: 'Transcribe audio' });
	await expect(main.getByRole('row', { name: /Radio Al Houda/ })).toBeVisible();
	await expect(row).toHaveCount(0);
	await task.selectOption({ label: 'Read a YouTube video' });
	await expect(main.locator('tbody tr')).toHaveCount(1);
	// The sidebar, which lists the job open whatever its age, shows it so too.
	await row.getByRole('button', { name: 'Conférences Ramadan 2023', exact: true }).click();
	const listed = page.getByRole('navigation').locator('[data-job]', { hasText: 'Ramadan 2023' });
	await expect(listed.locator('svg.lucide-video')).toBeAttached();
	await expect(listed).toContainText('Read a YouTube video');
});

test('each task keeps its circle on the first line of its name', async ({ page }) => {
	await page.setViewportSize({ width: 1180, height: 1000 });
	const main = await openView(page, 'new', '&lang=fr');
	const apart = await main.locator('.task').evaluateAll((tasks) =>
		tasks.map((task) => {
			const circle = task.querySelector('.radio')!.getBoundingClientRect();
			const name = task.querySelector('.named')!.getBoundingClientRect();
			return { above: name.top - circle.top, beside: name.left - circle.right };
		})
	);
	expect(apart).toHaveLength(8);
	for (const { above, beside } of apart) {
		expect(above).toBeLessThanOrEqual(0);
		expect(beside).toBeGreaterThan(0);
	}
});

test('what a video can be asked for keeps its words in its own box at any width', async ({
	page
}) => {
	for (const width of [1760, 1280, 1000, 560]) {
		await page.setViewportSize({ width, height: 1000 });
		const main = await openView(page, 'new', '&lang=fr');
		await main
			.getByRole('button', { name: /YouTube/ })
			.first()
			.click();
		const ask = main.getByRole('region', { name: 'Ce que vous demandez à la vidéo' });
		await expect(ask.locator('.choice')).toHaveCount(5);
		const spilled = await ask
			.locator('.choice')
			.evaluateAll((boxes) =>
				boxes.filter((b) => b.scrollWidth > b.clientWidth + 1).map((b) => b.textContent)
			);
		expect(spilled, `at ${width} px`).toEqual([]);
	}
});
