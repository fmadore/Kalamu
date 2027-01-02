// Die deutsche Oberfläche: Arbeitsabläufe, gespeicherte Pipelines und Vergleichswerte. Wird mit
// den übrigen Teilen in `index.ts` zusammengeführt.

import type { Messages } from '../en/index.js';

export const workflows: Messages['workflows'] = {
	title: 'Arbeitsabläufe',
	lede: 'Pipelines, die nacheinander auf dieselben Dateien angewendet werden: Text extrahieren, prüfen und dann analysieren.',
	newWorkflow: 'Neuer Arbeitsablauf',
	import: 'Arbeitsablauf importieren',
	imported: (name: string) => `„${name}“ mit seinen Prompts importiert.`,
	saved: 'Gespeicherte Arbeitsabläufe',
	empty:
		'Noch kein Arbeitsablauf gespeichert. Beginnen Sie mit einem Beispiel unten oder stellen Sie einen aus Ihren Pipelines zusammen.',
	steps: (n: number) => (n === 1 ? '1 Schritt' : `${n} Schritte`),
	version: (n: number) => `Version ${n}`,
	runs: 'Durchläufe',
	activeRuns: 'Aktiv und wartend',
	pastRuns: 'Vergangene Durchläufe',
	noRuns: 'Ausgeführte Arbeitsabläufe erscheinen hier, samt dem Auftrag jedes Schritts.',
	started: (when: string) => `Gestartet am ${when}`,
	concepts: {
		toggle: 'Unterschied zwischen Prompt, gespeicherter Pipeline und Arbeitsablauf',
		lead: 'Zum Beispiel bei einem Ordner mit gescannten Briefen:',
		prompt: 'Prompt',
		promptText:
			'Die Anweisungen an ein Modell für eine einzelne Aufgabe, etwa „Gedrucktes oder maschinengeschriebenes Dokument“ zum Transkribieren einer Seite oder „Personen, Orte und Organisationen“ zum Erfassen von Namen.',
		pipeline: 'Gespeicherte Pipeline',
		pipelineText:
			'Eine wiederverwendbare Auftragskonfiguration (Aufgabe, Modell, Prompt, Sprachen und Formate), etwa das Lesen dieser Briefe auf Französisch mit Ausgabe als .txt und .docx.',
		workflow: 'Arbeitsablauf',
		workflowText:
			'Mehrere Schritte nacheinander auf denselben Dateien: zuerst diese Lese-Pipeline ausführen, pausieren, damit Sie den Text prüfen und korrigieren können, und dann „Personen, Orte und Organisationen“ auf Ihren korrigierten Text anwenden.'
	},
	back: 'Alle Arbeitsabläufe',
	name: 'Name des Arbeitsablaufs',
	stepsTitle: 'Schritte',
	noSteps:
		'Fügen Sie einen ersten Schritt hinzu: einen Prompt, wie Kalamu ihn mitliefert oder wie Sie ihn verfasst haben, oder eine Ihrer gespeicherten Pipelines.',
	addStep: 'Schritt hinzufügen',
	addStepHint: 'Prompt oder Pipeline wählen',
	fromPipelines: 'Ihre Pipelines',
	fromPrompts: (task: string) => `Prompts · ${task}`,
	prompt: 'Prompt',
	promptMissing: 'Ein nicht mehr aufgeführter Prompt',
	language: 'Übersetzen in',
	languageNone: 'Sprache wählen',
	saveNeedsStep: 'Zum Speichern einen Schritt hinzufügen',
	stepNumber: (n: number) => `Schritt ${n}`,
	reads: 'Arbeitet mit',
	readsFiles: 'Den Ausgangsdateien oder dem Ausgangstext',
	readsStep: (n: number, name: string) =>
		`Dem Text aus Schritt ${n} (${name}), wie von Ihnen korrigiert`,
	review: 'Ergebnisse vor dem Fortfahren prüfen lassen',
	reviewHint:
		'Kalamu wartet, während Sie die Ergebnisse in der Prüfung kontrollieren und korrigieren, und fährt fort, sobald Sie auf „Fortsetzen“ klicken.',
	moveUp: (n: number) => `Schritt ${n} nach oben`,
	moveDown: (n: number) => `Schritt ${n} nach unten`,
	remove: (n: number) => `Schritt ${n} entfernen`,
	save: 'Speichern',
	savedAs: (name: string, version: number) => `„${name}“ gespeichert, Version ${version}.`,
	savedNote:
		'Beim Speichern entsteht eine neue Version. Bereits gestartete Durchläufe behalten die Schritte und Prompts ihres Starts.',
	duplicate: 'Duplizieren',
	copyName: (name: string) => `${name} (Kopie)`,
	export: 'Exportieren',
	exported: (file: string) =>
		`In ${file} geschrieben, mit einer Markdown-Beschreibung daneben. Schlüssel, Dateien oder Ordner sind nicht enthalten.`,
	delete: 'Löschen',
	deleteConfirm: (name: string) =>
		`Den Arbeitsablauf „${name}“ löschen? Seine Durchläufe und deren Aufträge bleiben erhalten.`,
	run: 'Auf Dateien anwenden',
	runTitle: 'Diesen Arbeitsablauf ausführen',
	chooseFiles: 'Dateien wählen',
	files: (n: number) => (n === 1 ? '1 Datei' : `${n} Dateien`),
	runName: 'Name des Durchlaufs',
	unsaved: 'Speichern Sie den Arbeitsablauf, bevor Sie ihn ausführen.',
	sends: 'Was jeder Schritt sendet',
	sendsFiles: (provider: string) => `die Dateien an ${provider}`,
	sendsText: (n: number, provider: string) => `den Text aus Schritt ${n} an ${provider}`,
	sendsTextWithPage: (n: number, provider: string) =>
		`den Text aus Schritt ${n} und das Bild jeder Seite an ${provider}`,
	offline: 'bleibt auf diesem Computer',
	costKnown: (usd: string) => `etwa ${usd}`,
	costHere: 'kostenlos',
	costLater: (n: number) => `bekannt, sobald Schritt ${n} die Dateien gelesen hat`,
	costUnknown: 'Kosten unbekannt',
	cloudAfterOffline:
		'Ein Schritt liest auf diesem Computer, und ein späterer sendet seinen Text nach außen, an einen Cloud-Anbieter oder einen Server im Netzwerk. Entfernen Sie den späteren Schritt, wenn das Material auf diesem Computer bleiben muss.',
	start: 'Starten',
	fromProject: (name: string) => `Seine Aufträge werden dem Projekt „${name}“ zugeordnet.`,
	onText: (files: string) =>
		`Läuft auf dem bereits gelesenen Text, wie Sie ihn korrigiert haben: ${files}. Wählen Sie einen Arbeitsablauf, der mit Korrektur oder Analyse beginnt.`,
	notOnText: 'beginnt mit Scans oder Aufnahmen',
	runOf: (name: string, version: number) => (version > 0 ? `${name}, Version ${version}` : name),
	diagram: {
		title: 'Wie die Schritte aufeinander folgen',
		replay: 'Erneut abspielen',
		files: 'Ihre Dateien',
		check: 'Sie prüfen',
		checkNote: 'und klicken auf Fortsetzen',
		written: 'Ergebnisse gespeichert'
	},
	examplesTitle: 'Mit einem Beispiel beginnen',
	useExample: 'Dieses Beispiel verwenden',
	examplesHint:
		'Jedes Beispiel nutzt die Modelle, für die Sie Schlüssel hinterlegt haben. Öffnen Sie eines, passen Sie es nach Wunsch an, speichern Sie es und führen Sie es auf Ihren Dateien aus.',
	examples: {
		letters: {
			name: 'Briefe: lesen, prüfen, dann Personen und Orte',
			about: 'Gescannte Briefe oder Berichte, deren Text vor dem Erfassen der Namen geprüft wird.',
			steps: ['Text lesen', 'Personen, Orte und Organisationen']
		},
		interviews: {
			name: 'Interviews: transkribieren, prüfen, dann zusammenfassen',
			about:
				'Aufnahmen transkribiert, die Transkription korrigiert und anschließend für die Forschung zusammengefasst.',
			steps: ['Interview transkribieren', 'Zusammenfassung und Schlagwörter']
		},
		library: {
			name: 'Text aus digitaler Bibliothek: korrigieren, dann zusammenfassen',
			about:
				'Automatisch erkannter Text aus einer digitalen Bibliothek, korrigiert und anschließend zusammengefasst.',
			steps: ['Text korrigieren', 'Zusammenfassung und Schlagwörter']
		},
		translated: {
			name: 'Fremdsprachige Dokumente: lesen, prüfen, übersetzen, dann zusammenfassen',
			about:
				'Gescannte Dokumente gelesen und geprüft, in die gewünschte Sprache übersetzt und aus der Übersetzung zusammengefasst.',
			steps: ['Text lesen', 'Text übersetzen', 'Zusammenfassung und Schlagwörter']
		},
		ocr_keep_layout: {
			name: 'Lesen und korrigieren, Positionen behalten',
			about:
				'Tesseract platziert jedes Wort auf diesem Computer, danach korrigiert ein Vision-Modell den Text Zeile für Zeile anhand jedes Seitenbilds, sodass ALTO, PAGE XML und das durchsuchbare PDF ihre Positionsrahmen behalten. Für stark beschädigte Scans oder Handschriften, die Tesseract schlecht liest, verwenden Sie besser direkt LightOnOCR-3 oder Mistral OCR.',
			steps: ['Mit Tesseract lesen', 'Korrigieren mit Layout-Erhalt']
		}
	},
	stepState: {
		waiting: 'Wartet',
		running: 'Läuft',
		paused: 'Nicht gestartet',
		review: 'Zu prüfen',
		attention: 'Einige Seiten nicht gelesen',
		done: 'Fertig',
		done_with_errors: 'Mit Fehlern beendet',
		cancelled: 'Abgebrochen',
		blocked: 'Kann nicht starten',
		failed: 'Konnte nicht starten'
	},
	runStatus: {
		running: 'Läuft',
		needs_you: 'Wartet auf Sie',
		finished: 'Abgeschlossen',
		stopped: 'Gestoppt'
	},
	runDetail: {
		review: (n: number, of: number, name: string, next: string) =>
			next
				? `Schritt ${n} von ${of} (${name}) abgeschlossen · Nächster Schritt → ${next}`
				: `Schritt ${n} von ${of} (${name}) abgeschlossen`,
		attention: (n: number, of: number, name: string, next: string) =>
			next
				? `Schritt ${n} von ${of} (${name}): Einige Seiten nicht gelesen · Wiederholen oder vor ${next} fortsetzen`
				: `Schritt ${n} von ${of} (${name}): Einige Seiten nicht gelesen · Wiederholen oder fortsetzen`,
		paused: (n: number, of: number, name: string) =>
			`Schritt ${n} von ${of} (${name}) · Zum Starten oder Fortsetzen öffnen`,
		running: (n: number, of: number, name: string, progress: string | null) =>
			progress
				? `Schritt ${n} von ${of} (${name}): ${progress}`
				: `Schritt ${n} von ${of} (${name}) läuft`,
		waiting: (n: number, of: number, name: string) =>
			`Schritt ${n} von ${of} (${name}) wartet auf den Start`,
		stepsWaiting: (n: number) => (n === 1 ? '1 Schritt wartet' : `${n} Schritte warten`),
		finished: (n: number) =>
			n === 1 ? '1 Schritt abgeschlossen' : `Alle ${n} Schritte abgeschlossen`,
		finishedWithErrors: (n: number) =>
			n === 1
				? '1 Schritt abgeschlossen, mit ungelesenen Seiten'
				: `Alle ${n} Schritte abgeschlossen, mit ungelesenen Seiten`,
		stoppedCancelled: (done: number, of: number) =>
			done > 0
				? `Gestoppt · ${done} von ${of === 1 ? '1 Schritt' : `${of} Schritten`} abgeschlossen`
				: 'Vor Abschluss gestoppt',
		stoppedStep: (n: number, of: number, name: string, state: string) =>
			`Schritt ${n} von ${of} (${name}): ${state}`
	},
	waitingFor: (n: number) => `Startet, sobald Schritt ${n} abgeschlossen ist.`,
	reviewNotice:
		'Prüfen und korrigieren Sie die Ergebnisse und setzen Sie dann fort: Die nächsten Schritte lesen den Text so, wie Sie ihn hinterlassen.',
	attentionNotice:
		'Einige Abschnitte konnten nicht gelesen werden. Wiederholen Sie sie auf der Auftragsseite oder setzen Sie mit dem Gelesenen fort: Die ausgelassenen Abschnitte werden in der Provenienz genannt.',
	pausedNotice: 'Der zugehörige Auftrag läuft nicht. Öffnen Sie ihn zum Starten oder Fortsetzen.',
	blockedNotice:
		'Der Schritt, auf dem dieser aufbaut, wurde abgebrochen, gelöscht oder konnte nicht starten.',
	failedNotice: (reason: string) => `Start fehlgeschlagen: ${reason}`,
	continue: 'Fortsetzen',
	continueAnyway: 'Mit dem Gelesenen fortsetzen',
	openJob: 'Auftrag öffnen',
	openReview: 'Prüfen',
	approved: (when: string) => `Fortgesetzt am ${when}`,
	approvedPartial: (when: string) => `Fortgesetzt am ${when} mit den gelesenen Abschnitten`,
	cancel: 'Durchlauf stoppen',
	cancelConfirm:
		'Diesen Durchlauf stoppen? Laufende Schritte werden abgebrochen und kein weiterer Schritt startet. Was bereits gelesen wurde, bleibt erhalten.',
	forget: 'Aus dieser Liste entfernen',
	forgetConfirm:
		'Diesen Durchlauf aus der Liste entfernen? Seine Aufträge und deren Ergebnisse bleiben erhalten.',
	banner: {
		position: (n: number, of: number) => `Schritt ${n} von ${of} · Danach`,
		step: (n: number, of: number, run: string) => `Schritt ${n} von ${of} in „${run}“.`,
		review: (next: string) =>
			`Sobald Sie den Text geprüft und korrigiert haben, klicken Sie auf „Fortsetzen“: ${next} liest ihn dann genau so weiter.`,
		attention: (next: string) =>
			`Einige Seiten konnten nicht gelesen werden. Wiederholen Sie sie oder setzen Sie fort: ${next} liest die gelesenen Seiten.`,
		next: (next: string) => `Danach: ${next}, sobald dieser Auftrag abgeschlossen ist.`,
		nextAfterCheck: (next: string) => `Danach: ${next}, sobald Sie den Text geprüft haben.`,
		see: 'Arbeitsablauf ansehen'
	},
	notify: {
		review: 'bereit zum Prüfen, danach auf „Fortsetzen“ klicken',
		attention: 'einige Seiten wurden nicht gelesen; wiederholen oder fortsetzen'
	}
};

