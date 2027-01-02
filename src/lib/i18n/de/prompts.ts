// The German interface: Prompts and the fields of an analysis. Assembled with the other parts in
// `index.ts`.

import type { Messages } from '../en/index.js';

export const prompts: Messages['prompts'] = {
	title: 'Prompts',
	backToNewJob: 'Zurück zu Neuer Auftrag',
	hint: 'Jede Aufgabe enthält erprobte Prompts. Bearbeiten Sie einen Prompt, um ihn anzupassen; Ihre Version ersetzt die Vorlage, bis Sie ihn zurücksetzen. Variablen: {languages}, {speakers}.',
	builtin: 'Standard',
	modified: 'Bearbeitet',
	own: 'Eigener',
	name: 'Name',
	description: 'Beschreibung',
	instructions: 'Anweisungen (System-Prompt)',
	userPrompt: 'Anfrage zu jeder Seite',
	userPromptDocument: 'Anfrage zu jedem Dokument',
	question: 'Worum geht es in Ihrer Forschung?',
	questionHint:
		'Optional. Wird mit jedem Dokument gesendet, sodass Sie sie nur einmal für alle Interviews formulieren müssen. Eine unter „Dieses Interview analysieren“ eingegebene Beschreibung ersetzt sie.',
	themes: 'Ihre eigenen Themen oder Ihr Interviewleitfaden',
	themesHint:
		'Optional. Ein Thema pro Zeile, wird mit jedem Dokument gesendet. Unter „Dieses Interview analysieren“ eingegebene Themen ersetzen diese Liste.',
	mergeInstructions: 'Anweisungen zum Zusammenführen der Seiten',
	dense: 'Textdichte Seiten',
	denseHint:
		'Für Zeitungen und andere Seiten mit eng gesetzten Spalten. Wenn ein Auftrag mehrere Seiten pro Aufruf liest, werden weniger Seiten gebündelt, damit die Antwort Platz für den gesamten Text hat.',
	save: 'Speichern',
	duplicate: 'Duplizieren',
	copyName: (name: string) => `${name} (Kopie)`,
	newPrompt: 'Neuer Prompt',
	newName: 'Mein Prompt',
	task: 'Verwendet für',
	taskHint:
		'Ein Prompt gehört zu genau einer Aufgabe: Neuer Auftrag bietet ihn an, sobald diese Aufgabe gewählt ist.',
	newHint:
		'Verfassen Sie Ihre Anweisungen. Die Anfrage sowie – bei einer Analyse oder einem Inhaltsverzeichnis – die Felder gehen vom Standard-Prompt dieser Aufgabe aus; passen Sie sie nach Bedarf an.',
	instructionsPlaceholder:
		'Beispiel: Sie lesen gedruckte Zeitungsseiten aus Französisch-Westafrika (1940–1960). Transkribieren Sie den Text exakt wie gedruckt, Spalte für Spalte, unter Beibehaltung der Originalschreibweise.',
	discard: 'Verwerfen',
	reset: 'Auf Standard zurücksetzen',
	resetConfirm: (name: string) =>
		`„${name}“ auf den Standard zurücksetzen? Ihre eigene Version wird gelöscht; bereits ausgeführte Aufträge behalten den von ihnen verwendeten Prompt.`,
	delete: 'Löschen',
	deleteConfirm: (name: string) =>
		`Den Prompt „${name}“ löschen? Dies kann nicht rückgängig gemacht werden; bereits ausgeführte Aufträge behalten den von ihnen verwendeten Prompt.`,
	export: 'Exportieren…',
	import: 'Importieren…',
	imported: (n: number) => `${n} importiert`,
	saved: 'Gespeichert',
	unsaved: 'Ungespeicherte Änderungen',
	analysisHint:
		'Eine Analyse besteht aus einer Gruppe von Feldern, die für jedes Dokument ausgefüllt werden. Erstellen Sie einen neuen Prompt oder duplizieren Sie eine Vorlage als Ausgangspunkt.',
	contentsHint:
		'Ein Inhaltsverzeichnis entsteht in zwei Schritten: Anweisungen zum Lesen jeder Seite und Anweisungen zum Zusammenführen der Seiten. Jeder Eintrag erhält einen Titel und Seitenzahlen; die Felder unten ergänzen weitere gewünschte Angaben.',
	dictionary: 'Wörterbuch',
	dictionaryHint:
		'Wird gesendet, wenn Sie ein Modell bitten, Zusammenführungen im Projektwörterbuch vorzuschlagen. Passen Sie die Anweisungen an, um die Gruppierung zu steuern; Zurücksetzen stellt den Standard wieder her.',
	dictionaryFields:
		'Die Felder der Antwort sind fest vorgegeben (die Zeilen jeder Gruppe, eine Bezeichnung, eine Begründung und eine Sicherheit), da das Wörterbuch sie einliest. Die Anweisungen bestimmen, was zusammengeführt wird.',
	translated:
		'Übersetzung zum Lesen. Das Modell erhält diesen Prompt wie gespeichert auf Englisch.',
	translatedMarks:
		'Markierungen und Werte, die das Modell ausgeben muss – etwa [illegible] oder die Auswahlwerte eines Feldes –, bleiben auf Englisch.',
	showOriginal: 'Original anzeigen',
	showTranslation: 'Übersetzung anzeigen',
	duplicateTranslated: 'Auf Deutsch duplizieren',
	duplicateTranslatedHint:
		'Erstellt einen eigenen Prompt mit diesem Text und den Feldnamen auf Deutsch, der genau so an das Modell gesendet wird.'
};

