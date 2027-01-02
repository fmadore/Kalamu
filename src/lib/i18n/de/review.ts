// The German interface: the review of a job’s results. Assembled with the other parts in
// `index.ts`.

import type { Messages } from '../en/index.js';

export const review: Messages['review'] = {
	title: 'Prüfung',
	back: 'Zurück zum Auftrag',
	page: (label: string) => `Seite ${label}`,
	pageLabelled: (page: string, label: string) => `${page} · ${label}`,
	pageHalf: (n: number, half: 'left' | 'right') =>
		`Seite ${n}, ${half === 'left' ? 'linke' : 'rechte'} Hälfte`,
	pageHalfShort: (n: number, half: 'left' | 'right') => `${n}${half === 'left' ? 'l' : 'r'}`,
	passage: (n: number) => `Textstelle ${n}`,
	chapter: (n: number, title: string | null, part: number | null) => {
		const base = title ? `Kapitel ${n} · ${title}` : `Kapitel ${n}`;
		return part ? `${base} (Teil ${part})` : base;
	},
	turns: (n: number, first: number, last: number) => `Teil ${n} (Beiträge ${first}–${last})`,
	segment: (label: string) => `Ab ${label}`,
	document: 'Ganzes Dokument',
	video: 'Ganzes Video',
	openVideo: 'Auf YouTube öffnen',
	originalFile: (name: string) => `Original: ${name}`,
	originalHint: 'Originalbild dieser Seite öffnen',
	videoPlayer: 'Das Video im YouTube-Player',
	videoHint: 'Klicken Sie auf eine Zeile, um das Video ab dort abzuspielen.',
	videoHintOpen: 'Klicken Sie auf eine Zeile, um das Video an dieser Stelle auf YouTube zu öffnen.',
	playVideo: 'Video abspielen',
	playVideoNote: 'Wird von YouTube im erweiterten Datenschutzmodus abgespielt.',
	videoBlocked:
		'Dieses Video kann hier nicht abgespielt werden: Möglicherweise erlaubt der Eigentümer dies nicht, oder dieser Computer ist offline.',
	videoNotHere:
		'Der YouTube-Player spielt auf diesem Computer keine Videos in Kalamu ab. Öffnen Sie das Video stattdessen auf YouTube.',
	previous: 'Zurück',
	next: 'Weiter',
	source: 'Quelle',
	panes: 'Ansicht der Prüfung',
	split: 'Geteilte Ansicht',
	textPane: 'Text',
	showOriginal: 'Gelesenen Text zeigen',
	showOriginalHint: 'Der Text der Seite, wie ihn das Modell erhalten hat, anstelle des Seitenbilds',
	showPage: 'Seite zeigen',
	showPageHint: 'Das Seitenbild anstelle des Textes, den das Modell erhalten hat',
	itemMenu: (name: string) => `Aktionen für „${name}“`,
	renameItem: 'Umbenennen',
	removeItem: 'Aus Antworten entfernen',
	itemKeys:
		'In der Quelle markiert, solange der Fokus darauf liegt. Eingabe oder Menütaste benennt um oder entfernt.',
	pageImage: 'Seitenbild: Pfeiltasten verschieben es, mit Umschalt in größeren Schritten',
	itemRemoved: (name: string) => `„${name}“ aus den Antworten entfernt`,
	itemEverywhere:
		'In den korrigierten Antworten dieses Dokuments für jedes Modell geändert, das diesen Eintrag fand. Die Originalantworten der Modelle bleiben erhalten.',
	addItem: 'Hinzufügen',
	addTo: (field: string) => `Zu „${field}“ hinzufügen`,
	addName: (field: string) =>
		`Zu „${field}“ hinzufügen: ein Name oder mehrere, durch Semikolon getrennt`,
	addChoice: (field: string) => `Option zu „${field}“ hinzufügen`,
	addPlaceholder: 'Ein Name; noch ein Name',
	addHint:
		'Eingabe fügt hinzu und lässt das Feld offen; Esc schließt es. Für jedes Modell hinzugefügt, das das Dokument las; die Originalantworten bleiben erhalten.',
	addEmpty: 'Geben Sie einen Namen zum Hinzufügen ein.',
	allChosen: 'Alle Auswahlmöglichkeiten sind bereits aufgeführt.',
	itemsAdded: (names: string[]) =>
		`${names.map((n) => `„${n}“`).join(', ')} zu den Antworten hinzugefügt`,
	alreadyListed: (names: string[]) =>
		`Bereits in der Liste: ${names.map((n) => `„${n}“`).join(', ')}`,
	notAChoice: (names: string[]) =>
		`Keine der Optionen dieses Feldes: ${names.map((n) => `„${n}“`).join(', ')}`,
	yours: (name: string) => `${name}, Ihre Korrektur`,
	yoursHint: 'Von Ihnen hinzugefügt oder umbenannt; von keinem Modell aufgeführt',
	choiceKeys:
		'In der Quelle markiert, solange der Fokus darauf liegt. Eingabe oder Menütaste entfernt den Eintrag.',
	edit: 'Korrigieren',
	save: 'Korrektur speichern',
	discard: 'Änderungen verwerfen',
	revert: 'Zur Modellausgabe zurück',
	reviewed: 'Geprüft',
	markReviewed: 'Als geprüft markieren',
	corrected: 'Korrigiert',
	cutOtherwise:
		'Hat die Aufnahme anders unterteilt: Sein Text wird nicht mit diesem Teil verglichen',
	showItsText: 'Seinen Text zeigen',
	showDiff: 'Unterschiede hervorheben',
	showDifferences: (n: number) =>
		n === 1 ? '1 Unterschied hervorheben' : `${n} Unterschiede hervorheben`,
	scores: 'Kennzahlen',
	cer: 'Zeichenfehlerrate',
	wer: 'Wortfehlerrate',
	scoredPages: (n: number) => (n === 1 ? 'auf 1 geprüften Seite' : `auf ${n} geprüften Seiten`),
	noReference:
		'Korrigieren Sie eine Seite oder markieren Sie sie als geprüft, um die Modelle daran zu bewerten. Bis dahin zeigt die Ansicht Abweichungen.',
	agreement: (pct: string) => `${pct} Unterschied`,
	truncated:
		'Die Antwort des Modells brach hier an seiner Längengrenze ab; das Ende fehlt möglicherweise. Prüfen Sie an der Quelle oder korrigieren Sie sie.',
	truncatedFilter:
		'Der Filter des Anbieters stoppte die Antwort hier; das Ende fehlt möglicherweise. Prüfen Sie an der Quelle oder korrigieren Sie sie; ein anderes Modell liest die Stelle eventuell vollständig.',
	truncatedOther:
		'Der Anbieter stoppte die Antwort hier vor dem Ende; das Ende fehlt möglicherweise. Prüfen Sie an der Quelle oder korrigieren Sie sie.',
	truncatedRepetition:
		'Kalamu stoppte die Antwort hier, weil das Modell dieselben Wörter immer wiederholte. Lassen Sie die Seite mit einem anderen Modell erneut lesen oder drehen bzw. beschneiden Sie sie zuvor.',
	warningNoSpeakers:
		'Sprecherkennzeichnung wurde angefordert, doch das Modell lieferte für diesen Teil keine.',
	warningEmptyTranscript:
		'Das Modell lieferte für diesen Teil keinen gesprochenen Text. Prüfen Sie die Aufnahme oder versuchen Sie ein anderes Modell.',
	warningBadTimestamps:
		'Einige Zeitstempel des Modells laufen rückwärts oder über das Ende dieses Teils hinaus. Prüfen Sie die Zeiten an der Aufnahme.',
	warningUntranslated:
		'Das Modell gab diesen Text Wort für Wort zurück. Sofern er nicht bereits in der Zielsprache war, wurde er nicht übersetzt: Versuchen Sie ein anderes Modell.',
	wordless: (stretches: string) =>
		`Keine Wörter ${stretches}. Vielleicht ist die Aufnahme dort stumm, oder das Modell ließ Gesprochenes aus: Hören Sie zur Kontrolle hinein.`,
	fromTo: (from: string, to: string) => `von ${from} bis ${to}`,
	moreStretches: (n: number) => (n === 1 ? 'ein weiteres Mal' : `${n} weitere Male`),
	otherLetters: (found: string) =>
		`Zeichen aus einem anderen Alphabet: ${found}. Prüfen Sie diese Wörter an der Quelle.`,
	lettersIn: (alphabet: string, words: string) => `${alphabet} in ${words}`,
	quotedWord: (word: string) => `„${word}“`,
	moreWords: (n: number) => `${n} weitere`,
	alphabets: {
		latin: 'Lateinisch',
		romanian: 'Rumänisch',
		greek: 'Griechisch',
		cyrillic: 'Kyrillisch',
		arabic: 'Arabisch',
		hebrew: 'Hebräisch',
		ethiopic: 'Äthiopisch',
		devanagari: 'Devanagari',
		armenian: 'Armenisch',
		georgian: 'Georgisch',
		chinese: 'Chinesisch',
		japanese: 'Japanisch',
		korean: 'Koreanisch'
	},
	noPreview: 'Keine Vorschau für diesen Dateityp.',
	notDone: 'Noch nicht gelesen.',
	saved: 'Gespeichert; die Ergebnisdateien folgen in wenigen Sekunden.',
	pieceReviewed: (label: string) => `${label}, geprüft`,
	pieceNumbered: (number: string, label: string) => `${number}, ${label}`,
	zoomOutShortcut: '−',
	zoomInShortcut: '+',
	zoomFitShortcut: '0',
	zoomIn: 'Vergrößern',
	zoomOut: 'Verkleinern',
	zoomHint: (key: string) => `${key} + Rad: zoomen · Ziehen: verschieben · Doppelklick: vergrößern`,
	turnLeft: 'Seite nach links drehen',
	turnRight: 'Seite nach rechts drehen',
	regionsShow: 'Textbereiche zeigen',
	regionsHint:
		'Rahmt Blöcke, Zeilen und Wörter ein, die das Modell auf der Seite verortet hat; wählen Sie einen, um seinen Text zu finden',
	regionsFallback:
		'Dieses Modell hat den Text auf dieser Seite nicht verortet: Vergleichen Sie den Text mit der ganzen Seite.',
	regionsLabel: 'Textbereiche auf der Seite: Pfeiltasten wechseln von einem zum nächsten',
	regionMarked: 'Im Text markiert.',
	regionNotPlaced:
		'Nicht im Text markiert: Diese Wörter kommen dort mehrfach oder nicht genau so vor.',
	regionNotPlacedCorrected:
		'Nicht im Text markiert: Die Seite wurde korrigiert, sodass diese Wörter dort nicht mehr eindeutig so vorkommen.',
	regionEstimated:
		'Ungefähr: Das Modell verortete nur den gesamten Block; Zeilen und Wörter sind geschätzt.',
	regionClose: 'Schließen',
	regionEdit: {
		ownHint: 'Zeigt die von Ihnen auf der Seite gezeichneten Bereiche und lässt neue zeichnen',
		showOwn: 'Bereiche zeigen',
		draw: 'Bereich zeichnen',
		drawHint:
			'Ziehen Sie über die Seite, um einen Bereich einzurahmen. Erneutes Drücken setzt einen Rahmen in die Seitenmitte, der sich mit den Pfeiltasten bewegen lässt.',
		drawing:
			'Ziehen Sie über die Seite, um den Rahmen zu zeichnen, oder drücken Sie erneut „Bereich zeichnen“, um einen in der Mitte zu setzen. Esc bricht ab.',
		adjusting: (shift: string) =>
			`Ziehen Sie den Rahmen zum Verschieben oder Ecken und Kanten zum Ändern der Größe. Per Tastatur: Pfeiltasten verschieben, ${shift} und Pfeiltasten ändern die Größe, Eingabe speichert, Esc bricht ab.`,
		box: 'Rahmen des Bereichs',
		moveResize: 'Verschieben / Größe ändern',
		done: 'Fertig',
		cancel: 'Abbrechen',
		remove: 'Entfernen',
		putBack: 'Modellrahmen wiederherstellen',
		adjusted:
			'Sie haben diesen Rahmen verschoben oder in der Größe geändert. Der Rahmen des Modells bleibt erhalten und lässt sich wiederherstellen.',
		yours: 'Ihr Bereich',
		ownName: (text: string) => (text ? `Ihr Bereich: ${text}` : 'Ihr Bereich'),
		adjustedName: (text: string) => `${text} (Ihr Rahmen)`,
		text: 'Was hier steht (optional)',
		textHint: (keys: string) => `Wird beim Verlassen des Feldes oder mit ${keys} gespeichert.`,
		moveCard: 'Diese Karte verschieben',
		moveCardHint:
			'Ziehen Sie die Karte aus dem Weg oder nutzen Sie die Pfeiltasten hoch und runter. Doppelklick setzt sie zurück.',
		menu: 'Aktionen für diesen Bereich',
		copyText: 'Text kopieren',
		read: 'Bereich erneut lesen…',
		saved: 'Bereich gespeichert.',
		removed: 'Bereich entfernt.',
		putBackDone: 'Der Modellrahmen wurde wiederhergestellt.',
		noPositions:
			'Dieses Modell hat den Text auf dieser Seite nicht verortet: Vergleichen Sie mit der ganzen Seite oder zeichnen Sie selbst einen Bereich.',
		noneYet:
			'Noch kein Bereich auf dieser Seite. Zeichnen Sie einen um eine Stelle, die Sie festhalten möchten.',
		said: {
			right: 'Nach rechts verschoben',
			left: 'Nach links verschoben',
			up: 'Nach oben verschoben',
			down: 'Nach unten verschoben',
			wider: 'Breiter',
			narrower: 'Schmaler',
			taller: 'Höher',
			shorter: 'Flacher'
		}
	},
	play: 'Abspielen',
	pausePlayback: 'Pause',
	position: 'Position in diesem Abschnitt',
	noAudio: 'Dieser Abschnitt konnte nicht abgespielt werden.',
	lines: 'Zeilen der Transkription',
	noTimings:
		'Dieses Modell lieferte keine Zeitangaben; die Zeilen können der Aufnahme daher nicht folgen.',
	reviewedOf: (n: number, total: number) => `${n} von ${total} geprüft`,
	readingText: 'Gelesener Text',
	correcting: 'Korrektur',
	noText: '(kein Text)',
	speakers: 'Sprecher',
	speakersHint:
		'Geben Sie den Bezeichnungen des Modells echte Namen. Sie ersetzen sie hier und in jeder Datei; die Ausgabe des Modells bleibt erhalten.',
	speakerPlaceholder: 'Name',
	speakerName: (label: string) => `Name für ${label}`,
	speakerRole: (label: string) => `Rolle für ${label}`,
	speakerRoles: {
		none: 'Keine Rolle',
		interviewer: 'Interviewer/in',
		interlocutor: 'Gesprächspartner/in',
		interpreter: 'Dolmetscher/in',
		other: 'Weitere Person'
	},
	saveNames: 'Namen speichern',
	namesSaved: 'Namen gespeichert; die Ergebnisdateien folgen in wenigen Sekunden.',
	speakersPieces:
		'Diese Aufnahme wurde in mehreren Abschnitten gesendet: Dieselbe Bezeichnung kann in jedem Abschnitt eine andere Person meinen. Namen gelten für die gesamte Aufnahme.',
	yourCorrections: 'Ihre Korrekturen',
	answers: 'Antworten',
	noneFound: 'Nichts gefunden',
	onePerLine: 'Ein Eintrag pro Zeile.',
	reviewedShortcut: '↵',
	markNotReviewed: 'Als ungeprüft markieren',
	pages: 'Seiten',
	differences: (n: number) => (n === 1 ? '1 Unterschied' : `${n} Unterschiede`),
	noDifferences: 'Die Modelle stimmen überein',
	noneChanged: 'Kein Wort geändert',
	previousDifference: 'Vorheriger Unterschied',
	nextDifference: 'Nächster Unterschied',
	differenceOf: (n: number, total: number) => `${n} von ${total}`,
	disagree: 'Die Modelle lesen diese Stelle unterschiedlich',
	corrected_here: 'Von Ihnen korrigiert',
	useReading: 'Diese Lesart übernehmen',
	wordsChanged:
		'Die Wörter an dieser Stelle wurden gerade geändert, daher wurde diese Lesart nicht übernommen. Wählen Sie die Lesart erneut.',
	showReadings: 'Lesarten hier anzeigen',
	copyCompared: 'Gesamten verglichenen Text kopieren',
	compareMenu: 'Aktionen im verglichenen Text',
	inUse: 'Im Text',
	ownReading: 'Eigene Lesart',
	ownReadingPlaceholder: 'Was in der Quelle steht',
	apply: 'Übernehmen',
	readingKept: 'Der Modelltext bleibt erhalten; Ihre Wahl wird als Korrektur gespeichert.',
	modelText: (label: string) => `${label}, Modellausgabe`,
	models: 'Modelle',
	legendDiffer: 'Modelle weichen ab',
	legendCorrected: 'Ihre Korrektur',
	fitWidth: 'An Breite anpassen',
	compare: 'Vergleichen',
	compareWith: 'Verglichener Text',
	closeCompare: 'Vergleich schließen',
	resizeSource: 'Größe von Quelle und Text anpassen',
	resizeCompare: 'Größe von Text und verglichenem Text anpassen',
	addedHere: 'Ein anderes Modell fügt hier Wörter hinzu',
	leftOutHere: 'Dieses Modell lässt hier Wörter aus',
	pickReading: 'Richtige Lesart wählen',
	moveReadings: 'Dieses Feld verschieben (ziehen oder Pfeiltasten nutzen)',
	original: 'Originaltext',
	changedHere: 'Durch die Korrektur geändert',
	legendChanged: 'Gegenüber dem Original geändert',
	originalSiglum: 'O',
	contentsTitle: 'Inhaltsverzeichnis',
	entries: (n: number) => (n === 1 ? '1 Eintrag' : `${n} Einträge`),
	entryPages: 'Seiten',
	entryTitle: 'Titel',
	addEntry: 'Eintrag hinzufügen',
	removeEntry: 'Diesen Eintrag entfernen',
	goToPage: (page: string) => `Seite ${page} zeigen`,
	pageReading: 'Auf dieser Seite gelesen',
	pageNote: 'Auch auf dieser Seite',
	notCombined: 'Die Seiten wurden noch nicht zusammengeführt.',
	editEntries: 'Einträge korrigieren',
	search: 'Suchen',
	searchShortcut: 'F',
	table: 'Tabelle',
	copyText: 'Text kopieren',
	copyTextHint: 'Text kopieren: der angezeigte Text als reiner Text, mit Ihren Korrekturen',
	copyMenu: 'Weitere Möglichkeiten zum Kopieren',
	copyShown: 'Angezeigten Text kopieren',
	copyDocument: 'Gesamten Dokumenttext kopieren',
	textCopied: 'Text kopiert.',
	documentCopied: 'Der gesamte Dokumenttext wurde kopiert.',
	searchText: 'Dieses Dokument durchsuchen',
	searchEntries: 'Einträge durchsuchen',
	found: (n: number) => `${n} gefunden`,
	foundAt: (at: number, n: number) => `${at} von ${n}`,
	notFound: 'Nicht gefunden',
	previousMatch: 'Vorheriger Treffer',
	nextMatch: 'Nächster Treffer',
	listMatches: 'Liste',
	listMatchesHint: 'Treffer nach Seite auflisten',
	matches: 'Treffer',
	moreMatches: (shown: number, n: number) => `Die ersten ${shown} von ${n} werden aufgelistet.`,
	closeSearch: 'Suche schließen',
	entriesFound: (n: number, total: number) =>
		`${n} von ${total} ${total === 1 ? 'Eintrag' : 'Einträgen'}`,
	noEntryFound: 'Kein Eintrag enthält diese Wörter.',
	searchAnswers: 'Antworten durchsuchen',
	searchAnswersAndText: 'Antworten und Dokument durchsuchen',
	answersFound: (n: number, total: number) =>
		`${n} von ${total} ${total === 1 ? 'Antwort' : 'Antworten'}`,
	inDocument: (n: number) => `${n} im Dokument`,
	noAnswerFound: 'Keine Antwort enthält diese Wörter.',
	rowsTitle: 'Zeilen auf dieser Seite',
	rows: (n: number) => (n === 1 ? '1 Zeile' : `${n} Zeilen`),
	rowNumber: 'Nr.',
	rowActions: 'Zeile',
	noRows: 'Auf dieser Seite wurde kein Eintrag gelesen.',
	rowsNotRead:
		'Diese Seite konnte nicht gelesen werden, daher fehlen ihre Einträge. Wiederholen Sie sie auf der Auftragsseite.',
	addRow: 'Zeile hinzufügen',
	insertRow: (n: number) => `Zeile nach Zeile ${n} einfügen`,
	removeRow: (n: number) => `Zeile ${n} entfernen`,
	cell: (column: string, n: number) => `${column}, Zeile ${n}`,
	noChoice: 'Keine',
	rowsBy: 'Zeilen gelesen von',
	rowsKept:
		'Jede Änderung wird sofort getrennt von den Modellzeilen gespeichert, die unverändert bleiben. Trennen Sie Namen einer Liste mit Semikolon.'
};

