// An article read for a literature review, against the sample data (`?mock`), in both engines
// (#670): each answer over the passages that show it, with the page each stands on. A source the
// authors only discuss taken for one of theirs, and another author's finding taken for their own,
// are seen beside the words that show it, corrected and confirmed, what the model wrote kept in
// sight; an answer with no passage is told apart, put back, then given one; a passage opens on
// its page, at that one of its matches; one that stands in two places, one on a page corrected
// since and words that are not in the text are said to be so; and the same in French, from the
// keyboard, with no sideways scroll in a narrow window.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { openView } from './helpers.js';

test.describe.configure({ timeout: 60_000 });

const MOSQUES = 'The number of mosques doubled in ten years.';

/** The answers of the sample article's review, once its cards are drawn. */
async function answers(page: Page, extra = ''): Promise<Locator> {
	await openView(page, `review-evidence${extra}`);
	const pane = page.getByRole('main').getByRole('region', { name: 'Answers' });
	await expect(pane.getByRole('heading', { name: MOSQUES })).toBeVisible();
	return pane;
}

/** The card of the entry of field `field` that begins with `title`. */
const card = (pane: Locator, field: string, title: string) =>
	pane
		.getByRole('group', { name: field, exact: true })
		.locator('[data-entry]')
		.filter({ has: pane.page().getByRole('heading', { name: title }) });

test('each answer stands over its passages, and says what was checked and what was not', async ({
	page
}) => {
	const pane = await answers(page);
	await expect(
		pane.getByText(
			'Whether they support the answer is for you to say: read them, then press Confirm.'
		)
	).toBeVisible();
	const women = card(pane, 'Findings', 'Women pay the most regular contributions');
	await expect(women.locator('blockquote')).toHaveText(
		'les femmes versent les cotisations les plus régulières, sans siéger au comité'
	);
	await expect(women.getByText('Page 3')).toBeVisible();
	await expect(women).toContainText("Whose The authors' own");

	// Words the model gave as the article's: said to be the model's, in no quotation.
	const mosques = card(pane, 'Findings', MOSQUES);
	await expect(
		mosques.getByText('The model also quoted words that are not in the text:')
	).toBeVisible();
	await expect(mosques.getByText('Les mosquées ont doublé depuis 2005.')).toBeVisible();
	await expect(mosques.locator('blockquote')).toHaveCount(1);
	// A sentence that stands on two pages, the model not having said which.
	await expect(
		card(pane, 'Findings', 'The committee gives an account').getByText(
			'These words stand in several places, and the model did not say which. Check that this is the right one.'
		)
	).toBeVisible();
	await expect(pane.getByText('The text has been corrected here since')).toHaveCount(0);
});

test('a finding that is another author’s is corrected beside its passage, then confirmed', async ({
	page
}) => {
	const pane = await answers(page);
	const mosques = card(pane, 'Findings', MOSQUES);
	await mosques.getByRole('button', { name: `Edit “${MOSQUES}”` }).focus();
	await page.keyboard.press('Enter');
	// An answer is a sentence: typed in a box, with its choice in the interface's words.
	const form = pane.locator('[data-entry="1"] .edit');
	await expect(form.getByRole('textbox', { name: 'Finding' })).toBeFocused();
	await form.getByRole('combobox', { name: 'Whose' }).selectOption('Reported from others');
	await form.getByRole('textbox', { name: 'Reported from' }).fill('Sylla (2015)');
	await form.getByRole('button', { name: 'Save' }).click();
	await expect(mosques).toContainText('Whose Reported from others');
	await expect(mosques).toContainText('Reported from Sylla (2015)');
	// What the model wrote stays in sight under what was corrected.
	await expect(mosques.getByText("Whose, as the model wrote it: The authors' own")).toBeVisible();
	await expect(mosques.getByRole('button', { name: `Edit “${MOSQUES}”` })).toBeFocused();

	const confirm = mosques.getByRole('button', { name: `Confirm “${MOSQUES}”` });
	await expect(confirm).toHaveAttribute('aria-pressed', 'false');
	await confirm.focus();
	await page.keyboard.press('Enter');
	await expect(mosques.getByText('Confirmed by you')).toBeVisible();
	await expect(confirm).toHaveAttribute('aria-pressed', 'true');
	await expect(confirm).toBeFocused();
	// The button that confirms takes it back.
	await page.keyboard.press('Enter');
	await expect(mosques.getByText('Confirmed by you')).toHaveCount(0);
	await expect(confirm).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(mosques.getByText('Confirmed by you')).toBeVisible();
	// So does a change to what was confirmed: a passage taken away.
	await mosques.getByRole('button', { name: /^Remove the quotation/ }).click();
	await expect(mosques.getByText('Confirmed by you')).toHaveCount(0);
	await expect(mosques.getByText('No passage supports this yet.')).toBeVisible();
	await expect(confirm).toHaveCount(0);
	await page.getByRole('status').getByRole('button', { name: 'Undo' }).click();
	await expect(mosques.getByText('Confirmed by you')).toBeVisible();
});

/** Selects `words` in the article beside the answers. */
async function select(page: Page, words: string): Promise<void> {
	await page.evaluate((words) => {
		const sheet = document.querySelector('.source .desk.document');
		const walker = document.createTreeWalker(sheet!, NodeFilter.SHOW_TEXT);
		for (let node = walker.nextNode(); node; node = walker.nextNode()) {
			const at = node.textContent?.indexOf(words) ?? -1;
			if (at < 0) continue;
			const range = document.createRange();
			range.setStart(node, at);
			range.setEnd(node, at + words.length);
			getSelection()?.removeAllRanges();
			getSelection()?.addRange(range);
			return;
		}
		throw new Error(`${words} is not in the article`);
	}, words);
}

