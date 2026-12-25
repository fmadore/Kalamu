// A page whose table a model wrote in HTML, against the sample data (`?mock&table`), in both
// engines: the review sets it as a table, and what it holds is still the text, character for
// character. A difference is marked in its cell and its readings open there; words are searched
// for, copied and corrected in the cells, never in the tags.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { openView, selectPhrase } from './helpers.js';
import { TABLE_PAGE } from '../src/lib/dev/mockTable.js';

test.describe.configure({ timeout: 60_000 });

async function openReview(page: Page): Promise<{ main: Locator; text: Locator; table: Locator }> {
	const main = await openView(page, 'review', '&table');
	const text = main.getByRole('region', { name: 'Reading text' });
	const table = text.getByRole('table');
	await expect(table).toBeVisible();
	return { main, text, table };
}

/** The words shown in each cell of a table, row by row. */
function cellsOf(table: Locator): Promise<string[][]> {
	return table.evaluate((el) =>
		[...(el as HTMLTableElement).rows].map((row) =>
			[...row.cells].map((cell) => {
				// An entity is drawn as the character it stands for, which `innerText` leaves out.
				const copy = cell.cloneNode(true) as HTMLElement;
				for (const e of copy.querySelectorAll<HTMLElement>('.entity'))
					e.textContent = e.dataset.stands ?? '';
				for (const hidden of copy.querySelectorAll('.kept')) hidden.remove();
				return (copy.textContent ?? '').replace(/\s+/g, ' ').trim();
			})
		)
	);
}

test('a table is set as a table, and the page still holds the text as the model wrote it', async ({
	page
}) => {
	const { text, table } = await openReview(page);
	await expect(table.getByRole('caption')).toHaveText('Écoles et élèves', { useInnerText: true });
	expect(await cellsOf(table)).toEqual([
		['Cercle', 'Écoles', 'Élèves', 'Observations'],
		['1956', '1957'],
		['Kayes', '12', '14', '1 312', 'Deux classes du soir ouvertes en janvier'],
		['Ségou', '9', '9', '1 040', ''],
		['Gao & Ansongo', '', '3', '187', 'École de campement'],
		['Total', '21', '26', '2 539', '']
	]);
	await expect(table.getByRole('columnheader', { name: 'Écoles' })).toHaveAttribute('colspan', '2');
	// No tag is seen on the page.
	expect(await text.evaluate((el) => (el as HTMLElement).innerText)).not.toMatch(/[<>]|&amp;/);
	const held = await text
		.locator('.t')
		.evaluateAll((lines) => lines.map((l) => l.textContent).join('\n'));
	expect(held).toBe(TABLE_PAGE);
	// The line after the table keeps its place in the count of the text's lines.
	await expect(text.locator('.line').last().locator('.n')).toHaveText('13');
});

test('a difference opens in its cell, and the reading chosen goes into it', async ({ page }) => {
	const { main, text, table } = await openReview(page);
	const readings = main.getByRole('region', { name: /readings/i });

	await table.getByRole('button', { name: '312' }).click();
	await main.getByRole('button', { name: /^812/ }).click();
	await expect.poll(async () => (await cellsOf(table))[2][3]).toBe('1 812');

	// A row the other model left out: its words alone are shown, the cells apart.
	await table.getByRole('button', { name: 'Ségou' }).click();
	const row = main.getByRole('button', { name: /no text/i });
	await expect(row).toBeVisible();
	await expect(main.getByText('Ségou | 9 | 9 | 1 040')).toBeVisible();
	await row.click();
	await expect.poll(async () => (await cellsOf(table)).length).toBe(5);
	await expect(readings).toBeHidden();

	// A figure where the first model saw an empty cell.
	const row3 = table.getByRole('row', { name: /campement/ });
	await row3.getByRole('cell').nth(1).getByRole('button').click();
	await main.getByRole('button', { name: /^2\b/ }).click();
	await expect
		.poll(async () => (await cellsOf(table))[3])
		.toEqual(['Gao & Ansongo', '2', '3', '187', 'École de campement']);

	// Words the first model left out of a sentence, which stand apart from those around them.
	await text.locator('.line').last().getByRole('button').click();
	await main.getByRole('button', { name: /et de Tombouctou/ }).click();
	await expect(text.locator('.line').last()).toContainText(
		'Les chiffres de Mopti et de Tombouctou sont attendus'
	);
});