export const passage: Messages['passage'] = {
	menu: 'Aktionen für den ausgewählten Text',
	copy: 'Kopieren',
	correct: 'Diese Textstelle mit Modell korrigieren…',
	button: 'Mit Modell korrigieren…',
	buttonHint:
		'Ein Modell um Korrektur des ausgewählten Textes bitten. Nichts ändert sich, bis Sie den Vorschlag übernehmen.',
	title: 'Textstelle mit Modell korrigieren',
	passage: 'Ausgewählte Textstelle',
	context: 'Mitgesendeter Kontext, nicht zu ändern',
	chars: (n: number) => `${n} Zeichen`,
	sentCloud: (provider: string, context: number) =>
		`An ${provider} gesendet: die ausgewählte Textstelle sowie bis zu ${context} Zeichen davor und danach aus derselben Seite oder demselben Teil, als nicht zu ändernder Kontext markiert. Nichts sonst aus dem Dokument wird gesendet.`,
	sentOffline: (model: string) => `Auf diesem Computer von ${model} gelesen; nichts wird gesendet.`,
	sentServer: (server: string, host: string, context: number) =>
		`An den Server „${server}“ unter ${host} gesendet: die ausgewählte Textstelle sowie bis zu ${context} Zeichen davor und danach aus derselben Seite oder demselben Teil, als nicht zu ändernder Kontext markiert. Nichts sonst aus dem Dokument wird gesendet.`,
	cut: 'Die Auswahl ging über den Text dieser Seite oder dieses Teils hinaus: Nur dieser Text wird übernommen.',
	tooShort: (n: number) => `Wählen Sie mindestens ${n} Buchstaben oder Ziffern aus.`,
	tooLong: (n: number, max: number) =>
		`Die Auswahl ist ${n} Zeichen lang. Höchstens ${max} werden auf einmal gesendet, damit die korrigierte Textstelle vollständig in einer Antwort zurückkommt; korrigieren Sie längere Abschnitte mit einem Korrekturauftrag.`,
	costAbout: (usd: string) => `Rund ${usd}`,
	costStored: 'Bereits angefragt: Der gespeicherte Vorschlag wird erneut kostenlos angezeigt.',
	costOffline: 'Auf diesem Computer, kostenlos.',
	costUnknown: 'Für dieses Modell ist kein Preis veröffentlicht.',
	noKey: (provider: string) =>
		`Fügen Sie zuerst in den Einstellungen einen Schlüssel für ${provider} hinzu.`,
	notInstalled: (model: string) => `Laden Sie zuerst ${model} in den Einstellungen herunter.`,
	ask: 'Vorschlag anfordern',
	waiting: (model: string) => `Warte auf ${model}…`,
	stop: 'Nicht länger warten',
	stopped:
		'Warten beendet. Trifft die Antwort dennoch ein, wird sie gespeichert, und eine erneute Anfrage kostet nichts.',
	ready: 'Vorschlag bereit.',
	proposal: 'Korrekturvorschlag mit markierten Änderungen',
	removed: 'entfernt',
	added: 'hinzugefügt',
	notes: {
		context_removed: 'Das Modell gab Teile des Kontexts mit zurück; sie wurden entfernt.',
		commentary_removed:
			'Das Modell fügte eigene Bemerkungen um die Textstelle hinzu; sie wurden entfernt.',
		length_changed:
			'Der Vorschlag ist deutlich länger oder kürzer als die Textstelle: Prüfen Sie ihn genau.',
		unchanged: 'Das Modell fand nichts zu korrigieren.'
	},
	accept: 'Übernehmen',
	edit: 'Vor Übernahme bearbeiten',
	editLabel: 'Korrekturvorschlag zum Bearbeiten',
	discard: 'Verwerfen',
	failed: (reason: string) =>
		`Kein Vorschlag (${reason}). Eine Antwort, die keine Korrektur der Textstelle ist, wird nicht angeboten: Versuchen Sie es erneut oder mit einem anderen Modell oder Prompt.`,
	changed:
		'Der Text unter der Auswahl änderte sich, während das Modell antwortete; der Vorschlag wurde daher nicht angewendet.',
	lookAgain: 'Nochmals ansehen',
	accepted: 'Textstelle korrigiert; die Ergebnisdateien folgen in wenigen Sekunden.',
	undone: 'Korrektur der Textstelle rückgängig gemacht.'
};

