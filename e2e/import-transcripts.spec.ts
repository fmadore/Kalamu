// Transcripts imported from subtitle files (issue #674), against the sample data's three
// (src/lib/dev/mockImported.ts): an interview with its recording beside it, a market's beside a
// recording too short to be its own, and a radio programme whose times cannot be read. Imported
// from New job or a project, checked with or without a recording, corrected without losing their
// times unawares, and exported from their job's page.

import { expect, test, type Page } from '@playwright/test';
import { dropFiles, openView, pressTo } from './helpers.js';

const FOLDER = 'C:\\Archives\\Entretiens\\';
const INTERVIEW = `${FOLDER}imam-bobo-2024-03-14.srt`;
const MARKET = `${FOLDER}marche-koudougou.vtt`;
const SCAN = 'C:\\Archives\\Letters\\lettre-gouverneur.jpg';

const dialogOf = (page: Page) => page.getByRole('dialog', { name: 'Import transcripts' });
/** A file in the dialog, by its name. */
const card = (page: Page, name: string) => dialogOf(page).getByRole('region', { name });
const imported = (page: Page) => page.evaluate(() => window.__kalamuImported);
/** The words marked in the text for the line heard or chosen. */
const marked = (page: Page) =>
	page.evaluate(() =>
		[...(CSS.highlights.get('heard') ?? [])].map((r) => (r as Range).toString()).join('')
	);

/** Opens the import from New job's own button, on the files its picker gives. */
async function chooseFiles(page: Page, extra = '') {
	const main = await openView(page, 'new', extra);
	await main.getByRole('button', { name: /^Transcribe audio/ }).click();
	await main.getByRole('button', { name: 'Import a transcript…' }).click();
	await dialogOf(page).getByRole('button', { name: 'Choose subtitle files…' }).click();
}

test('an interview is imported as it was read, and opens to be checked', async ({ page }) => {
	await chooseFiles(page);
	const file = card(page, 'imam-bobo-2024-03-14.srt');
	await expect(file).toContainText('SRT · 10 subtitles, from 00:00:00 to 00:00:58');
	// What was read in it is there to be looked at, the first and the last of it.
	await expect(file.getByRole('list', { name: 'The first subtitles' })).toContainText(
		'00:00:00 Enquêtrice: Bonjour, merci de nous recevoir.'
	);
	await expect(file.getByRole('list', { name: 'The last' })).toContainText('Chacun a donné');
	// The recording beside it goes with it.
	await expect(file).toContainText('imam-bobo-2024-03-14.mp3');
	await expect(file).toContainText('Found beside the file.');
	// "Note" opens a line and speaks to nobody.
	await file.getByRole('checkbox', { name: 'Note (1)' }).uncheck();
	const dialog = dialogOf(page);
	await expect(dialog.getByLabel('Name of the job')).toHaveAttribute(
		'placeholder',
		'imam-bobo-2024-03-14'
	);
	await dialog.getByLabel('Name of the job').fill('The imam of Bobo');
	await dialog.getByRole('button', { name: 'Import the transcript' }).click();

	await expect(dialog).toHaveCount(0);
	await expect(page.locator('.toast')).toHaveText('Transcript imported.');
	const main = page.getByRole('main');
	await expect(main.getByText('The imam of Bobo')).toBeVisible();
	await expect(main).toContainText('Imported from a subtitle file; no model read it.');
	const lines = main.locator('ol.lines li');
	await expect(lines).toHaveCount(10);
	await expect(lines.nth(6)).toContainText('Note: le micro est déplacé');
	expect(await imported(page)).toEqual({
		name: 'The imam of Bobo',
		files: [
			{
				path: INTERVIEW,
				speakers: ['Enquêtrice', 'Imam'],
				recording: `${FOLDER}imam-bobo-2024-03-14.mp3`
			}
		],
		languages: { mode: 'auto' }
	});
	// Listed as what it is among the jobs.
	const listed = page.getByRole('navigation').locator('button[data-job]');
	await expect(listed.filter({ hasText: 'The imam of Bobo' })).toContainText('Imported transcript');
});

