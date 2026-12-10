// New job's model, then its prompt, as two steps
// (docs/decisions/2026-12-02-new-job-prompt-as-its-own-step.md): the prompts shown with what each
// does, a model that takes none said so, Prompts opened on the prompt and left with Back for the
// form as it was, and a comparison choosing once or for each model. And what a form left at its
// defaults sends, compared with what it sent before the steps were split. Against the sample data
// (`?mock`).

import { expect, test, type Page } from '@playwright/test';
import type { NewJob } from '../src/lib/bindings/NewJob.js';

const PROMPT = 'Which prompt should the model follow?';

async function open(page: Page, extra = ''): Promise<ReturnType<Page['getByRole']>> {
	await page.goto(`/?mock&view=new${extra}`);
	await page.waitForLoadState('networkidle');
	return page.getByRole('main');
}

/** The job New job asked for last, without its files, which the sample data names anew. */
async function asked(page: Page) {
	await expect.poll(() => page.evaluate(() => window.__kalamuJobAsked !== undefined)).toBe(true);
	const job = (await page.evaluate(() => window.__kalamuJobAsked)) as NewJob;
	return { task: job.task, setups: job.setups, settings: job.settings, output: job.output };
}

/** Start pressed, the question about sending files to a provider agreed to. */
async function start(page: Page) {
	page.on('dialog', (d) => void d.accept());
	await page.getByRole('button', { name: /^Start(?! over)/ }).click();
	return asked(page);
}

const OUTPUT = {
	formats: ['txt', 'docx', 'json'],
	destination: { kind: 'beside_sources' },
	options: { piece_markers: true, speaker_labels: true, timestamps: true }
};
const OPTIONS = { temperature: null, diarize: false, timestamps: false, speakers: null };
const SETTINGS = { languages: { mode: 'auto' }, sample_pages: null, pace: 'fast' };
const gemini = (preset: string) => ({
	provider: 'gemini',
	model: 'gemini-4-hydrogen',
	preset_id: preset,
	label: null,
	options: OPTIONS
});

// Recorded from main before the steps were split (6b3614fd), the form left as it opens.
const BEFORE = {
	extract: {
		task: 'text_extraction',
		setups: [gemini('text_extraction.printed')],
		settings: { ...SETTINGS, line_breaks: 'running_text' },
		output: OUTPUT
	},
	analysis: {
		task: 'analysis',
		setups: [gemini('analysis.entities')],
		settings: { ...SETTINGS, line_breaks: null },
		output: OUTPUT
	},
	contents: {
		task: 'contents',
		setups: [
			{
				...gemini('contents.periodical'),
				merge: { provider: 'gemini', model: 'gemini-3.5-flash-lite' }
			}
		],
		settings: { ...SETTINGS, line_breaks: null },
		output: { ...OUTPUT, formats: ['markdown', 'xlsx'] }
	},
	compare: {
		task: 'text_extraction',
		setups: [
			gemini('text_extraction.printed'),
			{ ...gemini('text_extraction.printed'), provider: 'anthropic', model: 'claude-sonnet-5-5' }
		],
		settings: { ...SETTINGS, line_breaks: 'running_text' },
		output: OUTPUT
	}
};

for (const [name, task, compare] of [
	['extract', /^Extract text/, false],
	['analysis', /^Analyse texts/, false],
	['contents', /^Detailed table of contents/, false],
	['compare', /^Extract text/, true]
] as const) {
	test(`a form left at its defaults sends what it sent before (${name})`, async ({ page }) => {
		const main = await open(page);
		await main.getByRole('button', { name: task }).click();
		await main.getByRole('button', { name: 'Add files' }).click();
		if (compare) await main.getByRole('button', { name: 'Compare with another model' }).click();
		expect(await start(page)).toEqual(BEFORE[name]);
	});
}

test('the model comes first, then the prompts, each shown with what it does', async ({ page }) => {
	const main = await open(page);
	const model = main.getByRole('region', { name: /^Which model should do the work\?/ });
	const prompt = main.getByRole('region', { name: new RegExp(`^${PROMPT.replace('?', '\\?')}`) });
	await expect(model.getByRole('combobox', { name: 'Provider' })).toBeVisible();
	// The prompt is no longer one of the model's fields.
	await expect(model.getByRole('radio')).toHaveCount(0);
	const box = (l: ReturnType<Page['getByRole']>) => l.boundingBox().then((b) => b?.y ?? 0);
	expect(await box(prompt)).toBeGreaterThan(await box(model));

	// One group of radio buttons, named by the step, each a prompt and its description.
	const group = prompt.getByRole('radiogroup', { name: PROMPT });
	const printed = group.getByRole('radio', { name: /^Printed or typed document/ });
	const newspaper = group.getByRole('radio', { name: /^Newspaper or magazine/ });
	await expect(printed).toBeChecked();
	await expect(printed).toHaveAccessibleName(
		'Printed or typed document Books, reports, typed letters and forms in any language, left to right or right to left; spelling kept as printed.'
	);
	await expect(group).toContainText('Article by article across the columns');

	// The keyboard moves the choice as in any group of radio buttons.
	await printed.focus();
	await page.keyboard.press('ArrowRight');
	await expect(newspaper).toBeChecked();
	await expect(newspaper).toBeFocused();
	await page.keyboard.press('ArrowLeft');
	await expect(printed).toBeChecked();

	await newspaper.check();
	await main.getByRole('button', { name: 'Add files' }).click();
	expect((await start(page)).setups[0].preset_id).toBe('text_extraction.newspaper');
});

