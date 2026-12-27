// The search by meaning and the map, against the sample data (`?mock`), in both engines: a model
// chosen, the consent asked before anything is sent, the estimate, a preparation followed and a
// question whose passage opens the review; coverage said with the results; the map's list and
// points reached by keyboard; and the screens with no model or too few documents. Elements are
// found by their accessible names, as a screen reader finds them.

import { expect, test, type Page } from '@playwright/test';
import { openMock } from './helpers.js';

async function meaning(page: Page) {
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Meaning', exact: true }).click();
	await expect(main.getByRole('button', { name: 'Meaning', exact: true })).toHaveAttribute(
		'aria-pressed',
		'true'
	);
	return main;
}

test('a cloud model asks first, shows what preparing will send, and a passage found by meaning opens the review', async ({
	page
}) => {
	await openMock(page, 'view=search');
	const main = await meaning(page);
	const setup = main.getByRole('region', { name: 'Set-up' });
	// Nothing prepared: the question waits.
	await expect(main.getByRole('searchbox', { name: 'Question or description' })).toBeDisabled();

	await setup.getByRole('combobox', { name: 'Model' }).selectOption({ label: 'Gemini Embedding' });
	await expect(setup).toContainText('Send this project’s text to');
	await expect(setup).toContainText('each question you type in the search by meaning is sent');
	await expect(setup.getByRole('button', { name: 'Prepare the text' })).toHaveCount(0);

	await setup.getByRole('button', { name: 'Agree to send it' }).click();
	await expect(setup).toContainText('What preparing will do');
	await expect(setup).toContainText('passages to send');
	await expect(setup).toContainText('An estimate');
	await setup.getByRole('button', { name: 'Prepare the text' }).click();
	await expect(setup.getByRole('button', { name: 'Pause' })).toBeVisible();
	// The preparation goes on to the end, and the set-up folds away.
	await expect(main.getByRole('button', { name: 'Show the set-up' })).toBeVisible({
		timeout: 15_000
	});

	const box = main.getByRole('searchbox', { name: 'Question or description' });
	await box.fill('the mosque of Bamako and its imam');
	await main.getByRole('search').getByRole('button', { name: 'Search' }).click();
	await expect(main).toContainText(/closest documents? of \d+ compared/);
	await expect(main).toContainText(/Compared the text of \d+ of \d+ documents/);
	await expect(main).toContainText('A passage not listed does not mean');
	await expect(main).toContainText('It is not a probability');

	await main.getByRole('button', { name: 'Open Page 2 in the review' }).click();
	await expect(page.getByRole('main').getByRole('region', { name: 'Reading text' })).toContainText(
		'mosquée de Bamako'
	);
});

test('a preparation that ends with the set-up folded away is over when it is opened again', async ({
	page
}) => {
	await page.clock.install();
	await openMock(page, 'view=search');
	const main = await meaning(page);
	const setup = main.getByRole('region', { name: 'Set-up' });
	await setup.getByRole('combobox', { name: 'Model' }).selectOption({ label: 'Gemini Embedding' });
	await setup.getByRole('button', { name: 'Agree to send it' }).click();
	await setup.getByRole('button', { name: 'Prepare the text' }).click();
	await expect(setup.getByRole('button', { name: 'Pause' })).toBeVisible();
	await main.getByRole('button', { name: 'Hide the set-up' }).click();
	await expect(setup).toHaveCount(0);

	// The rest of the preparation, and what follows its last event.
	await page.clock.runFor(10_000);
	await main.getByRole('button', { name: 'Show the set-up' }).click();
	await expect(setup).toContainText('Everything read is prepared.');
	await expect(setup.getByRole('button', { name: 'Pause' })).toHaveCount(0);
});

test('a preparation can be paused, and the record keeps what it cost', async ({ page }) => {
	await openMock(page, 'view=search');
	const main = await meaning(page);
	const setup = main.getByRole('region', { name: 'Set-up' });
	await setup.getByRole('combobox', { name: 'Model' }).selectOption({ label: 'Gemini Embedding' });
	await setup.getByRole('button', { name: 'Agree to send it' }).click();
	await setup.getByRole('button', { name: 'Prepare the text' }).click();
	await setup.getByRole('button', { name: 'Pause' }).click();
	await expect(setup.getByRole('button', { name: 'Continue' })).toBeVisible();
	await setup.getByText('Preparations').click();
	await expect(setup).toContainText('Paused');
	await expect(setup).toContainText('Recorded for this project so far');
});

test('a model on this computer not yet downloaded points to Offline models', async ({ page }) => {
	await openMock(page, 'view=search');
	const main = await meaning(page);
	const setup = main.getByRole('region', { name: 'Set-up' });
	await setup.getByRole('combobox', { name: 'Model' }).selectOption({ label: 'EmbeddingGemma' });
	await expect(setup).toContainText('On this computer: nothing is sent');
	await expect(setup).not.toContainText('Send this project’s text');
	await setup.getByRole('button', { name: 'Open Offline models' }).click();
	await expect(page.getByRole('main')).toContainText('Offline models');
});

