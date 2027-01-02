// Die deutsche Oberfläche: Texte und Interviews analysieren – Sichtung, Zitate, Einzelstücke,
// Themen und Memos. Wird mit den übrigen Teilen in `index.ts` zusammengeführt.

import type { Messages } from '../en/index.js';

export const interview: Messages['interview'] = {
	title: 'Dieses Interview analysieren',
	lede: 'Kalamu sendet die Transkription, wie Sie sie korrigiert haben, an ein Modell, das Themen, Schlagwörter und zitierwürdige Textstellen herausarbeitet. Eine Textstelle wird nur übernommen, wenn ihr Wortlaut in der Transkription vorkommt.',
	question: 'Worum geht es in Ihrer Forschung?',
	questionHint:
		'Ein oder zwei Sätze helfen dem Modell zu erkennen, was für Ihre Arbeit wichtig ist. Sie können das Feld auch leer lassen.',
	questionPlaceholder:
		'Zum Beispiel: wie junge Händlerinnen und Händler ihre ersten Kunden finden und welche Unterstützung sie von ihrer Familie erhalten.',
	model: (name: string, provider: string) => `Modell: ${name} (${provider})`,
	cost: (usd: string) => `Geschätzte Kosten: ${usd}`,
	tooLong: (model: string, words: string, most: string) =>
		`Diese Transkription ist zu lang für ${model}: etwa ${words} Wörter, während es höchstens etwa ${most} auf einmal liest. Wählen Sie unter „Weitere Optionen“ ein anderes Modell.`,
	more: 'Weitere Optionen',
	start: 'Analysieren',
	preparing: 'Transkription wird vorbereitet…',
	jobName: (file: string) => `Interviewanalyse: ${file}`,
	research: 'Ihre Forschung',
	researchNew: 'Eine neue Beschreibung',
	keep: 'Für meine nächsten Interviews speichern',
	keptName: 'Name',
	keptHint: 'Sie können sie unter Prompts ändern oder löschen.',
	openPrompts: 'Prompts öffnen',
	inParts: (n: number) =>
		`Dieses Interview ist lang: Es wird in ${n} Teilen gelesen und anschließend zusammengeführt.`,
	themes: 'Ihre eigenen Themen oder Ihr Interviewleitfaden',
	themesHint:
		'Optional. Ein Thema pro Zeile. Fügen Sie nach einem Gedankenstrich oder Doppelpunkt eine Definition hinzu (z. B. Landrecht – wie Parzellen vererbt oder umstritten sind). Jedes gefundene Thema gibt an, ob es aus Ihrer Liste oder aus dem Interview stammt; fehlende Themen werden gesondert aufgeführt.',
	themesPlaceholder:
		'Zum Beispiel:\nErste Kunden – wie junge Händler ihre ersten Käufer gewinnen\nUnterstützung durch die Familie\nSpargruppen',
	presetLabel: 'Analyseansatz',
	presetNames: {
		'analysis.interview': 'Themen und Zitate',
		'analysis.interview_emic': 'Lokale Begriffe und Sprachwechsel',
		'analysis.interview_interactional': 'Interaktions- und Reflexionsnotizen',
		'analysis.interview_life_history': 'Lebensgeschichte und soziale Beziehungen',
		'analysis.interview_focus_group': 'Gruppendiskussion und Konsens',
		'analysis.quasi_identifiers': 'Indirekte Identifikatoren prüfen'
	} as Record<string, string>,
	presetHints: {
		'analysis.interview':
			'Zusammenfassung, Themen (aus dem Leitfaden oder neu entstanden), Schlagwörter, Personen/Orte/Organisationen und zentrale wörtliche Zitate.',
		'analysis.interview_emic':
			'Lokale Begriffe, Wendungen und Kategorien in ihrer Originalsprache mit Kontext sowie Sprachwechsel.',
		'analysis.interview_interactional':
			'Zögern, Ausweichen, Widersprüche, Gesprächsführung durch die interviewende Person und offene Spuren.',
		'analysis.interview_life_history':
			'Chronologische Wendepunkte, Biografien sowie familiäre oder institutionelle Beziehungen.',
		'analysis.interview_focus_group':
			'Gemeinsame Annahmen, offene Meinungsverschiedenheiten, ungehörte Stimmen und Wendepunkte in der Gruppe.',
		'analysis.quasi_identifiers':
			'Spürt indirekte Identifikatoren auf, die auch nach dem Ersetzen von Namen bleiben: Berufe, Ämter, Verwandtschaftsbeziehungen, Daten oder Ereignisse.'
	} as Record<string, string>,
	counterReading:
		'Gegenlektüre einbeziehen (sucht zu jedem Thema nach Spannungen, Gegenbeispielen und Auslassungen)',
	pseudonymisedTitle: 'Diese pseudonymisierte Kopie analysieren',
	quasiIdentifiersTitle: 'Auf indirekte Identifikatoren prüfen',
	pseudonymisedLede: (name: string) =>
		`Kalamu sendet nur die Kopie, die Sie eben gelesen haben, unter dem Namen „${name}“: niemals den Namen oder Speicherort der Originaldatei und keinen ersetzten Namen. Die Antworten sprechen von Person 1, Ort 1 usw.`
};

