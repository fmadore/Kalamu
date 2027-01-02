// Placed extractions imported from PAGE XML and ALTO XML (issue #699), against the sample
// data's fixtures (src/lib/dev/mockImportedOcr.ts): two single-page PAGE XML folios (French +
// Arabic RTL), a multi-page ALTO XML issue, and a malformed XML refused with element and line.
// Imported from New job or a project, checked unpaired or paired with a scan/PDF, corrected
// while keeping original geometry, and exported from the job page.

import { expect, test, type Page } from '@playwright/test';
import { dropFiles, openView } from './helpers.js';

const FOLDER = 'C:\\Archives\\Manuscrits\\';
const FOLIO_1 = `${FOLDER}folio-01.page.xml`;
const FOLIO_2 = `${FOLDER}folio-02.page.xml`;
const SCAN = 'C:\\Archives\\Letters\\lettre-gouverneur.jpg';

const dialogOf = (page: Page) => page.getByRole('dialog', { name: 'Import PAGE / ALTO XML' });
const card = (page: Page, name: string) => dialogOf(page).getByRole('region', { name });
const imported = (page: Page) => page.evaluate(() => window.__kalamuOcrXmlImported);

async function chooseFiles(page: Page, extra = '') {
	const main = await openView(page, 'new', extra);
	await main.getByRole('button', { name: /^Extract text/ }).click();
	await main.getByRole('button', { name: 'Import PAGE / ALTO XML…' }).click();
	await dialogOf(page).getByRole('button', { name: 'Choose XML files…' }).click();
}

test('two single-page PAGE XML files combine into one ordered document and open in review', async ({
	page
}) => {
	await chooseFiles(page);
	const first = card(page, 'folio-01.page.xml');
	await expect(first).toContainText('PAGE XML · Schema 2019-07-15 · 1 page · 2 regions · 4 lines');
	await expect(first).toContainText('Made by eScriptorium / Kraken 5.2');
	await expect(first).toContainText('Explicit reading order');
	await expect(first).toContainText('Première colonne');
	await expect(first).toContainText('2 polygons were simplified to rectangular boxes.');

	const second = card(page, 'folio-02.page.xml');
	await expect(second).toContainText('Right-to-left');
	await expect(second).toContainText('السلام عليكم ورحمة الله');

	const dialog = dialogOf(page);
	const combine = dialog.getByRole('checkbox', {
		name: 'Combine single-page XML files into one ordered document'
	});
	await expect(combine).toBeChecked();
	await expect(dialog).toContainText('folio.pdf');
	await dialog.getByLabel('Name of the job').fill('Bobo-Dioulasso Folios');
	await dialog.getByRole('button', { name: 'Import the extraction' }).click();

	await expect(dialog).toHaveCount(0);
	await expect(page.locator('.toast')).toHaveText('Extraction imported.');
	const main = page.getByRole('main');
	await expect(main.getByRole('heading', { name: 'Bobo-Dioulasso Folios' })).toBeVisible();
	await expect(main).toContainText('Imported from PAGE or ALTO XML; no model read it.');
	await expect(main).toContainText('Première colonne');
	await expect(main).toContainText('folio.pdf');

	expect(await imported(page)).toEqual({
		name: 'Bobo-Dioulasso Folios',
		documents: [
			{
				name: 'Bobo-Dioulasso Folios',
				files: [FOLIO_1, FOLIO_2],
				scan_paths: [`${FOLDER}folio.pdf`]
			}
		],
		languages: { mode: 'explicit', languages: ['fr', 'ar'] }
	});

	const listed = page.getByRole('navigation').locator('button[data-job]');
	await expect(listed.filter({ hasText: 'Bobo-Dioulasso Folios' })).toContainText(
		'Imported extraction'
	);
});

test('malformed XML names its element and line, and unchecking combine imports separate documents', async ({
	page
}) => {
	await chooseFiles(page, '&ocrxml=all');
	const broken = card(page, 'broken.page.xml');
	await expect(broken).toContainText('This file cannot be imported');
	await expect(broken).toContainText('Line 4, <Page>: missing required attribute imageHeight');

	const dialog = dialogOf(page);
	await expect(dialog).toContainText('The file that cannot be read is left out.');
	await dialog
		.getByRole('checkbox', { name: 'Combine single-page XML files into one ordered document' })
		.uncheck();
	await dialog.getByRole('button', { name: 'Import 2 documents' }).click();

	const main = page.getByRole('main');
	await expect(main.getByRole('heading', { name: 'Files' })).toBeVisible();
	await expect(main).toContainText('folio-01.page.xml');
	await expect(main).toContainText('folio-02.page.xml');
	await expect(main).toContainText('eScriptorium / Kraken 5.2');
});