test('a server’s embedding model on the network is offered, asking first with the server and its host', async ({
	page
}) => {
	// #373: `server-embeds` has a server at 192.168.1.20 saved with an embedding model.
	await openMock(page, 'view=search&server-embeds');
	const main = await meaning(page);
	const setup = main.getByRole('region', { name: 'Set-up' });
	await setup
		.getByRole('combobox', { name: 'Model' })
		.selectOption({ label: 'embeddinggemma:latest (Lab Ollama)' });
	await expect(setup).toContainText('Sent to Lab Ollama, a server at 192.168.1.20');
	await expect(setup).toContainText('Send this project’s text to Lab Ollama at 192.168.1.20?');
	await setup.getByRole('button', { name: 'Agree to send it' }).click();
	await expect(setup).toContainText('to Lab Ollama at 192.168.1.20.');
	await expect(setup).toContainText('The price of this model is not known.');
	await expect(setup.getByRole('button', { name: 'Prepare the text' })).toBeVisible();
});

test('the map’s list and points are reached by keyboard, each showing its nearest documents', async ({
	page
}) => {
	await openMock(page, 'view=map&docs=12&meaning=ready');
	const main = page.getByRole('main');
	await expect(main).toContainText('Positions are approximate and the axes mean nothing');
	await expect(main).toContainText('A long document’s point is the average of everything in it');
	await expect(main).toContainText(/11 of 12 documents placed/);
	await expect(main).toContainText('1 with nothing read yet');

	// The list: a document chosen with the keyboard shows the documents nearest to it.
	const listed = main.getByRole('button', { name: /^journal-1958-03/ }).last();
	await listed.focus();
	await page.keyboard.press('Enter');
	const nearest = main.getByRole('list', { name: 'Nearest documents' });
	await expect(nearest.getByRole('listitem')).toHaveCount(10);
	await expect(main.getByRole('button', { name: 'Open the document' })).toBeVisible();

	// The points: one reached with Tab, the arrows moving on, Enter opening the document.
	const map = main.getByRole('group', { name: /Map of the documents/ });
	const point = map.getByRole('button', { name: /^journal-1958-03/ });
	await expect(point).toHaveAttribute('tabindex', '0');
	await point.focus();
	for (const key of ['ArrowUp', 'ArrowLeft', 'ArrowDown', 'ArrowRight']) {
		await page.keyboard.press(key);
	}
	const focused = map.locator('[role="button"]:focus');
	await expect(focused).toHaveCount(1);
	const title = (await focused.getAttribute('aria-label'))?.split(',')[0] ?? '';
	await expect(main.getByRole('region', { name: 'Selected' })).toContainText(title);
	await page.keyboard.press('Enter');
	await expect(page.getByRole('main').getByRole('heading', { name: title })).toBeVisible();
});

test('the map fits the window at the Store’s size, its points apart', async ({ page }) => {
	// 1920 × 1080 at 125 %, the size the Store's screenshots are taken at.
	await page.setViewportSize({ width: 1536, height: 864 });
	await openMock(page, 'view=map&docs=12&meaning=ready');
	const map = page.getByRole('main').getByRole('group', { name: /Map of the documents/ });
	await expect(map).toBeVisible();
	const box = await map.boundingBox();
	expect(box).not.toBeNull();
	if (!box) return;
	expect(box.y + box.height).toBeLessThanOrEqual(864);
	expect(box.height).toBeGreaterThan(250);
	// No two marks drawn on one another: their centres at least a mark across apart (a mark is
	// a halo's width over 2.2 across).
	const centres = await map.locator('[role="button"] .halo').evaluateAll((halos) =>
		halos.map((h) => {
			const r = h.getBoundingClientRect();
			return { x: r.x + r.width / 2, y: r.y + r.height / 2, across: r.width / 2.2 };
		})
	);
	for (let a = 0; a < centres.length; a++) {
		for (let b = a + 1; b < centres.length; b++) {
			const apart = Math.hypot(centres[a].x - centres[b].x, centres[a].y - centres[b].y);
			expect(apart).toBeGreaterThanOrEqual(centres[a].across * 0.95);
		}
	}
});

test('the map says why it is not drawn: no model, or too few documents placed', async ({
	page
}) => {
	await openMock(page, 'view=map');
	const main = page.getByRole('main');
	await expect(main).toContainText('Choose a model and prepare the text in Search');
	await main.getByRole('button', { name: 'Open the search by meaning' }).click();
	await expect(main.getByRole('button', { name: 'Meaning', exact: true })).toHaveAttribute(
		'aria-pressed',
		'true'
	);

	await openMock(page, 'view=map&meaning=ready');
	await expect(page.getByRole('main')).toContainText(
		'A map needs at least five documents placed, and only 3 are'
	);
	await expect(
		page.getByRole('main').getByRole('group', { name: /Map of the documents/ })
	).toHaveCount(0);
});
