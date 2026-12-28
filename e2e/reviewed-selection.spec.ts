// *Continue with the reviewed selection* (#671), against the sample data: the documents of the
// project under what becomes of each, the researcher's decisions told from what a model
// answered; one kept, one given a reading, from the list; the start, which makes nothing of a
// selection that changed since it was shown; what went on before, and its manifest. What goes
// into the job is Rust's, tested in `crates/projects/src/tests/handed.rs` and through the
// command line (`crates/cli/src/tests/continued.rs`).

import { expect, test, type Locator, type Page } from '@playwright/test';
import { heldBack, openView } from './helpers.js';

test.describe.configure({ timeout: 60_000 });

const PIPELINE = 'Press, people and places';

/** Opens the pane on the sample project, `extra` saying how it stands, a pipeline chosen. */
async function pane(page: Page, extra = '&docs=12&reviewed', pipeline = PIPELINE) {
	const main = await openView(page, 'project', `&originals-found${extra}`);
	await main.getByRole('button', { name: 'Reviewed selection' }).click();
	await expect(
		main.getByRole('heading', { name: 'Continue with the reviewed selection' })
	).toBeVisible();
	if (pipeline) await main.getByLabel('Saved pipeline').selectOption({ label: pipeline });
	return main;
}

const list = (main: Locator, name: string) => main.getByRole('table', { name, exact: true });
const go = (main: Locator) => main.getByRole('button', { name: /^Continue with \d+ document/ });
const behind = (main: Locator) => main.getByRole('checkbox', { name: /^Go on without/ });
const approved = (page: Page) => page.evaluate(() => window.__kalamuApproved ?? []);

/** Opens a list by its name and how many it holds. */
async function openList(main: Locator, name: string, n: number) {
	const heading = main.locator('summary').filter({ hasText: new RegExp(`^\\s*${name}\\s*${n}$`) });
	await heading.click();
	return list(main, name);
}

test('the section comes with the first decision, which is what goes on', async ({ page }) => {
	const main = await openView(page, 'project', '&originals-found');
	await expect(main.getByRole('button', { name: 'Reviewed selection' })).toHaveCount(0);
	await main
		.getByRole('combobox', { name: 'Filter by an answer' })
		.selectOption({ label: 'Unsure (1)' });
	await main.getByRole('button', { name: 'Keep “Interview with the imam”' }).click();
	await main.getByRole('button', { name: 'Reviewed selection' }).click();
	await expect(main.getByText('4 documents: 1 kept, 0 set aside, 3 undecided')).toBeVisible();
	// No pipeline is chosen for the researcher when several are saved, and nothing can start.
	await expect(main.getByLabel('Saved pipeline')).toHaveValue('');
	await expect(go(main)).toHaveCount(0);
	await main.getByLabel('Saved pipeline').selectOption({ label: PIPELINE });
	await expect(go(main)).toHaveText('Continue with 1 document');
	await expect(go(main)).toBeEnabled();
});

test('each document is listed under what becomes of it, an answer never a decision', async ({
	page
}) => {
	const main = await pane(page);
	await expect(main.getByRole('status')).toHaveText(
		'12 documents: 4 kept (2 by hand), 3 set aside (1 by hand), 5 undecided'
	);
	await expect(main).toContainText('Analyse texts · Gemini 3.8 Flash with “People, places');
	await expect(main).toContainText('This pipeline has read no earlier selection');
	const read = await openList(main, 'To be read', 2);
	const bulletin = read.getByRole('row').filter({ hasText: 'Bulletin, May 1957' }).first();
	await expect(bulletin).toContainText('Kept, by the thresholds');
	await expect(bulletin).toContainText('The text of “Bulletin, May 1957” (Claude Opus 5.5)');
	const interview = read.getByRole('row').filter({ hasText: 'Interview with the imam' });
	await expect(interview).toContainText('Kept, by hand');
	await expect(interview).toContainText('Changed since this answer');
	await expect(interview).toContainText('Page or part 2 not read');

	// The undecided ones that wait for the researcher come first; the answer is the model's.
	const undecided = await openList(main, 'Undecided', 5);
	const rows = undecided.locator('tbody tr');
	await expect(rows.nth(0)).toContainText('Kept and set aside');
	await expect(rows.nth(1)).toContainText('lettre-gouverneur-1956');
	await expect(rows.nth(1).getByRole('cell').nth(1)).toHaveText(/^\s*Keep\s+Set aside\s*$/);
	await expect(rows.nth(1).getByRole('cell').nth(2)).toHaveText('Partly relevant');
	await expect(rows.nth(2).getByRole('cell').nth(2)).toHaveText('Not asked');

	// Without the question, nothing of what a model said is shown.
	await main.getByLabel('Answers shown beside your decisions').selectOption({ label: 'None' });
	await expect(undecided.getByRole('columnheader')).toHaveText(['Document', 'Your decision']);
});

