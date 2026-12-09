// A project kept on this computer (#282), where work is asked of a job rather than of the
// project: the review's passage dialog and a sample's page offer only engines on this computer,
// and say why. `?kept` keeps the sample project, whose documents the sample jobs read
// (src/lib/dev/mockProjects.ts). That the engine refuses any other is Rust's, tested in
// `crates/engine/src/tests/kept.rs`.

import { expect, test, type Page } from '@playwright/test';

test.describe.configure({ timeout: 60_000 });

const NOTE =
	'The project “Missions in French West Africa” is kept on this computer: only engines on this computer are offered.';
const PHRASE = "plus de deux cents fidèles autour de l'imam";

type Asked = { cmd: string; args: Record<string, unknown> }[];
const asked = (page: Page) =>
	page.evaluate(() => (window as unknown as { __kalamuSample?: Asked }).__kalamuSample ?? []);

/** The names of a picker's choices. */
const options = (page: Page, select: ReturnType<Page['getByRole']>) =>
	select.locator('option').allTextContents();

/** Selects `phrase` in the text shown, across the marks that may cut it, as a pointer would. */
async function select(page: Page, phrase = PHRASE): Promise<void> {
	await page.evaluate((phrase) => {
		const root = document.querySelector('.text.numbered');
		if (!root) throw new Error('no text');
		for (const line of root.querySelectorAll('.line .t')) {
			const walker = document.createTreeWalker(line, NodeFilter.SHOW_TEXT);
			const nodes: Text[] = [];
			let all = '';
			for (let n = walker.nextNode(); n; n = walker.nextNode()) {
				nodes.push(n as Text);
				all += n.textContent ?? '';
			}
			const at = all.indexOf(phrase);
			if (at < 0) continue;
			const place = (offset: number): [Text, number] => {
				let seen = 0;
				for (const node of nodes) {
					const length = node.textContent?.length ?? 0;
					if (offset <= seen + length) return [node, offset - seen];
					seen += length;
				}
				const last = nodes[nodes.length - 1];
				return [last, last.textContent?.length ?? 0];
			};
			line.scrollIntoView({ block: 'center' });
			const range = document.createRange();
			range.setStart(...place(at));
			range.setEnd(...place(at + phrase.length));
			const chosen = getSelection();
			chosen?.removeAllRanges();
			chosen?.addRange(range);
			return;
		}
		throw new Error(`not found: ${phrase}`);
	}, phrase);
}

test('a passage of a kept project’s document is offered only engines on this computer', async ({
	page
}) => {
	await page.goto('/?mock&view=review&kept');
	await page.waitForLoadState('networkidle');
	const text = page.getByRole('main').getByRole('region', { name: 'Reading text' });
	await expect(text).toContainText('deux cents fidèles');
	await select(page);
	await page.getByRole('button', { name: 'Correct with a model…' }).click();
	const dialog = page.getByRole('dialog', { name: 'Correct a passage with a model' });
	await expect(dialog).toContainText(NOTE);
	const providers = await options(page, dialog.getByRole('combobox', { name: 'Provider' }));
	expect(providers.length).toBeGreaterThan(0);
	for (const name of providers) expect(name).not.toMatch(/Gemini|Anthropic|OpenAI|Mistral/);
});

test('without the lock, the same passage is offered every engine, with no note', async ({
	page
}) => {
	await page.goto('/?mock&view=review');
	await page.waitForLoadState('networkidle');
	await expect(page.getByRole('main').getByRole('region', { name: 'Reading text' })).toContainText(
		'deux cents fidèles'
	);
	await select(page);
	await page.getByRole('button', { name: 'Correct with a model…' }).click();
	const dialog = page.getByRole('dialog', { name: 'Correct a passage with a model' });
	await expect(dialog.getByRole('combobox', { name: 'Provider' })).toBeVisible();
	expect(await options(page, dialog.getByRole('combobox', { name: 'Provider' }))).toContain(
		'Anthropic Claude'
	);
	await expect(dialog).not.toContainText('is kept on this computer');
});

test('a kept project’s sample offers neither the rest with a cloud model nor one to compare', async ({
	page
}) => {
	await page.goto('/?mock&view=new&sample&kept');
	await page.waitForLoadState('networkidle');
	await page
		.getByRole('button', { name: /Bulletin, January 1958/ })
		.first()
		.click();
	const main = page.getByRole('main');
	await expect(main.getByText(NOTE)).toBeVisible();
	await expect(
		main.getByText(
			'The sample’s model is not on this computer, so reading the rest with it is not offered.'
		)
	).toBeVisible();
	await expect(main.getByRole('button', { name: /^Run the rest/ })).toHaveCount(0);

	await main.getByRole('button', { name: 'Compare with another model' }).click();
	const dialog = page.getByRole('dialog', { name: 'Compare with another model' });
	await expect(dialog).toContainText(NOTE);
	const providers = await options(page, dialog.getByRole('combobox', { name: 'Provider' }));
	expect(providers.length).toBeGreaterThan(0);
	for (const name of providers) expect(name).not.toMatch(/Gemini|Anthropic|OpenAI|Mistral/);
	await dialog.getByRole('button', { name: 'Start' }).click();
	await expect(dialog).toHaveCount(0);
	const compared = (await asked(page)).find((a) => a.cmd === 'compare_job');
	expect(['tesseract', 'local-ocr']).toContain(
		(compared?.args.request as { provider: string }).provider
	);
});

