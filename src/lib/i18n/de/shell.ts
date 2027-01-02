// The German interface: the window around every screen: the sidebar, navigation, tasks and words
// shared by every screen. Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const locale: Messages['locale'] = { name: 'Deutsch', tag: 'de' };

/** Languages a model lists that the system has no name for, or not one a reader would know. */
export const languageNames: Messages['languageNames'] = {
	kea: 'Kapverdisch',
	rup: 'Aromunisch',
	kdh: 'Kotokoli (Tem)',
	kbp: 'Kabiyé',
	gej: 'Mina (Gen)',
	ajg: 'Adja',
	bba: 'Bariba',
	ddn: 'Dendi',
	gux: 'Gourmantchéma',
	bci: 'Baulé',
	ses: 'Songhai (Koyraboro Senni)',
	mnk: 'Mandinka',
	dag: 'Dagbani',
	lg: 'Luganda',
	luo: 'Luo',
	rn: 'Kirundi',
	'he-x-oldprint': 'Hebräisch (älterer Druck)'
} as Record<string, string>;

export const app: Messages['app'] = {
	name: 'Kalamu'
};

export const shell: Messages['shell'] = {
	jobs: 'Aufträge',
	running: 'Laufend',
	unfinished: 'Unvollständig',
	toCheck: 'Zu prüfen',
	finished: 'Abgeschlossen',
	noJobs: 'Gestartete Aufträge erscheinen hier.',
	newJobShortcut: 'N',
	offlineReady: 'Bereit für Offline-Arbeit',
	offlineReadyHint: 'Modelle auf diesem Computer bereit, kein Internet nötig',
	guideLink: 'Handbuch lesen',
	guidePage: './',
	collapse: 'Auftragsliste ausblenden',
	expand: 'Auftragsliste einblenden',
	skipToContent: 'Zum Hauptinhalt springen',
	sidebarShortcut: 'B',
	settingsShortcut: ',',
	jobMenu: (name: string) => `Aktionen für „${name}“`,
	addToProject: 'Zu einem Projekt hinzufügen',
	noProjects:
		'Keine aktiven Projekte. Erstellen Sie eines oder stellen Sie eines unter Projekte wieder her.',
	projectsUnavailable:
		'Projekte konnten nicht geladen werden. Öffnen Sie Projekte, um es erneut zu versuchen.',
	addedTo: (project: string) => `Zum Projekt „${project}“ hinzugefügt.`,
	pauseFirst: 'Pausieren oder brechen Sie den Auftrag ab, bevor Sie ihn löschen.',
	showProjects: 'Projekte anzeigen',
	hideProjects: 'Projekte ausblenden',
	dropOnProject: 'Auf einem Projekt ablegen, um den Auftrag dort hinzuzufügen',
	dragHint: 'Auf ein Projekt in der Liste ziehen, um den Auftrag dort hinzuzufügen',
	toResume: 'Zum Fortsetzen',
	resumeJob: (name: string) => `„${name}“ fortsetzen`,
	resumeOthers: (n: number) => (n === 1 ? '1 weiterer' : `${n} weitere`),
	resumed: (name: string) => `„${name}“ fortgesetzt.`
};

export const nav: Messages['nav'] = {
	newJob: 'Neuer Auftrag',
	projects: 'Projekte',
	workflows: 'Arbeitsabläufe',
	jobs: 'Aufträge',
	prompts: 'Prompts',
	settings: 'Einstellungen',
	glossary: 'Glossar',
	back: 'Zurück'
};

export const task: Messages['task'] = {
	text_extraction: 'Text extrahieren',
	text_extractionHint: 'Gedruckte und handschriftliche Dokumente: PDF, JPEG, PNG, TIFF',
	audio_transcription: 'Audio transkribieren',
	audio_transcriptionHint: 'Aufnahmen und Videodateien auf diesem Computer: MP3, M4A, WAV, MP4',
	youtube: 'YouTube-Video auswerten',
	youtubeHint:
		'Öffentliche Videos über ihren Link, Ton und Bild: Transkription, Beschreibung oder Zusammenfassung. Nichts wird heruntergeladen',
	analysis: 'Texte analysieren',
	analysisHint:
		'Zusammenfassungen, Personen und Orte, Tonalität: Sie bestimmen, was erfasst wird. Texte, Word-, LibreOffice-, RTF-, EPUB- und HTML-Dateien, PDFs und frühere Ergebnisse',
	contents: 'Ausführliches Inhaltsverzeichnis',
	contentsHint:
		'Zeitungs- und Zeitschriftenausgaben, Archivakten, Bücher: ein Eintrag pro Artikel oder Einzelstück, mit Seitenangaben',
	references: 'Literaturangaben extrahieren',
	referencesHint:
		'Werke, die in Artikeln, Büchern und Abschlussarbeiten zitiert werden, eine Zeile pro Angabe, neben ihrer Seite geprüft und für Zotero oder LaTeX exportiert',
	text_correction: 'Vorhandenen Text korrigieren',
	text_correctionHint:
		'Maschinell gelesener Text aus einer digitalen Bibliothek oder einem PDF, Seite für Seite korrigiert: TXT, Word, LibreOffice, RTF, EPUB, HTML, PDF',
	translation: 'Text übersetzen',
	translationHint:
		'Bereits vorhandener Text aus einer Datei, einem PDF oder einem früheren Ergebnis, Seite für Seite in eine andere Sprache übertragen: TXT, Word, LibreOffice, RTF, EPUB, HTML, PDF',
	quick_decision: 'Schnellentscheidung',
	quick_decisionHint:
		'Dieselben kurzen Fragen für jede Datei, beantwortet mit Ja/Nein, einer Auswahl oder auf einer Skala',
	imported: 'Importierte Transkription',
	imported_ocr: 'Importierte Textextraktion'
};