export const regionReading: Messages['regionReading'] = {
	title: 'Bereich erneut lesen',
	picture: 'Der Teil der Seite, der gelesen wird',
	noPicture: 'Der Teil der Seite innerhalb des Rahmens wird gelesen.',
	readBy: (model: string) => `Gelesen von ${model}`,
	change: 'Anderes Modell wählen',
	defaultPrompt: 'Standard',
	sentCloud: (provider: string) =>
		`Nur dieser Ausschnitt der Seite wird als Bild an ${provider} gesendet. Nichts sonst aus dem Dokument wird gesendet.`,
	sentOffline: 'Auf diesem Computer gelesen; nichts wird gesendet.',
	sentServer: (server: string, host: string) =>
		`Nur dieser Ausschnitt der Seite wird als Bild an den Server „${server}“ unter ${host} gesendet. Nichts sonst aus dem Dokument wird gesendet.`,
	costAbout: (usd: string) => `Rund ${usd}.`,
	costOffline: 'Kostenlos, auf diesem Computer.',
	costStored: 'Bereits gelesen: kostenlos.',
	costUnknown: 'Für dieses Modell ist kein Preis veröffentlicht.',
	noKey: (provider: string) =>
		`Fügen Sie zuerst in den Einstellungen einen Schlüssel für ${provider} hinzu.`,
	notInstalled: (model: string) => `Laden Sie zuerst ${model} in den Einstellungen herunter.`,
	noModel:
		'Keines Ihrer Modelle liest Seitenbilder. Fügen Sie einen Schlüssel in den Einstellungen hinzu oder laden Sie ein Modell herunter, das auf diesem Computer läuft.',
	read: 'Lesen',
	waiting: (model: string) => `${model} liest diesen Seitenausschnitt…`,
	stop: 'Stoppen',
	stopped:
		'Gestoppt. Trifft die Antwort dennoch ein, wird sie gespeichert, und erneutes Lesen kostet nichts.',
	ready: 'Ergebnis bereit.',
	answer: 'Was das Modell gelesen hat',
	replaced: 'Die bisherigen Wörter im Seitentext und die neuen',
	removed: 'entfernt',
	added: 'hinzugefügt',
	useRegion: 'Als Text dieses Bereichs verwenden',
	useText: 'Diese Wörter im Seitentext ersetzen',
	edit: 'Zuerst bearbeiten',
	editLabel: 'Vom Modell Gelesenes zum Bearbeiten',
	copy: 'Kopieren',
	copied: 'Kopiert.',
	discard: 'Verwerfen',
	close: 'Schließen',
	nowhere:
		'Kalamu kann nicht sicher bestimmen, wo die Wörter dieses Bereichs im Seitentext stehen; dieses Ergebnis lässt sich daher kopieren, aber nicht in den Text einsetzen.',
	failed: (reason: string) =>
		`Nichts vorzuschlagen (${reason}). Versuchen Sie es erneut oder wählen Sie ein anderes Modell.`,
	changed: 'Die Wörter im Seitentext haben sich während des Lesens geändert; nichts wurde ersetzt.',
	lookAgain: 'Nochmals ansehen',
	acceptedRegion: 'Der Text des Bereichs wurde gespeichert.',
	acceptedText: 'Wörter ersetzt; die Ergebnisdateien folgen in wenigen Sekunden.',
	undone: 'Ergebnis für den Bereich rückgängig gemacht.'
};
