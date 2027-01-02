// Die deutsche Oberfläche: Welches Modell die Dokumente eines Projekts mit den wenigsten Fehlern
// gelesen hat (#588). Wird mit den übrigen Teilen in `index.ts` zusammengeführt.

import type { Messages } from '../en/index.js';

/** Seiten oder Abschnitte einer Aufnahme im Dativ (nach „auf“, „in“, „weniger als“). */
const countDat = (n: number, parts: boolean) =>
	`${n} ${parts ? (n === 1 ? 'Abschnitt' : 'Abschnitten') : n === 1 ? 'Seite' : 'Seiten'}`;

/** „Auf der Seite, die beide…“ / „In den 24 Abschnitten, die beide…“. */
const bothRead = (n: number, parts: boolean) =>
	parts
		? n === 1
			? 'In dem Abschnitt, den beide gelesen haben'
			: `In den ${n} Abschnitten, die beide gelesen haben`
		: n === 1
			? 'Auf der Seite, die beide gelesen haben'
			: `Auf den ${n} Seiten, die beide gelesen haben`;

export const models: Messages['models'] = {
	title: 'Modelle',
	lede: 'Welches Modell diese Dokumente mit den wenigsten Fehlern gelesen hat – gezählt auf den Seiten, die Sie korrigiert oder als geprüft markiert haben; übersehene Fehler werden nicht mitgezählt. Eine Fehlerquote hängt ebenso von den Seiten ab wie vom Modell, daher werden zwei Modelle nur auf gemeinsam gelesenen Seiten verglichen. Nichts wird gesendet und kein Modell wird abgefragt.',
	loading: 'Fehler werden gezählt…',
	empty: 'Noch hat kein Modell Text aus diesen Dokumenten gelesen.',

	fewer: (n, parts, own, other) =>
		`${bothRead(n, parts)}, machte {fewer} weniger Fehler als {more}: ${own.characters} der Zeichen und ${own.words} der Wörter fehlerhaft, gegenüber ${other.characters} und ${other.words}.`,
	even: (n, parts, own) =>
		`${bothRead(n, parts)}, machten {fewer} und {more} gleich viele Fehler: ${own.characters} der Zeichen und ${own.words} der Wörter fehlerhaft.`,
	tooFew: (enough, parts) =>
		`Das ist zu wenig als Grundlage: Bei weniger als ${countDat(enough, parts)} gibt ${parts ? 'ein einzelner schwer verständlicher Abschnitt' : 'eine einzelne schwer lesbare Seite'} den Ausschlag. Prüfen Sie weitere, die beide gelesen haben.`,
	apart:
		'Diese Modelle haben verschiedene Seiten gelesen, sodass sich ihre Quoten nicht nebeneinanderstellen lassen: Eines hatte möglicherweise die leichteren.',
	alone:
		'Nur ein einziges Modell hat Seiten gelesen, die Sie geprüft haben; es gibt also noch nichts zum Vergleichen.',
	unchecked:
		'Nichts von dem, was diese Modelle gelesen haben, wurde korrigiert oder als geprüft markiert; es gibt daher noch keine Fehler zu zählen.',
	compare: (button) =>
		`Um dieselben Seiten von einem zweiten Modell lesen zu lassen, öffnen Sie einen abgeschlossenen Auftrag und wählen Sie „${button}“.`,

	compareWith: 'Vergleichen mit',
	columns: {
		model: 'Modell',
		checked: (parts) => (parts ? 'Geprüfte Abschnitte' : 'Geprüfte Seiten'),
		characters: 'Fehlerhafte Zeichen',
		words: 'Fehlerhafte Wörter',
		cost: (hour) => (hour ? 'Kosten pro Stunde' : 'Kosten pro Seite'),
		used: 'Zuletzt verwendet',
		beside: (model, parts) => `Gleiche ${parts ? 'Abschnitte' : 'Seiten'} wie ${model}`
	},
	ahead: 'Vorne',
	few: (parts) => (parts ? 'Wenige Abschnitte' : 'Wenige Seiten'),
	unscored: (n) => `${n} nicht verglichen`,
	against: (own, other) => `${own} gegenüber ${other}`,
	on: (n, parts) => `der Zeichen, ${parts ? 'in' : 'auf'} ${countDat(n, parts)}`,
	noneShared: (parts) => (parts ? 'Kein gemeinsamer Abschnitt' : 'Keine gemeinsame Seite'),
	free: 'Kostenlos',
	notPriced: 'Unbekannt',
	openJob: (day, job) => `${day}: „${job}“ öffnen`,

	wordingOf: (day) => `in der Fassung vom ${day}`,
	options: {
		temperature: (value) => `Temperatur ${value}`,
		severalPages: 'Mehrere Seiten pro Aufruf',
		withPage: 'Mit jedem Seitenbild',
		namesGiven: 'Namen vorgegeben',
		speakers: 'Sprecher erkannt',
		timestamps: 'Zeitstempel'
	},

	aheadNote: (enough, parts) =>
		`Vorne: ${parts ? 'In' : 'Auf'} ${countDat(enough, parts)} oder mehr, die es gemeinsam mit einem anderen Modell gelesen hat, machte keines weniger Fehler.`,
	fewNote: (enough, parts) =>
		`${parts ? 'Wenige Abschnitte' : 'Wenige Seiten'}: weniger als ${enough} geprüft, sodass ${parts ? 'ein einzelner schwer verständlicher Abschnitt' : 'eine einzelne schwer lesbare Seite'} die Quoten stark beeinflusst.`,
	unscoredNote:
		'Nicht verglichen: Abschnitte einer Aufnahme, die Sie in einem Auftrag geprüft haben, der sie an anderen Stellen schnitt.',

	export: 'Tabelle exportieren…',
	file: (name) => `Modelle - ${name}`,
	exported: 'Exportiert.'
};