test('an analysis’s step asks which analysis, and lists what it fills in', async ({ page }) => {
	const main = await open(page);
	await main.getByRole('button', { name: /^Analyse texts/ }).click();
	const step = main.getByRole('region', { name: /^Which analysis should the model make\?/ });
	const group = step.getByRole('radiogroup', { name: 'Which analysis should the model make?' });
	await expect(
		group.getByRole('radio', { name: /^People, places and organisations/ })
	).toBeChecked();
	await expect(step).toContainText('Fills in People · Places · Subjects');
	await group.getByRole('radio', { name: /^Tone of the document/ }).check();
	await expect(step).not.toContainText('Fills in People');
});

test('a model that takes no prompt is said so, in place of the choice', async ({ page }) => {
	const main = await open(page);
	await main
		.getByRole('combobox', { name: 'Provider' })
		.first()
		.selectOption({ label: 'Tesseract (on this computer)' });
	const step = main.getByRole('region', { name: /^Which prompt should the model follow\?/ });
	await expect(step).toContainText(
		'Tesseract 5 takes no prompt: it works its own way, so there is nothing to choose here.'
	);
	await expect(step.getByRole('radio')).toHaveCount(0);
	await expect(step.getByRole('combobox')).toHaveCount(0);
});

test('past ten prompts, a list with the chosen prompt’s description under it', async ({ page }) => {
	const main = await open(page, '&many-prompts');
	const step = main.getByRole('region', { name: /^Which prompt should the model follow\?/ });
	await expect(step.getByRole('radio')).toHaveCount(0);
	const list = step.getByRole('combobox', { name: PROMPT });
	await expect(list.locator('option')).toHaveCount(11);
	await expect(list).toHaveAccessibleDescription(
		'Books, reports, typed letters and forms in any language, left to right or right to left; spelling kept as printed.'
	);
	await list.selectOption({ label: 'Parish register 1890' });
	await expect(step).toContainText(
		'Baptisms and burials of the register begun in 1890, names kept as written.'
	);
	await main.getByRole('button', { name: 'Add files' }).click();
	expect((await start(page)).setups[0].preset_id).toBe('user-page-3');
});

test('Prompts opens on the chosen prompt, and Back returns to the form with its files', async ({
	page
}) => {
	const main = await open(page);
	await main.getByRole('button', { name: /^Analyse texts/ }).click();
	await main.getByRole('button', { name: 'Add files' }).click();
	const files = main.getByRole('button', { name: /^Remove / });
	await expect(files).not.toHaveCount(0);
	const added = await files.count();
	const step = main.getByRole('region', { name: /^Which analysis should the model make\?/ });
	await step.getByRole('radio', { name: /^Interview: themes and quotations/ }).check();
	await expect(step).toContainText('This form stays as you left it, files included.');
	await step.getByRole('button', { name: 'Read or change these instructions in Prompts' }).click();

	// Prompts, on the prompt chosen.
	await expect(main.getByRole('heading', { level: 1, name: 'Prompts' })).toBeVisible();
	await expect(main.getByRole('textbox', { name: 'Name' }).first()).toHaveValue(
		'Interview: themes and quotations'
	);
	const description = main.getByRole('textbox', { name: 'Description', exact: true }).first();
	await description.fill('Themes and quotations, for my oral history project.');

	// Unsaved: Back asks first, and staying keeps the edit.
	const back = main.getByRole('button', { name: 'Back to New job' });
	let question = '';
	page.once('dialog', (d) => {
		question = d.message();
		void d.dismiss();
	});
	await back.click();
	await expect.poll(() => question).toBe('Your changes are not saved. Leave and discard them?');
	await expect(description).toHaveValue('Themes and quotations, for my oral history project.');
	await main.getByRole('button', { name: 'Save', exact: true }).click();
	await expect(main.getByRole('button', { name: 'Save', exact: true })).toBeDisabled();

	// Back: the form as it was left, the files there, the prompt chosen with its new words.
	await back.click();
	await expect(main.getByRole('heading', { level: 1, name: 'New job' })).toBeVisible();
	await expect(files).toHaveCount(added);
	await expect(
		step.getByRole('radio', { name: /^Interview: themes and quotations/ })
	).toBeChecked();
	await expect(step).toContainText('Themes and quotations, for my oral history project.');
});