export const screening: Messages['screening'] = {
	action: 'Welche Dokumente betreffen meine Frage?',
	title: 'Welche dieser Dokumente betreffen meine Frage?',
	lede: 'Kalamu sendet den Text jedes Dokuments, wie Sie ihn korrigiert haben, an ein Modell, das angibt, ob es Ihre Frage betrifft, warum und mit welchen Textstellen. Eine Textstelle wird nur übernommen, wenn ihr Wortlaut im Dokument vorkommt. „Unsicher“ ist eine redliche Antwort, die das Modell geben kann.',
	question: 'Ihre Forschungsfrage',
	questionHint:
		'In ein oder zwei Sätzen, so wie Sie sie einer Kollegin oder einem Kollegen stellen würden.',
	questionPlaceholder:
		'Zum Beispiel: was die Marktfrauen vom Stadtrat forderten und wie er darauf antwortete, 1950–1960.',
	documents: (n: number) =>
		n === 1 ? '1 Dokument wird gelesen.' : `${n} Dokumente werden gelesen.`,
	noText: (titles: string, n: number) =>
		n === 1
			? `Ausgelassen, noch nicht als Text gelesen: ${titles}. Lesen Sie es zuerst über „Neuer Auftrag“.`
			: `Ausgelassen, noch nicht als Text gelesen: ${titles}. Lesen Sie sie zuerst über „Neuer Auftrag“.`,
	undecided: (titles: string) =>
		`Ausgelassen, mehrfach gelesen ohne bevorzugte Fassung: ${titles}. Wählen Sie zuerst eine im Dokument.`,
	nothing:
		'Keines dieser Dokumente wurde bisher als Text gelesen. Lesen Sie sie zuerst über „Neuer Auftrag“ und kehren Sie dann hierher zurück.',
	model: (name: string, provider: string) => `Modell: ${name} (${provider})`,
	cost: (usd: string) => `Geschätzte Kosten: ${usd}`,
	tooLong: (files: string, model: string, n: number) =>
		n === 1
			? `Ausgelassen, selbst in Teilen zu lang für ${model}: ${files}. Ein anderes Modell unter „Weitere Optionen“ kann es möglicherweise lesen.`
			: `Ausgelassen, selbst in Teilen zu lang für ${model}: ${files}. Ein anderes Modell unter „Weitere Optionen“ kann sie möglicherweise lesen.`,
	more: 'Weitere Optionen',
	start: 'Starten',
	preparing: 'Texte werden vorbereitet…',
	filter: 'Nach einer Antwort filtern',
	anyAnswer: 'Alle Antworten',
	answerCount: (answer: string, n: number) => `${answer} (${n})`,
	group: (field: string, job: string) => `${field} · ${job}`,
	exportTable: 'Gesamte Tabelle exportieren',
	exportTableHint:
		'Jedes Dokument, zu dem diese Frage gestellt wurde, unabhängig von seiner Antwort, als Excel-Tabelle und als CSV.',
	exported: 'Tabelle exportiert, als Excel-Tabelle und als CSV.',
	keep: 'Behalten',
	setAside: 'Zurückstellen',
	keptTag: 'Behalten',
	setAsideTag: 'Zurückgestellt',
	decided: (tag: string, n: number) =>
		n === 1 ? `1 Dokument mit „${tag}“ etikettiert` : `${n} Dokumente mit „${tag}“ etikettiert`,
	docReadInParts: (n: number) =>
		`Dieses Dokument war lang: Es wurde in ${n} Teilen gelesen und anschließend zusammengeführt.`,
	docPagesNotRead: (first: number, last: number) =>
		first === last
			? `Seite ${first} konnte nicht gelesen werden: Die Antwort lässt sie aus.`
			: `Die Seiten ${first}–${last} konnten nicht gelesen werden: Die Antwort lässt sie aus.`,
	docPassagesNotRead: (first: number, last: number) =>
		`Die Textstellen ${first}–${last} konnten nicht gelesen werden: Die Antwort lässt sie aus.`,
	passagesOf: (title: string) => `Zitierte Textstellen aus „${title}“`,
	keepThis: (title: string) => `„${title}“ behalten`,
	setAsideThis: (title: string) => `„${title}“ zurückstellen`,
	decisionTakenOff: (tag: string) => `Etikett „${tag}“ entfernt`,
	decisionConflict: 'Behalten und zurückgestellt: bitte wählen',
	notReadAgainst: (n: number, question: string) =>
		n === 1
			? `1 Dokument wurde noch nicht auf „${question}“ hin gelesen.`
			: `${n} Dokumente wurden noch nicht auf „${question}“ hin gelesen.`,
	askAgain: 'Neue Dokumente auf diese Frage hin lesen',
	readAgainSince: (n: number, question: string) =>
		n === 1
			? `1 Dokument wurde erneut gelesen, seit es auf „${question}“ hin geprüft wurde: Die Antwort bezieht sich auf den früheren Text.`
			: `${n} Dokumente wurden erneut gelesen, seit sie auf „${question}“ hin geprüft wurden: Die Antworten beziehen sich auf die früheren Texte.`,
	askAgainAll: 'Auf diese Frage hin lesen',
	askedSince: (when: string) => `erstmals gefragt am ${when}`,
	promptChanged:
		'Der Prompt hat sich geändert, seit diese Frage gestellt wurde. Die neuen Antworten werden im Filter und in der exportierten Tabelle getrennt von den früheren geführt.'
};