export const useText: Messages['useText'] = {
	button: 'Diesen Text in einem neuen Auftrag verwenden',
	short: 'Diesen Text verwenden',
	hint: 'Sendet den Text in Ihrer korrigierten Fassung an einen neuen Auftrag, ohne die Dateien erneut zu lesen. Spätere Korrekturen wirken sich nicht auf den neuen Auftrag aus.',
	analyse: 'Analysieren',
	analyseHint: 'Personen und Orte, eine Zusammenfassung, Tonalität oder eigene Felder.',
	references: 'Literaturangaben extrahieren',
	referencesHint: 'Die zitierten Werke mit Autoren, Datum und Titel für Zotero oder eine Tabelle.',
	correct: 'Korrigieren',
	correctHint:
		'Ein Modell behebt Lesefehler und bewahrt Schreibung und Wortlaut; jede Änderung wird angezeigt.',
	translate: 'Übersetzen',
	translateHint:
		'In eine Sprache Ihrer Wahl, in derselben Reihenfolge; die Prüfung zeigt die Übersetzung neben dem Text.',
	workflow: 'Arbeitsablauf ausführen',
	workflowHint: 'Mehrere Schritte nacheinander, aus Ihren Arbeitsabläufen oder einem Beispiel.',
	interview: 'Dieses Interview analysieren',
	interviewHint:
		'Themen, Schlagwörter und zitierfähige Textstellen, jeweils mit Sprecher und Zeitangabe.'
};

export const status: Messages['status'] = {
	pending: 'Wartet',
	running: 'Läuft',
	paused: 'Pausiert',
	interrupted: 'Unterbrochen',
	completed: 'Fertig',
	completed_with_errors: 'Fertig mit Fehlern',
	cancelled: 'Abgebrochen',
	done: 'Fertig',
	cached: 'Aus dem Cache',
	submitted: 'Beim Anbieter',
	failed: 'Fehlgeschlagen'
};

export const common: Messages['common'] = {
	cancel: 'Abbrechen',
	yes: 'Ja',
	no: 'Nein',
	undo: 'Rückgängig',
	save: 'Speichern',
	close: 'Schließen',
	dismissMessage: 'Diese Meldung schließen',
	loading: 'Wird geladen…',
	colon: ':',
	semicolon: '; ',
	quoted: (text: string) => `„${text}“`,
	sources: 'Quellen',
	allSources: 'Alle unterstützten Dateien',
	unknown: 'Unbekannt',
	none: 'Keine',
	preview: 'Vorschau',
	retiring: 'läuft aus',
	replaced: 'ersetzt',
	retired: 'nicht mehr angeboten',
	notDownloaded: 'nicht heruntergeladen',
	opensInBrowser: ' (öffnet im Browser)',
	markdownBeside: (name: string) =>
		`Die Markdown-Datei wurde unter „${name}“ gespeichert, da bereits eine Datei mit diesem Namen vorhanden war.`,
	tableBeside: (names: string, count: number) =>
		count === 1
			? `Die Tabelle wurde unter ${names} gespeichert, da bereits eine Datei mit diesem Namen vorhanden war.`
			: `Die Tabelle wurde unter ${names} gespeichert, da bereits Dateien mit diesen Namen vorhanden waren.`,
	linkFailed: (url: string) => `Diese Seite konnte nicht im Browser geöffnet werden: ${url}`,
	unsaved: 'Ihre Änderungen sind nicht gespeichert. Verlassen und verwerfen?',
	discardChanges: 'Änderungen verwerfen',
	keepEditing: 'Weiter bearbeiten',
	shownRows: (shown: number, total: number) => `${shown} von ${total} angezeigt`,
	showMore: (n: number) => `${n} weitere anzeigen`,
	writtenBy: (model: string, date: string) => `Erstellt von ${model}, ${date}.`,
	atStep: (n: number, sentence: string) => `Schritt ${n}: ${sentence}`
};