test('words are searched for in the cells, never in the tags', async ({ page }) => {
	const { main } = await openReview(page);
	await main.getByRole('button', { name: 'Search', exact: true }).click();
	const box = main.getByRole('searchbox', { name: 'Search this document' });
	await box.fill('Gao & Ansongo');
	await expect(main.getByText('1 found')).toBeVisible();
	// Marked in its cell: the hidden characters (`&amp;`) are between its two ends.
	const marked = () =>
		page.evaluate(() =>
			[...(CSS.highlights.get('found') ?? [])].map((r) => (r as Range).toString())
		);
	await expect.poll(marked).toEqual(['Gao &amp; Ansongo']);
	await box.fill('td');
	await expect(main.getByText('Not found')).toBeVisible();
	await box.fill('rowspan');
	await expect(main.getByText('Not found')).toBeVisible();
});

test('cells selected are copied with a tab between them, and corrected where they stand', async ({
	page,
	context,
	browserName
}) => {
	if (browserName === 'chromium')
		await context.grantPermissions(['clipboard-read', 'clipboard-write']);
	const { main, table } = await openReview(page);
	const across = 'Kayes</td><td>12</td><td>14';
	await selectPhrase(page, across);
	await expect(page.getByRole('button', { name: 'Correct with a model…' })).toBeVisible();
	const at = await table.getByRole('cell', { name: 'Kayes' }).boundingBox();
	if (!at) throw new Error('no cell');
	await page.mouse.click(at.x + 20, at.y + at.height / 2, { button: 'right' });
	const menu = page.getByRole('menu', { name: 'What to do with the selected text' });
	await menu.getByRole('menuitem', { name: 'Copy' }).click();
	if (browserName === 'chromium')
		await expect
			.poll(() => page.evaluate(() => navigator.clipboard.readText()))
			.toBe('Kayes\t12\t14');

	// The correction holds the text as the model wrote it, open at the words selected.
	await selectPhrase(page, 'Total');
	await main.getByRole('button', { name: 'Correct', exact: true }).first().click();
	const editor = main.getByRole('textbox', { name: /^Correct / });
	await expect(editor).toHaveValue(TABLE_PAGE);
	await expect(editor).toBeFocused();
	expect(
		await editor.evaluate((el: HTMLTextAreaElement) =>
			el.value.slice(el.selectionStart, el.selectionEnd)
		)
	).toBe('Total');
});

test('a table is set in a compared text too', async ({ page }) => {
	const { main } = await openReview(page);
	await main.getByRole('button', { name: 'Compare', exact: true }).click();
	const tables = main.getByRole('table');
	await expect(tables).toHaveCount(2);
	const other = await cellsOf(tables.last());
	expect(other.map((row) => row[0])).toEqual(['Cercle', '1956', 'Kayes', 'Gao & Ansongo', 'Total']);
	expect(other[2][3]).toBe('1 812');
});

test('a table wider than its pane is scrolled on its own, from the keyboard too', async ({
	page
}) => {
	await page.setViewportSize({ width: 1000, height: 800 });
	const { text } = await openReview(page);
	const wide = text.getByRole('group', { name: 'Table' });
	await expect(wide).toBeAttached();
	expect(await wide.evaluate((el) => el.scrollLeft)).toBe(0);
	await wide.focus();
	await page.keyboard.press('ArrowRight');
	await expect.poll(() => wide.evaluate((el) => el.scrollLeft)).toBeGreaterThan(0);
	// The page around it does not scroll sideways.
	expect(await text.evaluate((el) => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(1);
});

test('a table typed in a correction is set as one, from the right when its words are Arabic', async ({
	page
}) => {
	const { main, text } = await openReview(page);
	await main.getByRole('button', { name: 'Correct', exact: true }).first().click();
	const rows = '<tr><th>المدينة</th><th>1956</th></tr><tr><td>باماكو</td><td>12</td></tr>';
	await main.getByRole('textbox', { name: /^Correct / }).fill(`Écoles\n<table>${rows}</table>`);
	await main.getByRole('button', { name: /^Save correction/ }).click();
	const table = text.getByRole('table');
	await expect(table).toBeVisible();
	expect(await cellsOf(table)).toEqual([
		['المدينة', '1956'],
		['باماكو', '12']
	]);
	const side = await table.evaluate((el) => {
		const [box, pane] = [el, el.closest('.t') ?? el].map((e) => e.getBoundingClientRect());
		const cells = [...(el as HTMLTableElement).rows[0].cells];
		const [first, second] = cells.map((c) => c.getBoundingClientRect().left);
		return { right: Math.abs(pane.right - box.right) < 2, fromTheRight: first > second };
	});
	expect(side).toEqual({ right: true, fromTheRight: true });
});
