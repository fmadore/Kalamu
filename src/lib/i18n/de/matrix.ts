// Die deutsche Oberfläche: Vergleichstabelle eines Projekts (#675), seine Dokumente nebeneinander
// mit den Antworten seiner Analysen. Wird mit den übrigen Teilen in `index.ts` zusammengeführt.

import type { Messages } from '../en/index.js';

const documents = (n: number) => (n === 1 ? '1 Dokument' : `${n} Dokumente`);
const documentsDat = (n: number) => (n === 1 ? '1 Dokument' : `${n} Dokumenten`);

export const matrix: Messages['matrix'] = {
	title: 'Vergleichstabelle',
	lede: 'Was Ihre Analysen geantwortet haben, eine Zeile pro Dokument. Öffnen Sie eine Antwort, um die zugrunde liegenden Textstellen zu lesen. Das Öffnen dieser Tabelle sendet nichts und fragt kein Modell ab.',
	loading: 'Antworten werden zusammengestellt…',
	empty: (prompt) =>
		`Noch hat keine Analyse diese Dokumente gelesen. Führen Sie eine darauf aus, etwa „${prompt}“, und ihre Antworten stehen hier nebeneinander.`,

	decisions: {
		kept: (n) => `Behalten (${n})`,
		set_aside: (n) => `Zurückgestellt (${n})`,
		undecided: (n) => `Unentschieden (${n})`,
		all: (n) => `Alle (${n})`
	},
	analyses: 'Verglichene Analysen',
	readOf: (read, all) => `${read} von ${all} gelesen`,
	stands: 'Mehrere Fassungen',
	standsFor: (analysis) => `Mehrere Fassungen aus „${analysis}“`,
	standsHint:
		'Wenn ein Dokument mehrfach gelesen wurde, die Fassung, deren Antworten verglichen werden.',
	oneByOne: 'Ich wähle selbst',
	kind: (model, prompt, n) => `${model}${prompt ? `, ${prompt}` : ''} (${n})`,
	newestPrompt: 'der neueste Prompt',
	promptOf: (day) => `der Prompt vom ${day}`,
	askedBefore: (day) => `Die Frage stammt vom Prompt vom ${day}, der seitdem geändert wurde.`,

	statesLegend: 'Nur Dokumente anzeigen',
	states: {
		read: 'Gelesen',
		to_choose: 'Fassung wählen',
		waiting: 'Wartet',
		failed: 'Fehlgeschlagen',
		not_read: 'Nicht gelesen',
		incomplete: 'Unvollständiger Text',
		changed: 'Eingabe geändert',
		earlier_version: 'Früherer Prompt',
		to_review: 'Ungeprüft',
		reviewed: 'Geprüft'
	},
	stateHints: {
		read: 'Die Antworten stehen in der Tabelle.',
		to_choose: 'Mehrfach gelesen; noch keine Fassung gewählt.',
		waiting: 'In einem Auftrag enthalten, aber noch nicht gelesen.',
		failed: 'In einem Auftrag enthalten, konnte aber nicht gelesen werden.',
		not_read: 'Noch von keinem Auftrag dieser Analyse gelesen.',
		incomplete: 'Dem gelesenen Text fehlen Seiten, oder er wurde nicht zu Ende gelesen.',
		changed: 'Text oder Datei entspricht nicht mehr dem gelesenen Stand.',
		earlier_version: 'Mit einer früheren Version des Prompts gelesen.',
		to_review: 'Die Antworten sind noch nicht als geprüft markiert.',
		reviewed: 'Die Antworten sind als geprüft markiert.'
	},

	find: 'In der Tabelle suchen',
	findPlaceholder: 'Ein Wort, ein Autor, ein Ort…',
	withAnswer: 'Mit der Antwort…',
	answersOf: (column, own) => `${column}: ${own}`,
	counted: (value, n) => `${value} (${n})`,
	withoutAnswer: 'Ohne Antwort in',
	answerIs: (field, value) => `${field}: ${value}`,
	noAnswerIn: (field) => `${field}: keine Antwort`,
	stopAsking: (asked) => `Nicht mehr nach „${asked}“ filtern`,
	sameEntry: 'Antworten aus derselben Spalte werden in ein und demselben Eintrag gesucht.',
	orders: { title: 'Titel', author: 'Autor', year: 'Jahr' },
	columns: (shown, all) => (shown === all ? `Spalten (${all})` : `Spalten (${shown} von ${all})`),
	columnsLegend: 'Angezeigte Spalten',
	everyColumn: 'Alle Spalten anzeigen',
	answeredBy: (n) => `eine Antwort in ${documentsDat(n)}`,
	shown: (kept, all) => (kept === all ? documents(all) : `${kept} von ${documentsDat(all)}`),
	noDocument: 'Kein Dokument trägt hier diese Entscheidung oder dieses Etikett.',
	noMatch: 'Kein passendes Dokument.',
	clear: 'Alle anzeigen',

	document: 'Dokument',
	reading: 'Fassung',
	memos: (n) => (n === 1 ? '1 Memo' : `${n} Memos`),
	addMemo: 'Memo hinzufügen',
	memosOn: (title) => `Memos zu „${title}“`,
	noAnswer: 'Keine Antwort',
	notAsked: 'Nicht gefragt',
	corrected: 'Von Ihnen korrigiert',
	passages: (n) => (n === 1 ? '1 Textstelle' : `${n} Textstellen`),
	moreEntries: (n) => (n === 1 ? 'und 1 weiterer' : `und ${n} weitere`),
	apart: (n) => `${n} ausgesondert`,
	readBy: (model, day) => `${model}, ${day}`,
	openReview: 'Prüfung öffnen',
	openReviewOf: (title) => `Prüfung von „${title}“ öffnen`,
	otherReadings: (n) => (n === 1 ? '1 andere Fassung' : `${n} andere Fassungen`),
	otherReadingsOf: (n, title) =>
		n === 1 ? `1 andere Fassung von „${title}“` : `${n} andere Fassungen von „${title}“`,
	missing: (n, list) => (n === 1 ? `Seite ${list} fehlt` : `Seiten ${list} fehlen`),
	partsFailed: (n, list) =>
		n === 1 ? `Abschnitt ${list} nicht gelesen` : `Abschnitte ${list} nicht gelesen`,
	reworded: 'Früher anders formuliert',
	differs: 'Formulierung oder Auswahlmöglichkeiten haben sich zwischen Prompt-Versionen geändert.',
	keys: 'Pfeiltasten wechseln von Antwort zu Antwort, die Eingabetaste öffnet eine Antwort, Esc schließt sie.',

	why: {
		to_choose: (n) => `${n}-mal gelesen. Wählen Sie die zu vergleichende Fassung:`,
		waiting: (job) => `„${job}“ hat es noch nicht gelesen.`,
		failed: (job) => `„${job}“ konnte es nicht lesen.`,
		not_read: 'Diese Analyse hat es nicht gelesen.'
	},
	chosenHint: 'Die gewählte Fassung wird zur bevorzugten Fassung des Projekts für dieses Dokument.',

	noAnswerHint:
		'Das Modell hat hier keine Antwort gegeben. Das ist kein Befund: Was es nicht gesehen hat, kann dennoch im Text stehen. Lesen Sie das Dokument, bevor Sie festhalten, dass es nichts dazu sagt.',
	notAskedHint:
		'Der Prompt, mit dem dieses Dokument gelesen wurde, stellte diese Frage nicht; eine andere Version tut es. Lesen Sie das Dokument erneut, um eine Antwort zu erhalten.',
	noPassageHint:
		'Diese Antwort nennt keine Textstelle, sodass nichts hier zeigt, woher sie stammt. Prüfen Sie sie am Dokument.',
	reason: 'Begründung des Modells',
	setApart: (n) =>
		n === 1
			? '1 weitere Antwort ist in der Prüfung ausgesondert: Kein Wortlaut im Text belegt sie.'
			: `${n} weitere Antworten sind in der Prüfung ausgesondert: Kein Wortlaut im Text belegt sie.`,
	from: (model, day, job) => `Gelesen von ${model} am ${day} in „${job}“.`,
	inTable: 'In der Tabelle',
	preferred: 'Bevorzugt',
	showOneOf: (said) => `Im Text der Prüfung zeigen: ${said}`,

	lacking: (n) =>
		n === 1
			? '1 Dokument muss noch gelesen werden oder wurde seitdem geändert.'
			: `${n} Dokumente müssen noch gelesen werden oder wurden seitdem geändert.`,
	outdated: (n) =>
		n === 1
			? '1 Dokument wurde mit einem früheren Prompt gelesen.'
			: `${n} Dokumente wurden mit einem früheren Prompt gelesen.`,
	read: (n) => (n === 1 ? 'Dieses lesen…' : `Diese ${n} lesen…`),
	readAgain: (n) => (n === 1 ? 'Erneut lesen…' : `Diese ${n} erneut lesen…`),
	readHint:
		'Öffnet die geprüfte Auswahl allein mit diesen Dokumenten: Was gelesen wird und was es kostet, sehen Sie vor jedem Versand.',
	savePipeline: (job) =>
		`Noch keine gespeicherte Pipeline stellt diese Fragen. Die Konfiguration von „${job}“ als Pipeline speichern, um sie damit zu lesen?`,

	exportMenu: 'Exportieren',
	exportMenuLabel: 'Vergleichstabelle exportieren',
	exportTable: 'Vergleichstabelle…',
	exportTableHint:
		'Die angezeigten Dokumente und Spalten, eine Zeile pro Dokument: eine Excel-Arbeitsmappe mit einer CSV-Datei daneben.',
	exportPassages: 'Belegende Textstellen…',
	exportPassagesHint:
		'Eine Zeile pro Textstelle hinter den angezeigten Antworten, über document_id mit der Tabelle verknüpft: eine Excel-Arbeitsmappe mit einer CSV-Datei daneben.',
	noPassages: 'Keine angezeigte Spalte zitiert ihren Text.',
	exportProfile: (name) => `Mit dem Profil „${name}“…`,
	exportProfileHint:
		'Die angezeigten Dokumente in den Spalten Ihres Exportprofils: eine JSON-Datei mit einer Excel-Arbeitsmappe und einer CSV-Datei daneben.',
	exportedTable: 'Vergleichstabelle exportiert.',
	exportedPassages: 'Belegende Textstellen exportiert.',
	tableName: (project) => `${project} - Vergleich`,
	passagesName: (project) => `${project} - Textstellen`,
	profileName: (project, profile) => `${project} - ${profile}`
};