export const cited: Messages['cited'] = {
	listen: 'Anhören',
	listenTo: (said: string) => `Anhören: ${said}`,
	showInText: 'Im Text zeigen',
	showInTextOf: (said: string) => `Im Text zeigen: ${said}`,
	openPage: 'Seite öffnen',
	openPageOf: (said: string) => `Seite öffnen: ${said}`,
	quotes: 'Zitate',
	checked:
		'Kalamu hat jede dieser Textstellen Wort für Wort im Text gefunden. Ob sie die Antwort stützen, entscheiden Sie: Lesen Sie sie und klicken Sie dann auf „Bestätigen“.',
	noQuote: 'Keine Textstelle stützt dies.',
	noQuoteYet:
		'Noch stützt keine Textstelle diese Angabe. Markieren Sie eine im Text und klicken Sie mit der rechten Maustaste darauf, um sie hier hinzuzufügen.',
	unsure:
		'Dieser Wortlaut kommt an mehreren Stellen vor, und das Modell hat nicht angegeben, welche gemeint ist. Prüfen Sie, ob dies die richtige Stelle ist.',
	changedSince: 'Der Text wurde an dieser Stelle korrigiert, seit die Analyse ihn gelesen hat.',
	notInText: 'Das Modell hat Worte zitiert, die nicht im Text stehen:',
	alsoNotInText: 'Das Modell hat außerdem Worte zitiert, die nicht im Text stehen:',
	modelWrote: (label: string, value: string) => `${label}, wie vom Modell geschrieben: ${value}`,
	confirm: 'Bestätigen',
	confirmEntry: (title: string) => `„${title}“ bestätigen`,
	confirmThis: 'Diesen Eintrag bestätigen',
	confirmHint: 'Sie haben die Textstellen gelesen, und sie stützen diese Aussage',
	unconfirmHint: 'Bestätigung zurücknehmen',
	confirmedByYou: 'Von Ihnen bestätigt',
	leftOutTitle: (n: number) =>
		n === 1 ? '1 Antwort ohne Textstelle' : `${n} Antworten ohne Textstelle`,
	leftOutHint: (n: number): string =>
		n === 1
			? 'Das Modell hat sie angegeben, doch kein Wortlaut im Text belegt sie. Holen Sie sie zurück, um sie zu behalten, und fügen Sie ihr dann eine Textstelle hinzu.'
			: 'Das Modell hat sie angegeben, doch kein Wortlaut im Text belegt sie. Holen Sie eine zurück, die Sie behalten möchten, und fügen Sie ihr dann eine Textstelle hinzu.',
	nothingQuoted: 'Das Modell hat nichts dafür zitiert.',
	putBack: 'Zurückholen',
	putBackOne: (title: string) => `„${title}“ zurückholen`,
	putBackDone: (title: string) => `„${title}“ wieder in die Antworten aufgenommen`,
	edit: 'Bearbeiten',
	editEntry: (title: string) => `„${title}“ bearbeiten`,
	editThis: 'Diesen Eintrag bearbeiten',
	remove: 'Entfernen',
	removeEntry: (title: string) => `„${title}“ entfernen`,
	removeThis: 'Diesen Eintrag entfernen',
	removeQuote: (start: string) => `Zitat „${start}“ entfernen`,
	quoteRemoved: 'Zitat aus den Antworten entfernt',
	entryRemoved: (title: string) => `„${title}“ aus den Antworten entfernt`,
	thisRemoved: 'Eintrag aus den Antworten entfernt',
	leftOut: (n: number) =>
		n === 1
			? '1 Zitat wurde im Text nicht gefunden und wurde ausgelassen.'
			: `${n} Zitate wurden im Text nicht gefunden und wurden ausgelassen.`,
	dropped: (n: number) =>
		n === 1
			? '1 Eintrag wurde ausgelassen: Keines seiner Zitate wurde im Text gefunden.'
			: `${n} Einträge wurden ausgelassen: Keines ihrer Zitate wurde im Text gefunden.`,
	inCards:
		'Diese Antworten und ihre Zitate werden außerhalb dieses Editors direkt in ihren Karten geändert.',
	readInParts: (n: number) =>
		`Diese Transkription war lang: Sie wurde in ${n} Teilen gelesen und anschließend zusammengeführt.`,
	partNotRead: (from: string | null, to: string | null, first: number, last: number) =>
		from && to
			? `Der Abschnitt von ${from} bis ${to} konnte nicht gelesen werden: Die Antworten lassen ihn aus.`
			: from
				? `Der Abschnitt ab ${from} bis zum Ende konnte nicht gelesen werden: Die Antworten lassen ihn aus.`
				: `Die Redebeiträge ${first}–${last} konnten nicht gelesen werden: Die Antworten lassen sie aus.`,
	readAgain: 'Erneut lesen',
	readingAgain: 'Der Abschnitt wird erneut gelesen.',
	addQuotation: 'Als Zitat hinzufügen',
	quoteAdded: (title: string) => `Zitat zu „${title}“ hinzugefügt`,
	addedByYou: 'Von Ihnen hinzugefügt',
	turnsRange: (from: number, to: number) => `Redebeiträge ${from}–${to}`,
	addEntry: 'Eintrag hinzufügen',
	addEntryTo: (field: string) => `Eintrag zu „${field}“ hinzufügen`,
	newEntryWithSelection: 'Neuer Eintrag mit dieser Textstelle…',
	entryAdded: (title: string) => `„${title}“ zu den Antworten hinzugefügt`
};

