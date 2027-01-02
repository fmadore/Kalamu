// The German interface: the queue and the list of jobs. Assembled with the other parts in
// `index.ts`.

import type { Messages } from '../en/index.js';

export const queue: Messages['queue'] = {
	title: 'Zu prüfen',
	lede: 'Aus gespeicherten Ergebnissen erstellt – nichts wird an ein Modell gesendet. Nur Sie markieren eine Seite als geprüft.',
	scope: 'Dokumente',
	wholeProject: 'Das ganze Projekt',
	selection: (n: number) =>
		n === 1 ? 'Das ausgewählte Dokument' : `Die ${n} ausgewählten Dokumente`,
	checkSelection: 'Was geprüft werden soll',
	loading: 'Stelle zusammen, was zu prüfen ist…',
	coverage: {
		documents: (read: number, total: number) =>
			`${read} von ${total === 1 ? '1 Dokument' : `${total} Dokumenten`} gelesen`,
		pieces: (processed: number, pieces: number) =>
			`${processed} von ${pieces === 1 ? '1 Seite oder Teil' : `${pieces} Seiten oder Teilen`} gelesen`,
		unprocessed: (n: number) => `${n} fehlgeschlagen oder noch nicht gelesen`,
		reviewed: (reviewed: number, processed: number) => `${reviewed} von ${processed} geprüft`,
		flagged: (flagged: number, unresolved: number) =>
			`${flagged} markiert, ${unresolved} noch offen`
	},
	coverageHint:
		'Gezählt über alle unten gelesenen Ergebnisse, unabhängig von der aktuellen Ansicht. Nur geprüfte Seiten wurden kontrolliert; markierte Seiten sind keine Stichprobe des Ganzen.',
	results: 'Gelesene Ergebnisse',
	resultsExcluded: (n: number) => `${n} ausgeklammert`,
	resultsHint:
		'Wo Sie eine bevorzugte Fassung für ein Dokument gewählt haben, wird nur diese gelesen. Andernfalls wird jedes Ergebnis gelesen und hier aufgeführt: Klammern Sie jene aus, die Sie nicht prüfen möchten. Das Projekt merkt sich diese Auswahl für die Liste, und Zufallsstichproben lassen sie außen vor. Ein von mehreren Modellen gelesenes Dokument bleibt ein einziges Dokument.',
	preferred: (n: number) =>
		n === 1
			? '1 Dokument anhand seiner bevorzugten Fassung gelesen'
			: `${n} Dokumente anhand ihrer bevorzugten Fassung gelesen`,
	resultChoice: (label: string, job: string, documents: number) =>
		`${label}, ${job} (${documents === 1 ? '1 Dokument' : `${documents} Dokumente`})`,
	show: 'Anzeigen',
	reason: {
		failed: 'Fehlgeschlagen',
		not_read: 'Nicht gelesen',
		truncated: 'Abgeschnitten',
		wordless: 'Minuten ohne Text',
		passages: 'Textstellen zu prüfen',
		references: 'Literaturangaben zu prüfen',
		translation: 'Übersetzung zu prüfen',
		register_checks: 'Registerprüfungen',
		disagrees: 'Modelle weichen ab',
		stale: 'Vorlage geändert',
		not_reviewed: 'Ungeprüft'
	},
	showResolved: 'Geprüfte einschließen',
	resetFilters: 'Filter zurücksetzen',
	showUnreviewed: (n: number) => `Ungeprüfte Einträge anzeigen (${n})`,
	showWholeProject: 'Gesamtes Projekt anzeigen',
	processing: 'Fehlgeschlagen oder nicht gelesen',
	processingHint:
		'Öffnen Sie den Auftrag, um ihn zu starten oder fehlgeschlagene Seiten erneut zu versuchen. Wählen Sie die Zeile, um die Quelle anzusehen.',
	answers: 'Antworten zu prüfen',
	allFlaggedResolved: 'Alle markierten Einträge hier sind geprüft.',
	nothingFlagged: 'Hier ist nichts markiert.',
	none: 'Für die angezeigten Gründe gibt es nichts zu prüfen.',
	empty:
		'Hier wurde noch nichts gelesen. Sobald ein Auftrag diese Dokumente gelesen hat, zeigt diese Liste fehlgeschlagene oder abgeschnittene Seiten, Abweichungen zwischen Modellen und ungeprüfte Seiten.',
	detail: {
		failed: (error: string | null) => (error ? `Fehlgeschlagen: ${error}` : 'Fehlgeschlagen'),
		notRead: 'Noch nicht gelesen',
		neverStarted: 'Noch nicht gestartet',
		truncated: 'An der Längengrenze des Modells abgebrochen: Das Ende fehlt möglicherweise',
		truncatedFilter: 'Vom Filter des Anbieters gestoppt: Das Ende fehlt möglicherweise',
		truncatedOther: 'Vom Anbieter vorzeitig gestoppt: Das Ende fehlt möglicherweise',
		truncatedRepetition: 'Wegen Wiederholungen gestoppt: Von der Antwort wurde nichts behalten',
		wordless: (stretches: number, from: string, to: string) =>
			stretches === 1
				? `Keine Wörter von ${from} bis ${to}`
				: `Keine Wörter an ${stretches} Stellen, längste von ${from} bis ${to}`,
		leftOut: (n: number) =>
			n === 1 ? 'Keine Textstelle belegt 1 Antwort' : `Keine Textstelle belegt ${n} Antworten`,
		unsure: (n: number) =>
			n === 1 ? '1 Textstelle kommt mehrfach vor' : `${n} Textstellen kommen mehrfach vor`,
		references: (n: number) =>
			n === 1 ? '1 Literaturangabe zu prüfen' : `${n} Literaturangaben zu prüfen`,
		untranslated: (n: number) =>
			n === 1 ? '1 Absatz, der unübersetzt scheint' : `${n} Absätze, die unübersetzt scheinen`,
		numbers: (n: number) =>
			n === 1 ? '1 Zahl fehlt in der Übersetzung' : `${n} Zahlen fehlen in der Übersetzung`,
		terms: (n: number) =>
			n === 1 ? '1 Glossarbegriff nicht verwendet' : `${n} Glossarbegriffe nicht verwendet`,
		length: (percent: number) =>
			percent === 0 ? 'Eine leere Übersetzung' : `${percent}\u00A0% der üblichen Länge`,
		registerBroken: (n: number) =>
			n === 1 ? '1 verletzte Registerregel' : `${n} verletzte Registerregeln`,
		registerIncomplete: (n: number) =>
			n === 1 ? '1 unvollständige Registerangabe' : `${n} unvollständige Registerangaben`,
		disagreesWords: (labels: string, words: number) =>
			`Weicht von ${labels} ab: ${words === 1 ? '1 Wort' : `${words} Wörter`}`,
		disagreesFields: (labels: string, fields: string) =>
			`Antwortet anders als ${labels}: ${fields}`,
		stale: 'Las einen Text, der seither korrigiert wurde',
		gone: 'Las einen Text, dessen Auftrag seither gelöscht wurde',
		unitChanged: 'Las ein Einzelstück, dessen Seiten seither geändert wurden',
		unitGone: 'Las ein Einzelstück, das seither gelöscht wurde',
		notReviewed: 'Noch nicht geprüft'
	},
	wholeResult: 'Das ganze Ergebnis',
	correctedBadge: 'Korrigiert',
	reviewedBadge: 'Geprüft',
	answered: (when: string) => `Antwort vom ${when}`,
	answeredHint: 'Zeitpunkt der Speicherung. Eine neue Antwort wird erneut geprüft.',
	open: (document: string, place: string) => `${document}, ${place}, in der Prüfung öffnen`,
	openJob: 'Auftrag öffnen',
	openJobLabel: (job: string) => `Auftrag ${job} öffnen`,
	more: (n: number) => `${n} weitere anzeigen`,
	export: 'Liste exportieren',
	exported:
		'Die Liste wurde als JSON gespeichert, zusammen mit einer Excel-Tabelle und einer CSV-Datei.',
	fileName: (project: string) => `${project} Prüfliste`,
	sample: {
		title: 'Zufällig gezogen',
		hint: 'Zufällig ausgewählte Seiten aus den nicht markierten, um die Qualität des übrigen Materials zu beurteilen. Markierte Seiten wurden wegen eines Problems ausgewählt: Was Sie dort finden, sagt nichts über das Ganze aus.',
		size: 'Seiten',
		draw: 'Zufällig ziehen',
		drawAgain: 'Erneut ziehen',
		drawAgainHint:
			'Ein neuer Startwert und damit andere Seiten. Die bisher gezogenen Seiten bleiben nicht mehr markiert.',
		remove: 'Stichprobe entfernen',
		summary: (drawn: number, candidates: number) =>
			`${drawn} von ${candidates === 1 ? '1 nicht markierten Seite' : `${candidates} nicht markierten Seiten`}`,
		seed: (seed: number) => `Startwert ${seed}`,
		seedHint:
			'Derselbe Startwert zieht dieselben Seiten aus denselben Dokumenten: Notieren Sie ihn, um diese Stichprobe zu zitieren.',
		drawnOn: (when: string) => `gezogen am ${when}`,
		reviewed: (reviewed: number, drawn: number) => `${reviewed} von ${drawn} geprüft`,
		none: 'Keine Seite hier ist zugleich gelesen und ohne Markierung: Es gibt nichts zu ziehen.',
		badge: 'Zufällig gezogen',
		seedField: 'Startwert',
		seedFieldHint:
			'Leer lassen für eine neue Ziehung, oder den Startwert einer Stichprobe aus einem Bericht oder Artikel eingeben, um dieselben Seiten erneut zu ziehen.',
		seedInvalid: 'Ein Startwert ist eine Zahl mit höchstens sechs Ziffern.'
	},
	keep: {
		action: 'Beiseitelegen',
		label: (document: string, place: string) => `${document}, ${place} beiseitelegen`,
		note: 'Notiz',
		notePlaceholder: 'Warum, und was später zu tun ist',
		save: 'Beiseitelegen',
		cancel: 'Abbrechen',
		putBack: 'Zurück in die Liste',
		badge: 'Beiseitegelegt',
		earlier: 'Mit früherer Antwort beiseitegelegt',
		earlierHint: (note: string) =>
			`Die Antwort hat sich geändert, seit Sie sie beiseitegelegt haben${note ? ` („${note}“)` : ''}: Diese hier wird bei den anderen aufgeführt.`,
		section: 'Beiseitegelegt',
		sectionHint:
			'Einträge, die Sie mit einer Notiz für später zurückgestellt haben. Sie bleiben in der Liste und erfordern weiterhin Ihre Prüfung: Beiseitelegen erledigt sie nicht.'
	},
	banner: {
		position: (at: number, total: number) => `${at} von ${total} zu prüfen`,
		previous: 'Vorheriger Eintrag',
		next: 'Nächster Eintrag',
		back: 'Zurück zur Liste'
	}
};

