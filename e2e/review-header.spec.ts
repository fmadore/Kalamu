// #387: the review's header at 1280 × 800, the window the Store's screenshots are taken in, with
// the sidebar open. In French, whose labels are the longest, and in English: the header keeps
// one row, the file's name shows whole (a long one at least in part), and no button is cut.
// Narrower, its buttons give up their shortcut, then their labels, never their names.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { openView } from './helpers.js';

/** The reviews whose header holds the most, with whether the file's name is long enough that
 * it may be cut at its end. */
const VIEWS: { view: string; long?: boolean }[] = [
	{ view: 'review' },
	{ view: 'review-correction' },
	{ view: 'review-audio' },
	{ view: 'review-interview' },
	{ view: 'review-analysis-scan' },
	{ view: 'review-contents' },
	{ view: 'review-youtube', long: true }
];

async function open(page: Page, view: string): Promise<void> {
	await page.setViewportSize({ width: 1280, height: 800 });
	await openView(page, view);
	await expect(page.locator('.masthead h1')).toBeVisible();
	await page.evaluate(() => document.fonts.ready);
}

/** What the header shows: its rows, the file's name and each button, measured. */
function measure(page: Page) {
	return page.evaluate(() => {
		const header = document.querySelector<HTMLElement>('.masthead')!;
		const box = header.getBoundingClientRect();
		const parts = [...header.children].map((c) => c.getBoundingClientRect());
		const file = header.querySelector<HTMLElement>('h1')!;
		const back = header.querySelector<HTMLElement>('.names .back')!;
		const buttons = [...header.querySelectorAll<HTMLElement>('.actions button, .pager button')]
			.filter((b) => b.offsetParent !== null)
			.map((b) => {
				const r = b.getBoundingClientRect();
				return {
					name: b.getAttribute('aria-label') ?? b.textContent?.trim() ?? '',
					cut: b.scrollWidth > b.clientWidth + 1,
					inside: r.left >= box.left - 1 && r.right <= box.right + 1
				};
			});
		return {
			oneRow: parts.every((p) => p.top < parts[0].bottom - 1),
			file: { shown: file.clientWidth, whole: file.scrollWidth },
			back: { shown: back.clientWidth, whole: back.scrollWidth },
			buttons
		};
	});
}

for (const locale of ['fr-FR', 'en-US']) {
	test.describe(`the review's header in ${locale}`, () => {
		test.use({ locale });

		for (const { view, long } of VIEWS) {
			test(`${view} holds on one row at 1280 × 800`, async ({ page }) => {
				await open(page, view);
				const m = await measure(page);
				expect(m.oneRow, 'one row').toBe(true);
				// Whole, or a long one at least 16rem of it, cut at its end. Within a pixel, as
				// `fitRow` reads it: a name 176.4px wide is 176 shown and 177 whole, and not cut.
				const enough = (whole: number) => (long ? Math.min(whole, 256) : whole) - 1;
				expect(m.file.shown, 'the file name').toBeGreaterThanOrEqual(enough(m.file.whole));
				expect(m.back.shown, 'the job name').toBeGreaterThanOrEqual(enough(m.back.whole));
				for (const b of m.buttons) {
					expect(b.cut, `${b.name}: cut`).toBe(false);
					expect(b.inside, `${b.name}: inside the header`).toBe(true);
				}
			});
		}
	});
}

test('a button that gives up its label keeps its name and says it on hover', async ({ page }) => {
	// English, as the other specs find buttons: the text review's header with Compare, Correct,
	// Copy text and the page menu needs its labels gone at this width.
	await open(page, 'review-correction');
	const main = page.getByRole('main');
	for (const name of ['Compare', 'Correct']) {
		const button = main.getByRole('button', { name, exact: true });
		await expect(button).toBeVisible();
		await expect(button).toHaveAttribute('title', name);
	}
	await expect(main.getByRole('button', { name: /^Mark as reviewed/ })).toBeVisible();
	// Wider, with the sidebar closed, the labels come back.
	await page.setViewportSize({ width: 1600, height: 900 });
	const correct = main.getByRole('button', { name: 'Correct', exact: true });
	await expect(correct).toHaveText('Correct');
	// The header takes its steps again in the frame after its new width: waited for.
	await expect
		.poll(() => correct.evaluate((b) => b.querySelector('.label')!.clientWidth))
		.toBeGreaterThan(20);
});