export const units: Messages['units'] = {
	tab: 'Einzelstücke',
	lede: 'Jeder Artikel, Brief oder jedes Einzelstück als Seiten dieses Dokuments, um sie für sich zu lesen, zu analysieren oder zu exportieren. Das Inhaltsverzeichnis bleibt unverändert.',
	make: 'Einzelstücke erstellen',
	makeHint:
		'Ein Einzelstück pro Eintrag, mit Titel, Seiten und Feldern. Anschließend können Sie die Einzelstücke frei korrigieren; spätere Korrekturen an den Einträgen verändern sie nicht.',
	made: (n: number) => (n === 1 ? '1 Einzelstück erstellt.' : `${n} Einzelstücke erstellt.`),
	unknownPages: (entry: number, pages: string) =>
		`Eintrag ${entry} nennt ${pages}, die dieses Dokument nicht hat.`,
	unreadPages: (entry: number, pages: string) =>
		`Die Seiten von Eintrag ${entry} („${pages}“) konnten nicht gelesen werden: Geben Sie dem Einzelstück seine Seiten.`,
	count: (n: number) => (n === 1 ? '1 Einzelstück' : `${n} Einzelstücke`),
	selected: (n: number, total: number) => `${n} von ${total} ausgewählt`,
	select: (title: string) => `„${title}“ auswählen`,
	selectAll: 'Alle Einzelstücke auswählen',
	untitled: 'Ohne Titel',
	noPages: 'Noch keine Seiten',
	shares: (page: string, titles: string) => `${page} enthält außerdem ${titles}.`,
	precision:
		'Ein Einzelstück besteht aus ganzen Seiten: Teilen sich zwei Stücke eine Seite, umfasst jedes die ganze Seite, und ein Modell, das eines liest, sieht auch das andere.',
	title: 'Titel',
	pages: 'Seiten',
	pagesHint: 'In Lesereihenfolge, wie dieses Dokument sie nummeriert: 1, 3-5, 8 (links).',
	halves: { left: 'links', right: 'rechts' },
	edit: 'Korrigieren',
	editItem: (title: string) => `„${title}“ korrigieren`,
	save: 'Speichern',
	cancel: 'Abbrechen',
	add: 'Einzelstück hinzufügen',
	remove: 'Entfernen',
	removeItem: (title: string) => `„${title}“ entfernen`,
	joinNext: 'Mit nächstem verbinden',
	joinHint:
		'Die Seiten des nächsten Einzelstücks werden hinten angefügt – etwa ein Artikel und seine Fortsetzung.',
	split: 'Teilen',
	splitHint:
		'Zwei Einzelstücke, die ein Eintrag zusammenfasste: Das zweite beginnt auf der gewählten Seite.',
	splitAt: (page: string) => `ab ${page}`,
	extract: 'Text extrahieren',
	extractHint:
		'Ein neuer Auftrag liest nur die Seiten der ausgewählten Einzelstücke, jedes Einzelstück als eigene Datei.',
	analyse: 'Analysieren',
	analyseHint:
		'Eine neue Analyse liest die Seiten jedes ausgewählten Einzelstücks als ein eigenes Dokument.',
	export: 'Exportieren',
	exportHint:
		'Die Seiten jedes ausgewählten Einzelstücks als PDF in einem Ordner Ihrer Wahl, samt einer Liste der Einzelstücke als Excel-Tabelle, CSV und JSON.',
	exported: (n: number) => (n === 1 ? '1 Datei gespeichert.' : `${n} Dateien gespeichert.`),
	pdfOnly: 'Derzeit können nur Einzelstücke eines PDFs einzeln gelesen oder exportiert werden.',
	notCombined:
		'Einzelstücke entstehen aus den zusammengeführten Einträgen: Führen Sie den Auftrag zuerst zu Ende.'
};