test('several are imported together, but for one that cannot be read, which says why', async ({
	page
}) => {
	await chooseFiles(page, '&subtitles=all');
	const market = card(page, 'marche-koudougou.vtt');
	await expect(market).toContainText('Named by the file: Awa and Salif.');
	await expect(market).toContainText('1 subtitle begins before another has ended.');
	await expect(market).toContainText('See no. 3 (00:00:07).');
	// A recording that ends before the last subtitle may be another's: it is offered, not taken.
	await expect(market).toContainText(
		'marche-koudougou.mp4 lies beside the file. It ends at 00:00:21, before the last subtitle does (00:00:38)'
	);
	const radio = card(page, 'radio-1998.srt');
	await expect(radio).toContainText('This file cannot be imported');
	await expect(radio.getByRole('listitem')).toHaveText([
		'Subtitle 12, line 46 of the file: the times cannot be read 00:01:2l,000 --> 00:01:24,500',
		'Subtitle 31, line 122 of the file: it ends before it begins 00:04:10,000 --> 00:04:01,000'
	]);
	const dialog = dialogOf(page);
	await expect(dialog).toContainText('The file that cannot be read is left out.');
	await market.getByRole('button', { name: 'Pair with it all the same' }).click();
	await expect(market.getByRole('button', { name: /^Take .* away/ })).toBeVisible();
	// What makes it doubtful stays said.
	await expect(market).toContainText('It ends at 00:00:21, before the last subtitle does');
	await dialog.getByRole('button', { name: 'Import 2 transcripts' }).click();

	// Two are opened on their job's page.
	const main = page.getByRole('main');
	await expect(main.getByRole('heading', { name: 'Files' })).toBeVisible();
	await expect(main).toContainText('marche-koudougou.vtt');
	await expect(main).toContainText('SRT and WebVTT');
	const asked = await imported(page);
	expect(asked?.files.map((f) => f.recording)).toEqual([
		`${FOLDER}imam-bobo-2024-03-14.mp3`,
		`${FOLDER}marche-koudougou.mp4`
	]);
	// The second file says it is in French.
	expect(asked?.languages).toEqual({ mode: 'explicit', languages: ['fr'] });
});

test('the keyboard goes on from what a file or a recording taken away leaves', async ({ page }) => {
	await chooseFiles(page, '&subtitles=all');
	const dialog = dialogOf(page);
	const interview = card(page, 'imam-bobo-2024-03-14.srt');
	const away = interview.getByRole('button', { name: /^Take imam-bobo-2024-03-14.mp3 away/ });
	await pressTo(page, away, 'Shift+Tab');
	await page.keyboard.press('Enter');
	await expect(interview.getByRole('button', { name: 'Pair with it all the same' })).toBeFocused();

	const out = (name: string) => dialog.getByRole('button', { name: `Take out ${name}` });
	await out('imam-bobo-2024-03-14.srt').press('Enter');
	await expect(out('marche-koudougou.vtt')).toBeFocused();
	await out('radio-1998.srt').press('Enter');
	await expect(out('marche-koudougou.vtt')).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(dialog.getByRole('button', { name: 'Choose subtitle files…' })).toBeFocused();
	await expect(dialog.getByRole('button', { name: /^Import / })).toHaveCount(0);
	await page.keyboard.press('Escape');
	await expect(dialog).toHaveCount(0);
});

