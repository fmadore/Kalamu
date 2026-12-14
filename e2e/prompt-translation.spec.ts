// The default prompts read in the interface language (#435), against the sample data
// (`?mock&research`: the defaults as shipped, an edited one and two prompts of the
// researcher's own). In French an unmodified default's text is shown translated, read only and
// marked so, the English one click away; what Prompts saves and what New job sends stay the
// stored English whatever the interface language.

import { expect, test, type Page } from '@playwright/test';
import type { NewJob } from '../src/lib/bindings/NewJob.js';
import type { Preset } from '../src/lib/bindings/Preset.js';
import shippedPrompts from '../src/lib/i18n/defaultPrompts.json' with { type: 'json' };

test.describe.configure({ timeout: 60_000 });

const SHIPPED = shippedPrompts as Record<string, { instructions: string; user_prompt: string }>;

async function open(page: Page, view = 'prompts'): Promise<void> {
	await page.goto(`/?mock&research&view=${view}`);
	await page.waitForLoadState('networkidle');
}

/** The prompts Prompts asked the app to save, as sent. */
const saved = (page: Page) =>
	page.evaluate(() => window.__kalamuPresetsSaved ?? []) as Promise<Preset[]>;

/** The job New job asked for, without its files, which the sample data names anew. */
async function jobAsked(page: Page, task: RegExp, addFiles: string, start: RegExp) {
	await open(page, 'new');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: task }).click();
	await main.getByRole('button', { name: addFiles }).click();
	page.on('dialog', (d) => void d.accept());
	await page.getByRole('button', { name: start }).click();
	await expect.poll(() => page.evaluate(() => window.__kalamuJobAsked !== undefined)).toBe(true);
	const job = (await page.evaluate(() => window.__kalamuJobAsked)) as NewJob;
	return { task: job.task, setups: job.setups, settings: job.settings, output: job.output };
}

test('in English a default is shown and edited as stored, with no translation', async ({
	page
}) => {
	await open(page);
	await page.getByRole('button', { name: 'Printed or typed document Default' }).click();
	const editor = page.getByRole('region', { name: 'Printed or typed document' });
	await expect(editor.getByRole('note')).toHaveCount(0);
	const instructions = editor.getByLabel('Instructions (system prompt)');
	await expect(instructions).toHaveValue(SHIPPED['text_extraction.printed'].instructions);
	await expect(instructions).toBeEditable();
});