export const themes: Messages['themes'] = {
	tab: 'Themen',
	title: 'Themen über Interviews hinweg',
	lede: 'Vergleichen Sie abgeglichene Themen über alle analysierten Interviews hinweg, lesen Sie alle wörtlichen Zitate hinter jeder Zelle, führen Sie analytische Memos und exportieren Sie Tabellen oder ein REFI-QDA-Projekt.',
	filter: 'Themen filtern',
	filterPlaceholder: 'Thema, Gesprächspartner/in oder Ort…',
	empty:
		'In diesem Projekt gibt es noch keine Interviewanalyse. Führen Sie eine Interviewanalyse auf einer Transkription aus, damit ihre Themen und Zitate hier erscheinen.',
	themeColumn: 'Thema',
	casesColumn: (n: number) => (n === 1 ? '1 Fall' : `${n} Fälle`),
	quotesColumn: (n: number) => (n === 1 ? '1 Zitat' : `${n} Zitate`),
	originGuide: 'Leitfaden',
	originEmerged: 'Entstanden',
	originMixed: 'Beides',
	absentSection: 'Leitfadenthemen, die in manchen Interviews fehlen',
	absentIn: (n: number) => (n === 1 ? 'fehlt in 1 Interview' : `fehlt in ${n} Interviews`),
	quotationsFor: (theme: string) => `Zitate zu „${theme}“`,
	closeDrawer: 'Schließen',
	openReview: 'In Prüfung öffnen',
	exportMenu: 'Exportieren',
	exportMenuLabel: 'Themen des Projekts exportieren',
	exportMatrix: 'Matrix exportieren…',
	exportQuotations: 'Zitate exportieren…',
	exportQda: 'Projekt exportieren (.qdpx)…',
	matrixFileName: (project: string) => `${project} Themenmatrix`,
	quotationsFileName: (project: string, theme: string | null) =>
		theme ? `${project} - ${theme}` : `${project} Themenzitate`,
	qdaFileName: (project: string) => project,
	exported: 'Tabelle als Excel und CSV gespeichert.',
	exportedQda: 'REFI-QDA-Projektpaket gespeichert.',
	synthesise: 'Über Interviews synthetisieren…',
	synthesising: 'Synthese wird erstellt…',
	counterReading: 'Spannungen und Gegenbeispiele prüfen (Gegenlektüre)',
	nextBrief: 'Nächstes Interview vorbereiten…',
	preparingBrief: 'Notiz wird erstellt…',
	keptNotice:
		'Dieses Projekt wird auf diesem Computer behalten: Wählen Sie ein lokales Offline-Modell oder einen lokalen Server für interviewübergreifende KI-Synthesen.',
	estimateLine: (
		items: number,
		chars: string,
		usd: string | null,
		offline: boolean,
		kept: boolean
	) => {
		const count = items === 1 ? '1 Textstelle' : `${items} Textstellen`;
		if (kept) return `${count} (${chars} Zeichen) · Bereits erstellt: ohne Kosten erneut angezeigt`;
		return offline
			? `${count} (${chars} Zeichen) · Läuft lokal ohne Kosten`
			: usd
				? `${count} (${chars} Zeichen) · Geschätzte Kosten: ${usd}`
				: `${count} (${chars} Zeichen)`;
	},
	sendSynthesis: 'Geprüfte Synthese erstellen',
	sendBrief: 'Vorbereitungsnotiz erstellen',
	stopWaiting: 'Nicht weiter warten',
	stopped:
		'Warten beendet. Trifft die Antwort dennoch ein, wird sie gespeichert, und eine erneute Abfrage kostet nichts.',
	notAnswered: 'Laut Modell erlauben diese Zitate keine Synthese zu diesem Thema.',
	noneChecked:
		'Das Modell hat eine Synthese geschrieben, doch keines seiner Zitate steht Wort für Wort in den Textstellen; daher wird nichts davon angezeigt.',
	uncheckedWarning: (n: number) =>
		n === 1
			? '1 Satz enthielt kein geprüftes Zitat.'
			: `${n} Sätze enthielten kein geprüftes Zitat.`,
	leftOut: (n: number) =>
		n === 1 ? '1 ungeprüftes Zitat ausgelassen.' : `${n} ungeprüfte Zitate ausgelassen.`,
	passage: (n: number) => `Textstelle ${n}`,
	wellCovered: 'In den Interviews gut abgedeckt',
	underExplored: 'Bisher wenig behandelte Leitfadenthemen',
	followUpProbes: 'Vorschläge für Nachfragen',
	emergentLeads: 'Neu entstandene Spuren',
	researchQuestion: 'Forschungsfrage (optional)',
	guideLabel: 'Interviewleitfaden (ein Thema pro Zeile)',
	briefLeads: 'Offene Spuren oder Feldnotizen (eine pro Zeile)'
};

