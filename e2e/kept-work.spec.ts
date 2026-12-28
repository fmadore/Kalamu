// Work kept where it was easily lost: a description and a note not saved yet, a theme typed anew
// and the names of a recording's speakers, asked about before what would lose them; what was typed
// for the next interview, there again on coming back and asked about only as the window closes or
// Kalamu restarts; and Back once a job is deleted, which goes past its pages rather than to an
// empty one.

import { expect, test, type Page } from '@playwright/test';
import { onMac, openMock, openView } from './helpers.js';

const QUESTION = 'Your changes are not saved';

/** Answers the next question asked, and gives what it said. */
function answer(page: Page, accept: boolean): Promise<string> {
	return new Promise((said) =>
		page.once('dialog', (dialog) => {
			said(dialog.message());
			void (accept ? dialog.accept() : dialog.dismiss());
		})
	);
}

test('leaving a document asks about its description and its note', async ({ page }) => {
	const main = await openView(page, 'document');
	const fonds = main.getByRole('textbox', { name: 'Fonds or collection' });
	const before = await fonds.inputValue();
	await fonds.fill('Fonds AOF');
	let asked = answer(page, false);
	await main.locator('button.back').click();
	expect(await asked).toContain(QUESTION);
	await expect(fonds).toHaveValue('Fonds AOF');

	// Put back as it was, nothing is asked for it; a note begun is.
	await fonds.fill(before);
	const notes = main.getByRole('region', { name: 'Analytic memos & fieldnotes' });
	await notes.getByRole('button', { name: 'New memo' }).click();
	await notes.getByRole('textbox').last().fill('Seen on 3 May');
	asked = answer(page, false);
	await main.locator('button.back').click();
	expect(await asked).toContain(QUESTION);
	await expect(notes.getByRole('textbox').last()).toHaveValue('Seen on 3 May');
	asked = answer(page, true);
	await main.locator('button.back').click();
	await asked;
	await expect(fonds).toHaveCount(0);
});

test('Back goes past the pages of a job deleted', async ({ page }) => {
	const main = await openMock(page, 'idle&view=jobs');
	const name = (await main.getByRole('heading', { level: 1 }).textContent())?.trim() ?? '';
	await page.keyboard.press((await onMac(page)) ? 'Meta+n' : 'Control+n');
	await expect(main.getByRole('heading', { level: 1 })).toHaveText('New job');
	await page.keyboard.press('Alt+ArrowLeft');
	await expect(main.getByRole('heading', { level: 1 })).toHaveText(name);
	const asked = answer(page, true);
	await main.getByRole('button', { name: `Actions for “${name}”` }).click();
	await page.getByRole('menuitem', { name: 'Delete', exact: true }).click();
	expect(await asked).toContain(name);
	await expect(main.getByRole('heading', { level: 1 })).not.toHaveText(name);
	await page.keyboard.press('Alt+ArrowLeft');
	await expect(main.getByRole('heading', { level: 1 })).toBeVisible();
	await expect(main.getByRole('heading', { level: 1 })).not.toHaveText(name);
});

test('a theme typed anew is asked about before the review is left or another takes its place', async ({
	page
}) => {
	const main = await openView(page, 'review-interview');
	const pane = main.getByRole('region', { name: 'Answers' });
	const edit = (theme: string) => pane.getByRole('button', { name: `Edit “${theme}”` });
	const name = pane.getByRole('textbox', { name: 'Name' });
	const [first, second] = ['Apprendre en regardant', 'La tontine comme appui'];

	await edit(first).click();
	await name.fill('Apprendre par l’observation');
	// Another theme opened, one removed, or the screen left: each asks first.
	for (const away of [
		edit(second),
		pane.getByRole('button', { name: `Remove “${second}”` }),
		main.locator('button.back')
	]) {
		const asked = answer(page, false);
		await away.click();
		expect(await asked).toContain(QUESTION);
		await expect(name).toHaveValue('Apprendre par l’observation');
	}
	await expect(pane.getByRole('heading', { name: second })).toBeVisible();

	// Agreed to, the other theme opens and the first stands as it was.
	const asked = answer(page, true);
	await edit(second).click();
	await asked;
	await expect(name).toHaveValue(second);
	await expect(pane.getByRole('heading', { name: first })).toBeVisible();

	// Nothing typed, nothing asked: the theme before it goes, and the name typed after that is
	// saved on the theme it was typed for.
	await pane.getByRole('button', { name: `Remove “${first}”` }).click();
	await expect(pane.getByRole('heading', { name: first })).toHaveCount(0);
	await edit(second).click();
	await name.fill('La tontine');
	// Undo puts the theme before it back: what is typed is asked about first.
	const undo = page
		.getByRole('status')
		.filter({ hasText: `“${first}” removed` })
		.getByRole('button', { name: 'Undo' });
	const undone = answer(page, false);
	await undo.click();
	expect(await undone).toContain(QUESTION);
	await pane.getByRole('button', { name: 'Save', exact: true }).click();
	await expect(pane.getByRole('heading', { name: 'La tontine', exact: true })).toBeVisible();
	await expect(pane.getByRole('heading', { name: 'Le téléphone et les clientes' })).toBeVisible();
});

