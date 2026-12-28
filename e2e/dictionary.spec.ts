// A project's dictionary, against the sample data (`?mock`): the names ticked are gathered under
// the label the researcher gives, kept apart or marked reviewed, and a label typed for some names
// is not kept for the next ones ticked.

import { expect, test, type Page } from '@playwright/test';
import { openView } from './helpers.js';
import { dictionary as en } from '../src/lib/i18n/en/dictionary.js';

/** The dictionary's screen, its bar of what to do with the names ticked, and a name's row. */
async function opened(page: Page) {
	const main = await openView(page, 'project');
	await main.getByRole('button', { name: en.title }).click();
	const table = main.getByRole('table');
	const boxOf = (label: string) =>
		page.getByRole('checkbox', { name: en.select(label), exact: true });
	return {
		box: (label: string) => table.locator(boxOf(label)),
		bar: main.getByRole('toolbar'),
		label: main.getByRole('combobox', { name: en.mergeLabel }),
		row: (label: string) => table.getByRole('row').filter({ has: boxOf(label) })
	};
}

test('two spellings of a name become one entry, under the label given', async ({ page }) => {
	const { bar, box, label, row } = await opened(page);
	await row('Moussa Traoré').getByRole('button', { name: en.selectSimilar }).click();
	await expect(bar).toHaveAccessibleName(en.selected(2));
	// The label proposed is the one most documents name.
	await bar.getByRole('button', { name: en.merge }).click();
	await expect(label).toHaveValue('Moussa Traoré');
	await label.fill('Traoré, Moussa');
	await bar.getByRole('button', { name: en.mergeConfirm, exact: true }).click();

	await expect(bar).toBeHidden();
	await expect(box('Traore Moussa')).toHaveCount(0);
	await expect(row('Traoré, Moussa')).toContainText('Traore Moussa');
	await expect(row('Traoré, Moussa')).toContainText(en.reviewed);
});

test('two names are kept apart, and no longer', async ({ page }) => {
	const { bar, box, row } = await opened(page);
	const apart = bar.getByRole('button', { name: en.keepApart });
	await box('Moussa Traoré').check();
	await expect(apart).toBeDisabled();
	await box('Traore Moussa').check();
	await apart.click();

	await expect(bar).toBeHidden();
	await expect(row('Moussa Traoré')).toContainText(`${en.apart} Traore Moussa`);
	await expect(row('Moussa Traoré')).not.toContainText(en.similar);
	await row('Moussa Traoré')
		.getByRole('button', { name: en.withdraw('Traore Moussa') })
		.click();
	await expect(row('Moussa Traoré')).toContainText(en.similar);
	await expect(row('Moussa Traoré')).not.toContainText(en.apart);
});

test('names are marked reviewed, and to review again', async ({ page }) => {
	const { bar, box, row } = await opened(page);
	for (const [press, status] of [
		[en.markReviewed, en.reviewed],
		[en.markToReview, en.toReview]
	]) {
		await box('Imam Diallo').check();
		await bar.getByRole('button', { name: press }).click();
		await expect(bar).toBeHidden();
		await expect(row('Imam Diallo')).toContainText(status);
	}
});

test('a label typed for some names is not kept for the next ones ticked', async ({ page }) => {
	const { bar, box, label } = await opened(page);
	await box('El Hadj Oumar Tall').check();
	await box('Oumar Tall').check();
	await bar.getByRole('button', { name: en.merge }).click();
	await label.fill('Tall, Oumar');
	await bar.getByRole('button', { name: en.clearSelection, exact: true }).click();
	await expect(bar).toBeHidden();

	await box('Moussa Traoré').check();
	await box('Traore Moussa').check();
	await expect(label).toHaveCount(0);
	await bar.getByRole('button', { name: en.merge }).click();
	await expect(label).toHaveValue('Moussa Traoré');
});
