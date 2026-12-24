// Prompts › Question sets (#494): a quick decision's closed questions made, checked, shared and
// deleted, against the sample data (`?mock`: one saved set, *Sorting pages*). Each edit but typing
// goes to the shell, whose rules (`kalamu_prompts::QuestionEdit`) the mock mirrors; what keeps a
// set from being saved is shown beside what it concerns once Save is tried.

import { expect, test, type Page } from '@playwright/test';
import { openView } from './helpers.js';

test.describe.configure({ timeout: 60_000 });

async function open(page: Page): Promise<void> {
	await openView(page, 'prompts');
	await page.getByRole('tab', { name: 'Question sets' }).click();
	await expect(page.getByRole('heading', { name: 'Question sets' })).toBeVisible();
}

test('Prompts opens on its prompts, the question sets one tab away', async ({ page }) => {
	await openView(page, 'prompts');
	await expect(page.getByRole('tab', { name: 'Prompts' })).toHaveAttribute('aria-selected', 'true');
	await expect(page.getByRole('button', { name: 'New prompt' })).toBeVisible();
	// Reached by the keyboard too.
	await page.getByRole('tab', { name: 'Prompts' }).focus();
	await page.keyboard.press('ArrowRight');
	await expect(page.getByRole('tab', { name: 'Question sets' })).toBeFocused();
	await expect(page.getByText('such as “Is this page handwritten?”')).toBeVisible();
});

test('two new sets saved under the name each starts with are both kept', async ({ page }) => {
	await open(page);
	for (const [question, saved] of [
		['Is this page handwritten?', 'My questions 1 question'],
		['Is there a stamp?', 'My questions (2) 1 question']
	]) {
		await page.getByRole('button', { name: 'New question set' }).click();
		await expect(page.getByLabel('Name', { exact: true })).toHaveValue('My questions');
		await page
			.getByRole('group', { name: 'Question 1' })
			.getByLabel('Question', { exact: true })
			.fill(question);
		await page.getByRole('button', { name: 'Save', exact: true }).click();
		await expect(page.getByRole('button', { name: saved, exact: true })).toBeVisible();
	}
	await page.getByRole('button', { name: 'My questions 1 question', exact: true }).click();
	await expect(
		page.getByRole('group', { name: 'Question 1' }).getByLabel('Question', { exact: true })
	).toHaveValue('Is this page handwritten?');
});

test('a set with a question of each kind is made and saved', async ({ page }) => {
	await open(page);
	await page.getByRole('button', { name: 'New question set' }).click();
	await expect(page.getByLabel('Name', { exact: true })).toBeFocused();
	await page.getByLabel('Name', { exact: true }).fill('Archive boxes');

	const first = page.getByRole('group', { name: 'Question 1' });
	await first.getByLabel('Question', { exact: true }).fill('Is this page handwritten?');
	await first.getByLabel('What “yes” means (optional)').fill('Most of the text is written by hand');

	await page.getByRole('button', { name: 'Add a question' }).click();
	const second = page.getByRole('group', { name: 'Question 2' });
	await expect(second.getByLabel('Question', { exact: true })).toBeFocused();
	await second.getByLabel('Question', { exact: true }).fill('What kind of document is it?');
	await second.getByLabel('Answer').selectOption({ label: 'One choice among several' });
	await second.getByLabel('Choice 1', { exact: true }).fill('letter');
	await second.getByLabel('Choice 2', { exact: true }).fill('printed form');
	await second.getByLabel('What choice 2 means (optional)').fill('A form printed, then filled in');

	await page.getByRole('button', { name: 'Add a question' }).click();
	const third = page.getByRole('group', { name: 'Question 3' });
	await third.getByLabel('Question', { exact: true }).fill('How legible is it?');
	await third.getByLabel('Answer').selectOption({ label: 'A scale' });
	await third.getByLabel('Level 1', { exact: true }).fill('Easy to read');
	await third.getByLabel('Level 2', { exact: true }).fill('Illegible');
	await third.getByRole('button', { name: 'Add a level' }).click();
	await third.getByLabel('Level 3', { exact: true }).fill('Hard to read');
	// Lowest first: moved where they belong.
	await third.getByRole('button', { name: 'Move level 2 up' }).click();
	await third.getByRole('button', { name: 'Move level 3 up' }).click();
	await expect(third.getByLabel('Level 1', { exact: true })).toHaveValue('Illegible');
	await expect(third.getByLabel('Level 2', { exact: true })).toHaveValue('Hard to read');
	await expect(third.getByLabel('Level 3', { exact: true })).toHaveValue('Easy to read');

	// The key, under Advanced, says what saving gives it.
	await third.getByText('Advanced').click();
	await expect(third.getByLabel('Name in exports')).toHaveAttribute(
		'placeholder',
		'Given when saved: how_legible_is_it'
	);

	await page.getByRole('button', { name: 'Save', exact: true }).click();
	await expect(page.getByRole('button', { name: 'Archive boxes 3 questions' })).toBeVisible();
	await expect(page.getByRole('button', { name: 'Save', exact: true })).toBeDisabled();
	await page.getByRole('group', { name: 'Question 3' }).getByText('Advanced').click();
	await expect(
		page.getByRole('group', { name: 'Question 3' }).getByLabel('Name in exports')
	).toHaveValue('how_legible_is_it');
});