test('the names typed for the speakers stay while the text is corrected, and are asked about on leaving', async ({
	page
}) => {
	const main = await openView(page, 'review-audio');
	const first = main.getByRole('textbox', { name: 'Name for Speaker 1' });
	await first.fill('Awa Traoré');
	const correct = main.getByRole('button', { name: 'Correct', exact: true }).first();
	await correct.click();
	await expect(first).toHaveCount(0);
	await main.getByRole('button', { name: 'Discard changes' }).click();
	await expect(first).toHaveValue('Awa Traoré');
	// The recording's next piece has the same speakers.
	await main.getByRole('button', { name: 'Next', exact: true }).click();
	await expect(main.getByRole('combobox', { name: 'Review' })).toHaveValue('1');
	await expect(first).toHaveValue('Awa Traoré');

	const asked = answer(page, false);
	await main.locator('button.back').click();
	expect(await asked).toContain(QUESTION);
	await expect(first).toHaveValue('Awa Traoré');

	// Saved, they are asked about no more.
	await main.getByRole('button', { name: 'Save names' }).click();
	await expect(main.getByRole('region', { name: 'Reading text' })).toContainText('Awa Traoré');
	let questions = 0;
	page.on('dialog', (dialog) => {
		questions++;
		void dialog.accept();
	});
	await main.locator('button.back').click();
	await expect(first).toHaveCount(0);
	expect(questions).toBe(0);
});

test('what was typed for the next interview is there again, and only closing asks about it', async ({
	page
}) => {
	const main = await openView(page, 'project');
	const panes = main.getByRole('navigation', { name: 'Collections' });
	const open = async () => {
		await panes.getByRole('button', { name: 'Themes' }).click();
		await main.getByRole('button', { name: 'Prepare next interview…' }).click();
	};
	const guide = main.getByRole('textbox', { name: 'Interview guide (one theme per line)' });
	let questions = 0;
	page.on('dialog', (dialog) => {
		questions++;
		void dialog.dismiss();
	});

	await open();
	await guide.fill('Apprentissage\nTontine');
	await panes.getByRole('button', { name: 'Documents' }).click();
	await expect(guide).toHaveCount(0);
	await open();
	await expect(guide).toHaveValue('Apprentissage\nTontine');
	expect(questions).toBe(0);
	await page.evaluate(() => window.__kalamuCloseWindow?.());
	await expect.poll(() => questions).toBe(1);

	// The brief made from it stays too, and nothing typed is left to ask about.
	await main.getByRole('button', { name: 'Generate preparation brief' }).click();
	const brief = main.locator('.brief-result');
	await expect(brief).toBeVisible();
	await panes.getByRole('button', { name: 'Documents' }).click();
	await expect(brief).toHaveCount(0);
	await open();
	await expect(brief).toBeVisible();
	await page.evaluate(() => window.__kalamuCloseWindow?.());
	await expect
		.poll(() => page.evaluate(() => window.__kalamuWindow?.closed ?? window.__kalamuWindow?.quit))
		.toBe(true);
	expect(questions).toBe(1);
});

test('restarting to move the data folder asks about what was typed for the next interview', async ({
	page
}) => {
	const main = await openView(page, 'project');
	const panes = main.getByRole('navigation', { name: 'Collections' });
	await panes.getByRole('button', { name: 'Themes' }).click();
	await main.getByRole('button', { name: 'Prepare next interview…' }).click();
	const guide = main.getByRole('textbox', { name: 'Interview guide (one theme per line)' });
	await guide.fill('Apprentissage\nTontine');

	// The copy made, Kalamu restarts to use it: not through the window's closing guard (#653).
	await page
		.getByRole('navigation', { name: 'Jobs' })
		.getByRole('button', { name: 'Settings' })
		.click();
	await main.getByRole('tab', { name: 'Storage' }).click();
	const asked: string[] = [];
	page.on('dialog', (dialog) => {
		asked.push(dialog.message());
		// The move is agreed to; the restart is not.
		void (asked.length === 1 ? dialog.accept() : dialog.dismiss());
	});
	await main.getByRole('button', { name: 'Move…', exact: true }).click();
	const restart = main.getByRole('button', { name: 'Restart now' });
	await expect(restart).toBeEnabled({ timeout: 20_000 });
	expect(asked).toHaveLength(1);
	await restart.click();
	await expect.poll(() => asked.length).toBe(2);
	expect(asked[1]).toBe('Your changes are not saved. Leave and discard them?');

	// Not restarted: what was typed is still there.
	await page
		.getByRole('navigation', { name: 'Jobs' })
		.getByRole('button', { name: 'Projects', exact: true })
		.click();
	await main.getByRole('button', { name: /^Missions in French West Africa/ }).click();
	await panes.getByRole('button', { name: 'Themes' }).click();
	await main.getByRole('button', { name: 'Prepare next interview…' }).click();
	await expect(guide).toHaveValue('Apprentissage\nTontine');
});
