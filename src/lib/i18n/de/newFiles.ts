// Die deutsche Oberfläche: neue Dateien in den Ordnern, aus denen die Dokumente eines Projekts
// stammen. Wird mit den übrigen Teilen in `index.ts` zusammengeführt.

import type { Messages } from '../en/index.js';

const files = (n: number) => (n === 1 ? '1 Datei' : `${n} Dateien`);
const fresh = (n: number) => (n === 1 ? '1 neue Datei' : `${n} neue Dateien`);

export const newFiles: Messages['newFiles'] = {
	notice: (folders) => {
		const [first, second] = folders;
		if (!first) return '';
		if (!second) return `${fresh(first.files)} in „${first.name}“.`;
		if (folders.length === 2)
			return `${fresh(first.files)} in „${first.name}“ und ${second.files} in „${second.name}“.`;
		return `${fresh(folders.reduce((n, f) => n + f.files, 0))} in ${folders.length} Ordnern.`;
	},
	open: 'Neue Dateien hinzufügen…',
	openHint:
		'Die Dateien, die in den Ordnern hinzugekommen sind, aus denen Projektdokumente stammen.',
	title: 'Neu in den Ordnern dieses Projekts',
	lede: 'Kalamu sucht in den Ordnern, aus denen die Dokumente dieses Projekts stammen, nach lesbaren Dateien, die noch nicht im Projekt sind. Eine umbenannte oder verschobene Datei wird an ihrem Inhalt erkannt und nicht erneut aufgeführt. Nichts wird ohne Ihre Auswahl hinzugefügt.',
	looking: (n: number) =>
		n === 1 ? 'Suche… 1 Datei untersucht' : `Suche… ${n} Dateien untersucht`,
	stop: 'Stoppen',
	stopped: 'Sie haben die Suche gestoppt: Hier ist, was bis dahin gefunden wurde.',
	noFolder:
		'Kalamu sucht für dieses Projekt noch in keinem Ordner. Wählen Sie einen: Die darin enthaltenen Dateien, die dem Projekt fehlen, werden aufgelistet, und Kalamu sieht dort bei jedem Öffnen des Projekts erneut nach.',
	new: fresh,
	nothing: 'Nichts Neues',
	withSubFolders: 'mit Unterordnern',
	file: 'Datei',
	changed: 'Geändert',
	tick: (name: string) => `„${name}“ hinzufügen`,
	tickAll: (folder: string) => `Alle neuen Dateien in „${folder}“ hinzufügen`,
	tickAllLeftOut: (folder: string) => `Alle ausgelassenen Dateien in „${folder}“ hinzufügen`,
	leftOut: (n: number) => `${files(n)} ausgelassen`,
	showLeftOut: 'Ausgelassene Dateien anzeigen',
	noneLeftOut: 'Keine Datei wurde ausgelassen.',
	away: 'Kalamu kann diesen Ordner nicht durchsuchen: Er ist nicht vorhanden (Laufwerk getrennt, Ordner verschoben oder umbenannt) oder darf nicht gelesen werden.',
	choose: 'Speicherort wählen…',
	cutShort:
		'Dieser Ordner enthält zu viele Dateien oder zu tief verschachtelte Unterordner, um ihn auf einmal zu durchsuchen: Einige wurden nicht untersucht.',
	stopLooking: 'Hier nicht mehr suchen',
	stopLookingIn: (folder: string) => `In „${folder}“ nicht mehr suchen`,
	notLookedIn: 'Nicht durchsuchte Ordner',
	youStopped: 'Sie haben Kalamu angewiesen, hier nicht zu suchen.',
	mostlyOthers: 'Die meisten Dateien darin gehören nicht zu diesem Projekt.',
	look: 'Hier suchen',
	lookIn: (folder: string) => `In „${folder}“ suchen`,
	another: 'In einem anderen Ordner suchen…',
	joins: (collection: string) => `Die Dateien werden der Sammlung „${collection}“ hinzugefügt.`,
	willLeave: (n: number) =>
		n === 1
			? 'Die abgewählte Datei bleibt, wo sie ist, und wird nicht mehr als neu angezeigt.'
			: `Die ${n} abgewählten Dateien bleiben, wo sie sind, und werden nicht mehr als neu angezeigt.`,
	then: 'Nach dem Hinzufügen',
	stay: 'Auf dieser Seite bleiben',
	read: (some: number, all: number, job: string) =>
		`„Neuer Auftrag“ öffnen mit ${
			some < all
				? some === 1
					? '1 davon'
					: `${some} davon`
				: all === 1
					? 'dieser Datei'
					: 'diesen Dateien'
		}, eingerichtet wie „${job}“`,
	add: (n: number) => (n === 1 ? '1 Datei hinzufügen' : `${n} Dateien hinzufügen`),
	leave: (n: number) => (n === 1 ? '1 Datei auslassen' : `${n} Dateien auslassen`),
	left: (n: number) => (n === 1 ? '1 Datei ausgelassen.' : `${n} Dateien ausgelassen.`),
	unread: (n: number) =>
		n === 1
			? '1 Datei konnte nicht gelesen werden: Sie bleibt bei den neuen Dateien.'
			: `${n} Dateien konnten nicht gelesen werden: Sie bleiben bei den neuen Dateien.`,
	close: 'Schließen'
};
