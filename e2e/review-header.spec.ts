// #387: the review's header at 1280 × 800, the window the Store's screenshots are taken in, with
// the sidebar open. In French, whose labels are the longest, and in English: the header keeps
// one row, the file's name shows whole (a long one at least in part), and no button is cut.
// Narrower, its buttons give up their shortcut, then their labels, never their names.

import { expect, test, type Page } from '@playwright/test';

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
	await page.goto(`/?mock&view=${view}`);
	await page.waitForLoadState('networkidle');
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
		await page.goto('/?mock&view=review');
		await page.waitForLoadState('networkidle');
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