export const fields: Messages['fields'] = {
	title: 'Felder',
	hint: 'Was in jedem Dokument erfasst werden soll. Jedes Feld wird zu einer Spalte im Tabellenexport.',
	name: 'Name',
	kind: 'Antwort',
	kinds: {
		text: 'Text',
		list: 'Liste von Namen oder Begriffen',
		choice: 'Eine Auswahl',
		choices: 'Mehrere Auswahlen',
		supported: 'Antwort mit Textbelegen',
		cited: 'Aus dem Text zitierte Textstellen'
	},
	supportedNote:
		'Kalamu sucht jede Textstelle Wort für Wort im Text und sondert Antworten aus, für die keine Stelle gefunden wird. Ob eine Textstelle die Antwort tatsächlich belegt, beurteilen Sie bei der Prüfung.',
	citedNote:
		'Kalamu prüft jedes Zitat Wort für Wort am Text. Der Aufbau jedes Eintrags wird durch den Prompt vorgegeben und lässt sich hier nicht ändern.',
	entryHolds: (fields: string) => `Jeder Eintrag enthält: ${fields}.`,
	readsText:
		'Zitiert werden kann nur aus einem Text oder einer Transkription: Lesen Sie zunächst einen Scan, ein PDF oder eine Aufnahme als Text ein und wählen Sie dann „Diesen Text in einem neuen Auftrag verwenden“.',
	howMany: 'Anzahl',
	oneAnswer: 'Eine Antwort',
	severalAnswers: 'Mehrere Antworten',
	answerLabel: 'Antwort',
	answerInstructions: 'Was die Textstellen zeigen, in ein bis zwei Sätzen.',
	max: 'Höchstens',
	values: 'Auswahlwerte, durch Kommas getrennt',
	valuesPlaceholder: 'Positiv, Neutral, Negativ',
	instructions: 'Was hierher gehört',
	instructionsPlaceholder: 'Beispiel: Städte, Dörfer und Regionen; Moscheen zählen als Orte.',
	whatCounts: 'Was als Antwort zählt',
	whatCountsPlaceholder:
		'Beispiel: die Archive, mit denen die Autoren gearbeitet haben, nicht solche, die sie nur erwähnen.',
	reason: 'Begründung anfordern',
	remove: (label: string) => `${label || 'Dieses Feld'} entfernen`,
	up: 'Nach oben',
	down: 'Nach unten',
	add: 'Feld hinzufügen',
	rowsToggle: 'Eine Zeile pro Eintrag',
	rowsHint:
		'Für ein Register, ein Verzeichnis oder eine Namensliste: Jede Seite wird einzeln gelesen, und jeder Eintrag darauf wird zu einer Zeile mit den unten stehenden Feldern als Spalten. Ist dies deaktiviert, antwortet die Analyse einmal pro Dokument.',
	rowsNotQuoting:
		'Nicht bei aus dem Text zitierten Textstellen: Diese Analyse antwortet einmal pro Dokument.',
	rowsLabel: 'Einträge',
	rowsInstructions: 'Jeder Eintrag auf dieser Seite, eine Zeile pro Eintrag, in Lesereihenfolge.',
	rowsWhich: 'Welche Einträge erfasst werden',
	columns: 'Spalten',
	columnsHint:
		'Was in jedem Eintrag erfasst werden soll. Jede Spalte wird zu einer Spalte im Tabellenexport, zusammen mit der Seite und der Position des Eintrags.',
	firstColumn: 'Name',
	addColumn: 'Spalte hinzufügen',
	removeColumn: (label: string) => `${label || 'Diese Spalte'} entfernen`,
	templates: {
		summary: {
			label: 'Zusammenfassung',
			instructions: 'Worum es in diesem Dokument konkret geht: wer, was, wo, wann.'
		},
		people: { label: 'Personen', instructions: 'Im Dokument genannte Personen.' },
		places: { label: 'Orte', instructions: 'Im Dokument genannte Orte.' },
		organisations: {
			label: 'Organisationen',
			instructions: 'Vereine, Parteien, Verwaltungen, Unternehmen, religiöse Einrichtungen.'
		},
		keywords: {
			label: 'Schlagwörter',
			instructions: 'Begriffe, nach denen man suchen würde, eher spezifisch als allgemein.'
		},
		tone: {
			label: 'Tonalität',
			instructions: 'Wie das Dokument sein Hauptthema darstellt.'
		},
		supported: { label: 'Antwort mit Textbelegen', instructions: '' },
		custom: { label: 'Sonstiges', instructions: '' }
	},
	toneValues: ['Positiv', 'Neutral', 'Negativ', 'Gemischt']
};
