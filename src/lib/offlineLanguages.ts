// Tesseract's language data as Settings › Offline models lists it: of its hundred-odd languages
// only those kept or asked for are rows; the others are found by name.

import type { Catalog } from './bindings/Catalog.js';
import type { OfflineModel } from './bindings/OfflineModel.js';
import { listNames, messages, readerOrder } from './i18n/index.js';
import { languageLabel } from './languages.js';
import { isKept } from './offlineList.js';

/** One file of language data, by the name of what it reads. */
export interface LanguageData {
	status: OfflineModel;
	name: string;
}

/** Language data by name, in the interface language's order, a script shared by several
 * languages after the languages. */
export function languageData(catalog: Catalog, files: OfflineModel[]): LanguageData[] {
	const collator = readerOrder({ sensitivity: 'base' });
	return files
		.map((status) => {
			const names = status.languages.map((code) => languageLabel(catalog, code));
			const script = names.length > 1;
			const name = script ? messages().settings.latinScript(listNames(names)) : names[0];
			return { status, name, script };
		})
		.sort((a, b) => Number(a.script) - Number(b.script) || collator.compare(a.name, b.name))
		.map(({ status, name }) => ({ status, name }));
}

/** Language data New job asked for by its languages' codes, not downloaded yet. */
export function isWanted(status: OfflineModel, wanted: string[]): boolean {
	return !status.installed && status.languages.some((code) => wanted.includes(code));
}

/** The languages listed as rows (downloaded, downloading, stopped part-way, or asked for), and
 * those left to find by name. */
export function languageRows(
	data: LanguageData[],
	wanted: string[],
	starting: string | null
): { kept: LanguageData[]; offered: LanguageData[] } {
	const row = ({ status }: LanguageData) =>
		isKept(status) || status.id === starting || isWanted(status, wanted);
	return { kept: data.filter(row), offered: data.filter((one) => !row(one)) };
}