export const consent: Messages['consent'] = {
	title: 'Dateien an einen KI-Anbieter senden?',
	ask: (providers: string, policy: string) =>
		`Kalamu sendet nun den Inhalt Ihrer Dateien an ${providers}: die Seiten, Aufnahmen oder Texte mitsamt den darin enthaltenen Namen und sonstigen personenbezogenen Daten. Jeder Anbieter liest sie mit seinen KI-Modellen über Ihr eigenes Konto und Ihren API-Schlüssel und bewahrt sie gemäß seinen eigenen Bedingungen auf. Der Entwickler von Kalamu erhält nichts.\n\nSie werden pro Anbieter einmal gefragt. Datenschutzerklärung von Kalamu: ${policy}`,
	serverNamed: (name: string, host: string) => `den Server „${name}“ unter ${host}`,
	titleServer: 'Dateien an einen anderen Server senden?',
	titleBoth: 'Dateien an einen KI-Anbieter und einen Server senden?',
	askServers: (servers: string, policy: string) =>
		`Kalamu sendet nun den Inhalt Ihrer Dateien an ${servers}: die Seiten, Aufnahmen oder Texte mitsamt den darin enthaltenen Namen und sonstigen personenbezogenen Daten. Sie gehen nicht über Ihr eigenes Konto und Ihren API-Schlüssel an ein Unternehmen: Wer diesen Server betreibt, liest sie mit seinen Modellen nach eigenen Regeln und entscheidet über die Aufbewahrung. Der Entwickler von Kalamu erhält nichts.\n\nSie werden pro Server einmal gefragt, sowie erneut, falls sich seine Adresse ändert. Datenschutzerklärung von Kalamu: ${policy}`,
	askBoth: (providers: string, servers: string, policy: string) =>
		`Kalamu sendet nun den Inhalt Ihrer Dateien an ${providers} sowie an ${servers}: die Seiten, Aufnahmen oder Texte mitsamt den darin enthaltenen Namen und sonstigen personenbezogenen Daten. Jeder Anbieter liest sie mit seinen KI-Modellen über Ihr eigenes Konto und Ihren API-Schlüssel und bewahrt sie gemäß seinen eigenen Bedingungen auf. Ein Server ist kein Unternehmen unter Ihrem Konto: Wer ihn betreibt, liest sie nach eigenen Regeln und entscheidet über die Aufbewahrung. Der Entwickler von Kalamu erhält nichts.\n\nSie werden pro Anbieter und pro Server einmal gefragt. Datenschutzerklärung von Kalamu: ${policy}`,
	send: 'Senden'
};

export const access: Messages['access'] = {
	ask: (folder: string) =>
		`Um Ergebnisse neben Ihren Dateien zu speichern, benötigt Kalamu Ihre Erlaubnis für den Ordner „${folder}“. Wählen Sie diesen Ordner im nächsten Fenster aus.`,
	choose: 'Ordner wählen…',
	missing: (folder: string) =>
		`Kalamu darf nicht in „${folder}“ speichern. Wählen Sie diesen Ordner bei der Nachfrage aus, oder wählen Sie unter Ergebnisse einen einzelnen Ordner für alle Ergebnisse.`
};

export const format: Messages['format'] = {
	txt: 'Text (.txt)',
	markdown: 'Markdown (.md)',
	docx: 'Word (.docx)',
	json: 'JSON',
	srt: 'Untertitel (.srt)',
	vtt: 'Untertitel (.vtt)',
	xlsx: 'Tabelle für Excel (.xlsx)',
	csv: 'Tabelle für andere Werkzeuge: R, Python… (.csv)',
	searchable_pdf: 'Durchsuchbares PDF',
	alto: 'ALTO XML (Wortpositionen)',
	page_xml: 'PAGE XML (eine Datei pro Seite)',
	tei: 'TEI XML',
	bibtex: 'BibTeX (.bib)',
	ris: 'RIS (.ris)',
	csl_json: 'CSL JSON (.csl.json)'
};

