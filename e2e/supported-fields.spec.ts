// An analysis field whose answers come with the passages that show them (#670), against the sample
// data (`?mock`), in both engines: added in Prompts from the keyboard, one answer or several, saved
// as the engine reads it; the ready-made literature review's fields shown with what each answer
// holds and kept as they are; and New job saying, before Start, that a scan or a PDF has to be
// read into text first.

import { expect, test, type Page } from '@playwright/test';
import { openMock, openView, tabTo } from './helpers.js';
import type { Preset } from '../src/lib/bindings/Preset.js';

test.describe.configure({ timeout: 60_000 });

/** The prompts Prompts asked the app to save, as sent. */
const saved = (page: Page) =>
	page.evaluate(() => window.__kalamuPresetsSaved ?? []) as Promise<Preset[]>;

/** Prompts on *People, places and organisations*, whose fields are shown. */
async function openFields(page: Page) {
	const main = await openMock(page, 'view=prompts-analysis');
	const editor = main.getByRole('region', { name: 'People, places and organisations' });
	await expect(editor).toBeVisible();
	return editor;
}

test('an answer with supporting passages is added, limited and saved', async ({ page }) => {
	const editor = await openFields(page);
	const add = editor.getByRole('button', { name: 'Answer with supporting passages' });
	await add.focus();
	await page.keyboard.press('Enter');

	// The new field has the focus, named by nobody yet.
	const field = editor.getByRole('listitem').last();
	const name = field.getByRole('textbox', { name: 'Name' });
	await expect(name).toBeFocused();
	await page.keyboard.type('Archives used');
	const answer = field.getByRole('combobox', { name: 'Answer' });
	await expect(answer.locator('option:checked')).toHaveText('Answer with supporting passages');

	// What Kalamu checks and what it does not, and what can be quoted at all.
	await expect(field).toContainText('Whether a passage supports its answer is for you to say');
	await expect(field).toContainText('Only a text or a transcript can be quoted');

	// One answer unless said otherwise; several have a limit, never under two.
	const many = field.getByRole('combobox', { name: 'How many' });
	await expect(many.locator('option:checked')).toHaveText('One answer');
	await expect(field.getByRole('spinbutton', { name: 'At most' })).toHaveCount(0);
	await many.selectOption({ label: 'Several answers' });
	const most = field.getByRole('spinbutton', { name: 'At most' });
	await expect(most).toHaveValue('5');
	await most.fill('3');
	const counts = field.getByRole('textbox', { name: 'What counts as an answer' });
	await tabTo(page, counts);
	await page.keyboard.type('Only the archives the authors worked from.');

	await editor.getByRole('button', { name: 'Save', exact: true }).click();
	await expect.poll(async () => (await saved(page)).length).toBe(1);
	const [preset] = await saved(page);
	const kept = preset.schema!.fields.at(-1)!;
	expect(kept.label).toBe('Archives used');
	expect(kept.instructions).toBe('Only the archives the authors worked from.');
	expect(kept.kind).toMatchObject({ type: 'cited', max: 3, answer: true });
	// The answer itself is a field of its entry, so the review can correct it like any other.
	expect(kept.kind.type === 'cited' && kept.kind.fields.map((f) => [f.label, f.kind.type])).toEqual(
		[['Answer', 'text']]
	);
});

test('a field already there becomes one, and goes back to text', async ({ page }) => {
	const editor = await openFields(page);
	const field = editor.getByRole('listitem').first();
	const answer = field.getByRole('combobox', { name: 'Answer' });
	await answer.selectOption({ label: 'Answer with supporting passages' });
	await expect(field.getByRole('combobox', { name: 'How many' })).toBeVisible();
	// A reason is one more sentence with nothing to show it: not asked beside passages.
	await expect(field.getByRole('checkbox', { name: 'Ask for a reason' })).toHaveCount(0);
	await answer.selectOption({ label: 'Text' });
	await expect(field.getByRole('combobox', { name: 'How many' })).toHaveCount(0);
	await expect(field.getByRole('checkbox', { name: 'Ask for a reason' })).toBeVisible();
	await editor.getByRole('button', { name: 'Save', exact: true }).click();
	await expect.poll(async () => (await saved(page)).length).toBe(1);
	expect((await saved(page))[0].schema!.fields[0].kind).toEqual({ type: 'text' });
});