export const jobs: Messages['jobs'] = {
	title: 'Aufträge',
	empty: 'Noch keine Aufträge. Starten Sie einen unter Neuer Auftrag.',
	resume: 'Fortsetzen',
	pause: 'Pausieren',
	cancel: 'Abbrechen',
	cancelling:
		'Wird abgebrochen: Bereits gesendete Seiten laufen noch zu Ende und werden berechnet.',
	pausing:
		'Wird pausiert: Laufende Seiten werden erst abgeschlossen und gespeichert. Sofort stoppen beendet die Arbeit auf diesem Computer oder einem Ihrer Server unmittelbar; beim Fortsetzen wird sie wiederholt.',
	stopNow: 'Sofort stoppen',
	save: 'Speichern',
	retry: 'Fehlgeschlagene Seiten wiederholen',
	delete: 'Löschen',
	deleteConfirm: (name: string) =>
		`„${name}“ löschen? Bereits geschriebene Dateien bleiben auf der Festplatte.`,
	review: 'Prüfen',
	summarise: 'Ergebnisse analysieren',
	analyseSetup: 'Text aus',
	derivedChanged:
		'Der Text, den diese Analyse gelesen hat, wurde seither korrigiert. Die Antworten bleiben unverändert; analysieren Sie den Text erneut, um die Korrekturen einzubeziehen.',
	derivedAgain: 'Korrigierten Text analysieren',
	derivedGone:
		'Der Auftrag, aus dem dieser Text stammte, wurde gelöscht. Der gelesene Text bleibt erhalten, und die Antworten bleiben unverändert.',
	noTextOutputs:
		'Dieser Auftrag hat keine Textdatei zum Analysieren geschrieben. Fügen Sie Text (.txt) zu den Formaten hinzu und exportieren Sie erneut.',
	openFolder: 'Im Ordner anzeigen',
	openFile: 'In Standard-App öffnen',
	rename: 'Umbenennen',
	nameLabel: 'Name des Auftrags',
	progress: (done: number, total: number) =>
		`${done} von ${total} ${total === 1 ? 'Abschnitt' : 'Abschnitten'}`,
	failed: (n: number) => `${n} fehlgeschlagen`,
	truncated: (n: number) => `${n} abgeschnitten`,
	truncatedNote:
		'Die Antwort des Modells brach vor dem Ende ab – an der Längengrenze oder durch den Filter des Anbieters –, sodass das Ende dieser Abschnitte fehlen kann. Die Prüfung markiert sie und nennt den Grund; prüfen Sie sie an der Quelle.',
	files: 'Dateien',
	filesShown: 'Angezeigte Dateien',
	allFiles: (n: number) => `Alle Dateien (${n})`,
	failedFiles: (n: number) => `Dateien mit Fehlern (${n})`,
	failedListed: (n: number, total: number) =>
		`${n === 1 ? '1 Datei' : `${n} Dateien`} mit Fehlern angezeigt, von ${total}`,
	exportAgain: {
		format: 'Format',
		button: 'Exportieren…',
		written: (n: number) => (n === 1 ? '1 Datei geschrieben.' : `${n} Dateien geschrieben.`),
		replaceConfirm: (names: string, count: number, named: number) =>
			count === 1
				? `${names} befindet sich bereits in diesem Ordner. Ersetzen?`
				: count === named
					? `${names} befinden sich bereits in diesem Ordner. Ersetzen?`
					: `${count} Dateien mit denselben Namen befinden sich bereits in diesem Ordner, darunter ${names}. Ersetzen?`,
		replace: 'Ersetzen'
	},
	livePreview: 'Letztes Ergebnis',
	livePreviewCorrected: 'Wie in der Prüfung korrigiert',
	outputs: 'Geschrieben',
	unplaced: (formats: string, models: string, n: number) =>
		`Kein ${formats} von ${models}: ${n === 1 ? 'Dieses Modell meldet nicht, wo sein' : 'Diese Modelle melden nicht, wo ihr'} Text auf der Seite steht.`,
	unplacedFiles: (formats: string, n: number) =>
		n === 1
			? `Kein ${formats} für 1 Datei: Der Text enthielt keine Positionsangaben auf der Seite.`
			: `Kein ${formats} für ${n} Dateien: Der Text enthielt keine Positionsangaben auf der Seite.`,
	unplacedHint:
		'Um sie zu erhalten, lassen Sie Tesseract die Wörter verorten und ein anderes Modell sie korrigieren.',
	placedFormat: { searchable_pdf: 'durchsuchbares PDF', alto: 'ALTO XML', page_xml: 'PAGE XML' },
	created: 'Erstellt',
	task: 'Aufgabe',
	models: 'Modelle',
	pieces: 'Abschnitte',
	cost: 'Ausgegeben',
	ceilingAhead: (limit: string) => `Pausiert bei ${limit}, seiner Ausgabenobergrenze`,
	interruptedNotice:
		'Dieser Auftrag stoppte vor dem Abschluss, weil die App geschlossen wurde oder ein Schlüssel nicht mehr funktionierte. Fertige Abschnitte sind gespeichert: Beim Fortsetzen geht es dort weiter, und nichts wird doppelt gesendet oder bezahlt.',
	pausedNotice: 'Pausiert. Wählen Sie Fortsetzen, um an der unterbrochenen Stelle weiterzumachen.',
	unwrittenNotice: 'Einige Dateien konnten nicht geschrieben werden:',
	unreachableNotice: (provider: string) =>
		`Von Kalamu pausiert: ${provider} war nicht erreichbar, daher wurde nichts weiter gesendet. Der Auftrag läuft selbstständig weiter, sobald ${provider} wieder antwortet; Fortsetzen versucht es sofort. Fertige Abschnitte sind gespeichert, und nichts wird doppelt gesendet oder bezahlt.`,
	noConsentNotice: (provider: string) =>
		`Von Kalamu pausiert: Ihre Zustimmung zum Senden von Dateien an ${provider} fehlt, daher wurde nichts weiter gesendet. Wählen Sie Fortsetzen, um zuzustimmen und weiterzumachen. Fertige Abschnitte sind gespeichert, und nichts wird doppelt gesendet oder bezahlt.`,
	notDownloadedNotice: (model: string) =>
		`Von Kalamu pausiert: ${model} ist nicht auf diesem Computer heruntergeladen, daher kann der Auftrag nicht weiterlaufen. Laden Sie es unter Einstellungen › Offline-Modelle herunter und wählen Sie Fortsetzen. Fertige Abschnitte sind gespeichert.`,
	languageDataNotice: (languages: string) =>
		`Von Kalamu pausiert: Die Sprachdaten für ${languages} sind nicht auf diesem Computer heruntergeladen, daher kann der Auftrag nicht weiterlaufen. Laden Sie sie unter Einstellungen › Offline-Modelle herunter und wählen Sie Fortsetzen. Fertige Abschnitte sind gespeichert.`,
	diskFullNotice: (folder: string | null, free: string | null) =>
		`Von Kalamu pausiert: ${folder ? `Das Laufwerk mit ${folder}` : 'Das Laufwerk mit den Kalamu-Daten'} ist ${free ? `zu voll zum Weiterarbeiten (${free} frei)` : 'voll'}. Schaffen Sie Speicherplatz und wählen Sie Fortsetzen. Fertige Abschnitte sind gespeichert; Einstellungen › Speicher zeigt, was Kalamu aufbewahrt.`,
	waitingNotice: (n: number, due: string) =>
		`${n === 1 ? '1 Abschnitt befindet sich' : `${n} Abschnitte befinden sich`} bei der Stapelverarbeitung des Anbieters, mit Antwort bis spätestens ${due}. Kalamu kann inzwischen geschlossen werden und holt die Antworten beim nächsten Öffnen ab.`,
	restWaits:
		'Die übrigen Abschnitte dieses Auftrags warten auf deren Rückkehr: Jetzt gesendet, könnten sie mehr kosten als erlaubt.',
	heldNotice: (n: number) =>
		`${n === 1 ? '1 Abschnitt befindet sich' : `${n} Abschnitte befinden sich`} noch bei der Stapelverarbeitung des Anbieters. Wählen Sie Fortsetzen, um die Antworten abzuholen; nichts wird doppelt gesendet oder bezahlt.`,
	pace: 'Tempo',
	paceName: { fast: 'Schneller', economy: 'Günstiger (Stapelverarbeitung)' },
	sample: {
		first: (n: number) =>
			n === 1
				? 'Eine Stichprobe: die erste Seite jedes Dokuments.'
				: `Eine Stichprobe: die ersten ${n} Seiten jedes Dokuments.`,
		spread: (n: number) =>
			n === 1
				? 'Eine Stichprobe: 1 Seite aus jedem Dokument.'
				: `Eine Stichprobe: ${n} über jedes Dokument verteilte Seiten.`,
		next: 'Sobald Sie sie angesehen haben, starten Sie den Rest oder testen ein anderes Modell an denselben Seiten.',
		runRest: (model: string) => `Rest mit ${model} ausführen`,
		left: (n: number) => (n === 1 ? '1 Seite übrig' : `${n} Seiten übrig`),
		about: (cost: string) => `rund ${cost}`,
		free: (n: number) =>
			n === 1
				? 'Die bereits gelesene Seite kostet nichts.'
				: `Die ${n} bereits gelesenen Seiten kosten nichts.`,
		restName: (name: string) => `${name} (alle Seiten)`,
		compareStart: 'Starten',
		compareName: (name: string) => `${name} (Vergleich)`
	},
	compare: {
		lede: (models: string) =>
			`Ein weiteres Modell liest dieselben Dokumente neben ${models}. Nur das neue Modell wird bezahlt: Was bereits gelesen wurde, stammt aus dem Speicher von Kalamu.`,
		other: 'Weitere Einstellungen',
		otherHint:
			'Um ein Modell mit sich selbst bei anderen Einstellungen zu vergleichen, wählen Sie oben dasselbe Modell und hier einen anderen Prompt oder eine andere Denktiefe.',
		prompt: 'Prompt',
		sameModel:
			'Dieses Modell hat diese Dokumente bereits gelesen. Um es mit sich selbst zu vergleichen, ändern Sie Prompt oder Denktiefe unter Weitere Einstellungen.',
		sameModelOnly:
			'Dieses Modell hat diese Dokumente bereits gelesen und hat weder Prompt noch Denktiefe zum Ändern. Wählen Sie ein anderes Modell.',
		scope: 'Dokumente',
		scopeReviewed: (n: number) => `Nur korrigierte oder geprüfte Dokumente (${n})`,
		scopeAll: (n: number) => `Alle Dokumente (${n})`,
		selected: (n: number) =>
			n === 1 ? 'Für das ausgewählte Dokument.' : `Für die ${n} ausgewählten Dokumente.`,
		scoredOn: (_n: number, amount: string, documents: string) =>
			`Bewertet anhand der von Ihnen korrigierten oder als geprüft markierten Textgrundlage (${amount}, verteilt auf ${documents}).`,
		noReference:
			'In diesen Dokumenten wurde nichts korrigiert oder als geprüft markiert; der Vergleich zeigt daher Abweichungen zwischen den Modellen, aber keine Fehlerraten.',
		cost: (cost: string, model: string) => `Rund ${cost} für ${model}.`,
		costHere: (model: string) => `Kostenlos für ${model}: Es läuft auf diesem Computer.`,
		costUnknown: (model: string) => `Für ${model} ist kein Preis veröffentlicht.`,
		free: (models: string) =>
			`Die Ergebnisse von ${models} kosten nichts: Sie stammen aus dem Speicher von Kalamu.`,
		retired: (models: string, n: number) =>
			n === 1
				? `${models} wird von seinem Anbieter nicht mehr angeboten: Die Ergebnisse stammen nur aus dem Speicher von Kalamu.`
				: `${models} werden von ihren Anbietern nicht mehr angeboten: Die Ergebnisse stammen nur aus dem Speicher von Kalamu.`,
		readAgain: (n: number, amount: string) =>
			n === 1
				? `${amount} aus dem früheren Durchlauf ist nicht mehr gespeichert oder unvollständig und wird mit dem früheren Modell zu dessen Preis erneut gelesen – zusätzlich zum obigen Preis.`
				: `${amount} aus dem früheren Durchlauf sind nicht mehr gespeichert oder unvollständig und werden mit dem früheren Modell zu dessen Preis erneut gelesen – zusätzlich zum obigen Preis.`,
		readAgainRetired: (n: number, amount: string) =>
			n === 1
				? `${amount} aus dem früheren Durchlauf ist nicht mehr gespeichert oder unvollständig: Ein noch angebotenes Modell liest diesen Teil zu seinem eigenen Preis erneut (zusätzlich zum obigen Preis), ein nicht mehr angebotenes Modell belässt es dabei.`
				: `${amount} aus dem früheren Durchlauf sind nicht mehr gespeichert oder unvollständig: Ein noch angebotenes Modell liest sie zu seinem eigenen Preis erneut (zusätzlich zum obigen Preis), ein nicht mehr angebotenes Modell belässt es dabei.`,
		pages: (n: number) => (n === 1 ? '1 Seite' : `${n} Seiten`),
		parts: (n: number) => (n === 1 ? '1 Teil' : `${n} Teile`),
		documents: (n: number) => (n === 1 ? '1 Dokument' : `${n} Dokumente`),
		whyNot: {
			several_jobs:
				'Die Texte dieser Dokumente wurden von verschiedenen Aufträgen gelesen. Wählen Sie Dokumente aus demselben Auftrag.',
			undecided: (titles: string, n: number) =>
				n === 1
					? `${titles} wurde mehrfach gelesen, ohne bevorzugte Fassung. Wählen Sie zuerst eine im Dokument.`
					: `${titles} wurden mehrfach gelesen, ohne bevorzugte Fassung. Wählen Sie zuerst jeweils eine im Dokument.`,
			no_text: (titles: string) => `Aus ${titles} wurde noch kein Text gelesen.`
		}
	},
	empty_new: 'Auftrag starten'
};

