// The German interface: a translation looked at beside its original (#679), above it in the
// review and on the job’s page. Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

const about: Messages['translation']['about'] = {
	paragraphs: (n: number) =>
		n === 1 ? 'Ein Absatz, der unübersetzt scheint' : `${n} Absätze, die unübersetzt scheinen`,
	number: (written: string, instead: string | null) =>
		instead
			? `${written} fehlt in der Übersetzung; dort steht stattdessen ${instead}`
			: `${written} fehlt in der Übersetzung`,
	term: (written: string, translation: string) =>
		`Das Glossar sieht ${translation} für ${written} vor; die Übersetzung verwendet es nicht`,
	length: (percent: number) =>
		percent === 0
			? 'Die Übersetzung ist leer'
			: `Die Seite ist hier ${percent}\u00A0% so lang wie üblich: Möglicherweise fehlt ein Teil oder steht doppelt`
};

export const translation: Messages['translation'] = {
	about,
	title: (n: number) =>
		n === 1 ? '1 Textstelle nochmals prüfen' : `${n} Textstellen nochmals prüfen`,
	none: 'Keine weitere Textstelle auf dieser Seite zu prüfen',
	hint: 'Was nicht aufgeführt ist, kann dennoch fehlerhaft sein.',
	show: 'In beiden Texten anzeigen',
	right: 'Stimmt so',
	rightHint:
		'Die Übersetzung stimmt hier: Die Textstelle wird nicht mehr aufgeführt. Sonst ändert sich nichts.',
	foundRight: (n: number) => `${n} als richtig bestätigt`,
	again: 'Nochmals prüfen',
	next: (page: string) => `Weiter: ${page}`,
	nextHint: 'Die nächste Seite dieses Dokuments mit einer erneut zu prüfenden Textstelle',

	job: {
		title: 'Im Vergleich zum Original',
		toLookAt: (passages: number, pages: number) =>
			`${passages === 1 ? '1 Textstelle' : `${passages} Textstellen`} nochmals zu prüfen (${
				pages === 1 ? '1 Seite oder Abschnitt' : `${pages} Seiten oder Abschnitte`
			})`,
		none: (n: number) =>
			n === 1
				? 'Nichts nochmals zu prüfen (1 Seite oder Abschnitt verglichen)'
				: `Nichts nochmals zu prüfen (${n} Seiten oder Abschnitte verglichen)`,
		look: 'Prüfen',
		foundRight: (n: number) => `${n} als richtig bestätigt`,
		notCompared: (n: number) =>
			n === 1
				? '1 Seite oder Abschnitt nicht verglichen: Das Original ist nicht lesbar oder wurde geändert'
				: `${n} Seiten oder Abschnitte nicht verglichen: Die Originale sind nicht lesbar oder wurden geändert`,
		hint: 'Jede Seite wird auf diesem Computer mit ihrem Original verglichen: Absätze, Zahlen, Glossarbegriffe und Länge. Eine nicht aufgeführte Textstelle kann dennoch fehlerhaft sein. Nichts wird gesendet.',
		save: 'Bericht speichern…',
		saved:
			'Der Bericht wurde als JSON gespeichert, zusammen mit einer Excel-Tabelle und einer CSV-Datei.',
		fileName: (job: string) => `${job} Übersetzungsbericht`
	}
};
