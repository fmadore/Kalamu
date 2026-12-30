// An answer written from the passages a search by meaning found (#323), against the sample data
// (`?mock&view=search&meaning=ready`, the text already prepared), in both engines: nothing more
// than the search until the one named button is pressed; then what is sent and what it costs,
// the answer with its quotations opening the review, a sentence that could not be checked kept
// apart, the passages sent beneath; an answer the passages do not give said as such; a new
// search closing the answer; and the same question asked in several collections, each answer
// belonging to its own passages. Elements are found by their accessible names.

import { expect, test, type Page } from '@playwright/test';
import { openView } from './helpers.js';

test.describe.configure({ timeout: 60_000 });

async function searched(page: Page, question: string, extra = '') {
	page.on('dialog', (d) => void d.accept());
	await openView(page, 'search', `&meaning=ready${extra}`);
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Meaning', exact: true }).click();
	await main.getByRole('searchbox', { name: 'Question or description' }).fill(question);
	await main.getByRole('search').getByRole('button', { name: 'Search' }).click();
	await expect(main).toContainText(/closest documents? of \d+ compared/);
	return main;
}

test('an answer is written only when asked, each sentence with the passages it rests on', async ({
	page
}) => {
	const main = await searched(page, 'the mosque of Bamako and its imam');
	// The search as before: the answer is one button, closed.
	const offer = main.getByRole('button', { name: 'Write an answer from these passages' });
	await expect(offer).toBeVisible();
	await expect(main.getByRole('button', { name: 'Write the answer' })).toHaveCount(0);

	await offer.click();
	const panel = main.getByTestId('meaning-answer');
	await expect(panel).toContainText('your question and the');
	await expect(panel).toContainText('No title or file name is sent.');
	await expect(panel.getByTestId('answer-cost')).toContainText(/About \$/);
	await panel.getByRole('button', { name: 'Write the answer' }).click();

	await expect(panel.getByRole('heading', { name: 'Answer', exact: true })).toBeVisible();
	await expect(panel).toContainText('not from every document of the project');
	await expect(panel).toContainText('Sentences that could not be checked');
	await expect(panel).toContainText('The writer was paid by the governor.');
	await expect(panel).toContainText('1 quotation could not be found in the passages');
	await expect(panel.getByTestId('written-by')).toHaveText(/^\s*Written by .+, .+ \d{4}\.\s*$/);
	await expect(panel.getByRole('heading', { name: 'Passages sent' })).toBeVisible();
	await expect(panel.getByRole('button', { name: /^Open passage 1, / })).toBeVisible();

	// A quotation opens the review on its passage.
	await panel.getByRole('button', { name: 'Open these words of passage 1 in the review' }).click();
	await expect(page.getByRole('main').getByRole('region', { name: 'Reading text' })).toBeVisible();
});

test('passages that do not answer are said not to, and asked again cost nothing', async ({
	page
}) => {
	const main = await searched(page, 'the moon over the mosque');
	await main.getByRole('button', { name: 'Write an answer from these passages' }).click();
	const panel = main.getByTestId('meaning-answer');
	await panel.getByRole('button', { name: 'Write the answer' }).click();
	// The model's own judgement, named as such (#388), not Kalamu's check.
	await expect(panel.getByTestId('answer-outcome')).toContainText(
		'Gemini Helium said the passages found do not answer this question.'
	);
	await expect(panel).not.toContainText('word for word in the passages, so none');
	await expect(panel).toContainText('Which of these speak of my question?');
	await panel.getByRole('button', { name: 'Close' }).click();

	await main.getByRole('button', { name: 'Write an answer from these passages' }).click();
	await expect(panel.getByTestId('answer-cost')).toContainText('Asked before');
});