export const allJobs: Messages['allJobs'] = {
	title: 'Alle Aufträge',
	count: (n: number) => (n === 1 ? '1 Auftrag' : `${n} Aufträge`),
	link: (n: number) => `Alle Aufträge (${n})`,
	search: 'In Namen und Dateien suchen',
	anyTask: 'Alle Aufgaben',
	anyStatus: 'Alle Status',
	sortBy: 'Sortieren nach',
	sortNewest: 'Neueste zuerst',
	sortOldest: 'Älteste zuerst',
	sortName: 'Name',
	columnName: 'Name',
	columnTask: 'Aufgabe',
	columnStatus: 'Status',
	columnPieces: 'Abschnitte',
	columnCost: 'Ausgegeben',
	columnDate: 'Erstellt',
	files: (n: number) => (n === 1 ? '1 Datei' : `${n} Dateien`),
	videos: (n: number) => (n === 1 ? '1 Video' : `${n} Videos`),
	noMatch: 'Kein Auftrag entspricht diesen Filtern.',
	selectAll: 'Alle angezeigten Aufträge auswählen',
	select: (name: string) => `„${name}“ auswählen`,
	selected: (n: number) => `${n} ausgewählt`,
	clearSelection: 'Auswahl aufheben',
	actions: 'Aktionen',
	addTo: 'Zu Projekt hinzufügen…',
	addedTo: (n: number, project: string) =>
		`${n === 1 ? '1 Auftrag' : `${n} Aufträge`} zum Projekt „${project}“ hinzugefügt.`,
	delete: 'Löschen',
	deleteConfirm: (n: number) =>
		`${n === 1 ? 'Diesen Auftrag' : `Diese ${n} Aufträge`} löschen? Bereits geschriebene Dateien bleiben auf der Festplatte.`,
	runningKept:
		'Laufende Aufträge können nicht gelöscht werden: Pausieren oder brechen Sie sie zuerst ab.'
};