export const pipeline: Messages['pipeline'] = {
	title: 'So funktioniert es',
	replay: 'Erneut abspielen',
	moreFiles: (n: number) => (n === 1 ? 'und 1 weitere Datei' : `und ${n} weitere Dateien`),
	theModel: 'Das Modell',
	extractSource: 'Ein PDF oder Bilder',
	extractSplit: 'In Seiten geteilt: ein Abschnitt pro Seite',
	extractSpreads: 'Doppelseiten werden zuerst in zwei Hälften geteilt',
	extractRead: (model: string) => `${model} liest jede Seite einzeln`,
	extractJoin: 'Zu einem Text pro Datei zusammengefügt, Seitenzahlen bleiben erhalten',
	extractJoinDocument:
		'Zu einem Text für das Dokument zusammengefügt, Seitenzahlen bleiben erhalten',
	extractPlace: 'Und vermerkt, wo der Text auf der Seite steht',
	extractPlaces: (models: string) => `Textpositionen werden ebenfalls erfasst (${models})`,
	extractTextOnly:
		'Nur Text, ohne Position auf der Seite: kein durchsuchbares PDF, kein ALTO und kein PAGE XML',
	extractSearchable:
		'Auch ALTO XML, PAGE XML und ein durchsuchbares PDF, jedes Wort an seinem Platz',
	extractPdfOnly: 'Das durchsuchbare PDF nur für PDF-Dateien',
	analysisWhole: 'Im Ganzen als ein Abschnitt gelesen, unabhängig von der Seitenzahl',
	analysisFill: (model: string) => `${model} füllt Ihre Felder aus`,
	analysisTable: 'Eine Antwortzeile pro Dokument, bereit für eine Tabellenkalkulation',
	recordsSource: 'Ein Register, Verzeichnis oder eine Liste: ein PDF oder Bilder',
	recordsRead: (model: string) =>
		`${model} erfasst die Einträge jeder Seite in Lesereihenfolge in Ihren Spalten`,
	recordsTable:
		'Eine Zeile pro Eintrag, mit Datei, Seite und Position auf der Seite, bereit für eine Tabellenkalkulation',
	referencesSource: 'Eine Publikation: ein PDF, ein Scan oder ihr Text',
	referencesPages: 'Die Seiten des Literaturverzeichnisses oder alle Seiten',
	referencesChosen: 'Die von Ihnen gewählten Seiten, ein Abschnitt pro Seite',
	referencesRead: (model: string) =>
		`${model} übernimmt jede Literaturangabe wie gedruckt und erfasst dann ihre Teile`,
	referencesContext:
		'Jede Seite wird zusammen mit der vorherigen gelesen, falls eine Literaturangabe über den Seitenumbruch läuft',
	referencesTable:
		'Eine Zeile pro zitiertem Werk mit Seitenzahl, bereit für Zotero, LaTeX oder eine Tabellenkalkulation',
	recordsPage: 'Seite',
	exampleFields: ['Zusammenfassung', 'Personen', 'Orte', 'Tonalität'],
	document: (n: number) => `Dokument ${n}`,
	video: (n: number) => `Video ${n}`,
	question: (n: number) => `Frage ${n}`,
	decisionSource: 'Bilder, PDFs, Texte, Aufnahmen oder Videos',
	decisionRead: (model: string) =>
		`${model} beantwortet Ihre geschlossenen Fragen und gibt an, wie sicher es sich bei jeder Antwort ist`,
	decisionPieces: 'Wird für jede Seite einzeln gestellt; bei Texten oder Videos für das Ganze',
	decisionTable: 'Eine Tabelle der Antworten: eine Zeile pro Datei, eine Spalte pro Frage',
	audioSource: 'Eine Aufnahme',
	audioCut: (pieces: number, minutes: number): string =>
		pieces === 1
			? 'Kurz genug für den Versand am Stück: ein Abschnitt'
			: `An Pausen geteilt in ${pieces} Abschnitte von etwa ${minutes}\u00A0min`,
	audioCutExample: 'An Pausen geteilt in Abschnitte von höchstens 20\u00A0min',
	audioRead: (model: string) => `${model} transkribiert jeden Abschnitt`,
	audioJoin: 'Zu einer Transkription mit Zeitstempeln zusammengefügt',
	audioJoinUntimed: 'Zu einer Transkription zusammengefügt',
	audioJoinSome: (names: string) =>
		`Zu einer Transkription mit Zeitstempeln zusammengefügt, außer von ${names}`,
	audioSpeakers: 'Sprecherbezeichnungen können von Abschnitt zu Abschnitt abweichen',
	youtubeSource: 'Ein öffentlicher YouTube-Link',
	youtubeSend: 'Nur der Link verlässt diesen Computer: Es wird nichts heruntergeladen',
	youtubeRead: (model: string) =>
		`${model} wertet das gesamte Video, Ton und Bild, in einem Zug aus`,
	youtubeAnswer: {
		transcript: 'Eine Transkription mit Zeitstempeln',
		visual_notes: 'Eine Transkription mit Zeitstempeln und Hinweisen zum Bild',
		description: 'Eine Beschreibung, Szene für Szene, mit Zeitstempeln',
		summary: 'Eine Zusammenfassung, ihre Hauptabschnitte mit Zeitstempeln',
		quick_decision: 'Eine Tabelle mit Wahrscheinlichkeiten für Ihre geschlossenen Fragen'
	},
	thisPc: 'Dieser Computer',
	google: 'Google',
	contentsSource: 'Ein langes Dokument: ein Heft, eine Archivakte, ein Band',
	contentsRead: (model: string) => `${model} erfasst die Artikel oder Einzelstücke auf jeder Seite`,
	contentsContinues: 'Hinweise wie „Fortsetzung auf Seite 5“ bleiben erhalten',
	contentsMerge: (model: string) =>
		`${model} führt die Seiten zusammen: ein Eintrag pro Artikel oder Einzelstück`,
	contentsTable:
		'Ein ausführliches Inhaltsverzeichnis: jeder Eintrag mit seinen Seiten und Ihren Feldern',
	exampleEntries: ['Leitartikel', 'Interview', 'Leserbriefe'],
	correctionSource: 'Bereits vorhandener Text: die Textschicht eines PDFs oder eine Textdatei',
	correctionSplit: 'Ein Abschnitt pro Seite oder pro Textstelle eines langen Texts',
	correctionRead: (model: string) => `${model} korrigiert Fehler der automatischen Texterkennung`,
	correctionCompare:
		'Jede Änderung wird gegenüber dem Originaltext angezeigt – zum Übernehmen oder Verwerfen',
	translationSource:
		'Bereits vorhandener Text: eine Datei, die Textschicht eines PDFs oder ein früheres Ergebnis',
	translationRead: (model: string) =>
		`${model} übersetzt jede Seite vollständig, ohne Auslassungen`,
	translationBeside: 'Jede Textseite neben ihrer Übersetzung, zum Prüfen und Korrigieren'
};

