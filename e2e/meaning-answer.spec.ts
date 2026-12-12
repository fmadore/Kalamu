// An answer written from the passages a search by meaning found (#323), against the sample data
// (`?mock&view=search&meaning=ready`, the text already prepared), in both engines: nothing more
// than the search until the one named button is pressed; then what is sent and what it costs,
// the answer with its quotations opening the review, a sentence that could not be checked kept
// apart, the passages sent beneath; an answer the passages do not give said as such; and a new
// search closing the answer. Elements are found by their accessible names.

import { expect, test, type Page } from '@playwright/test';

test.describe.configure({ timeout: 60_000 });

async function searched(page: Page, question: string) {
	page.on('dialog', (d) => void d.accept());
	await page.goto('/?mock&view=search&meaning=ready');
	await page.waitForLoadState('networkidle');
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
		'Gemini 4 Hydrogen said the passages found do not answer this question.'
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