test('one is kept from the list, the focus on the next', async ({ page }) => {
	const main = await pane(page);
	const undecided = await openList(main, 'Undecided', 5);
	await undecided.getByRole('button', { name: 'Keep “lettre-gouverneur-1956”' }).click();
	await expect(main.getByRole('status')).toContainText('5 kept (3 by hand)');
	await expect(undecided).not.toContainText('lettre-gouverneur-1956');
	await expect(undecided.locator('tbody tr').nth(1).getByRole('button').nth(1)).toBeFocused();
	// Kept, but nothing was read of it: New job can, on it alone.
	const cannot = await openList(main, 'Kept, but cannot be read', 1);
	await expect(cannot).toContainText('Nothing has been read of it into text yet.');
	await main.getByRole('button', { name: 'Read it into text in New job' }).click();
	await expect(main.getByRole('heading', { name: 'New job' })).toBeVisible();
	await expect(main).toContainText('lettre-gouverneur-1956.jpg');
});

test('a document read twice waits for a reading, or stays behind by the researcher’s word', async ({
	page
}) => {
	const main = await pane(page);
	const twice = list(main, 'Kept, read several times: choose a reading');
	await expect(twice.locator('tbody tr')).toHaveCount(2);
	await expect(go(main)).toBeDisabled();
	await expect(go(main)).toHaveAccessibleDescription(/^Choose a reading/);
	await twice
		.getByRole('button', {
			name: 'Use the reading of “Bulletin, May 1957” (Gemini 3.8 Flash) for journal-1958-01'
		})
		.click();
	await expect(twice.locator('tbody tr')).toHaveCount(1);
	await expect(go(main)).toHaveText('Continue with 3 documents');
	await expect(go(main)).toBeDisabled();
	await behind(main).check();
	await expect(go(main)).toBeEnabled();
	// Agreed for the documents shown: another one left behind is asked about again.
	const undecided = await openList(main, 'Undecided', 5);
	await undecided.getByRole('button', { name: 'Keep “journal-1958-06”' }).click();
	await expect(twice.locator('tbody tr')).toHaveCount(2);
	await expect(behind(main)).not.toBeChecked();
	await expect(go(main)).toBeDisabled();
});

test('it starts as shown, its job says where it came from, and what went on is exported', async ({
	page
}) => {
	const main = await pane(page);
	await expect(main).toContainText('Will send to Google Gemini');
	await expect(main).toContainText('$0.025');
	await main.getByRole('textbox', { name: 'Name of the job' }).fill('Names of the letters');
	await main.getByRole('textbox', { name: 'Stop at (USD)' }).fill('2');
	await behind(main).check();
	await go(main).click();
	await expect(
		main.getByText('Made from the reviewed selection of “Missions in French West Africa”')
	).toBeVisible();
	await expect(main).toContainText('4 documents kept; 2 left behind, 3 set aside, 5 undecided.');
	const [asked] = await approved(page);
	expect(asked.pipeline).toBe('pipeline-1');
	expect(asked.agreed).toMatchObject({ leave_behind: true, name: 'Names of the letters' });
	expect(asked.agreed.digest).not.toBe('');

	// Back to what went on, as it was then.
	await main.getByRole('button', { name: 'See the selection' }).click();
	const record = main.getByRole('listitem').filter({ hasText: '2 documents to “Press, people' });
	await expect(record.locator('summary')).toHaveText([
		/Read by the job\s*2/,
		/Kept, no reading chosen\s*2/,
		/Undecided\s*5/,
		/Set aside\s*3/
	]);
	await expect(record).toBeInViewport();
	await record.locator('summary').filter({ hasText: 'Undecided' }).click();
	await expect(record.getByRole('button', { name: /^Keep / })).toHaveCount(0);
	await record.getByRole('button', { name: 'Export…' }).click();
	await expect(page.locator('.toast')).toHaveText('Exported what went on.');
	expect(await page.evaluate(() => window.__kalamuManifests?.[0].path)).toBe(
		'C:\\Users\\me\\Documents\\selection.json'
	);
	// Unchanged since, the same documents are not given to the same pipeline again.
	await expect(main.locator('summary').filter({ hasText: 'already read' })).toContainText('1');
});