test('the literature review’s fields say what each answer holds, and stay as they are', async ({
	page
}) => {
	const main = await openMock(page, 'view=prompts-analysis');
	await main.getByRole('button', { name: /^Evidence for a literature review/ }).click();
	const editor = main.getByRole('region', { name: 'Evidence for a literature review' });
	const findings = editor.getByRole('listitem').nth(3);
	await expect(findings.getByRole('textbox', { name: 'Name' })).toHaveValue('Findings');
	await expect(findings).toContainText('Each entry holds: Finding, Whose, Reported from.');
	await expect(findings.getByRole('combobox', { name: 'Answer' })).toHaveCount(0);
	// The limitations are one answer in words, so they are the editor's own kind.
	const limits = editor.getByRole('listitem').nth(4);
	await expect(
		limits.getByRole('combobox', { name: 'Answer' }).locator('option:checked')
	).toHaveText('Answer with supporting passages');
	await expect(limits.getByRole('spinbutton', { name: 'At most' })).toHaveValue('5');
});

test('a table of contents has no answer with passages', async ({ page }) => {
	const main = await openMock(page, 'view=prompts');
	await main.getByRole('button', { name: /^Newspaper or magazine issue/ }).click();
	const answers = main.getByRole('combobox', { name: 'Answer' });
	await expect(answers).not.toHaveCount(0);
	await expect(
		answers.first().locator('option', { hasText: 'Answer with supporting passages' })
	).toHaveCount(0);
	await expect(main.getByRole('button', { name: 'Answer with supporting passages' })).toHaveCount(
		0
	);
});

test('New job says before Start that a scan has to be read into text', async ({ page }) => {
	const main = await openView(page, 'new');
	await main.getByRole('button', { name: /^Analyse texts/ }).click();
	const step = main.getByRole('region', { name: /^Which analysis should the model make\?/ });
	const entities = step.getByRole('radio', { name: /^People, places and organisations/ });
	const wait = main.getByText(
		'The prompt chosen quotes the text, and a scan, a PDF or a recording has none yet. Read these files into text first, then choose Use this text in a new job.'
	);
	await step.getByRole('radio', { name: /^Evidence for a literature review/ }).check();
	// Nothing to say while no file is there.
	await expect(wait).toHaveCount(0);
	await main.getByRole('button', { name: 'Add files' }).click();
	await expect(wait).toBeVisible();
	await expect(page.getByRole('button', { name: /^Start(?! over)/ })).toBeDisabled();
	// Another prompt reads the scans themselves.
	await entities.check();
	await expect(wait).toHaveCount(0);
	await expect(page.getByRole('button', { name: /^Start(?! over)/ })).toBeEnabled();
});

test.describe('in French', () => {
	test.use({ locale: 'fr-FR' });

	test('the kind of answer, its limit and the review’s fields are in French', async ({ page }) => {
		const main = await openMock(page, 'view=prompts-analysis');
		const editor = main.getByRole('region', { name: 'Personnes, lieux et organisations' });
		await editor.getByRole('button', { name: 'Réponse avec passages à l’appui' }).click();
		const field = editor.getByRole('listitem').last();
		await expect(field.getByRole('combobox', { name: 'Combien' })).toBeVisible();
		await field.getByRole('combobox', { name: 'Combien' }).selectOption('several');
		await expect(field.getByRole('spinbutton', { name: 'Au plus' })).toHaveValue('5');
		await expect(field).toContainText('Qu’un passage appuie bien sa réponse');

		page.on('dialog', (d) => void d.accept());
		await main.getByRole('button', { name: /^État de l’art/ }).click();
		const review = main.getByRole('region', { name: /^État de l’art/ });
		// The fields as they are sent, in English, as every default's are here.
		await expect(review.getByRole('listitem').nth(3)).toContainText(
			/Chaque entrée comprend\s: Finding, Whose, Reported from\./
		);

		// The researcher's own copy in French names what each answer holds in French.
		await review.getByRole('button', { name: 'Dupliquer en français' }).click();
		await expect.poll(async () => (await saved(page)).length).toBe(1);
		const [copy] = await saved(page);
		const findings = copy.schema!.fields[3];
		expect(findings.label).toBe('Résultats');
		const { kind } = findings;
		if (kind.type !== 'cited') throw new Error(kind.type);
		expect(kind.answer).toBe(true);
		expect(kind.fields.map((f) => f.label)).toEqual(['Résultat', 'De qui', 'Rapporté de']);
		// The choices stay as the model writes them.
		expect(kind.fields[1].kind).toEqual({
			type: 'choice',
			values: ["The authors' own", 'Reported from others']
		});
	});
});