test('a comparison chooses the prompt once, or for each model', async ({ page }) => {
	const main = await open(page);
	await main.getByRole('button', { name: 'Add files' }).click();
	await main.getByRole('button', { name: 'Compare with another model' }).click();
	const step = main.getByRole('region', { name: /^Which prompt should the model follow\?/ });
	await expect(step).toContainText('Every model compared gets the same instructions.');
	await expect(step.getByRole('radiogroup')).toHaveCount(1);
	await step.getByRole('radio', { name: /^Newspaper or magazine/ }).check();

	// For each model: a list each, named by its letter and model, starting from the shared one.
	const split = step.getByRole('button', { name: 'Choose separately for each model' });
	// From the keyboard, as WebKit, like Safari, gives a clicked button no focus.
	await split.focus();
	await page.keyboard.press('Enter');
	const join = step.getByRole('button', { name: 'Choose once for every model' });
	await expect(join).toBeFocused();
	const a = step.getByRole('combobox', { name: 'A · Gemini 4 Hydrogen' });
	const b = step.getByRole('combobox', { name: 'B · Claude Sonnet 5.5' });
	await expect(a.locator('option:checked')).toHaveText('Newspaper or magazine');
	await expect(b.locator('option:checked')).toHaveText('Newspaper or magazine');
	await b.selectOption({ label: 'Printed or typed document' });
	await expect(step).toContainText('Books, reports, typed letters');
	const sent = await start(page);
	expect(sent.setups.map((s) => s.preset_id)).toEqual([
		'text_extraction.newspaper',
		'text_extraction.printed'
	]);
});

test('set-ups whose prompts differ open on a choice for each, and join on the first’s', async ({
	page
}) => {
	const main = await open(page);
	await main.getByRole('button', { name: 'Compare with another model' }).click();
	const step = main.getByRole('region', { name: /^Which prompt should the model follow\?/ });
	await step.getByRole('button', { name: 'Choose separately for each model' }).click();
	await step
		.getByRole('combobox', { name: 'B · Claude Sonnet 5.5' })
		.selectOption({ label: 'Newspaper or magazine' });
	await step.getByRole('button', { name: 'Choose once for every model' }).click();
	const group = step.getByRole('radiogroup', { name: PROMPT });
	await expect(group.getByRole('radio', { name: /^Printed or typed document/ })).toBeChecked();
	await main.getByRole('button', { name: 'Add files' }).click();
	expect((await start(page)).setups.map((s) => s.preset_id)).toEqual([
		'text_extraction.printed',
		'text_extraction.printed'
	]);
});

test('a model compared that takes no prompt is named, and the choice is the others’', async ({
	page
}) => {
	const main = await open(page);
	await main.getByRole('button', { name: 'Compare with another model' }).click();
	await main
		.getByRole('combobox', { name: 'Provider' })
		.nth(1)
		.selectOption({ label: 'Tesseract (on this computer)' });
	const step = main.getByRole('region', { name: /^Which prompt should the model follow\?/ });
	await expect(step).toContainText(
		'Tesseract 5 takes no prompt: this choice is for the other models.'
	);
	// One model left to choose for: one choice, no switch.
	await expect(step.getByRole('radiogroup', { name: PROMPT })).toBeVisible();
	await expect(step.getByRole('button', { name: 'Choose separately for each model' })).toHaveCount(
		0
	);
});

test('in French, the steps ask their questions in plain words', async ({ page }) => {
	const main = await open(page, '&lang=fr');
	await expect(
		main.getByRole('heading', { name: 'Quel modèle doit faire le travail ?' })
	).toBeVisible();
	await expect(
		main.getByRole('radiogroup', { name: 'Quel prompt le modèle doit-il suivre ?' })
	).toBeVisible();
	await expect(main).toContainText(
		'Ce formulaire reste tel que vous l’avez laissé, fichiers compris.'
	);
});

test('“Does it speak of my question?” asks for the question, and Start waits for it (#51)', async ({
	page
}) => {
	const main = await open(page);
	await main.getByRole('button', { name: /^Analyse texts/ }).click();
	await main.getByRole('button', { name: 'Add files' }).click();
	const step = main.getByRole('region', { name: /^Which analysis should the model make\?/ });
	const box = step.getByRole('textbox', { name: 'Your research question' });
	// Not asked for another analysis.
	await expect(box).toHaveCount(0);
	await step.getByRole('radio', { name: /^Does it speak of my question\?/ }).check();
	await expect(box).toBeVisible();
	const startButton = page.getByRole('button', { name: /^Start(?! over)/ });
	await expect(startButton).toBeDisabled();
	await expect(main).toContainText('Write your research question under the analysis chosen.');

	await box.fill('  What the market women asked of the town council  ');
	await expect(startButton).toBeEnabled();
	const job = await start(page);
	expect(job.setups[0].preset_id).toBe('analysis.screening');
	expect(job.setups[0].options.question).toBe('What the market women asked of the town council');
});