test('subtitles dropped with other files are offered to the import, alone they open it', async ({
	page
}) => {
	const main = await openView(page, 'new');
	await main.getByRole('button', { name: /^Extract text/ }).click();
	await dropFiles(page, [SCAN, INTERVIEW]);
	const row = (name: string) => main.locator('li[data-source]').filter({ hasText: name });
	await expect(row('lettre-gouverneur.jpg')).toBeVisible();
	await expect(row('imam-bobo-2024-03-14.srt')).toHaveCount(0);
	const notice = main.getByRole('status').filter({ hasText: '1 subtitle file was not added' });
	await notice.getByRole('button', { name: 'Import the transcript…' }).click();
	await expect(card(page, 'imam-bobo-2024-03-14.srt')).toBeVisible();

	// What is dropped while it is open is for it, not for the job beneath.
	await dropFiles(page, [MARKET]);
	await expect(card(page, 'marche-koudougou.vtt')).toBeVisible();
	await dropFiles(page, ['C:\\Archives\\Bulletin\\bulletin-1957-06.pdf']);
	await expect(dialogOf(page)).toContainText('None of these files is a subtitle file');
	await dialogOf(page).getByRole('button', { name: 'Cancel' }).click();
	await expect(main.locator('li[data-source]')).toHaveCount(1);
	// Not imported, it is still offered; closed, it no longer is.
	await expect(notice).toBeVisible();
	await notice.getByRole('button', { name: 'Dismiss this message' }).click();
	await expect(notice).toHaveCount(0);

	await dropFiles(page, [MARKET]);
	await expect(card(page, 'marche-koudougou.vtt')).toBeVisible();
});

test('in a project, what is imported joins it and the project stays on screen', async ({
	page
}) => {
	const main = await openView(page, 'project');
	await main.getByRole('button', { name: 'Add', exact: true }).click();
	await page.getByRole('menuitem', { name: 'Import a transcript…' }).click();
	await dialogOf(page).getByRole('button', { name: 'Choose subtitle files…' }).click();
	const joined = page.evaluate(
		() =>
			new Promise<unknown>((resolve) => {
				const { __TAURI_INTERNALS__: tauri } = window as unknown as {
					__TAURI_INTERNALS__: { invoke: (cmd: string, args?: unknown) => Promise<unknown> };
				};
				const { invoke } = tauri;
				tauri.invoke = (cmd, args) => {
					if (cmd === 'link_job') resolve(args);
					return invoke(cmd, args);
				};
			})
	);
	await dialogOf(page).getByRole('button', { name: 'Import the transcript' }).click();
	expect(await joined).toMatchObject({ job: '00000000-0000-0000-0000-0000000000ji' });
	await expect(page.locator('.toast')).toContainText('Transcript imported.');
	await expect(main.getByRole('table')).toBeVisible();
	await page.locator('.toast').getByRole('button', { name: 'Open it' }).click();
	await expect(main).toContainText('Imported from a subtitle file; no model read it.');
});

test('with no recording, a line chosen finds its words; one paired is heard', async ({ page }) => {
	const main = await openView(page, 'review-imported');
	await expect(main).toContainText('No recording is paired with it.');
	await expect(main.getByRole('button', { name: 'Play', exact: true })).toHaveCount(0);
	await main.locator('ol.lines li').last().getByRole('button').click();
	await expect.poll(() => marked(page)).toBe('Oui. Chacun a donné ce qu’il pouvait');

	// Another's recording is paired when the researcher says so, and what is wrong is said.
	await main.getByRole('button', { name: /^Pair imam-bobo-2024-03-14.srt with/ }).click();
	await expect(page.locator('.toast')).toHaveText('Paired with imam-bobo-2024-03-14.mp3.');
	await expect(main.getByRole('button', { name: 'Play', exact: true })).toBeVisible();
	await expect(main.locator('ol.lines li')).toHaveCount(10);
	await main.getByRole('button', { name: /^Take imam-bobo-2024-03-14.mp3 away/ }).click();
	await expect(main.getByRole('button', { name: 'Play', exact: true })).toHaveCount(0);
	await expect(main.getByRole('button', { name: /^Pair imam-bobo/ })).toBeFocused();
});