test('XML files dropped with scans are offered to import, and alone open the import dialog', async ({
	page
}) => {
	const main = await openView(page, 'new');
	await main.getByRole('button', { name: /^Extract text/ }).click();
	await dropFiles(page, [SCAN, FOLIO_1]);
	const notice = main
		.getByRole('status')
		.filter({ hasText: '1 PAGE or ALTO XML file was not added' });
	await expect(notice).toBeVisible();
	await notice.getByRole('button', { name: 'Import the XML…' }).click();
	await expect(card(page, 'folio-01.page.xml')).toBeVisible();
	await dialogOf(page).getByRole('button', { name: 'Cancel' }).click();

	await dropFiles(page, [FOLIO_2]);
	await expect(card(page, 'folio-02.page.xml')).toBeVisible();
});

test('in a project, Add offers Import PAGE / ALTO XML and joins the project', async ({ page }) => {
	const main = await openView(page, 'project');
	await main.getByRole('button', { name: 'Add', exact: true }).click();
	await page.getByRole('menuitem', { name: 'Import PAGE / ALTO XML…' }).click();
	await dialogOf(page).getByRole('button', { name: 'Choose XML files…' }).click();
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
	await dialogOf(page).getByRole('button', { name: 'Import the extraction' }).click();
	expect(await joined).toMatchObject({ job: '00000000-0000-0000-0000-0000000000jo' });
	await expect(page.locator('.toast')).toContainText('Extraction imported.');
	await expect(main.getByRole('table')).toBeVisible();
});

test('unpaired review shows regions and pairs or unpairs a scan live, warning on mismatch', async ({
	page
}) => {
	const main = await openView(page, 'review-ocr', '&mismatch-scan');
	await expect(main).toContainText('No scan or PDF is paired with it.');
	await expect(main).toContainText('1200 × 1700 · 2 regions · 4 lines');
	await expect(main).toContainText('Names folio.pdf#page=1');

	// Pairing a mismatched PDF shows both the scan lightbox and page-count + aspect warnings.
	await main.getByRole('button', { name: /^Pair folio with a scan or PDF/ }).click();
	await expect(page.locator('.toast')).toHaveText('Paired with short.pdf.');
	await expect(main).toContainText('The XML has 2 pages, while the scan has 1 page');
	await expect(main).toContainText(
		'Page 1 has different proportions in the XML (1200 × 1700) and the scan (1700 × 1100)'
	);

	// Taking the scan away returns cleanly to the unpaired XML pane.
	await main.getByRole('button', { name: /^Take short.pdf away/ }).click();
	await expect(main).toContainText('No scan or PDF is paired with it.');
});

test('job page pairs a scan and exports ALTO XML, and says it all in French', async ({ page }) => {
	const main = await openView(page, 'jobs-ocr');
	await expect(main).toContainText('Original format');
	await expect(main).toContainText('PAGE XML');
	await expect(main).toContainText('eScriptorium / Kraken 5.2');
	await expect(main.getByRole('button', { name: /Compare/ })).toHaveCount(0);

	await main.getByRole('button', { name: /^Pair folio with a scan or PDF/ }).click();
	await expect(main).toContainText('folio.pdf');

	const exporting = main.getByRole('region', { name: 'Export the extraction' });
	await exporting.getByLabel('Format').selectOption({ label: 'ALTO XML (word positions)' });
	await exporting.getByRole('button', { name: 'Export…' }).click();
	await expect(exporting.getByText('1 file written.')).toBeVisible();
	expect((await page.evaluate(() => window.__kalamuJobExported))?.format).toBe('alto');

	const fr = await openView(page, 'review-ocr', '&lang=fr');
	await expect(fr).toContainText('Extraction importée');
	await expect(fr).toContainText('Aucune numérisation ni aucun PDF ne lui est associé.');
	await expect(fr).toContainText(/Importée de PAGE ou ALTO XML\s; aucun modèle/);
});
