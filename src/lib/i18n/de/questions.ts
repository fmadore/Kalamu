// The German interface: question sets, the closed questions a quick decision asks of each file,
// kept beside the prompts. Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const questions: Messages['questions'] = {
	tabsLabel: 'Prompts und Fragensätze',
	promptsTab: 'Prompts',
	tab: 'Fragensätze',
	title: 'Fragensätze',
	hint: 'Ein Fragensatz ist eine kurze Liste geschlossener Fragen, die an jede Datei gestellt werden, etwa „Ist diese Seite handgeschrieben?“. Eine Schnellentscheidung beantwortet jede Frage für jede Datei und gibt an, wie sicher sich das Modell ist.',
	empty: 'Noch kein Fragensatz.',
	count: (n: number) => (n === 1 ? '1 Frage' : `${n} Fragen`),
	newSet: 'Neuer Fragensatz',
	newName: 'Meine Fragen',
	name: 'Name',
	description: 'Beschreibung',
	descriptionHint: 'Optional. Eine Zeile zur Erinnerung, wofür dieser Fragensatz dient.',
	questionsTitle: 'Fragen',
	questionsHint:
		'Formulieren Sie jede Frage so, dass sie allein anhand der Datei beantwortet werden kann. Das Hinzufügen oder Entfernen einer Frage verändert die übrigen Antworten geringfügig.',
	question: (n: number) => `Frage ${n}`,
	text: 'Frage',
	textPlaceholder: 'Beispiel: Ist diese Seite handgeschrieben?',
	kind: 'Antwort',
	kinds: {
		yes_no: 'Ja oder Nein',
		choice: 'Eine Auswahl unter mehreren',
		scale: 'Eine Skala'
	},
	yesMeans: 'Was „Ja“ bedeutet (optional)',
	noMeans: 'Was „Nein“ bedeutet (optional)',
	yesNoHint:
		'Nur wenn die Frage dies nicht schon selbst erklärt, zum Beispiel „Der größte Teil des Textes ist von Hand geschrieben“.',
	options: 'Auswahlmöglichkeiten',
	optionsHint:
		'2 bis 255 Auswahlmöglichkeiten. Das Modell liest den Namen jeder Auswahl und ihre Bedeutung; benennen Sie sie daher in klaren Worten.',
	optionName: (n: number) => `Auswahl ${n}`,
	optionDescription: (n: number) => `Was Auswahl ${n} bedeutet (optional)`,
	optionMeaning: 'Bedeutung (optional)',
	addOption: 'Auswahl hinzufügen',
	removeOption: (n: number) => `Auswahl ${n} entfernen`,
	moveOptionUp: (n: number) => `Auswahl ${n} nach oben`,
	moveOptionDown: (n: number) => `Auswahl ${n} nach unten`,
	levels: 'Stufen, von der niedrigsten zur höchsten',
	levelsHint:
		'2 bis 10 Stufen, jeweils in wenigen Worten beschrieben: zum Beispiel „Unleserlich“, „Schwer lesbar“, „Gut lesbar“.',
	level: (n: number) => `Stufe ${n}`,
	addLevel: 'Stufe hinzufügen',
	removeLevel: (n: number) => `Stufe ${n} entfernen`,
	moveLevelUp: (n: number) => `Stufe ${n} nach oben`,
	moveLevelDown: (n: number) => `Stufe ${n} nach unten`,
	addQuestion: 'Frage hinzufügen',
	moveUp: (n: number) => `Frage ${n} nach oben`,
	moveDown: (n: number) => `Frage ${n} nach unten`,
	remove: (n: number) => `Frage ${n} entfernen`,
	advanced: 'Erweitert',
	key: 'Name in Exporten',
	keyHint:
		'Die Spalte dieser Frage in exportierten Tabellen. Das Modell sieht diesen Namen nie. Er bleibt gleich, wenn Sie die Frage umformulieren, sodass frühere Exporte weiterhin übereinstimmen.',
	keyGiven: (key: string) => `Wird beim Speichern vergeben: ${key}`,
	save: 'Speichern',
	saved: 'Fragensatz gespeichert',
	discard: 'Verwerfen',
	duplicate: 'Duplizieren',
	copyName: (name: string) => `${name} (Kopie)`,
	delete: 'Löschen',
	deleteConfirm: (name: string) =>
		`Den Fragensatz „${name}“ löschen? Dies kann nicht rückgängig gemacht werden; bereits ausgeführte Aufträge behalten die gestellten Fragen.`,
	export: 'Exportieren…',
	import: 'Importieren…',
	imported: (n: number) => (n === 1 ? '1 Fragensatz importiert' : `${n} Fragensätze importiert`),
	fileType: 'Fragensätze',
	unsaved: 'Ungespeicherte Änderungen',
	problems: {
		unnamed: 'Geben Sie dem Fragensatz einen Namen.',
		no_question: 'Fügen Sie mindestens eine Frage hinzu.',
		bad_key:
			'Dieser Name für Exporte ist nicht zulässig: Verwenden Sie 1 bis 64 Buchstaben, Ziffern, „-“ oder „_“, ohne Leerzeichen, Umlaute oder Akzente.',
		duplicate_key:
			'Eine andere Frage trägt denselben Namen in Exporten. Vergeben Sie jeweils einen eigenen.',
		no_instructions: 'Formulieren Sie die Frage.',
		option_count: 'Geben Sie 2 bis 255 Auswahlmöglichkeiten an.',
		bad_option: 'Geben Sie dieser Auswahl einen Namen mit höchstens 128 Zeichen.',
		duplicate_option:
			'Zwei Auswahlmöglichkeiten tragen diesen Namen. Vergeben Sie jeweils einen eigenen.',
		level_count: 'Geben Sie 2 bis 10 Stufen an.',
		empty_level: 'Beschreiben Sie diese Stufe.'
	}
};
