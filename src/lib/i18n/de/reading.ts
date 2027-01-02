// Die deutsche Oberfläche: Projekttexte im Zusammenhang lesen – Wörter im Kontext, Zitatprüfung
// eines Entwurfs und Dokumente auf der Zeitachse. Wird mit den übrigen Teilen in `index.ts`
// zusammengeführt.

import type { Messages } from '../en/index.js';

const documents = (n: number) => (n === 1 ? '1 Dokument' : `${n} Dokumente`);
const documentsDat = (n: number) => (n === 1 ? '1 Dokument' : `${n} Dokumenten`);
const occurrences = (n: number) => (n === 1 ? '1 Fundstelle' : `${n} Fundstellen`);

export const coverage: Messages['coverage'] = {
	read: (read, of) => `Text von ${read} von ${documentsDat(of)} gelesen.`,
	withoutText: (n) => `${documents(n)} noch ohne Text.`,
	undated: (n) =>
		n === 1
			? '1 Dokument ausgelassen: Dort konnte kein Datum gelesen werden.'
			: `${n} Dokumente ausgelassen: Dort konnte kein Datum gelesen werden.`,
	undecided: (n) =>
		n === 1
			? '1 Dokument ausgelassen: Es hat mehrere Fassungen ohne bevorzugte Fassung. Wählen Sie eine im Dokument, um es einzubeziehen.'
			: `${n} Dokumente ausgelassen: Jedes hat mehrere Fassungen ohne bevorzugte Fassung. Wählen Sie jeweils eine im Dokument, um sie einzubeziehen.`,
	piecesUnread: (n) =>
		n === 1
			? '1 Seite oder Abschnitt steht noch aus oder konnte nicht gelesen werden.'
			: `${n} Seiten oder Abschnitte stehen noch aus oder konnten nicht gelesen werden.`
};