test('what changed since it was shown makes nothing, and is shown again', async ({ page }) => {
	const main = await pane(page, '&docs=12&reviewed=changed');
	await behind(main).check();
	await go(main).click();
	const notice = main.getByRole('alert');
	await expect(notice).toContainText('nothing was made and nothing was sent');
	await expect(notice).toBeInViewport();
	await expect(main.getByRole('status')).toContainText('5 kept');
	// One more would stay behind: agreed to again before it starts.
	await expect(behind(main)).not.toBeChecked();
	await behind(main).check();
	await go(main).click();
	await expect(main.getByText('Made from the reviewed selection')).toBeVisible();
	expect(await approved(page)).toHaveLength(2);
});

test('next month, what was given and has not changed is not read again unless asked', async ({
	page
}) => {
	// The last selection's pipeline is chosen again.
	const main = await pane(page, '&docs=12&reviewed=again', '');
	await expect(main.getByLabel('Saved pipeline')).toHaveValue('pipeline-1');
	await expect(main).toContainText('1 changed · 1 unchanged · 1 no longer goes on');
	await expect(main).toContainText('lettre-1912-pere-eric: set aside since');
	const read = await openList(main, 'To be read', 1);
	await expect(read).toContainText('Changed since the last selection');
	await expect(go(main)).toHaveText('Continue with 1 document');
	await main.getByRole('checkbox', { name: 'Read them again' }).check();
	await expect(go(main)).toHaveText('Continue with 2 documents');
	// The record of last month stands as it was, its job deleted since.
	await expect(main).toContainText('Its job was deleted.');
	await main.getByRole('button', { name: 'Show the documents' }).click();
	await expect(main.getByText('Read by the job')).toBeVisible();
});

test('a project kept on this computer is refused a model that is not on it', async ({ page }) => {
	const main = await pane(page, '&docs=12&reviewed&kept');
	await behind(main).check();
	await expect(main).toContainText('is kept on this computer');
	await expect(go(main)).toBeDisabled();
});

test('with no pipeline saved, New job is where one is made', async ({ page }) => {
	const main = await pane(page, '&reviewed&no-pipelines', '');
	await expect(main).toContainText('You have no saved pipeline yet.');
	await main.getByRole('button', { name: 'Open New job' }).click();
	await expect(main.getByRole('heading', { name: 'New job' })).toBeVisible();
	await expect(main).toContainText('Missions in French West Africa');
});

test('a selection that cannot be read is said, until another can', async ({ page }) => {
	const main = await pane(page, '&docs=12&reviewed', '');
	const letGo = await heldBack(page, 'handoff_preview', 'fails');
	await main.getByLabel('Saved pipeline').selectOption({ label: PIPELINE });
	await expect(main.getByRole('alert')).toBeVisible();
	await expect(go(main)).toHaveCount(0);
	await letGo();
	await main.getByLabel('Documents of').selectOption({ label: 'Letters' });
	await expect(main.getByRole('alert')).toHaveCount(0);
	await expect(main.getByRole('status')).toContainText('2 documents:');
});

test('a quick decision leads to it once files are kept', async ({ page }) => {
	const main = await openView(page, 'jobs-decision', '&decisionProject');
	await main.getByRole('radio', { name: /Sort and decide/ }).check();
	const onwards = main.getByRole('button', {
		name: 'Continue with the documents kept in “Box 1932”'
	});
	await expect(onwards).toHaveCount(0);
	await main.getByRole('button', { name: 'Keep letter-04.jpg' }).click();
	await onwards.click();
	await expect(
		main.getByRole('heading', { name: 'Continue with the reviewed selection' })
	).toBeVisible();
});

test('in French, with the same choices', async ({ page }) => {
	const main = await openView(page, 'project', '&originals-found&docs=12&reviewed&lang=fr');
	await main.getByRole('button', { name: 'Sélection vérifiée' }).click();
	await main.getByLabel('Configuration enregistrée').selectOption({ label: PIPELINE });
	await expect(main.getByRole('status')).toHaveText(
		/^12 documents\s: 4 gardés \(2 à la main\), 3 écartés \(1 à la main\), 5 sans décision$/
	);
	await expect(
		main.locator('summary').filter({ hasText: /Gardés, lus plusieurs fois/ })
	).toBeVisible();
	await main.getByRole('checkbox', { name: /^Continuer sans/ }).check();
	await expect(main.getByRole('button', { name: 'Continuer avec 2 documents' })).toBeEnabled();
});