/** „1 Dokument“ / „2 Dokumente“ aus `jobs.compare.documents` im Dativ (nach „aus“). */
const datDocs = (documents: string) =>
	documents.endsWith('Dokumente') ? `${documents}n` : documents;

export const scores: Messages['scores'] = {
	title: 'Bei der Prüfung gefundene Fehler',
	rates: (characters: string, words: string) =>
		`${characters} der Zeichen und ${words} der Wörter fehlerhaft`,
	summary: (rates: string, plain: string, on: string) => `${rates} (${plain}), ${on}`,
	noErrors: (on: string) => `Keine Fehler, ${on}`,
	oneIn: (n: string) => `etwa 1 von ${n} Zeichen`,
	many: 'die Hälfte der Zeichen oder mehr',
	over: 'mehr als 100\u00A0%',
	pages: (n: number) => (n === 1 ? 'auf 1 geprüften Seite' : `auf ${n} geprüften Seiten`),
	parts: (n: number) => (n === 1 ? 'in 1 geprüften Abschnitt' : `in ${n} geprüften Abschnitten`),
	note: 'Gemessen an den Seiten, die Sie korrigiert oder als geprüft markiert haben; übersehene Fehler werden nicht mitgezählt.',
	against: (date: string, amount: string, documents: string, corrected: number) =>
		`Gemessen an dem Text, den Sie in „{job}“ korrigiert oder als geprüft markiert haben, Stand ${date}: ${amount} aus ${datDocs(documents)}, davon ${corrected} korrigiert.`,
	againstDeleted: (date: string, amount: string, documents: string, corrected: number) =>
		`Gemessen an dem Text, den Sie in einem inzwischen gelöschten Auftrag korrigiert oder als geprüft markiert haben, Stand ${date}: ${amount} aus ${datDocs(documents)}, davon ${corrected} korrigiert.`,
	againstSeveral: (jobs: number, amount: string, documents: string, corrected: number) =>
		`Gemessen an dem Text, den Sie in ${jobs} Aufträgen korrigiert oder als geprüft markiert haben: ${amount} aus ${datDocs(documents)}, davon ${corrected} korrigiert.`,
	againstFrom: (date: string, amount: string, documents: string, corrected: number) =>
		`„{job}“, Stand ${date}: ${amount} aus ${datDocs(documents)}, davon ${corrected} korrigiert.`,
	againstFromDeleted: (date: string, amount: string, documents: string, corrected: number) =>
		`Ein inzwischen gelöschter Auftrag, Stand ${date}: ${amount} aus ${datDocs(documents)}, davon ${corrected} korrigiert.`,
	againstShort: 'gegenüber Ihren früheren Korrekturen',
	unscored: (n: number, amount: string) =>
		n === 1
			? `${amount} des korrigierten oder als geprüft markierten Texts konnte nicht bewertet werden: nicht gelesen oder in einem nur teilweise geprüften Dokument anders geteilt.`
			: `${amount} des korrigierten oder als geprüft markierten Texts konnten nicht bewertet werden: nicht gelesen oder in einem nur teilweise geprüften Dokument anders geteilt.`,
	whole: (n: number) =>
		n === 1
			? 'Dieses Modell hat 1 Dokument anders aufgeteilt; es wurde daher über das gesamte Dokument bewertet.'
			: `Dieses Modell hat ${n} Dokumente anders aufgeteilt; sie wurden daher jeweils über das gesamte Dokument bewertet.`
};