test('a kept project’s finished job, and its selection, are compared only with engines here', async ({
	page
}) => {
	// The bulletin's job read a document of the kept mission archives.
	await page.goto('/?mock&view=project&kept');
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');
	await main
		.getByRole('row')
		.filter({ hasText: 'Bulletin, May 1957' })
		.getByRole('checkbox')
		.check();
	await main
		.getByRole('toolbar')
		.getByRole('button', { name: 'Compare with another model' })
		.click();
	const dialog = page.getByRole('dialog', { name: 'Compare with another model' });
	await expect(dialog).toContainText(NOTE);
	const providers = await options(page, dialog.getByRole('combobox', { name: 'Provider' }));
	expect(providers.length).toBeGreaterThan(0);
	for (const name of providers) expect(name).not.toMatch(/Gemini|Anthropic|OpenAI|Mistral/);
	await dialog.getByRole('button', { name: 'Start' }).click();
	await expect(dialog).toHaveCount(0);
	const compared = (await asked(page)).find((a) => a.cmd === 'compare_job');
	expect(['tesseract', 'local-ocr']).toContain(
		(compared?.args.request as { provider: string }).provider
	);
	// From the job's own page, the same.
	await page.goto('/?mock&view=new&kept');
	await page.waitForLoadState('networkidle');
	await page
		.getByRole('button', { name: /Bulletin, May 1957/ })
		.first()
		.click();
	await page.getByRole('button', { name: 'Compare with another model' }).click();
	const again = page.getByRole('dialog', { name: 'Compare with another model' });
	await expect(again).toContainText(NOTE);
	for (const name of await options(page, again.getByRole('combobox', { name: 'Provider' }))) {
		expect(name).not.toMatch(/Gemini|Anthropic|OpenAI|Mistral/);
	}
});

/** New job opened from the kept project's page, with its documents chosen. */
async function newJobFromProject(page: Page) {
	await page.goto('/?mock&view=project&kept');
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');
	await main.getByRole('checkbox', { name: 'Select all documents shown' }).check();
	await main.getByRole('toolbar').getByRole('button', { name: 'New job with these' }).click();
	await expect(
		main.getByText(
			'This project is kept on this computer: only engines on this computer are offered.'
		)
	).toBeVisible();
	return main;
}

const CLOUD = /Gemini|Anthropic|OpenAI|Mistral|Claude|GPT/;

test('New job from a kept project offers only engines on this computer, by provider and by tier', async ({
	page
}) => {
	const main = await newJobFromProject(page);
	const setups = main.getByRole('region', { name: /^Which model should do the work\?/ });
	await setups.getByRole('button', { name: 'Provider', exact: true }).click();
	const providers = await options(page, setups.getByRole('combobox', { name: 'Provider' }));
	expect(providers.length).toBeGreaterThan(0);
	for (const name of providers) expect(name).not.toMatch(CLOUD);

	await setups.getByRole('button', { name: 'Tier', exact: true }).click();
	await setups.getByRole('combobox', { name: 'Model' }).first().click();
	const list = page.getByRole('listbox', { name: 'Model' });
	const offered = await list.getByRole('option').allTextContents();
	expect(offered.length).toBeGreaterThan(0);
	for (const name of offered) expect(name).not.toMatch(CLOUD);
	await page.keyboard.press('Escape');
	// Nothing in the way of Start but the engine on this computer itself.
	await expect(
		main.getByText('This project is kept on this computer: choose an engine on this computer')
	).toHaveCount(0);
});

test('a saved pipeline naming a cloud model, applied from a kept project, moves to one here', async ({
	page
}) => {
	const main = await newJobFromProject(page);
	await main.getByRole('button', { name: /^Printed bulletins/ }).click();
	const setups = main.getByRole('region', { name: /^Which model should do the work\?/ });
	await setups.getByRole('button', { name: 'Provider', exact: true }).click();
	const provider = setups.getByRole('combobox', { name: 'Provider' });
	await expect(provider).not.toHaveValue('gemini');
	for (const name of await options(page, provider)) expect(name).not.toMatch(CLOUD);
	await expect(setups.getByRole('combobox', { name: 'Model' }).first()).not.toHaveText(CLOUD);
});

test('a kept project’s file added in New job from its folder is offered only engines on this computer', async ({
	page
}) => {
	await page.goto('/?mock&view=new&kept');
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Add files' }).click();
	// The bulletin, a document of the kept mission archives by its bytes.
	await expect(main).toContainText('bulletin-1957-06.pdf');
	await expect(main).toContainText(
		'These files are documents of “Missions in French West Africa”, a project kept on this computer, or texts read from them: only engines on this computer are offered.'
	);
	const providers = await options(page, main.getByRole('combobox', { name: 'Provider' }).first());
	expect(providers.length).toBeGreaterThan(0);
	for (const name of providers) expect(name).not.toMatch(/Gemini|Anthropic|OpenAI|Mistral/);
});

test('without the lock, the same file in New job is offered every engine', async ({ page }) => {
	await page.goto('/?mock&view=new');
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Add files' }).click();
	await expect(main).toContainText('bulletin-1957-06.pdf');
	await expect(main).not.toContainText('a project kept on this computer');
	expect(await options(page, main.getByRole('combobox', { name: 'Provider' }).first())).toContain(
		'Anthropic Claude'
	);
});