test('an answer no passage shows is told apart, put back, and given its passage', async ({
	page
}) => {
	const pane = await answers(page);
	const sources = pane.getByRole('group', { name: 'Sources and data', exact: true });
	const apart = sources.getByRole('region', { name: '1 answer without a passage' });
	await expect(apart).toContainText('The town hall’s archives');
	await expect(apart).toContainText(
		'Les archives de la mairie de Pikine complètent les entretiens.'
	);
	await expect(sources.locator('[data-entry]')).toHaveCount(3);

	await apart.getByRole('button', { name: 'Put back “The town hall’s archives”' }).focus();
	await page.keyboard.press('Enter');
	await expect(apart).toHaveCount(0);
	const archives = card(pane, 'Sources and data', 'The town hall’s archives');
	await expect(archives).toHaveAttribute('data-entry', '3');
	await expect(archives.getByRole('button', { name: /^Edit/ })).toBeFocused();
	// Nothing to confirm before it has a passage.
	await expect(archives.getByText('No passage supports this yet.')).toBeVisible();
	await expect(archives.getByRole('button', { name: /^Confirm/ })).toHaveCount(0);

	await select(page, 'Les archives de la mairie n’ont pas pu être consultées.');
	await page.keyboard.press('Shift+F10');
	await page
		.getByRole('menu', { name: 'Add as a quotation' })
		.getByRole('menuitem', { name: 'The town hall’s archives' })
		.click();
	await expect(archives.locator('blockquote')).toHaveText(
		'Les archives de la mairie n’ont pas pu être consultées.'
	);
	await expect(archives.getByText('Page 2')).toBeVisible();
	await expect(archives.getByRole('button', { name: /^Confirm/ })).toBeVisible();

	// The passage says they were not used: the role is corrected from it.
	await archives.getByRole('button', { name: /^Edit/ }).click();
	await pane.getByRole('combobox', { name: 'Role' }).selectOption('Only discussed');
	await pane.getByRole('button', { name: 'Save' }).click();
	await expect(archives).toContainText('Role Only discussed');
});

test('a passage opens on its page, at that one of its matches', async ({ page }) => {
	const pane = await answers(page);
	const friday = card(pane, 'Findings', 'The committee gives an account');
	await friday.getByRole('button', { name: 'Show in the text: Page 3' }).click();
	await expect(page.locator('mark.quoted')).toHaveText(
		'Le comité rend ses comptes après la prière du vendredi.'
	);

	await friday.getByRole('button', { name: 'Open the page: Page 3' }).click();
	const main = page.getByRole('main');
	await expect(main).toContainText('ba-2019.pdf');
	await expect(main.locator('select.pages')).toHaveValue('2');
	await expect(main.getByRole('region', { name: 'Reading text' })).toContainText(
		'Sylla (2015) montre que le nombre de mosquées a doublé'
	);
	// The page's image is beside it, and the words are found in its text.
	await expect(main.getByRole('searchbox')).toHaveValue(
		'Le comité rend ses comptes après la prière du vendredi.'
	);
	await expect(main.locator('.summary')).toHaveText('1 of 2');
	await expect
		.poll(() =>
			page.evaluate(() =>
				[...(CSS.highlights.get('found-now') ?? [])].map((r) => (r as Range).toString())
			)
		)
		.toEqual(['Le comité rend ses comptes après la prière du vendredi.']);
});

test('a page corrected since is said under its passage; without the extraction no page opens', async ({
	page
}) => {
	let pane = await answers(page, '&evidence-changed');
	const forty = card(pane, 'Sources and data', 'Forty interviews');
	await expect(
		forty.getByText('The text has been corrected here since the analysis read it.')
	).toBeVisible();
	await expect(pane.getByText('The text has been corrected here since')).toHaveCount(1);

	pane = await answers(page, '&evidence-gone');
	await expect(pane.getByRole('button', { name: /^Show in the text/ }).first()).toBeVisible();
	await expect(pane.getByRole('button', { name: /^Open the page/ })).toHaveCount(0);
});

test('a narrow window scrolls down only', async ({ page }) => {
	await page.setViewportSize({ width: 860, height: 700 });
	const pane = await answers(page, '&evidence-changed');
	expect(await pane.evaluate((el) => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(1);
	// The passage's button to take it away stays beside its words.
	const forty = card(pane, 'Sources and data', 'Forty interviews');
	const words = await forty.locator('blockquote').boundingBox();
	const away = await forty.getByRole('button', { name: /^Remove the quotation/ }).boundingBox();
	expect(away?.y).toBeCloseTo(words?.y ?? -1, 0);
});

test.describe('in French', () => {
	test.use({ locale: 'fr-FR' });

	test('the cards, what was left out and the page speak French', async ({ page }) => {
		await openView(page, 'review-evidence&names=fr');
		const pane = page.getByRole('main').getByRole('region', { name: 'Réponses' });
		const title = 'Le nombre de mosquées a doublé en dix ans.';
		await expect(pane.getByRole('heading', { name: title })).toBeVisible();
		await expect(pane.getByRole('region', { name: '1 réponse sans passage' })).toHaveCount(2);
		await pane.getByRole('button', { name: `Confirmer « ${title} »` }).click();
		await expect(pane.getByText('Confirmée par vous')).toBeVisible();
		await expect(
			pane.getByRole('button', { name: 'Ouvrir la page : Page 3' }).first()
		).toBeVisible();
	});
});
