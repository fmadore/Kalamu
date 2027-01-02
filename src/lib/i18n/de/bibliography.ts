// Die deutsche Oberfläche: die in einer Publikation zitierten Werke (#664), in der Prüfung des
// gelesenen Literaturverzeichnisses und auf der Auftragsseite, wo sie gemeinsam gespeichert werden.
// Wird mit den übrigen Teilen in `index.ts` zusammengeführt.

import type { Messages } from '../en/index.js';

const onPlace = (place: string) => (place.startsWith('Seite') ? `auf ${place}` : `in ${place}`);

export const bibliography: Messages['bibliography'] = {
	title: 'Literaturangaben',
	inDocument: 'In diesem Dokument',
	found: (n: number) => (n === 1 ? '1 Literaturangabe' : `${n} Literaturangaben`),
	toCheck: (n: number) => `${n} zu prüfen`,
	checkedAll: 'Keine zu prüfen',
	previousToCheck: 'Vorherige zu prüfende Literaturangabe',
	nextToCheck: 'Nächste zu prüfende Literaturangabe',
	nextDocument: 'Nächstes Dokument',
	nextDocumentHint: 'Das nächste Dokument des Auftrags mit zu prüfenden Literaturangaben',
	nothingLeft: 'In diesem Auftrag bleibt keine Literaturangabe mehr zu prüfen.',
	readBy: 'Literaturangaben gelesen von',
	none: 'Hier wurde keine Literaturangabe gelesen.',
	notRead:
		'Dieser Abschnitt konnte nicht gelesen werden, sodass die darin zitierten Werke fehlen. Wiederholen Sie ihn auf der Auftragsseite.',
	saved:
		'Jede Änderung wird sofort gespeichert, getrennt von dem, was das Modell gelesen hat. Trennen Sie Namen durch Semikolons.',
	page: (n: string) => `Seite ${n}`,
	passage: (n: string) => `Textstelle ${n}`,
	chapter: (n: string) => `Kapitel ${n}`,
	named: (n: number, start: string) => `Literaturangabe ${n}: ${start}`,
	printed: (n: number) => `Literaturangabe ${n} wie gedruckt`,
	printedRest: (n: number, place: string) =>
		`Literaturangabe ${n} wie gedruckt, Fortsetzung ${onPlace(place)}`,
	part: (label: string, n: number) => `${label}, Literaturangabe ${n}`,
	putBack: (label: string) => `${label}: wiederherstellen, was das Modell gelesen hat`,
	putBackPrinted: 'Vom Modell gelesenen Wortlaut wiederherstellen',
	standsFor: (names: string) => `gelesen als ${names}`,
	goesOn: (place: string) => `Fortsetzung ${onPlace(place)}`,
	restOf: (place: string, start: string) =>
		`Fortsetzung einer Literaturangabe, die ${onPlace(place)} beginnt: „${start}“`,
	show: (place: string) => `${place} anzeigen`,
	separate: 'Nicht dieselbe Literaturangabe',
	addedByYou: 'Von Ihnen hinzugefügt',
	reasons: 'Warum prüfen',
	check: 'Als geprüft markieren',
	checked: 'Geprüft',
	checkHint: 'Sie haben sie an der Seite geprüft: Sie wartet nicht mehr auf Prüfung',
	uncheckHint: 'Zurücknehmen: Die Literaturangabe wartet wieder auf Prüfung',
	leaveOut: 'Weglassen',
	leaveOutHint:
		'Aus den Dateien ausschließen: eine Anmerkung, ein Kolumnentitel, gar keine Literaturangabe',
	putIn: 'Wieder aufnehmen',
	leftOut: 'Aus den Dateien ausgeschlossen',
	key: 'Schlüssel in den Dateien',
	more: (n: number) => `Weitere Aktionen für Literaturangabe ${n}`,
	join: 'Mit vorheriger verbinden',
	split: 'In zwei teilen…',
	addAfter: 'Literaturangabe danach einfügen…',
	remove: 'Entfernen',
	empty: (n: number) => (n === 1 ? '1 leeres Feld' : `${n} leere Felder`),
	splitWhere: 'Wählen Sie das erste Wort der zweiten Literaturangabe.',
	splitKeys:
		'Die Links- und Rechtspfeiltaste wechseln von Wort zu Wort, die Eingabetaste teilt die Literaturangabe dort.',
	splitWords: 'Wörter der Literaturangabe',
	add: 'Literaturangabe hinzufügen',
	addLabel: 'Die Literaturangabe wie gedruckt',
	addHint:
		'Es wird nichts an ein Modell gesendet: Die einzelnen Felder füllen Sie nach dem Hinzufügen aus.',
	addNow: 'Hinzufügen',
	doubt: {
		said: (words: string) => `Das Modell merkt an: ${words}`,
		missing: (part: string) => `Fehlt: ${part}`,
		unclassified: 'Art des Werks unbekannt',
		repeated: (part: string) =>
			`${part}: ein Gedankenstrich, übernommen aus der vorherigen Literaturangabe`,
		unresolved: (part: string) => `${part}: ein Gedankenstrich, ohne Hinweis, wofür er steht`,
		notPrinted: (part: string) => `${part}: steht nicht im gedruckten Text`,
		malformed: (part: string) => `${part}: entspricht nicht der erwarteten Form`,
		inTwo: (part: string) => `${part}: aus zwei Teilen zusammengesetzt`,
		several: 'Möglicherweise mehrere Literaturangaben als eine gelesen',
		gap: (from: number, to: number) =>
			from === to
				? `Nummer ${from} der Liste fehlt davor`
				: `Die Nummern ${from}–${to} der Liste fehlen davor`,
		startMissing: 'Beginnt möglicherweise auf der vorherigen Seite, die nicht gelesen wurde',
		endMissing: 'Das Ende fehlt möglicherweise'
	},
	said: {
		leftOut: 'Aus den Dateien ausgeschlossen.',
		putIn: 'Wieder in den Dateien.',
		joined: 'Mit der vorherigen Literaturangabe verbunden.',
		separated: 'Jetzt eine eigene Literaturangabe.',
		split: 'In zwei Literaturangaben geteilt.',
		added: 'Literaturangabe hinzugefügt.',
		removed: 'Literaturangabe entfernt.'
	},
	job: {
		title: 'Literaturangaben',
		counted: (found: number, documents: number) =>
			`${found === 1 ? '1 Literaturangabe' : `${found} Literaturangaben`} gelesen in ${
				documents === 1 ? '1 Dokument' : `${documents} Dokumenten`
			}`,
		leftOut: (n: number) => `${n} aus den Dateien ausgeschlossen`,
		toCheck: (n: number) => `${n} noch zu prüfen`,
		corrected: (n: number) => `${n} korrigiert`,
		pagesWithout: (n: number) =>
			n === 1 ? '1 Seite ohne Literaturangaben' : `${n} Seiten ohne Literaturangaben`,
		pagesNotRead: (n: number) =>
			n === 1
				? '1 Seite nicht gelesen: Die dort zitierten Werke fehlen'
				: `${n} Seiten nicht gelesen: Die dort zitierten Werke fehlen`,
		none: 'Noch keine Literaturangabe gelesen.',
		check: 'Prüfen',
		format: 'Speichern als',
		formats: {
			bibtex: 'BibTeX (.bib), für Zotero und LaTeX',
			ris: 'RIS (.ris), für Zotero, EndNote und Mendeley',
			csl_json: 'CSL JSON (.json), für Zotero und Pandoc',
			xlsx: 'Tabelle (.xlsx und .csv)'
		},
		exportAll: 'Exportieren…',
		exportHint:
			'Eine Datei für den gesamten Auftrag, mit Ihren Korrekturen. Eine Tabelle daneben zeigt, wo jede Literaturangabe gelesen wurde. Es wird nichts gesendet.',
		fileName: (job: string) => `${job} Literaturangaben`,
		written: (n: number) =>
			n === 1
				? 'Datei gespeichert, mit 1 Literaturangabe.'
				: `Datei gespeichert, mit ${n} Literaturangaben.`,
		lost: 'Was dieses Format nicht wie gelesen aufnehmen konnte; die Tabelle neben der Datei enthält es:',
		losses: {
			unclassified: (n: number) =>
				`${n} mit einer Werkart, die das Format nicht unterscheidet: in der allgemeinsten Form gespeichert`,
			unknownAuthors: (n: number) =>
				`${n} mit einem ungeklärten Gedankenstrich statt Autoren: ohne Autoren gespeichert`,
			untitled: (n: number) => `${n} ohne Titel: der gedruckte Text steht in der Notiz`,
			yearLetters: (n: number) =>
				`${n} mit einem Buchstaben nach der Jahreszahl (2019a): nur die Jahreszahl bleibt erhalten`,
			accessDates: (n: number) =>
				`${n} mit einem Abrufdatum in einer Schreibweise, die das Format nicht übernimmt`,
			namesWithComma: (n: number) =>
				`${n} mit einem Institutionsnamen, der ein Komma enthält: ein Programm könnte ihn für einen Personennamen halten`,
			ownColumns: (n: number) => `${n} mit Werten in eigenen Spalten`
		}
	}
};