test.describe('in French, the review', () => {
	test.use({ locale: 'fr-FR' });

	test('*Tracer une zone* goes under the switch in a narrow source pane, not past its edge', async ({
		page
	}) => {
		// French, whose two labels are wider than the source pane at its narrowest.
		await page.setViewportSize({ width: 1280, height: 800 });
		await openView(page, 'review');
		const main = page.getByRole('main');
		const source = main.getByRole('region', { name: 'Source' });
		await source.getByRole('button', { name: 'Afficher les zones de texte' }).click();
		const draw = source.getByRole('button', { name: 'Tracer une zone' });
		await expect(draw).toBeVisible();
		// The source pane at its narrowest, as the handle between the panes leaves it with Home.
		const handle = page.getByRole('separator', { name: 'Redimensionner la source et le texte' });
		await handle.focus();
		await handle.press('Home');
		await expect
			.poll(async () => Number(await handle.getAttribute('aria-valuenow')))
			.toBeLessThan(30);
		// The text pane begins where the source pane shows no more: a button past it is under it.
		const text = main.getByRole('region', { name: 'Texte lu' });
		const [edge, button] = [await text.boundingBox(), await draw.boundingBox()];
		if (!edge || !button) throw new Error('not drawn');
		expect(button.x + button.width).toBeLessThanOrEqual(edge.x + 1);
	});

	test('readings show the own reading field’s hint whole at 1280 × 800', async ({ page }) => {
		await open(page, 'review');
		const mark = page.locator('[data-entry]').first();
		await mark.scrollIntoViewIfNeeded();
		await mark.click();
		const field = page.getByRole('textbox', { name: 'Votre propre lecture' });
		await expect(field).toBeVisible();
		const fits = await field.evaluate((input: HTMLInputElement) => {
			const style = getComputedStyle(input);
			const context = document.createElement('canvas').getContext('2d')!;
			context.font = `${style.fontSize} ${style.fontFamily}`;
			const room =
				input.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
			return context.measureText(input.placeholder).width <= room;
		});
		expect(fits).toBe(true);
	});
});

/** #641: what the researcher chose at two places, one right after the other, on a disk so slow
 * that the first is still being saved when the second is chosen. */
test.describe('two readings used one right after the other', () => {
	const SLOW = '&save-slow=1500';

	/** The page's text, and its words `lemma`, marked where the two models differ. */
	async function reading(page: Page, extra = SLOW) {
		await page.setViewportSize({ width: 1280, height: 800 });
		const main = await openView(page, 'review', extra);
		const text = main.getByRole('region', { name: 'Reading text' });
		await expect(text.locator('[data-entry]')).toHaveCount(4);
		return { main, text };
	}

	/** Uses the researcher's `own` reading, or the other model's, at the words `lemma`. */
	async function use(page: Page, lemma: string, own?: string) {
		const text = page.getByRole('region', { name: 'Reading text' });
		await text.locator('[data-entry]', { hasText: lemma }).click();
		const readings = page.getByRole('dialog', { name: 'Choose the correct reading' });
		if (own === undefined) {
			await readings.getByRole('button', { name: /Use this reading/ }).click();
		} else {
			await readings.getByRole('textbox', { name: 'Your own reading' }).fill(own);
			await readings.getByRole('button', { name: 'Apply', exact: true }).click();
		}
	}

	/** Leaves the document and opens it again: its text is then the one stored. */
	async function reopened(page: Page, main: Locator) {
		await main.locator('button.back').click();
		await expect(main.getByRole('region', { name: 'Reading text' })).toHaveCount(0);
		await page.keyboard.press('Alt+ArrowLeft');
		return main.getByRole('region', { name: 'Reading text' });
	}

	test('both stay, whichever comes first in the text', async ({ page }) => {
		for (const order of [
			['3', 'minaret'],
			['minaret', '3']
		]) {
			const { main, text } = await reading(page);
			// Longer than the words it replaces, so every place after it moves.
			for (const lemma of order) {
				await use(page, lemma, lemma === '3' ? 'vingt-trois ou vingt-quatre' : undefined);
			}
			await expect(text).toContainText('réfection du marché');
			await expect(text).toContainText('le vingt-trois ou vingt-quatre mai');
			const again = await reopened(page, main);
			await expect(again).toContainText('Dakar, le vingt-trois ou vingt-quatre mai 1957');
			await expect(again).toContainText('pour la réfection du marché.');
		}
	});

	test('the second stays when the first could not be saved, and the first is said not to be', async ({
		page
	}) => {
		const { main, text } = await reading(page, `${SLOW}&save-refused`);
		await use(page, '3', 'vingt-trois');
		await use(page, 'minaret');
		await expect(text).toContainText('réfection du marché');
		await expect(main.getByText(/^The disk is full\./)).toBeVisible();
		const again = await reopened(page, main);
		await expect(again).toContainText('Dakar, le 3 mai 1957');
		await expect(again).toContainText('pour la réfection du marché.');
	});

	test('the readings opened meanwhile stay open at their own words', async ({ page }) => {
		const { main, text } = await reading(page);
		await use(page, '3', 'vingt-trois ou vingt-quatre');
		await text.locator('[data-entry]', { hasText: 'minaret' }).click();
		const readings = page.getByRole('dialog', { name: 'Choose the correct reading' });
		await expect(text).not.toContainText('vingt-trois');
		await expect(text).toContainText('le vingt-trois ou vingt-quatre mai');
		await expect(readings.locator('.pick')).toHaveText([/marché/]);
		await readings.locator('.pick').click();
		await expect(text).toContainText('réfection du marché');
		const again = await reopened(page, main);
		await expect(again).toContainText('Dakar, le vingt-trois ou vingt-quatre mai 1957');
		await expect(again).toContainText('pour la réfection du marché.');
	});

	test('the text opened to be corrected holds the one still being saved', async ({ page }) => {
		const { main } = await reading(page);
		await use(page, 'minaret');
		await main.getByRole('button', { name: 'Correct', exact: true }).first().click();
		const editor = main.locator('textarea.editor');
		await expect(editor).toHaveValue(/pour la réfection du marché\./);
		await editor.press('End');
		await main.getByRole('button', { name: /^Save/ }).click();
		await expect(editor).toHaveCount(0);
		const again = await reopened(page, main);
		await expect(again).toContainText('pour la réfection du marché.');
	});
});