test('a question tried with another kind of answer keeps what was written for the first', async ({
	page
}) => {
	await open(page);
	await page.getByRole('button', { name: 'New question set' }).click();
	const first = page.getByRole('group', { name: 'Question 1' });
	const answer = first.getByLabel('Answer');
	await first.getByLabel('What “yes” means (optional)').fill('Most of the text is written by hand');
	await answer.selectOption({ label: 'One choice among several' });
	await first.getByLabel('Choice 1', { exact: true }).fill('letter');
	await first.getByLabel('Choice 2', { exact: true }).fill('printed form');
	await first.getByLabel('What choice 2 means (optional)').fill('A form printed, then filled in');
	// A scale has no room for what a choice means: it is there again with the choices.
	await answer.selectOption({ label: 'A scale' });
	await expect(first.getByLabel('Level 2', { exact: true })).toBeVisible();
	await answer.selectOption({ label: 'One choice among several' });
	await expect(first.getByLabel('Choice 2', { exact: true })).toHaveValue('printed form');
	await expect(first.getByLabel('What choice 2 means (optional)')).toHaveValue(
		'A form printed, then filled in'
	);
	await answer.selectOption({ index: 0 });
	await expect(first.getByLabel('What “yes” means (optional)')).toHaveValue(
		'Most of the text is written by hand'
	);
});

test('what keeps a set from being saved is said beside it', async ({ page }) => {
	await open(page);
	await page.getByRole('button', { name: 'New question set' }).click();
	const first = page.getByRole('group', { name: 'Question 1' });
	const text = first.getByLabel('Question', { exact: true });

	// Nothing said while the set is being written; once Save is tried, beside the question.
	await expect(page.getByText('Write the question.')).toHaveCount(0);
	await page.getByRole('button', { name: 'Save', exact: true }).click();
	await expect(first.getByText('Write the question.')).toBeVisible();
	await expect(text).toBeFocused();
	await expect(text).toHaveAttribute('aria-invalid', 'true');
	await expect(text).toHaveAccessibleDescription('Write the question.');

	// Each fix is checked again as it is made.
	await text.fill('Which hand wrote it?');
	await first.getByLabel('Answer').selectOption({ label: 'One choice among several' });
	await first.getByLabel('Choice 1', { exact: true }).fill('scribe A');
	await first.getByLabel('Choice 2', { exact: true }).fill('scribe A');
	await expect(first.getByText('Two choices have this name. Give each its own.')).toBeVisible();
	await expect(first.getByLabel('Choice 2', { exact: true })).toHaveAttribute(
		'aria-invalid',
		'true'
	);
	await first.getByRole('button', { name: 'Remove choice 2' }).click();
	await expect(first.getByText('Give 2 to 255 choices.')).toBeVisible();

	await page.getByRole('button', { name: 'Remove question 1' }).click();
	await expect(page.getByText('Add at least one question.')).toBeVisible();
	await page.getByLabel('Name', { exact: true }).fill('');
	await expect(page.getByText('Give the question set a name.')).toBeVisible();
	await expect(page.getByRole('button', { name: /^My questions/ })).toHaveCount(0);
});

test('a set is exported, imported beside itself, and deleted after a question', async ({
	page
}) => {
	await open(page);
	await page.getByRole('button', { name: 'Sorting pages 2 questions' }).click();

	await page.getByRole('button', { name: 'Export…' }).click();
	await expect
		.poll(() => page.evaluate(() => window.__kalamuQuestionsExported?.path))
		.toMatch(/Sorting pages\.json$/);

	await page.getByRole('button', { name: 'Import…' }).click();
	await expect(page.getByText('1 question set imported')).toBeVisible();
	const copy = page.getByRole('button', { name: 'Sorting pages (2) 2 questions' });
	await expect(copy).toBeVisible();

	const asked: string[] = [];
	page.once('dialog', (d) => {
		asked.push(d.message());
		void d.dismiss();
	});
	await page.getByRole('button', { name: 'Delete', exact: true }).click();
	await expect
		.poll(() => asked)
		.toEqual([
			'Delete the question set “Sorting pages (2)”? This cannot be undone; jobs already run keep the questions they asked.'
		]);
	await expect(copy).toBeVisible();

	page.once('dialog', (d) => void d.accept());
	await page.getByRole('button', { name: 'Delete', exact: true }).click();
	await expect(copy).toHaveCount(0);
	await expect(page.getByRole('button', { name: 'Sorting pages 2 questions' })).toBeVisible();
});