export const agreement: Messages['agreement'] = {
	title: 'Übereinstimmung zwischen Modellen',
	intro:
		'Wie häufig die Modelle Feld für Feld dieselben Antworten gaben, über alle Dokumente hinweg, die beide beantwortet haben. Verglichen werden ihre eigenen Antworten vor Ihren Korrekturen. Freitextfelder werden nicht gezählt.',
	field: 'Feld',
	pair: 'Modelle',
	measure: 'Maß',
	measures: { choice: 'Gleiche Wahl', overlap: 'Gemeinsame Einträge' },
	agreement: 'Übereinstimmung',
	kappa: 'Kappa',
	compared: 'Verglichene Antworten',
	pairOf: (a: string, b: string) => `${a} und ${b}`,
	none: 'Noch keine',
	notApplicable: 'Nicht anwendbar',
	noKappa: 'Nicht berechenbar',
	kappaNote:
		'Kappa rechnet die zufällige Übereinstimmung heraus, die zwei Modelle angesichts ihrer Antworthäufigkeiten erreichen würden: 1 bedeutet vollständige Übereinstimmung, 0 nicht mehr als Zufall, unter 0 weniger als Zufall. Gaben beide bei jedem Dokument dieselbe Antwort, erklärt der Zufall die Übereinstimmung allein und Kappa ist nicht berechenbar.',
	overlapNote:
		'Bei Listen: der Anteil gemeinsamer Einträge an allen von einem der beiden genannten Einträgen (ohne Berücksichtigung von Groß-/Kleinschreibung und Akzenten), gemittelt über die Dokumente; zwei leere Listen zählen als Übereinstimmung.'
};
