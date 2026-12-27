// What a visitor can do on the website: step through two readings and correct one, order a
// concordance, show an article on its page, search, follow an address from before the guide was
// divided, see a screenshot whole, copy a command.

import { expect, test } from '@playwright/test';

test('the letter: from one difference to the next, and a correction', async ({ page }) => {
	await page.goto('/');
	const letter = page.locator('[data-letter]');
	const now = letter.locator('.mark.on');
	const b = letter.locator('[data-reading="b"]');
	const count = await letter.locator('.mark').count();
	const first = await now.textContent();

	await letter.locator('[data-step="1"]').click();
	await expect(now).not.toHaveText(first!);
	await expect(now).toHaveAttribute('aria-current', 'true');
	await expect(letter.locator('.spot.on')).toHaveCount(1);

	// Past the last one, the first again: as many steps as there are differences.
	for (let i = 1; i < count; i++) await letter.locator('[data-step="1"]').click();
	await expect(now).toHaveText(first!);

	const other = await b.textContent();
	await letter.locator('[data-use]').click();
	await expect(now).toHaveText(other!.trim());
	await expect(now).toHaveClass(/corrected/);

	await letter.locator('input').fill('44 m.');
	await letter.locator('input').press('Enter');
	await expect(now).toHaveText('44 m.');
	const note = letter.locator('.note');
	await expect(note).toContainText((await note.getAttribute('data-right'))!);
});

test('the concordance is put in another order', async ({ page }) => {
	await page.goto('/');
	const figure = page.locator('[data-concordance]');
	const after = () =>
		figure.locator('li').evaluateAll((all) => all.map((li) => (li as HTMLElement).dataset.after!));
	const before = await after();
	await figure.locator('[data-order="after"]').click();
	await expect(figure.locator('[data-order="after"]')).toHaveAttribute('aria-pressed', 'true');
	await expect(figure.locator('[data-order="before"]')).toHaveAttribute('aria-pressed', 'false');
	const sorted = await after();
	expect(sorted).not.toEqual(before);
	expect(sorted).toEqual([...before].sort((a, b) => a.localeCompare(b, 'en')));
});

test('an entry of the issue shows its article on the page', async ({ page }) => {
	await page.goto('/newspapers/');
	const issue = page.locator('[data-issue]');
	const entry = issue.locator('li').last();
	await entry.getByRole('button').click();
	await expect(entry.getByRole('button')).toHaveAttribute('aria-pressed', 'true');
	const number = await entry.getAttribute('data-entry');
	for (const place of await issue.locator('.place.on').all()) {
		await expect(place).toHaveAttribute('data-entry', number!);
	}
	await expect(issue.locator('.place.on').first()).toBeVisible();
});