test('a recording that ends too soon is said to be, and stays paired if it was chosen', async ({
	page
}) => {
	const main = await openView(page, 'review-imported', '&other-recording');
	await main.getByRole('button', { name: /^Pair imam-bobo-2024-03-14.srt with/ }).click();
	await expect(main).toContainText('marche-koudougou.mp4');
	await expect(main).toContainText(
		'It ends at 00:00:21, before the last subtitle does (00:00:58): it may be the recording of another transcript.'
	);
});

test('a correction keeps each subtitle’s times, and says when it loses them', async ({ page }) => {
	const main = await openView(page, 'review-imported');
	const correct = async (change: (text: string) => string) => {
		await main.getByRole('button', { name: 'Correct', exact: true }).click();
		const text = main.locator('textarea.editor');
		await text.fill(change(await text.inputValue()));
		await main.getByRole('button', { name: /^Save correction/ }).click();
		await expect(text).toHaveCount(0);
	};
	await main.getByRole('button', { name: 'Correct', exact: true }).click();
	await expect(main).toContainText('Each paragraph is one subtitle and keeps its times.');
	await main.getByRole('button', { name: 'Discard changes' }).click();

	await correct((text) => text.replace('depuis 1998', 'depuis 1989'));
	await expect(page.locator('.toast').first()).toHaveText('Saved.');
	await expect(main.locator('ol.lines li').nth(1)).toContainText('depuis 1989');
	await expect(main).not.toContainText('the times of its words are lost');

	const lost = 'This part has 9 paragraphs for 10 subtitles, so the times of its words are lost';
	await correct((text) => text.replace('\n\n', '\n'));
	const toast = page.locator('.toast').filter({ hasText: 'the times of these subtitles are lost' });
	await expect(main).toContainText(lost);
	await toast.getByRole('button', { name: 'Undo' }).click();
	await expect(main).not.toContainText(lost);
	await expect(main.locator('ol.lines li').nth(1)).toContainText('depuis 1989');

	// Left so, it stays said above the text until its paragraphs are back.
	await correct((text) => text.replace('\n\n', '\n'));
	await expect(main).toContainText(lost);
	await main.getByRole('button', { name: 'Correct', exact: true }).click();
	await main.getByRole('button', { name: 'Back to the imported text' }).click();
	await expect(main).not.toContainText(lost);
	await expect(main.locator('ol.lines li').nth(1)).toContainText('depuis 1998');
});

test('its job’s page pairs and exports it, and offers no other model', async ({ page }) => {
	const main = await openView(page, 'jobs-imported');
	await expect(main).toContainText('Original format');
	await expect(main).toContainText('10 subtitles, from 00:00:00 to 00:00:58');
	await expect(main.getByRole('button', { name: /Compare/ })).toHaveCount(0);
	await expect(main.getByRole('button', { name: /^Retry/ })).toHaveCount(0);
	await main.getByRole('button', { name: /^Pair imam-bobo-2024-03-14.srt with/ }).click();
	await expect(main).toContainText('imam-bobo-2024-03-14.mp3');

	const exporting = main.getByRole('region', { name: 'Export the transcript' });
	await exporting.getByLabel('Format').selectOption({ label: 'Subtitles (.srt)' });
	await exporting.getByRole('button', { name: 'Export…' }).click();
	await expect(exporting.getByText('1 file written.')).toBeVisible();
	expect((await page.evaluate(() => window.__kalamuJobExported))?.format).toBe('srt');

	// Its text is what a model may be given, in a job of its own.
	await main.locator('summary', { hasText: 'Use this text in a new job' }).click();
	await expect(main.getByRole('button', { name: /^Translate/ })).toBeVisible();
});

test('says it all in French', async ({ page }) => {
	const main = await openView(page, 'review-imported', '&lang=fr');
	await expect(main).toContainText('Transcription importée');
	await expect(main).toContainText('Aucun enregistrement ne lui est associé.');
	await expect(main).toContainText(/Importée d’un fichier de sous-titres\s; aucun modèle/);
	await expect(main.getByRole('button', { name: /^Associer un enregistrement à/ })).toBeVisible();
});