test('an answer whose quotations all fail the check says so, not that the passages do not answer', async ({
	page
}) => {
	// #388: the model answered, but no quotation of its stands word for word in the passages.
	const main = await searched(page, 'the rumour about the imam');
	await main.getByRole('button', { name: 'Write an answer from these passages' }).click();
	const panel = main.getByTestId('meaning-answer');
	await panel.getByRole('button', { name: 'Write the answer' }).click();
	const outcome = panel.getByTestId('answer-outcome');
	await expect(outcome).toContainText(
		/ wrote an answer, but none of its quotations stands word for word in the passages, so none of it is shown\./
	);
	await expect(outcome).not.toContainText('do not answer');
	await expect(panel).toContainText('Sentences that could not be checked');
	await expect(panel.getByRole('button', { name: /^Open these words/ })).toHaveCount(0);
});

test('a new search closes the answer, which no longer matches the passages listed', async ({
	page
}) => {
	const main = await searched(page, 'the mosque of Bamako and its imam');
	await main.getByRole('button', { name: 'Write an answer from these passages' }).click();
	await main.getByRole('button', { name: 'Write the answer' }).click();
	await expect(main.getByRole('heading', { name: 'Answer', exact: true })).toBeVisible();
	await main.getByRole('searchbox', { name: 'Question or description' }).fill('the school');
	await main.getByRole('search').getByRole('button', { name: 'Search' }).click();
	await expect(main.getByRole('heading', { name: 'Answer', exact: true })).toHaveCount(0);
	await expect(
		main.getByRole('button', { name: 'Write an answer from these passages' })
	).toBeVisible();
});

test.describe('the same question asked in several collections', () => {
	const QUESTION = 'the mosque of Bamako and its imam';
	const parts = (page: Page) => {
		const main = page.getByRole('main');
		return {
			main,
			offer: main.getByRole('button', { name: 'Write an answer from these passages' }),
			write: main.getByRole('button', { name: 'Write the answer' }),
			answer: main.getByRole('heading', { name: 'Answer', exact: true }),
			scope: main.getByRole('combobox', { name: 'Documents' }),
			compared: main.getByText(/closest documents? of \d+ compared/)
		};
	};

	test('the answer written from one is not shown under the passages of another', async ({
		page
	}) => {
		// #633: it was kept by its question alone.
		await searched(page, QUESTION);
		const { offer, write, answer, scope, compared } = parts(page);
		const everything = await compared.textContent();
		await offer.click();
		await write.click();
		await expect(answer).toBeVisible();

		await scope.selectOption({ label: 'Bulletins' });
		await expect(compared).not.toHaveText(everything ?? '');
		await expect(offer).toBeVisible();
		await expect(answer).toHaveCount(0);
	});

	test('none can be asked while another search runs, whose results take the place', async ({
		page
	}) => {
		await searched(page, QUESTION, '&search-slow=0,1500');
		const { main, offer, write, scope } = parts(page);
		await offer.click();
		await expect(write).toBeEnabled();
		await scope.selectOption({ label: 'Bulletins' });
		await expect(main.getByText('Searching…')).toBeVisible();
		await expect(write).toBeDisabled();
		await expect(offer).toBeVisible();
	});

	test('it is written from the passages shown, when an earlier search ends after them', async ({
		page
	}) => {
		await searched(page, QUESTION, '&search-slow=0,1500');
		const { main, offer, write, answer, scope, compared } = parts(page);
		await scope.selectOption({ index: 1 });
		await scope.selectOption({ label: 'Bulletins' });
		await expect(compared).toHaveText(/^The closest document of 1 compared/);
		const shown = await main.locator('.document h3 button').allTextContents();
		// The first of the two ends now, and is not shown.
		await page.waitForTimeout(1700);
		await expect(compared).toHaveText(/^The closest document of 1 compared/);

		await offer.click();
		await write.click();
		await expect(answer).toBeVisible();
		const titles = await main.locator('.passages .origin').allTextContents();
		expect(titles.length).toBeGreaterThan(0);
		for (const title of titles) expect(title).toContain(shown[0].trim());
	});
});