test('the search finds a page in the language read', async ({ page }) => {
	await page.goto('/fr/');
	await page.keyboard.press('/');
	const dialog = page.locator('#search-dialog');
	const field = dialog.locator('input');
	await expect(field).toBeFocused();
	await field.fill('pseudonyme');
	const first = dialog.locator('ol a').first();
	await expect(first).toHaveAttribute('href', /\/fr\//);
	await field.fill('zzxqj');
	await expect(dialog.getByRole('status')).toContainText('zzxqj');
	await page.keyboard.press('Escape');
	await expect(dialog).toBeHidden();
	await page.goto('/guide/');
	await page.locator('header button.search').click();
	await field.fill('pseudonym');
	await expect(first).toHaveAttribute('href', /^\/(?!fr\/|guide\/fr\/)/);
	await first.click();
	await expect(page.locator('h1')).toBeVisible();
});

test('the search finds a word in quotation marks or after an apostrophe', async ({ page }) => {
	const dialog = page.locator('#search-dialog');
	const field = dialog.locator('input');
	const found = dialog.locator('ol a');
	const typed: [string, string[], string][] = [
		['/', ['"quick"', '“quick”', '--model'], 'zzxqj'],
		['/fr/', ["l'archive", 'l’export', "d'entretien", '«\u00a0archive\u00a0»'], "l'zzxqj"]
	];
	for (const [home, terms, nowhere] of typed) {
		await page.goto(home);
		await page.keyboard.press('/');
		for (const term of terms) {
			await field.fill(term);
			await expect(found.first(), term).toBeVisible();
			// A word no page holds is still said to be found nowhere, its article aside.
			await field.fill(nowhere);
			await expect(found, nowhere).toHaveCount(0);
			await expect(dialog.getByRole('status')).toContainText(nowhere);
		}
	}
});

test('an address from before the guide was divided leads to its section', async ({ page }) => {
	await page.goto('/guide/projects.html#pseudonyms');
	await expect(page).toHaveURL(/\/guide\/dictionary\.html#pseudonyms$/);
	await expect(page.locator('#pseudonyms')).toBeInViewport();
});

test('an address that cannot be read leaves a chapter its links and its copy buttons', async ({
	page
}) => {
	for (const section of ['100%', '%E9t%E9']) {
		await page.goto('about:blank');
		await page.goto(`/guide/install.html#${section}`);
		await expect(page.locator('.code button').first(), section).toBeAttached();
		await expect(page.locator('.prose h2 .anchor').first(), section).toBeAttached();
	}
});

test('a screenshot of the guide opens whole, and closes', async ({ page }) => {
	await page.goto('/guide/review.html');
	const figure = page.locator('figure[data-zoom]').first();
	await figure.getByRole('button').click();
	const whole = page.locator('dialog.zoom');
	await expect(whole.locator('img')).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(whole).toBeHidden();
});

const INSTALL = [
	'winget install 9MXT5555BZ1H -s msstore',
	'brew install --cask fmadore/tap/kalamu'
];
const CHECK = [
	expect.stringMatching(/^Get-FileHash \.\\Kalamu_[\d.]+_x64-setup\.exe$/),
	'shasum -a 256 -c SHA256SUMS --ignore-missing',
	'sha256sum -c SHA256SUMS --ignore-missing',
	expect.stringMatching(
		/^gh attestation verify Kalamu_[\d.]+_x64-setup\.exe --repo fmadore\/Kalamu$/
	)
];

for (const [path, copy, commands] of [
	['/', 'Copy', INSTALL],
	['/fr/', 'Copier', INSTALL],
	['/features/', 'Copy', INSTALL],
	['/fr/fonctions/', 'Copier', INSTALL],
	['/download/', 'Copy', [...INSTALL, ...CHECK]],
	['/fr/telecharger/', 'Copier', [...INSTALL, ...CHECK]]
] as const) {
	test(`${path}: every command is copied as it is typed`, async ({ page, context }) => {
		await context.grantPermissions(['clipboard-read', 'clipboard-write']);
		await page.goto(path);
		const taken: string[] = [];
		for (const button of await page.locator('button.copies').all()) {
			await expect(button).toHaveText(copy);
			const name = await button.getAttribute('aria-label');
			await button.click();
			taken.push(await page.evaluate(() => navigator.clipboard.readText()));
			expect(name).toBe(`${copy}: ${taken.at(-1)}`);
		}
		expect(taken).toEqual(commands);
	});
}

test('a command of the guide and a reference are copied', async ({ page, context }) => {
	await context.grantPermissions(['clipboard-read', 'clipboard-write']);
	const copied = () => page.evaluate(() => navigator.clipboard.readText());
	await page.goto('/guide/command-line-jobs.html');
	const blocks = page.locator('.code');
	expect(await blocks.count()).toBeGreaterThan(10);
	for (const block of await blocks.all()) {
		// Seen without the pointer over it, and beside the command, never over its end.
		const button = block.getByRole('button', { name: 'Copy' });
		await expect(button).toHaveCSS('opacity', '1');
		const [text, beside] = [await block.locator('pre').boundingBox(), await button.boundingBox()];
		expect(text!.x + text!.width).toBeLessThanOrEqual(beside!.x);
	}
	await blocks.first().getByRole('button').click();
	expect(await copied()).toBe(await blocks.first().locator('code').textContent());
	expect(await copied()).toMatch(/^kalamu-cli run --pipeline Letters scans\n.*[^\n]$/);
	await page.goto('/about/');
	await page.locator('.copyable button').first().click();
	expect(await copied()).toMatch(/^Madore, F\. \(\d{4}\)\. Kalamu \(Version [\d.]+\)/);
});

test('without JavaScript, the readings and the guide are still there', async ({ browser }) => {
	const context = await browser.newContext({ javaScriptEnabled: false });
	const page = await context.newPage();
	await page.goto('/');
	await expect(page.locator('.apparatus li').first()).toBeVisible();
	await expect(page.locator('button.copies').first()).toBeHidden();
	await expect(page.locator('[data-letter] input')).toBeHidden();
	await page.goto('/guide/review.html');
	await expect(page.locator('.prose h2').first()).toBeVisible();
	await context.close();
});