export const memos: Messages['memos'] = {
	title: 'Analytische Memos und Feldnotizen',
	empty: 'Noch keine Memos.',
	newMemo: 'Neues Memo',
	titleLabel: 'Titel',
	titlePlaceholder: 'Beobachtung, Arbeitshypothese, Reflexionsnotiz…',
	bodyLabel: 'Notiz',
	bodyPlaceholder: 'Schreiben Sie Ihre Feldbeobachtung oder Ihr analytisches Memo…',
	save: 'Memo speichern',
	edit: 'Bearbeiten',
	delete: 'Löschen',
	deleteConfirm: (title: string) => `Memo „${title}“ löschen?`,
	cancel: 'Abbrechen',
	exportAll: 'Memos exportieren (.md)…',
	exportFileName: (project: string) => `${project} Memos`,
	exported: 'Memos als Markdown exportiert.',
	saved: 'Memo gespeichert.',
	deleted: 'Memo gelöscht.',
	noteQuotation: 'Memo zu diesem Zitat'
};

export const qda: Messages['qda'] = {
	title: 'Für NVivo, MAXQDA oder ATLAS.ti',
	lede: 'Ein REFI-QDA-Projekt (.qdpx), das diese Programme importieren: jeder Text sowie jedes Zitat als Textstelle, codiert unter dieser Analyse, ihrem Feld und ihrem Thema. Jede Textstelle vermerkt, dass das Modell sie vorgeschlagen hat und ob Sie sie geprüft haben. Erstellt aus dem Bestand in Kalamu; es wird nichts gesendet.',
	export: 'Als REFI-QDA-Projekt exportieren…',
	exportOf: (label: string) => `${label} als REFI-QDA-Projekt exportieren…`,
	exported:
		'REFI-QDA-Projekt gespeichert. In Ihrem Programm liegen seine Codes unter einem nach der Analyse benannten Code: Prüfen Sie sie, bevor Sie sich darauf stützen.',
	savedWithout: (n: number) =>
		n === 1 ? 'Gespeichert ohne 1 Dokument:' : `Gespeichert ohne ${n} Dokumente:`,
	nothingSaved:
		'Es wurde nichts gespeichert, da kein Dokument in die Datei aufgenommen werden konnte:',
	leftOut: {
		no_answer: (names: string, _n: number) => `Keine Antwort aus dieser Analyse: ${names}.`,
		no_text: (names: string, n: number) =>
			n === 1
				? `Noch nicht als Text gelesen: ${names}. Lesen Sie es zuerst über „Neuer Auftrag“.`
				: `Noch nicht als Text gelesen: ${names}. Lesen Sie sie zuerst über „Neuer Auftrag“.`,
		undecided: (names: string, n: number) =>
			n === 1
				? `Mehrfach gelesen ohne bevorzugte Fassung: ${names}. Wählen Sie zuerst eine im Dokument.`
				: `Mehrfach gelesen ohne bevorzugte Fassung: ${names}. Wählen Sie zuerst jeweils eine im Dokument.`,
		changed: (names: string, n: number) =>
			n === 1
				? `Die Datei wurde seit dem Lesen geändert: ${names}. Starten Sie einen neuen Auftrag, um sie im aktuellen Stand zu lesen.`
				: `Die Dateien wurden seit dem Lesen geändert: ${names}. Starten Sie einen neuen Auftrag, um sie im aktuellen Stand zu lesen.`,
		unreadable: (names: string, n: number) =>
			n === 1
				? `Die Datei ist nicht mehr lesbar, vielleicht verschoben oder gelöscht: ${names}.`
				: `Die Dateien sind nicht mehr lesbar, vielleicht verschoben oder gelöscht: ${names}.`
	}
};