export const modelLoad: Messages['modelLoad'] = {
	graphics: (model: string, size: string) =>
		`${model} passt vollständig in den Grafikspeicher (${size}): die schnellste Ausführung auf diesem Server.`,
	partly: (model: string, percent: string, size: string) =>
		`Nur ${percent} von ${model} (${size}) passen in den Grafikspeicher; der Rest läuft auf dem Prozessor, was jede Seite verlangsamt. Ein kleineres Modell oder ein niedrigerer Wert bei „Liest bis zu“ schafft Abhilfe.`,
	processor: (model: string, size: string) =>
		`${model} läuft auf dem Prozessor (${size}), ohne Grafikspeicher – wie auf einem Computer ohne Grafikkarte. Seiten dauern länger als mit Grafikkarte, ohne dass ein Fehler vorliegt; ein kleineres Modell liest schneller.`,
	gigabytes: (size: string) => `${size}\u00A0GB`,
	megabytes: (size: string) => `${size}\u00A0MB`,
	context: (tokens: string) => `liest bis zu ${tokens} Tokens`,
	until: (time: string) => `bleibt geladen bis ${time}`,
	pace: (seconds: string) => `rund ${seconds}\u00A0s pro Seite auf diesem Server`,
	paceLoading: (seconds: string, loading: string) =>
		`rund ${seconds}\u00A0s pro Seite auf diesem Server, plus ${loading}\u00A0s für die erste Seite zum Laden des Modells`
};