export const concordance: Messages['concordance'] = {
	lede: 'Jede Stelle, an der ein Wort in den Dokumenten vorkommt – je eine Zeile mit den umgebenden Wörtern – sowie die Häufigkeit nach Dokument und im Zeitverlauf. Jedes Dokument wird einmal in seiner bevorzugten Fassung gelesen. Es wird nichts gesendet.',
	query: 'Aufzulistendes Wort',
	placeholder: 'Laizismus, imam*, „katholische Mission“…',
	go: 'Auflisten',
	hint: 'Es werden ganze Wörter aufgelistet, und Umlaute sowie Akzente zählen mit: * steht für beliebige Buchstaben (imam* findet Imame und Imamat), und ODER (oder OR) in Großbuchstaben zwischen zwei Wörtern findet eines von beiden.',
	options: 'Optionen',
	near: 'Wörter nahe beieinander',
	nearWords: 'Wörter Abstand',
	anyAccent: 'Akzente/Umlaute ignorieren',
	case: 'Groß-/Kleinschreibung beachten',
	oldSpelling:
		'Frühe Druckschreibweisen (u und v, i und j, ſ und s, am Zeilenende getrennte Wörter)',
	context: 'Wörter je Seite anzeigen',
	order: 'Sortierung',
	orders: {
		document: 'Nach Dokument',
		before: 'Nach vorherigem Wort',
		after: 'Nach folgendem Wort',
		found: 'Nach gefundenem Wort'
	},
	text: 'Gelesener Text',
	ownText: 'Der eigene Wortlaut der Dokumente',
	from: 'Datiert von',
	to: 'bis',
	anyDate: 'beliebiges Datum',
	dateHint: 'Ein Jahr, ein Monat und ein Jahr oder ein Datum: 1985, März 1985, 12. März 1985',
	reading: 'Texte werden gelesen…',
	total: (n, of, words) => `${occurrences(n)} in ${documentsDat(of)}, unter ${words} Wörtern`,
	none: 'Dieses Wort kommt im gelesenen Text nicht vor.',
	noneHint:
		'Akzente und Umlaute zählen mit, sofern Sie sie nicht ignorieren, und es werden nur ganze Wörter gefunden: Fügen Sie * für weitere Endungen hinzu. Ein Modell kann das Wort auch falsch gelesen haben.',
	listed: (shown, total) =>
		`${shown} von ${total} Zeilen angezeigt, reihum aus jedem Dokument entnommen. Der Export schreibt alle.`,
	lines: 'Zeilen',
	place: 'Stelle',
	open: (title, place) => `${title}, ${place}, in der Prüfung öffnen`,
	overTime: 'Im Zeitverlauf',
	overTimeNote:
		'Fundstellen pro 10.000 Wörter, nach dem Datum in der Beschreibung jedes Dokuments.',
	step: 'Balken',
	steps: { year: 'Nach Jahr', decade: 'Nach Jahrzehnt' },
	bar: (period, count, rate, inDocuments) =>
		`${period}: ${occurrences(count)}, ${rate} pro 10.000 Wörter, ${documents(inDocuments)} gelesen`,
	outside: (count, of) =>
		`${occurrences(count)} nicht dargestellt: ${documents(of)} ohne Datum oder mit einem Datum, das mehr als einen Balken umfasst oder nicht gelesen werden konnte.`,
	noDates:
		'Kein gelesenes Dokument hat ein platzierbares Datum: Fügen Sie den Beschreibungen Daten hinzu.',
	byDocument: 'Nach Dokument',
	columns: {
		document: 'Dokument',
		date: 'Datum',
		count: 'Fundstellen',
		words: 'Wörter',
		rate: 'Pro 10.000 Wörter'
	},
	company: 'Häufige Nachbarwörter',
	companyNote:
		'Wörter, die innerhalb von fünf Wörtern Abstand häufiger neben dem Suchwort stehen als anderswo auf denselben Seiten.',
	companyCount: (near, times) =>
		times ? `${near}-mal daneben, ${times}-mal häufiger als anderswo` : `${near}-mal daneben`,
	exportLines: 'Zeilen exportieren…',
	exportCounts: 'Häufigkeiten exportieren…',
	linesFile: (word) => `Konkordanz - ${word}`,
	countsFile: (word) => `Häufigkeiten - ${word}`,
	exported: 'Exportiert.'
};