test.describe('in French', () => {
	test.use({ locale: 'fr-FR' });

	test('an unmodified default is shown translated, marked, the original one click away', async ({
		page
	}) => {
		await open(page);
		await page
			.getByRole('button', { name: 'Document imprimé ou dactylographié Par défaut' })
			.click();
		const editor = page.getByRole('region', { name: 'Document imprimé ou dactylographié' });
		const note = editor.getByRole('note');
		await expect(note).toContainText(
			'Traduction pour la lecture. Le modèle reçoit ce prompt en anglais, tel qu’il est enregistré.'
		);
		const instructions = editor.getByLabel('Instructions (prompt système)');
		await expect(instructions).toHaveValue(/^# Document imprimé ou dactylographié\n/);
		await expect(instructions).toHaveAttribute('readonly', '');
		await expect(instructions).toHaveAttribute('lang', 'fr');
		await expect(editor.getByLabel('Requête envoyée avec chaque page')).toHaveValue(
			'Transcrivez cette page en entier, en suivant les instructions données.'
		);
		// The translation banner must not crush the instructions box into the next field's label.
		const instructionsBox = await instructions.boundingBox();
		const nextFieldBox = await editor
			.getByText('Requête envoyée avec chaque page', { exact: true })
			.boundingBox();
		expect(instructionsBox).not.toBeNull();
		expect(nextFieldBox).not.toBeNull();
		expect(instructionsBox!.height).toBeGreaterThanOrEqual(120);
		expect(instructionsBox!.y + instructionsBox!.height).toBeLessThanOrEqual(nextFieldBox!.y + 1);

		await note.getByRole('button', { name: 'Afficher l’original' }).click();
		await expect(instructions).toHaveValue(SHIPPED['text_extraction.printed'].instructions);
		await expect(instructions).toBeEditable();
		await expect(instructions).toHaveAttribute('lang', 'en');
		await note.getByRole('button', { name: 'Afficher la traduction' }).click();
		await expect(instructions).toHaveValue(/^# Document imprimé/);
	});

	test('what is edited and saved is the stored English', async ({ page }) => {
		await open(page);
		await page
			.getByRole('button', { name: 'Document imprimé ou dactylographié Par défaut' })
			.click();
		const editor = page.getByRole('region', { name: 'Document imprimé ou dactylographié' });
		await editor.getByRole('button', { name: 'Afficher l’original' }).click();
		const instructions = editor.getByLabel('Instructions (prompt système)');
		await instructions.press('ControlOrMeta+End');
		await instructions.pressSequentially('\nKeep the page numbers.');
		// Edited: no longer the shipped English, so no longer translated.
		await expect(editor.getByRole('note')).toHaveCount(0);
		await editor.getByRole('button', { name: 'Enregistrer' }).click();
		await expect.poll(async () => (await saved(page)).length).toBe(1);
		const [sent] = await saved(page);
		const shipped = SHIPPED['text_extraction.printed'];
		expect(sent.instructions).toBe(`${shipped.instructions}\nKeep the page numbers.`);
		expect(sent.user_prompt).toBe(shipped.user_prompt);
	});

	test('an edited default and a prompt of the researcher’s own are shown as stored', async ({
		page
	}) => {
		await open(page);
		// Its name too is shown as the researcher saved it.
		await page.getByRole('button', { name: 'Newspaper or magazine Modifié' }).click();
		const edited = page.getByRole('region', { name: 'Newspaper or magazine' });
		await expect(edited.getByLabel('Instructions (prompt système)')).toHaveValue(
			'# Newspaper or magazine page…'
		);
		await expect(edited.getByRole('note')).toHaveCount(0);

		await page.getByRole('button', { name: /Market traders/ }).click();
		const own = page.getByRole('region', { name: /Market traders/ });
		await expect(own.getByLabel('Instructions (prompt système)')).toBeEditable();
		await expect(own.getByRole('note')).toHaveCount(0);
	});

	test('Duplicate in French makes a prompt of the researcher’s own with the French text', async ({
		page
	}) => {
		await open(page);
		await page.getByRole('button', { name: 'Tonalité du document Par défaut' }).click();
		const editor = page.getByRole('region', { name: 'Tonalité du document' });
		await editor.getByRole('button', { name: 'Dupliquer en français' }).click();

		await expect.poll(async () => (await saved(page)).length).toBe(1);
		const [sent] = await saved(page);
		expect(sent).toMatchObject({ id: '', name: 'Tonalité du document (copie)', builtin: false });
		expect(sent.instructions).toMatch(/^# Tonalité du document\n/);
		expect(sent.user_prompt).toBe(
			'Lisez le document ci-dessus et remplissez chaque champ, en suivant les instructions données.'
		);
		const tone = sent.schema?.fields.find((f) => f.key === 'tone');
		expect(tone?.label).toBe('Tonalité');
		// The model still answers, and Kalamu still stores, the English choices.
		expect(tone?.kind).toEqual({
			type: 'choice',
			values: ['Positive', 'Neutral', 'Negative', 'Mixed']
		});

		// The copy is opened as the researcher's own: its French text edited as written.
		const copy = page.getByRole('region', { name: 'Tonalité du document (copie)' });
		await expect(copy.getByLabel('Instructions (prompt système)')).toHaveValue(
			/^# Tonalité du document\n/
		);
		await expect(copy.getByLabel('Instructions (prompt système)')).toBeEditable();
		await expect(copy.getByRole('note')).toHaveCount(0);
		await expect(
			page.getByRole('button', { name: 'Tonalité du document (copie) Le vôtre' })
		).toBeVisible();
	});
});

test('New job sends the same job in French as in English', async ({ browser }) => {
	const english = await browser.newPage({ locale: 'en-GB' });
	const french = await browser.newPage({ locale: 'fr-FR' });
	const asked = await jobAsked(english, /^Extract text/, 'Add files', /^Start(?! over)/);
	expect(asked.setups[0].preset_id).toBe('text_extraction.printed');
	expect(
		await jobAsked(french, /^Extraire le texte/, 'Ajouter des fichiers', /^Lancer(?! le)/)
	).toEqual(asked);
	await english.close();
	await french.close();
});
