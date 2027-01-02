// Die deutsche Oberfläche: behaltene Dokumente eines Projekts, die an eine gespeicherte Pipeline
// übergeben werden (#671), sowie bisherige Übergaben. Wird mit den übrigen Teilen in `index.ts`
// zusammengeführt.

import type { Messages } from '../en/index.js';

const documents = (n: number) => (n === 1 ? '1 Dokument' : `${n} Dokumente`);
const hand = (n: number) => (n > 0 ? ` (${n} manuell)` : '');

export const handoff: Messages['handoff'] = {
	tab: 'Geprüfte Auswahl',
	title: 'Mit der geprüften Auswahl fortfahren',
	lede: 'Übergibt die Dokumente, die Sie behalten haben, an eine Ihrer gespeicherten Pipelines. Sie sehen vorher, was gelesen wird, was zurückbleibt, wohin es geht und was es kostet, bevor etwas angelegt oder gesendet wird. Die Antwort eines Modells leitet niemals ein Dokument weiter – nur Ihre Entscheidung tut es.',
	scope: 'Dokumente aus',
	wholeProject: 'Gesamtes Projekt',
	onlyThese: (n) =>
		n === 1
			? 'Es wird nur das in der Vergleichstabelle gewählte Dokument übernommen.'
			: `Es werden nur die ${n} in der Vergleichstabelle gewählten Dokumente übernommen.`,
	everyDocument: 'Alle Dokumente übernehmen',
	pipeline: 'Gespeicherte Pipeline',
	choosePipeline: 'Pipeline wählen…',
	noPipeline:
		'Sie haben noch keine gespeicherte Pipeline. Wählen Sie unter „Neuer Auftrag“, was mit den behaltenen Dokumenten geschehen soll (Aufgabe, Modell, Prompt), und klicken Sie dann auf „Als Pipeline speichern“.',
	openNewJob: 'Neuen Auftrag öffnen',
	with: (model, prompt) => `${model} mit „${prompt}“`,
	reads: 'Was sie von jedem Dokument liest',
	readsWhat: {
		texts: 'Seinen Text, wie gelesen und korrigiert',
		files: 'Die Datei selbst'
	},
	question: 'Antworten neben Ihren Entscheidungen',
	noQuestion: 'Keine',
	questionOf: (text, model, asked) => `${text} (${model}, ${asked})`,
	sorts: (n) => (n === 1 ? 'Angewendete Schwellenwerte' : `Angewendete Schwellenwerte (${n}-mal)`),
	sortOn: (day) => `Angewendet am ${day}`,
	counts: (all, kept, aside, undecided) =>
		`${documents(all)}: ${kept} behalten, ${aside} zurückgestellt, ${undecided} unentschieden`,
	countsByHand: (all, kept, keptByHand, aside, asideByHand, undecided) =>
		`${documents(all)}: ${kept} behalten${hand(keptByHand)}, ${aside} zurückgestellt${hand(asideByHand)}, ${undecided} unentschieden`,
	noDecision:
		'Hier ist noch kein Dokument behalten oder zurückgestellt. Filtern Sie die Dokumente nach einer Antwort oder sortieren Sie die Dateien einer Schnellentscheidung, und behalten Sie die gewünschten.',
	loading: 'Ermittle, was weitergeführt wird…',

	groups: {
		reads: 'Wird gelesen',
		not_chosen: 'Behalten, mehrfach gelesen: Fassung wählen',
		cannot_read: 'Behalten, aber nicht lesbar',
		read_before: 'Behalten, von dieser Pipeline bereits gelesen',
		undecided: 'Unentschieden',
		set_aside: 'Zurückgestellt'
	},
	groupsThen: {
		reads: 'Vom Auftrag gelesen',
		not_chosen: 'Behalten, keine Fassung gewählt',
		cannot_read: 'Behalten, konnte nicht gelesen werden',
		read_before: 'Behalten, von einem früheren Auftrag gelesen',
		undecided: 'Unentschieden',
		set_aside: 'Zurückgestellt'
	},
	hints: {
		reads: '',
		not_chosen:
			'Diese Dokumente wurden mehrfach gelesen, und Kalamu wählt nicht für Sie. Die gewählte Fassung wird zur bevorzugten Fassung des Projekts für dieses Dokument.',
		cannot_read: '',
		read_before:
			'Die letzte Auswahl hat diese Dokumente derselben Pipeline übergeben, und seitdem hat sich nichts geändert: Sie werden weder erneut gelesen noch erneut bezahlt.',
		undecided:
			'Sie haben diese Dokumente weder behalten noch zurückgestellt, daher bleiben sie unberührt. Die Antwort des Modells ist sein Vorschlag, nicht Ihre Entscheidung.',
		set_aside: ''
	},
	again: 'Erneut lesen',
	columns: {
		document: 'Dokument',
		decision: 'Ihre Entscheidung',
		answer: 'Antwort des Modells',
		input: 'Was gelesen wird'
	},
	decided: {
		keep: 'Behalten',
		set_aside: 'Zurückgestellt',
		both: 'Behalten und zurückgestellt'
	},
	byHand: 'manuell',
	chosenThere: 'Keine Entscheidung: in der Vergleichstabelle gewählt',
	byThresholds: 'durch Schwellenwerte',
	asked: {
		none: 'Nicht gefragt',
		failed: 'Konnte nicht beantwortet werden',
		waiting: 'Noch nicht beantwortet'
	},
	changed: 'Seit dieser Antwort geändert',
	changedHint:
		'Der Text oder die Datei, worauf das Modell geantwortet hat, entspricht nicht mehr dem aktuellen Stand dieses Dokuments: Es wurde seitdem korrigiert, erneut gelesen oder ersetzt.',
	reading: (job, model) => `Der Text aus „${job}“ (${model})`,
	ownFile: 'Die eigene Datei',
	notRead: (pages, list) =>
		pages.length === 1
			? `Seite oder Abschnitt ${list} nicht gelesen`
			: `Seiten oder Abschnitte ${list} nicht gelesen`,
	waiting: 'Dieser Auftrag hat es noch nicht gelesen: Setzen Sie ihn stattdessen fort.',
	openWaiting: 'Diesen Auftrag öffnen',
	why: {
		no_text: 'Daraus wurde noch kein Text gelesen.',
		other_kind: 'Diese Pipeline liest Dateien dieser Art nicht.',
		file_missing: 'Die Datei liegt nicht mehr dort, wo sie hinzugefügt wurde.',
		file_changed: 'Die Datei ist nicht mehr dieselbe wie beim Hinzufügen.',
		too_long: 'Der Text ist für das Modell zu lang.'
	},
	useReading: 'Diese Fassung verwenden',
	useReadingOf: (job, model, title) => `Fassung aus „${job}“ (${model}) für ${title} verwenden`,
	readIntoText: (n) =>
		n === 1
			? 'In „Neuer Auftrag“ als Text auslesen'
			: `Diese ${n} Dokumente in „Neuer Auftrag“ als Text auslesen`,
	since: (day) => `Seit der Auswahl vom ${day}`,
	mark: {
		added: 'Neu seit der letzten Auswahl',
		changed: 'Geändert seit der letzten Auswahl',
		unread: 'Beim letzten Mal übergeben, nie gelesen'
	},
	added: (n) => `${n} hinzugefügt`,
	changedInputs: (n) => `${n} geändert`,
	unchanged: (n) => `${n} unverändert`,
	unread: (n) => `${n} damals übergeben und nie gelesen`,
	removed: (n) =>
		n === 1 ? '1 wird nicht mehr weitergeführt' : `${n} werden nicht mehr weitergeführt`,
	removedWhy: {
		set_aside: 'inzwischen zurückgestellt',
		undecided: 'inzwischen unentschieden',
		not_readable: 'inzwischen nicht lesbar',
		gone: 'nicht mehr unter diesen Dokumenten'
	},
	moreRemoved: (n) => (n === 1 ? 'und 1 weiteres' : `und ${n} weitere`),
	pipelineChanged:
		'Die Pipeline wurde seitdem geändert (Modell, Prompt oder Einstellungen): Die zuvor damit gelesenen Dokumente werden erneut gelesen.',
	nothingBefore: 'Diese Pipeline hat noch keine frühere Auswahl dieser Dokumente gelesen.',

	start: 'Vor dem Start',
	costUnknown:
		'unbekannt: Ein Modell hat keinen veröffentlichten Preis, oder die Dauer einer Aufnahme konnte nicht gelesen werden',
	firstTime: (n) =>
		n === 1
			? '1 dieser Dokumente verlässt diesen Computer zum ersten Mal.'
			: `${n} dieser Dokumente verlassen diesen Computer zum ersten Mal.`,
	results: 'Ergebnisse',
	chooseFolder: 'Ordner wählen…',
	ownPlace: 'Wie in der Pipeline festgelegt',
	name: 'Name des Auftrags',
	nothing:
		'Es gibt nichts zu lesen: Kein hier behaltenes Dokument bringt etwas Neues für diese Pipeline.',
	noFolder: 'Wählen Sie einen Ordner für die Ergebnisse: Diese Dateien haben keinen eigenen.',
	leaveBehind: (n) =>
		n === 1
			? 'Ohne das behaltene Dokument fortfahren, das nicht weitergeführt werden kann'
			: `Ohne die ${n} behaltenen Dokumente fortfahren, die nicht weitergeführt werden können`,
	mustLeave:
		'Wählen Sie eine Fassung oder lesen Sie aus, was noch keinen Text hat; setzen Sie dieses Häkchen, um ohne fortzufahren.',
	go: (n) => (n === 1 ? 'Mit 1 Dokument fortfahren' : `Mit ${n} Dokumenten fortfahren`),
	going: 'Wird gestartet…',
	changedNotice:
		'Seit dieser Anzeige hat sich etwas geändert; daher wurde nichts erstellt und nichts gesendet. So sieht die Auswahl jetzt aus: Prüfen Sie sie erneut und fahren Sie dann fort.',

	before: 'Bisherige Übergaben',
	beforeNone: 'Von diesem Projekt wurde noch keine Auswahl weitergeführt.',
	went: (n, pipeline) => `${documents(n)} an „${pipeline}“`,
	of: (collection) => `aus „${collection}“`,
	chosenBefore: (n) =>
		n === 1 ? '(in der Vergleichstabelle gewählt)' : '(die in der Vergleichstabelle gewählten)',
	left: (behind, aside, undecided) =>
		`${behind} ausgelassen, ${aside} zurückgestellt, ${undecided} unentschieden`,
	readBefore: (n) => `${n} von einem früheren Auftrag gelesen`,
	job: (name) => `Auftrag „${name}“ öffnen`,
	jobGone: 'Der Auftrag wurde gelöscht.',
	show: 'Dokumente anzeigen',
	hide: 'Dokumente ausblenden',
	export: 'Exportieren…',
	exportHint:
		'Was weitergeführt wurde, Dokument für Dokument: Ihre Entscheidungen, die Fassungen und welche Auftragsdatei daraus wurde. Eine JSON-Datei samt Excel-Arbeitsmappe und CSV.',
	exported: 'Übergabe exportiert.',
	fileName: (job) => `${job} - Auswahl`,

	madeFrom: (project, day) => `Erstellt aus der geprüften Auswahl von „${project}“ am ${day}.`,
	madeOf: (kept, behind, aside, undecided) =>
		`${documents(kept)} behalten; ${behind} ausgelassen, ${aside} zurückgestellt, ${undecided} unentschieden.`,
	see: 'Auswahl ansehen'
};