export const quotations: Messages['quotations'] = {
	lede: 'Prüft Zitate gegen die Dokumente des Projekts: wo jedes steht, ob es Wort für Wort stimmt und, falls nicht, welche Wörter abweichen. Ihr Entwurf wird nur gelesen und nichts wird gesendet.',
	one: 'Ein Zitat',
	placeholder: 'Zitat hier einfügen…',
	oneHint:
		'Setzen Sie [...] dort, wo das Zitat gekürzt ist. Groß-/Kleinschreibung, Zeichensetzung und Leerzeichen werden nicht verglichen.',
	check: 'Prüfen',
	draft: 'Entwurf prüfen…',
	draftHint:
		'Liest eine Word-, LibreOffice- oder RTF-Datei (.docx, .odt, .rtf): Text zwischen Anführungszeichen ab fünf Wörtern sowie als Zitat abgesetzte Absätze im Haupttext und in den Anmerkungen.',
	fileType: 'Word-, LibreOffice- oder RTF-Dokument',
	checking: 'Wird geprüft…',
	of: (name) => `Zitate in ${name}`,
	noneInDraft:
		'In diesem Entwurf wurde kein Zitat ab fünf Wörtern gefunden: weder zwischen Anführungszeichen noch in einem abgesetzten Absatz.',
	summary: (n) => (n === 1 ? '1 Zitat' : `${n} Zitate`),
	show: 'Anzeigen',
	all: 'Alle',
	verdicts: { exact: 'Wörtlich', close: 'Nahe', differs: 'Weicht ab', not_found: 'Nicht gefunden' },
	verdictHints: {
		exact: 'Jedes Wort in derselben Reihenfolge.',
		close: 'Einige Wörter weichen ab.',
		differs: 'Eindeutig diese Textstelle, an mehreren Stellen verändert.',
		not_found:
			'Stammt vielleicht aus einem Werk außerhalb des Projekts oder von einer nicht oder falsch gelesenen Seite.'
	},
	paragraph: (n) => `Absatz ${n}`,
	footnote: (n) => `Fußnote ${n}`,
	endnote: (n) => `Endnote ${n}`,
	yours: 'Ihr Entwurf',
	source: 'Die Quelle',
	leftOut: 'Hier ausgelassene Wörter',
	added: 'Wörter, die in der Quelle hier nicht stehen',
	open: 'In Prüfung öffnen',
	cited: (cited) => `Zitiert als: ${cited}`,
	pages: {
		agrees: 'Die Seite stimmt überein.',
		shifted:
			'Die Seite stimmt überein: Die Seiten dieses Dokuments sind anders nummeriert als seine Datei.',
		differs: (place) => `Andere Seite als zitiert: gefunden auf Seite ${place} der Datei.`,
		unsure: (place) =>
			`Gefunden auf Seite ${place} der Datei: Prüfen Sie, ob die Nummerierung oder die Zitatangabe abweicht.`
	},
	quotedThere: 'Dieses Dokument zitiert die Stelle selbst: Sie steht dort in Anführungszeichen.',
	alsoIn: 'Auch in',
	export: 'Liste und Bericht exportieren…',
	file: (name) => `Zitate - ${name}`,
	exported: 'Exportiert: eine Arbeitsmappe, eine CSV-Datei und ein Word-Bericht.'
};

export const timeline: Messages['timeline'] = {
	title: 'Zeitachse',
	show: 'Diese Dokumente auf der Zeitachse anzeigen',
	lede: 'Die Dokumente nach dem Datum in ihrer Beschreibung. Ein Datum wird niemals geraten: fehlende oder nicht lesbare Daten werden unten aufgeführt.',
	compare: 'Vergleichen',
	addCollection: 'Sammlung hinzufügen',
	addTag: 'Etikett hinzufügen',
	whole: 'Gesamtes Projekt',
	remove: (name) => `${name} entfernen`,
	full: 'Es werden höchstens fünf Gruppen verglichen.',
	step: 'Balken',
	measure: 'Anzeigen',
	measures: { count: 'Dokumente', share: 'Anteil jeder Gruppe' },
	certain: 'Datum angegeben',
	uncertain: 'Datum unsicher (circa, Fragezeichen oder eckige Klammern)',
	range: 'Längerer Zeitraum',
	bar: (period, n, uncertain) =>
		`${period}: ${documents(n)}${uncertain > 0 ? `, davon ${uncertain} mit unsicherem Datum` : ''}`,
	shareOf: (share) => `${share} der datierten Dokumente dieser Gruppe`,
	decade: (start) => `${start}–${start + 9}`,
	keys: 'Pfeiltasten wechseln von Balken zu Balken, die Eingabetaste listet die Dokumente auf.',
	documentsIn: (name, period) => `${name}, ${period}`,
	ranges: (n) => `Über einen längeren Zeitraum datiert (${n})`,
	undated: (n) => `Ohne Datum (${n})`,
	unread: (n) => `Datum nicht gelesen (${n})`,
	unreadNote:
		'In einer Schreibweise, die Kalamu nicht liest: Öffnen Sie das Dokument, um das Datum anders zu schreiben.',
	nothing:
		'Noch hat kein Dokument ein darstellbares Datum. Fügen Sie den Beschreibungen Daten hinzu oder übernehmen Sie sie aus einer Bibliografiedatei.',
	export: 'Zahlen exportieren…',
	file: (name) => `Zeitachse - ${name}`,
	exported: 'Exportiert.',
	close: 'Liste schließen'
};