export const close: Messages['close'] = {
	title: 'Aufträge laufen noch',
	body: (tray: string) =>
		`Sie können im Hintergrund weiterlaufen, mit Kalamu ${tray}. Oder beenden Sie jetzt: Die Aufträge werden pausiert, fertige Seiten bleiben erhalten, und beim nächsten Mal setzen Sie sie unter Aufträge fort.`,
	preparing: {
		title: 'Ein Projekt wird noch für die Bedeutungssuche vorbereitet',
		body: (tray: string) =>
			`Die Vorbereitung kann im Hintergrund weiterlaufen, mit Kalamu ${tray}. Oder beenden Sie jetzt: Sie wird pausiert, das bereits Vorbereitete bleibt erhalten, und beim nächsten Mal setzen Sie sie in der Projektsuche unter Bedeutung fort.`
	},
	both: {
		title: 'Aufträge und eine Vorbereitung laufen noch',
		body: (tray: string) =>
			`Sie können im Hintergrund weiterlaufen, mit Kalamu ${tray}. Oder beenden Sie jetzt: Sie werden pausiert, das bereits Fertige bleibt erhalten, und beim nächsten Mal setzen Sie die Aufträge unter Aufträge und die Vorbereitung in der Projektsuche unter Bedeutung fort.`
	},
	answers: {
		title: 'Eine angeforderte Antwort steht noch aus',
		body: (tray: string) =>
			`Kalamu kann im Hintergrund darauf warten (${tray}). Oder beenden Sie jetzt: Eine bei einem Online-Dienst angeforderte Antwort ist bereits bezahlt, daher wartet Kalamu darauf und speichert sie vor dem Schließen; eine Antwort auf diesem Computer oder von einem eigenen Server wird abgebrochen.`,
		quit: 'Beenden'
	},
	background: 'Im Hintergrund weiterlaufen',
	quit: 'Pausieren und beenden',
	stay: 'Abbrechen',
	waiting: (n: number) =>
		n === 1
			? 'Wartet auf 1 bereits angeforderte Antwort. Sie ist bezahlt, daher speichert Kalamu sie vor dem Schließen; dies dauert höchstens einige Minuten.'
			: `Wartet auf ${n} bereits angeforderte Antworten. Sie sind bezahlt, daher speichert Kalamu sie vor dem Schließen; dies dauert höchstens einige Minuten.`,
	quitNow: 'Jetzt beenden',
	hidden: (reopen: string) =>
		`Kalamu arbeitet weiter. Klicken Sie auf das Symbol ${reopen}, um es wieder zu öffnen.`
};

export const textSize: Messages['textSize'] = {
	interface: 'Größe der Oberfläche',
	interfaceHint: (larger: string, smaller: string, usual: string) =>
		`Alles im Fenster, auf diesem Computer gespeichert. ${larger} und ${smaller} ändern sie von jeder Ansicht aus, und ${usual} setzt sie auf 100\u00A0% zurück. Bei der Prüfung eines Scans zoomen diese Tasten stattdessen den Scan.`,
	reading: 'Größe des gelesenen Textes',
	readingHint:
		'Der Text, den Sie in der Prüfung kontrollieren und korrigieren, zusätzlich zur Größe der Oberfläche. Auf diesem Computer gespeichert.',
	usual: (size: string) => `${size} (Standard)`,
	sample: 'Der Generalgouverneur empfing heute Morgen die Abgesandten der Katholischen Mission.',
	changed: (size: string) => `Größe der Oberfläche: ${size}`,
	largest: (size: string) => `Größe der Oberfläche: ${size}, Maximum`,
	smallest: (size: string) => `Größe der Oberfläche: ${size}, Minimum`
};

export const os: Messages['os'] = {
	windows: {
		keychain: 'der Windows-Anmeldeinformationsverwaltung',
		tray: 'im Infobereich neben der Uhr',
		reopen: 'im Infobereich',
		about: 'siehe Windows-Einstellungen › System › Info'
	},
	macos: {
		keychain: 'dem macOS-Schlüsselbund',
		tray: 'in der Menüleiste',
		reopen: 'in der Menüleiste oder im Dock',
		about: 'siehe Apple-Menü › Über diesen Mac'
	},
	linux: {
		keychain: 'dem Schlüsselbund Ihrer Desktop-Umgebung (Secret Service)',
		tray: 'im Infobereich, sofern Ihre Desktop-Umgebung einen anzeigt',
		reopen: 'im Infobereich (oder öffnen Sie Kalamu erneut über Ihre Anwendungen)',
		about: 'siehe Systemeinstellungen unter Info'
	}
};

export const keys: Messages['keys'] = {
	ctrl: 'Strg',
	shift: 'Umschalt',
	alt: 'Alt',
	escape: 'Esc',
	pageUp: 'Bild ↑',
	pageDown: 'Bild ↓',
	home: 'Pos1',
	end: 'Ende',
	space: 'Leertaste',
	menu: 'Menütaste'
};

export const tray: Messages['tray'] = {
	open: 'Kalamu öffnen',
	pause: 'Alle Aufträge pausieren',
	quit: 'Beenden',
	quitPausing: 'Aufträge pausieren und beenden',
	idle: 'Keine laufenden Aufträge',
	runningOne: (percent: string) => `1 Auftrag läuft · ${percent}\u00A0%`,
	runningMany: (jobs: string, percent: string) => `${jobs} Aufträge laufen · ${percent}\u00A0%`
};
