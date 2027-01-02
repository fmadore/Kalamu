// The German interface: a new job: its files, library, preparation, warnings and tips. Assembled
// with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const newJob: Messages['newJob'] = {
	startOver: 'Neu beginnen',
	startOverHint: 'Formular leeren: Dateien, Modelle und Einstellungen',
	then: {
		title: 'Danach (optional)',
		hint: 'Sobald der Text gelesen ist, kann Kalamu ihn für Sie analysieren: genannte Personen und Orte, eine Zusammenfassung, die Tonalität.',
		analyse: 'Text analysieren',
		nothing: 'Nichts weiter',
		check: 'Text zuerst prüfen',
		checkHint:
			'Empfohlen. Korrigieren Sie Lesefehler des Modells; die Analyse liest anschließend Ihren korrigierten Text.',
		whatHappens: (analysis: string, model: string) =>
			`Sobald der Text gelesen ist, analysiert ${model} ihn (${analysis}) sofort. Die Kosten hängen vom Text ab und stehen erst nach dem Lesen fest.`,
		whatHappensChecked: (analysis: string, model: string) =>
			`Prüfen Sie den gelesenen Text in der Prüfung und klicken Sie dann auf Fortsetzen: ${model} analysiert ihn (${analysis}). Zuvor wird nichts für die Analyse gesendet. Die Kosten hängen vom Text ab.`,
		workflowName: (task: string, analysis: string) => `${task}, dann ${analysis}`
	},
	title: 'Neuer Auftrag',
	lede: 'Wählen Sie Dateien, ein Modell und einen Prompt. Die Kosten werden geschätzt, bevor etwas gesendet wird.',
	taskLabel: 'Was möchten Sie tun?',
	taskFits: 'Passt zu diesen Dateien',
	taskFitsVideos: 'Passt zu diesen Videos',
	taskCompatibleNote: (count: number, videos: boolean) =>
		videos
			? count === 1
				? '1 Aufgabe passt zu diesen Videos. Alle Aufgaben bleiben verfügbar.'
				: `${count} Aufgaben passen zu diesen Videos. Alle Aufgaben bleiben verfügbar.`
			: count === 1
				? '1 Aufgabe passt zu diesen Dateien. Alle Aufgaben bleiben verfügbar.'
				: `${count} Aufgaben passen zu diesen Dateien. Alle Aufgaben bleiben verfügbar.`,
	compareDisclosure: 'Modelle vergleichen',
	batchDisclosure: 'Tempo und Stapelverarbeitung',
	batchFastShort: 'Schneller',
	batchEconomyShort: 'Günstiger (Stapelverarbeitung)',
	batchSaveHint: (usd: string) => `Stapelverarbeitung: ${usd}`,
	summary: {
		inputLabel: 'Eingabe',
		destinationLabel: 'Ziel',
		outputLabel: 'Ausgabe',
		paceLabel: 'Tempo',
		noFilesYet: 'Noch keine Dateien',
		noVideosYet: 'Noch keine Videos',
		files: (n: number) => (n === 1 ? '1 Datei' : `${n} Dateien`),
		videos: (n: number) => (n === 1 ? '1 Video' : `${n} Videos`),
		documentPages: (pages: number) =>
			pages === 1 ? '1 Dokument (1 Seite)' : `1 Dokument (${pages} Seiten)`,
		sampleFirst: (n: number) =>
			n === 1 ? 'Stichprobe: erste Seite' : `Stichprobe: erste ${n} Seiten`,
		sampleSpread: (n: number) =>
			n === 1 ? 'Stichprobe: 1 Seite' : `Stichprobe: ${n} verteilte Seiten`,
		staysHere: 'Bleibt auf diesem Computer',
		staysHereVia: (servers: string) => `Bleibt auf diesem Computer (${servers})`,
		sentTo: (targets: string) => `Wird gesendet an ${targets}`,
		linkSentTo: (targets: string) => `YouTube-Link gesendet an ${targets}`,
		hereAndSentTo: (targets: string) => `Auf diesem Computer und gesendet an ${targets}`,
		hereViaAndSentTo: (servers: string, targets: string) =>
			`Auf diesem Computer (${servers}) und gesendet an ${targets}`,
		serverAt: (name: string, where: string) => `${name} (${where})`,
		forMerge: (target: string) => `${target} (Seiten zusammenführen)`,
		forAnalysis: (target: string) => `${target} (anschließende Analyse)`,
		noModelChosen: 'Kein Modell gewählt',
		keptLocked: 'Nur auf diesem Computer',
		keptLockedOf: (name: string) => `Nur auf diesem Computer · ${name}`,
		keptBlocked: 'Blockiert: Projekt auf diesem Computer behalten',
		noFormat: 'Kein Format gewählt',
		folderNotChosen: 'Noch kein Ordner gewählt',
		addFilesForCost: 'Fügen Sie Dateien hinzu, um die Kosten zu schätzen.',
		freeHere: 'Kostenlos',
		needLinks: 'Fügen Sie zum Starten mindestens einen YouTube-Link hinzu.',
		needFormat: 'Wählen Sie zum Starten mindestens ein Ausgabeformat.',
		needModel: 'Wählen Sie zum Starten ein Modell, das diese Dateien lesen kann.',
		needText:
			'Der gewählte Prompt zitiert den Text, doch ein Scan, ein PDF oder eine Aufnahme enthält noch keinen. Lesen Sie diese Dateien zuerst als Text aus und wählen Sie dann Diesen Text in einem neuen Auftrag verwenden.',
		openKeys: 'Einstellungen › API-Schlüssel öffnen',
		openServers: 'Einstellungen › Ollama und andere Server öffnen',
		shortFormat: {
			txt: '.txt',
			markdown: '.md',
			docx: '.docx',
			json: 'JSON',
			srt: '.srt',
			vtt: '.vtt',
			xlsx: '.xlsx',
			csv: '.csv',
			searchable_pdf: 'Durchsuchbares PDF',
			alto: 'ALTO XML',
			page_xml: 'PAGE XML',
			tei: 'TEI XML',
			bibtex: '.bib',
			ris: '.ris',
			csl_json: 'CSL JSON'
		}
	},
	filesTitle: 'Dateien',
	addFiles: 'Dateien hinzufügen',
	addFolder: 'Ordner hinzufügen',
	dropHint: 'Oder ziehen Sie Dateien und Ordner an eine beliebige Stelle in diesem Fenster.',
	dropHere: 'Hier ablegen, um sie zum Auftrag hinzuzufügen',
	setAside: {
		files: (names: string, task: string, n: number) =>
			n === 1
				? `Nicht hinzugefügt: ${names}. ${task} liest diesen Dateityp nicht.`
				: `Nicht hinzugefügt: ${names}. ${task} liest diese Dateitypen nicht.`,
		folders: (names: string, task: string) =>
			`Nichts aus ${names} hinzugefügt: keine Datei enthalten, die ${task} liest.`,
		kinds:
			'Kalamu liest PDFs, Bilder (JPEG, PNG, TIFF, WebP, HEIC), Aufnahmen, Videodateien und Texte (TXT, Markdown, Word, LibreOffice, RTF, EPUB, HTML, CSV).',
		youtube:
			'Hier werden Videos über ihren YouTube-Link hinzugefügt. Aufnahmen und Videodateien auf diesem Computer verarbeitet „Audio transkribieren“.',
		instead: (task: string) => `Stattdessen: ${task}`,
		insteadHint: 'Wechselt die Aufgabe und fügt diese Dateien dort hinzu',
		dismiss: 'Diese Meldung schließen'
	},
	noFiles: 'Noch keine Dateien.',
	remove: 'Entfernen',
	pages: (n: number) => (n === 1 ? '1 Seite' : `${n} Seiten`),
	pagesChosen: (pages: string, count: number | null): string => {
		const one = /^\d+$/.test(pages);
		if (count === null)
			return `${one ? 'Seite oder Textstelle' : 'Seiten oder Textstellen'} ${pages}`;
		return `${one ? 'Seite' : 'Seiten'} ${pages} von ${count}`;
	},
	pagesReadOf: (read: number, count: number) => `${read} von ${count} Seiten`,
	choosePages: {
		open: 'Seiten wählen…',
		openHint: 'Nur bestimmte Seiten dieser Datei lesen',
		label: 'Zu lesende Seiten',
		hint: (count: number) =>
			`Von 1 bis ${count}, ab Dateianfang gezählt: Die auf einer Seite gedruckte Zahl kann abweichen. Leer lassen, um alle Seiten zu lesen.`,
		hintText:
			'Die im Text markierten Seiten oder Textstellen, ab 1 gezählt. Leer lassen, um alles zu lesen.',
		keep: 'Übernehmen',
		every: 'Alle Seiten lesen',
		find: 'Literaturverzeichnis suchen',
		finding: 'Durchsuche den Text…',
		none: 'Kein Literaturverzeichnis im Text gefunden: Alle Seiten werden gelesen. Wenn Sie die Seiten kennen, wählen Sie sie selbst aus.',
		noText:
			'Diese Datei enthält keinen durchsuchbaren Text: Alle Seiten werden gelesen. Wenn Sie die Seiten des Literaturverzeichnisses kennen, wählen Sie sie selbst aus.'
	},
	bibliographies: {
		title: 'Nur die Literaturverzeichnisse lesen',
		offer: (n: number): string =>
			n === 1
				? 'Kalamu kann auf diesem Computer im Text der Datei nach den Seiten des Literaturverzeichnisses suchen. Die übrigen Seiten werden dann weder gesendet noch bezahlt.'
				: `Kalamu kann auf diesem Computer im Text von ${n} Dateien nach den Seiten ihrer Literaturverzeichnisse suchen. Die übrigen Seiten werden dann weder gesendet noch bezahlt.`,
		find: (_n: number): string => 'Seiten suchen',
		looking: (at: number, total: number) => `Durchsuche Datei ${at} von ${total}…`,
		stop: 'Stoppen',
		found: (found: number, files: number): string => {
			const where =
				files === 1
					? ''
					: found === files
						? `In allen ${files} Dateien gefunden. `
						: `In ${found} von ${files} Dateien gefunden. `;
			return `${where}Die Seiten stehen neben jedem Dateinamen: Prüfen Sie sie und wählen Sie andere, falls sie nicht stimmen.`;
		},
		none: (files: number) =>
			files === 1
				? 'Kein Literaturverzeichnis im Text der Datei gefunden: Alle Seiten werden gelesen.'
				: `Kein Literaturverzeichnis im Text der ${files} Dateien gefunden: Alle Seiten werden gelesen.`,
		every: 'Alle Seiten lesen'
	},
	hoursMinutes: (h: number, min: string) => `${h}\u00A0h ${min}\u00A0min`,
	minutes: (min: number) => `${min}\u00A0min`,
	seconds: (s: number) => `${s}\u00A0s`,
	evenOut: 'Lautstärke ausgleichen',
	frozenText: 'korrigierter Text, Stand jetzt',
	itemPages: 'Seiten eines Einzelstücks, Stand jetzt',
	splitSpreads: 'Doppelseiten teilen',
	languageTitle: 'Sprache',
	languageAuto: 'Automatisch erkennen',
	languagePick: 'Sprachen wählen',
	analysisLanguageTitle: 'Sprache der Antworten',
	analysisLanguageAuto: 'Wie im Dokument',
	analysisLanguageHint:
		'Wählen Sie eine Sprache, damit Zusammenfassungen, Themen und Begründungen darin verfasst werden – unabhängig von der Sprache des Dokuments. Namen bleiben in der Schreibung des Dokuments.',
	contentsLanguageHint:
		'Wählen Sie eine Sprache, damit die Zusammenfassung jedes Eintrags darin verfasst wird – unabhängig von der Sprache der Seiten. Titel und Namen bleiben wie gedruckt.',
	translationLanguageTitle: 'Übersetzen in',
	translationLanguageHint:
		'Der Text wird in diese Sprache übersetzt, unabhängig von seiner Ausgangssprache. Namen von Personen, Orten und Organisationen bleiben in der Schreibung des Textes.',
	languageHint:
		'Eine Sprachangabe hilft bei kurzem oder verrauschtem Material. Wählen Sie mehrere Sprachen für mehrsprachige Dokumente oder Aufnahmen.',
	addLanguage: 'Sprache hinzufügen…',
	findLanguage: 'Tippen, um eine Sprache zu suchen',
	findModel: 'Tippen, um ein Modell zu suchen',
	findModelPlaceholder: 'Nach Name oder Anbieter suchen',
	noModelFound: 'Kein Modell entspricht Ihrer Eingabe.',
	favouriteLanguages: 'Favoriten',
	allLanguages: 'Alle Sprachen',
	noLanguageFound: 'Keine Sprache mit diesem Namen.',
	addFavourite: (language: string) => `${language} zu den Favoriten hinzufügen`,
	removeFavourite: (language: string) => `${language} aus den Favoriten entfernen`,
	favouritesHint:
		'Markieren Sie häufig genutzte Sprachen mit einem Stern, um sie ganz oben zu finden.',
	languagesNarrowed: (models: string) =>
		`Es werden nur Sprachen angezeigt, die für ${models} verfügbar sind.`,
	languageNotOffered: (language: string, models: string, others: string) =>
		`${language} gehört nicht zu den Sprachen von ${models}. Wählen Sie dafür ${others || 'ein anderes Modell'}.`,
	languageUnsupported: (language: string, models: string) =>
		`Bei ${models} wird ${language} nicht unterstützt: Entfernen Sie die Sprache oder wählen Sie ein anderes Modell.`,
	languageOneOnly: (models: string) =>
		`An ${models} wird nur eine Sprache übergeben: Bei mehreren ausgewählten Sprachen wird die Sprache stattdessen automatisch erkannt.`,
	languageNotWithTimes: (models: string) =>
		`Die Sprache wird an ${models} nur übergeben, wenn weder Sprecher gekennzeichnet noch Zeilen mit Zeitstempeln versehen werden; anderenfalls wird die Sprache erkannt.`,
	languageNeedsTwoLetters: (language: string, models: string) =>
		`An ${models} werden nur Sprachen mit zweistelligem Sprachcode übergeben; ${language} wird daher nicht übergeben, sondern automatisch erkannt.`,
	languageNotDetected: (models: string) =>
		`Bei ${models} wird die Sprache nicht automatisch erkannt: Wählen Sie die Sprachen der Dokumente.`,
	languageDataMissing: (languages: string) =>
		`Sprachdaten noch nicht auf diesem Computer: ${languages}. Laden Sie sie einmal in den Einstellungen herunter und starten Sie dann.`,
	languageIgnoredAll: (models: string) =>
		`Bei ${models} wird die Sprache selbstständig erkannt; hier muss nichts gewählt werden.`,
	languageIgnoredSome: (models: string) =>
		`Bei ${models} wird die Sprache selbstständig erkannt; Ihre Wahl gilt für die anderen Modelle.`,
	setupsTitle: 'Welches Modell soll arbeiten?',
	setupsHint: 'Fügen Sie ein zweites Modell hinzu, um Ergebnisse nebeneinander zu vergleichen.',
	provider: 'Anbieter',
	model: 'Modell',
	prompt: 'Prompt',
	promptStep: {
		title: {
			prompt: 'Welchem Prompt soll das Modell folgen?',
			analysis: 'Welche Analyse soll das Modell durchführen?',
			contents: 'Um welche Art von Dokument handelt es sich?'
		},
		none: (models: string, n: number) =>
			n === 1
				? `${models} verwendet keinen Prompt: Es arbeitet auf eigene Weise, hier gibt es also nichts zu wählen.`
				: `${models} verwenden keinen Prompt: Sie arbeiten auf eigene Weise, hier gibt es also nichts zu wählen.`,
		some: (models: string, n: number) =>
			n === 1
				? `${models} verwendet keinen Prompt: Diese Wahl gilt für die anderen Modelle.`
				: `${models} verwenden keinen Prompt: Diese Wahl gilt für die anderen Modelle.`,
		shared: 'Alle verglichenen Modelle erhalten dieselben Anweisungen.',
		separate: 'Für jedes Modell einzeln wählen',
		together: 'Einmal für alle Modelle wählen',
		questionNeeded: 'Formulieren Sie Ihre Forschungsfrage unter der gewählten Analyse.',
		forSetup: (siglum: string, model: string) => `${siglum} · ${model}`,
		open: 'Diese Anweisungen in Prompts lesen oder ändern',
		kept: 'Dieses Formular bleibt wie verlassen erhalten, einschließlich der Dateien.'
	},
	tiers: {
		listBy: 'Modelle ordnen nach',
		by: { provider: 'Anbieter', tier: 'Stufe' },
		group: { top: 'Leistungsfähigste', balanced: 'Ausgewogene', light: 'Schlanke' },
		one: { top: 'Leistungsfähig', balanced: 'Ausgewogen', light: 'Schlank' },
		local: 'Auf diesem Computer',
		servers: 'Andere Server',
		noKey: (provider: string) =>
			`Noch kein ${provider}-Schlüssel: Fügen Sie einen in den Einstellungen hinzu.`
	},
	modelLanguages: (n: number) =>
		n === 1 ? 'Die einzige unterstützte Sprache' : `Die ${n} unterstützten Sprachen`,
	reasoning: {
		title: 'Denktiefe',
		suggested: (level: string) => `${level} (empfohlen)`,
		level: (level: string) =>
			({
				none: 'Keine',
				minimal: 'Minimal',
				low: 'Niedrig',
				medium: 'Mittel',
				high: 'Hoch',
				xhigh: 'Sehr hoch',
				max: 'Maximal'
			})[level] ?? level,
		hint: 'Höhere Denktiefe kostet mehr und dauert länger.',
		hintFree: 'Höhere Denktiefe dauert länger.'
	},
	label: 'Bezeichnung',
	compareAdd: 'Mit einem weiteren Modell vergleichen',
	finds: 'Erfasst',
	entryHas: 'Jeder Eintrag enthält',
	mergeTitle: 'Seiten zusammenführen mit',
	mergeHint:
		'Das Lesen jeder Seite ist der schwierige Teil. Das Zusammenführen zu Einträgen ist einfacher, sodass meist ein kleineres, günstigeres Modell eines beliebigen Anbieters ausreicht.',
	mergeRow: (model: string) => `${model}, zum Zusammenführen der Seiten`,
	pipelinesTitle: 'Aus einer Pipeline starten',
	pipelineSave: 'Als Pipeline speichern',
	pipelineName: 'Name der Pipeline',
	pipelineSaved: (name: string) =>
		`Als „${name}“ gespeichert. Sie erscheint oben in Neuer Auftrag.`,
	pipelineReplaceConfirm: (name: string) =>
		`Eine Pipeline heißt bereits „${name}“. Mit diesen Einstellungen ersetzen?`,
	pipelineApplied: (name: string) =>
		`Einstellungen von „${name}“ übernommen. Fügen Sie die Dateien hinzu.`,
	setUpAs: (job: string) =>
		`Eingerichtet wie „${job}“. Prüfen Sie die Angaben und klicken Sie auf Starten.`,
	pipelineDelete: (name: string) => `Pipeline „${name}“ löschen`,
	pipelineDeleteConfirm: (name: string) =>
		`Pipeline „${name}“ löschen? Bereits damit ausgeführte Aufträge bleiben erhalten.`,
	pipelineExport: (name: string) =>
		`„${name}“ exportieren: Modelle, Einstellungen und vollständige Prompts zum Zitieren oder Teilen`,
	pipelineExported: (file: string, markdown: string) =>
		`${file}.json zum Import in Kalamu und ${markdown} für einen Methodenteil gespeichert.`,
	pipelineImport: 'Pipeline importieren',
	pipelineImported: (name: string) => `„${name}“ mitsamt Prompts importiert.`,
	linesTitle: 'Zeilenumbrüche',
	together: {
		title: 'Seiten pro Anfrage',
		one: 'Seite für Seite',
		one_hint: 'Empfohlen. Jede Seite wird einzeln gelesen.',
		several: 'Mehrere Seiten zusammen',
		several_hint:
			'Das Modell sieht einen Artikel im Ganzen, wenn er auf der nächsten Seite weitergeht. Weniger Anfragen.',
		whole: 'Das gesamte Dokument',
		whole_hint: 'So viele Seiten, wie das Modell in einer Antwort ausgeben kann.',
		pages: 'Seiten pro Anfrage',
		safety:
			'Kalamu sendet nie mehr Seiten gemeinsam, als das Modell in einer Antwort ausgeben kann, und teilt die Antwort für die Prüfung wieder in Seiten auf. Eine ausgelassene oder abgeschnittene Seite wird einzeln nachgelesen.',
		economy: 'Im Sparmodus (Stapelverarbeitung) werden Seiten einzeln gesendet.',
		alone: 'Bilder sowie PDFs mit geteilten Doppelseiten werden Seite für Seite gelesen.',
		noPrompt: (models: string) => `Bei ${models} werden Seiten einzeln gelesen.`
	},
	grouping: {
		title: 'Wie die Bilder gelesen werden',
		separate: 'Einzelne Dokumente',
		separate_hint: 'Jedes Bild ist ein eigenes Dokument mit eigenen Ergebnisdateien.',
		one: 'Seiten eines Dokuments',
		one_hint:
			'Die Bilder sind Seiten eines einzelnen Dokuments: in der Reihenfolge unten gelesen und als ein Ergebnis gespeichert.',
		name: 'Name des Dokuments',
		nameHint: 'Die Ergebnisdateien werden danach benannt und im Ordner der ersten Seite abgelegt.',
		order: 'Reihenfolge der Seiten',
		orderHint:
			'Nach den Zahlen im Dateinamen sortiert, Seite 2 vor Seite 10. Verschieben Sie eine Seite per Schaltfläche oder durch Ziehen.',
		orderHintMoved:
			'In der von Ihnen gewählten Reihenfolge. Verschieben Sie eine Seite per Schaltfläche oder durch Ziehen.',
		sorting: 'Seiten werden geordnet…',
		position: (n: number) => `Seite ${n}`,
		moveUp: (name: string) => `${name} nach oben`,
		moveDown: (name: string) => `${name} nach unten`,
		missing: (from: number, to: number) =>
			from === to
				? `Keine Datei mit Nummer ${from} vor dieser`
				: `Keine Dateien mit Nummern ${from} bis ${to} vor dieser`,
		duplicate: (n: number) => `Eine weitere Datei trägt ebenfalls die Nummer ${n}`,
		naturalOrder: 'Zurück zur Sortierung nach Namen',
		label: (n: number, name: string) => `Bezeichnung von Seite ${n} (${name})`,
		labelPlaceholder: 'Bezeichnung',
		labelsHint:
			'Eine Bezeichnung benennt die Seite in der Prüfung und den Ergebnisdateien statt ihrer Nummer: fol. 12v, S. iii, Taf. 4. Leer lassen, um die Nummer beizubehalten.',
		labelsHintLibrary:
			'Die Bezeichnungen der Bibliothek erscheinen ausgegraut; sie benennen die Seiten, sobald Sie sie eingeben oder übernehmen.',
		labelsAfter: (name: string) =>
			`Seiten nach ${name} ausgehend von dessen Bezeichnung nummerieren`,
		labelsAfterShort: 'Folgeseiten nummerieren',
		labelsCounted: (n: number) => (n === 1 ? '1 Seite bezeichnet.' : `${n} Seiten bezeichnet.`),
		labelsNotCounted: (label: string) =>
			`Kalamu kann ab „${label}“ nicht weiterzählen: Beenden Sie die Bezeichnung mit einer Zahl, einer Folioangabe wie 12v oder einer römischen Zahl wie iii.`,
		libraryLabels: 'Bezeichnungen der Bibliothek übernehmen',
		clearLabels: 'Bezeichnungen löschen',
		labelsCleared: 'Bezeichnungen gelöscht.',
		formats:
			'Ein durchsuchbares PDF entsteht nur aus einem PDF. ALTO und PAGE XML verorten, sofern das Modell Positionen liefert, jede Seite auf ihrem eigenen Bild.',
		refused: 'Eine Analyse liest jedes Bild als eigenes Dokument.'
	},
	lines: {
		running_text: 'Fließtext',
		running_text_hint:
			'Zeilen zu Absätzen verbunden und am Zeilenende getrennte Wörter wieder zusammengesetzt. Am besten zum Lesen und Durchsuchen.',
		as_on_page: 'Wie auf der Seite',
		as_on_page_hint:
			'Jeder Zeilenumbruch bleibt wie auf der Seite erhalten, einschließlich Trennstrichen. Am einfachsten mit dem Scan zu vergleichen, aber getrennte Wörter sind bei der Suche schwerer zu finden.'
	},
	linesNoPromptAll: (models: string) =>
		`Bei ${models} werden keine Anweisungen entgegengenommen und Zeilen auf eigene Weise gesetzt; hier gibt es nichts zu wählen.`,
	linesNoPromptSome: (models: string) =>
		`Bei ${models} werden keine Anweisungen entgegengenommen und Zeilen auf eigene Weise gesetzt; diese Wahl gilt für die anderen Modelle.`,
	removeSetup: 'Entfernen',
	noKey: (provider: string) =>
		`Fügen Sie in den Einstellungen einen ${provider}-Schlüssel hinzu, um es zu nutzen.`,
	noProvider:
		'Noch nichts startbereit: Fügen Sie in den Einstellungen einen API-Schlüssel hinzu oder laden Sie ein Offline-Modell herunter.',
	diarize: 'Sprecher kennzeichnen',
	noSpeakers: 'Dieses Modell kann keine Sprecher kennzeichnen',
	noTimestamps: 'Dieses Modell liefert keine Zeitstempel',
	costly:
		'Sehr teuer und für diese Aufgabe meist überdimensioniert: Die empfohlenen Modelle lesen Druck, Handschrift und Sprache fast genauso gut zu einem Bruchteil der Kosten. Testen Sie zuerst eine Stichprobe.',
	modelReplaced: (model: string, next: string) =>
		`${next} ersetzt ${model}. Diese Konfiguration behält ${model}, solange der Anbieter es bereitstellt, damit die Ergebnisse mit früheren vergleichbar bleiben.`,
	modelRetired: (model: string) =>
		`Der Anbieter stellt ${model} nicht mehr bereit: Wählen Sie zum Starten ein anderes Modell.`,
	useModel: (model: string) => `${model} verwenden`,
	notDownloaded: 'Dieses Offline-Modell wurde noch nicht heruntergeladen.',
	cannotRunHere: 'Dieses Modell kann auf diesem Computer nicht ausgeführt werden.',
	cannotRunHereStart: (model: string) =>
		`${model} kann auf diesem Computer nicht ausgeführt werden: Wählen Sie ein anderes Modell.`,
	diarisationNotDownloaded:
		'Die Sprecherzuordnung wurde noch nicht heruntergeladen. Laden Sie sie in den Einstellungen herunter oder deaktivieren Sie Sprecher kennzeichnen, um ohne Sprecher zu transkribieren.',
	openSettings: 'In Einstellungen laden',
	notDownloadedStart: (model: string) =>
		`${model} ist noch nicht auf diesem Computer: Laden Sie es unter Einstellungen › Offline-Modelle herunter oder wählen Sie ein anderes Modell.`,
	timestamps: 'Zeitstempel',
	translate: 'Auf Englisch schreiben',
	translateHint:
		'Whisper schreibt das Gesagte auf Englisch nieder, unabhängig von der gesprochenen Sprache. Die Transkription ist dann eine Übersetzung, was in der Provenienz vermerkt wird.',
	glossary: {
		title: 'Glossar',
		placeholder: 'medersa | médersa = madrasa\nTidjaniya = Tijāniyya',
		hint: 'Optional: Begriffe und Namen mit der gewünschten Übersetzung, ein Eintrag pro Zeile; ein senkrechter Strich trennt Schreibvarianten. An jede Seite werden nur die dort vorkommenden Begriffe gesendet, und bei einer späteren Änderung werden nur die betroffenen Seiten neu übersetzt.',
		terms: (n: number) => (n === 1 ? '1 Begriff.' : `${n} Begriffe.`),
		fromProject: (language: string) => `Übersetzungen dieses Projekts (${language}) hinzufügen`,
		noTranslations: (language: string) =>
			`Das Wörterbuch dieses Projekts enthält noch keine Übersetzung für ${language}: Öffnen Sie einen Eintrag im Wörterbuch und tragen Sie eine ein.`
	},
	vocabulary: {
		title: 'Namen und Wörter zur Schreibung',
		placeholder: 'Samory Touré\nBobo-Dioulasso\nmadrasa',
		hint: 'Personen, Orte und Fachbegriffe in Ihrer Schreibung, ein Eintrag pro Zeile. Das Modell erhält sie mit jedem Teil der Aufnahme und schreibt sie entsprechend, wenn es sie hört. Whisper auf diesem Computer berücksichtigt etwa die ersten sechzig; GPT Transcribe erhält sie zusammen mit der Aufnahme auf den Servern von OpenAI, und Voxtral auf denen von Mistral (etwa die ersten 6.000 Zeichen).',
		fromProject: 'Namen aus dem Projektwörterbuch hinzufügen',
		noProjectNames:
			'Das Wörterbuch dieses Projekts enthält noch keine Namen: Sie stammen aus seinen Analysen.'
	},
	sampleTitle: 'Stichprobe vorab testen',
	sample: (n: number) =>
		n === 1 ? 'Nur die erste Seite jedes Dokuments' : `Nur die ersten ${n} Seiten jedes Dokuments`,
	trySample: {
		title: 'Zuerst an wenigen Seiten testen',
		offer: (pages: number, n: number) =>
			`${pages} Seiten sind viel für einen Durchgang. Testen Sie das Modell zuerst an ${n} Seiten: Sie sehen, wie gut es liest und was es kostet, und starten danach den Rest von der Auftragsseite aus, ohne diese Seiten doppelt zu bezahlen.`,
		one: (n: number) => `An ${n} Seiten testen`,
		two: (n: number) => `An ${n} Seiten mit zwei Modellen testen`,
		chosen: (n: number) =>
			`Kalamu liest ${n} über jedes Dokument verteilte Seiten, nicht die ersten, die oft Einband oder Titelseite sind. Sobald Sie sie geprüft haben, starten Sie den Rest von der Auftragsseite aus.`,
		chosenTwo: (n: number) =>
			`Kalamu liest ${n} über jedes Dokument verteilte Seiten mit beiden Modellen, nicht die ersten, die oft Einband oder Titelseite sind. Vergleichen Sie sie in der Prüfung und starten Sie dann den Rest mit dem bevorzugten Modell von der Auftragsseite aus.`,
		every: 'Alle Seiten lesen',
		spread: (n: number) =>
			n === 1 ? '1 Seite aus jedem Dokument' : `${n} über jedes Dokument verteilte Seiten`
	},
	outputTitle: 'Ergebnisse',
	formats: 'Formate',
	subtitlesNeedTimes:
		'Untertitel (SRT, WebVTT) stehen für die Übersetzung einer Transkription mit Zeitstempeln bereit, die über Diesen Text in einem neuen Auftrag verwenden aus ihrem Auftrag übergeben wurde.',
	searchablePdfNone:
		'Ein durchsuchbares PDF entsteht nur aus einem PDF, und keine der gewählten Dateien ist ein PDF.',
	searchablePdfSome:
		'Nur die PDFs erhalten ein durchsuchbares PDF; die übrigen Dateien werden in den anderen Formaten gespeichert.',
	besideSources: 'Neben den Originaldateien',
	inFolder: 'In einem Ordner',
	chooseFolder: 'Wählen…',
	estimate: 'Geschätzte Kosten',
	estimateUnknown: 'kein Preis veröffentlicht',
	estimateNotPriced: 'kein Preis angegeben',
	estimateHere: 'kostenlos, auf diesem Computer',
	estimateNote:
		'Eine Schätzung anhand von Seitenzahlen und veröffentlichten Preisen; die tatsächlichen Kosten können abweichen.',
	estimateLength: 'Dauer unbekannt',
	estimateLengthNote:
		'Kalamu konnte die Dauer einer Aufnahme nicht lesen; die Kosten zeigen sich daher erst während der Ausführung unter Aufträge.',
	paceTitle: 'Tempo und Preis',
	pace: {
		fast: 'Schneller',
		fast_hint: 'Jede Seite wird einzeln gesendet, und Ergebnisse treffen laufend ein.',
		economy: 'Günstiger',
		economy_hint:
			'Alle Seiten werden gesammelt an die Stapelverarbeitung des Anbieters gesendet, etwa zum halben Preis. Ergebnisse können bis zu einem Tag dauern; Kalamu kann inzwischen geschlossen werden und holt sie beim nächsten Öffnen ab. Liegt eine Ausgabenobergrenze unter der Schätzung, gehen die Seiten in mehreren Stapeln nacheinander hinaus: Wurde Kalamu dazwischen geschlossen, setzen Sie den Auftrag fort, um den Rest zu senden.'
	},
	paceNotBatched: (names: string) =>
		`Bei ${names} ist in Kalamu keine Stapelverarbeitung verfügbar; der Auftrag läuft weiterhin Seite für Seite zum üblichen Preis.`,
	paceNoDiscount: (names: string) =>
		`Bei ${names} läuft die Stapelverarbeitung des Anbieters zum üblichen Preis: Der Anbieter weist dafür keinen Rabatt aus. Ergebnisse können dennoch bis zu einem Tag dauern.`,
	paceQuotes: (names: string) =>
		`Bei ${names} wird eine Analyse, die den Text zitiert, sofort zum üblichen Preis gesendet, damit Kalamu jedes Zitat am Text prüfen kann.`,
	paceTimedLines: (names: string) =>
		`Bei ${names} wird eine zeilenweise übersetzte Transkription sofort zum üblichen Preis gesendet, damit Kalamu prüfen kann, dass keine Zeile fehlt.`,
	paceKeepLayout: (names: string) =>
		`Bei ${names} wird eine OCR-Korrektur mit Beibehaltung des Layouts sofort zum üblichen Preis gesendet, damit Kalamu prüfen kann, dass jede Zeile an ihrem Platz bleibt.`,
	paceWithPage: (names: string) =>
		`Bei ${names} wird eine Korrektur mit Seitenbildern sofort zum üblichen Preis gesendet.`,
	paceLink: (names: string) =>
		`Bei ${names} wird ein YouTube-Video über seinen Link sofort zum üblichen Preis ausgewertet.`,
	videoAskTitle: 'Was das Video liefern soll',
	videoAsk: {
		transcript: 'Transkription',
		transcriptHint: 'Das Gesprochene, mit Zeitstempeln und Sprechern',
		visual_notes: 'Transkription mit Bildnotizen',
		visual_notesHint:
			'Die Transkription samt zeitmarkierten Notizen zum Bild: eingeblendeter Text, Folien',
		description: 'Bildbeschreibung',
		descriptionHint: 'Was das Video Szene für Szene zeigt, mit Zeitstempeln',
		summary: 'Zusammenfassung',
		summaryHint: 'Das Gesagte und Gezeigte, seine Hauptabschnitte mit Zeitstempeln',
		quick_decision: 'Geschlossene Fragen',
		quick_decisionHint: 'Ja/Nein-, Auswahl- oder Skalenfragen mit Wahrscheinlichkeiten beantwortet'
	},
	videoAskOneCall:
		'Google liest das Video selbst über seinen Link – Ton und Bild – in einer einzigen Anfrage, unabhängig von Ihrer Auswahl: Nichts wird heruntergeladen, und abgerechnet wird nach Videolänge. Eine Zusammenfassung aus einer Transkription in einem zweistufigen Arbeitsablauf ist günstiger, sieht aber nur den Text. Jede Auswahl beginnt mit einem fertigen Prompt, den Sie unten anpassen können.',
	withPageTitle: 'Seitenbilder',
	withPageLabel: 'Das Bild jeder Seite zusammen mit ihrem Text senden',
	withPageHint:
		'Ermöglicht dem Modell, falsch gelesene Wörter am Scan zu prüfen. Kostet mehr als reine Textkorrektur, und nur Modelle, die Bilder lesen, können die Seiten erhalten.',
	withPageDisclosure: 'Das Bild jeder Seite wird zusammen mit ihrem Text an das Modell gesendet.',
	start: 'Starten',
	startShortcut: '↵',
	starting: 'Wird gestartet…',
	name: 'Name des Auftrags',
	inspecting: 'Dateien werden gelesen…',
	linksTitle: 'Videos',
	linkField: 'YouTube-Links',
	linkPlaceholder: 'https://www.youtube.com/watch?v=…',
	addLinks: 'Hinzufügen',
	linksHint:
		'Fügen Sie einen oder mehrere Links ein, einen pro Zeile. Watch-, youtu.be-, Shorts- und Live-Links funktionieren; Playlists und Kanäle nicht.',
	openVideo: 'Auf YouTube öffnen',
	openVideoNamed: (title: string) => `${title} auf YouTube öffnen`,
	linksAdded: (added: number, refused: number) =>
		[
			added === 1 ? '1 Video hinzugefügt' : `${added} Videos hinzugefügt`,
			refused > 0
				? refused === 1
					? '1 Link nicht hinzugefügt'
					: `${refused} Links nicht hinzugefügt`
				: ''
		]
			.filter(Boolean)
			.join(', '),
	saveIn: 'Ergebnisse speichern in',
	linkFolder:
		'Ein Video hat keinen eigenen Ordner, daher benötigen seine Transkriptionen und Provenienzdateien einen.',
	needFolder: 'Wählen Sie vor dem Starten einen Ordner für die Ergebnisse.',
	keptStart:
		'Dieses Projekt bleibt auf diesem Computer: Wählen Sie zum Starten eine Engine auf diesem Computer.',
	keptStartOf: (name: string) =>
		`Diese Dateien sind Dokumente von „${name}“, einem Projekt, das auf diesem Computer bleibt: Wählen Sie zum Starten eine Engine auf diesem Computer.`,
	keptFiles: (name: string) =>
		`Diese Dateien sind Dokumente von „${name}“, einem Projekt, das auf diesem Computer bleibt, oder daraus gelesene Texte: Es werden nur Engines auf diesem Computer angeboten.`,
	libraryFolder:
		'Aus einer Bibliothek abgerufene Seiten liegen im Datenordner von Kalamu, daher benötigen ihre Ergebnisse einen Ordner Ihrer Wahl.',
	tooLong: (file: string, model: string, words: string, most: string, others: number) =>
		`${file} ist zu lang für ${model}: rund ${words} Wörter, während es etwa ${most} auf einmal liest${others === 0 ? '' : others === 1 ? ', ebenso 1 weiterer Text' : `, ebenso ${others} weitere Texte`}. Wählen Sie ein anderes Modell oder teilen Sie den Text in kürzere Dokumente auf.`,
	estimateVideo:
		'Die Länge eines Videos steht erst fest, wenn Gemini es gelesen hat; die Kosten erscheinen daher während der Ausführung unter Aufträge.'
};

export const library: Messages['library'] = {
	open: 'Aus digitaler Bibliothek hinzufügen (IIIF)',
	openHint:
		'Einen Band über die Adresse seines IIIF-Manifests aus einer digitalen Bibliothek abrufen und als ein Dokument lesen.',
	title: 'Aus digitaler Bibliothek hinzufügen (IIIF)',
	lede: 'Fügen Sie die Adresse eines IIIF-Manifests ein: den Link, den eine digitale Bibliothek für einen Band bereitstellt, oft neben einem IIIF-Logo oder unter „IIIF“. Kalamu listet die Seiten auf und lädt dann die von Ihnen gewählten herunter.',
	addressLabel: 'Manifest-Adresse',
	addressPlaceholder: 'https://…/manifest.json',
	read: 'Adresse lesen',
	reading: 'Manifest wird gelesen…',
	privacy:
		'Kalamu ruft diese Adresse beim Server der Bibliothek ab, anschließend die Vorschaubilder und die von Ihnen gewählten Seiten. Die Bibliothek sieht die Adresse Ihres Computers und was Sie abrufen, wie beim Besuch ihrer Website. Keine Ihrer Dateien wird gesendet, und nichts geht an den Entwickler von Kalamu.',
	collection: (label: string) => `„${label}“ enthält mehrere Bände. Wählen Sie einen aus.`,
	collectionWithin: 'Eine Sammlung',
	back: 'Zurück',
	rightsTitle: 'Rechte',
	rightsNone:
		'Das Manifest enthält keinen Rechtehinweis. Prüfen Sie die Nutzungsbedingungen der Bibliothek auf ihrer Website, bevor Sie diese Bilder verwenden.',
	licence: 'Lizenz oder Rechtehinweis',
	attribution: 'Namensnennung',
	responsible:
		'Sie bleiben selbst dafür verantwortlich, diese Bilder gemäß den Bedingungen der Bibliothek zu verwenden.',
	descriptionTitle: 'Beschreibung aus dem Manifest',
	fromManifest: (from: string) => `Aus dem Manifest (${from})`,
	fromParts: {
		provider: 'Anbieter',
		rights: 'Rechte',
		address: 'Adresse'
	},
	useDescription: 'Dokumentbeschreibung mit den markierten Angaben ausfüllen',
	pagesTitle: (n: number) => (n === 1 ? '1 Seite' : `${n} Seiten`),
	all: 'Alle Seiten',
	range: 'Seiten',
	rangeFrom: 'von',
	rangeTo: 'bis',
	pieces: (n: number) => `${n} Bilder: das die Seite abdeckende Bild wird abgerufen`,
	noImage: 'Kein Bild zum Abrufen',
	sizeNote:
		'Jede Seite wird mit etwa 3.000 Pixeln an der langen Kante abgerufen, soweit die Bibliothek dies erlaubt, und im Datenordner von Kalamu gespeichert. Vor dem Klick auf die Schaltfläche wird nichts heruntergeladen.',
	confirmMany: (n: number) =>
		`Ja, alle ${n} Seiten abrufen: Das dauert eine Weile und belegt Platz im Datenordner von Kalamu.`,
	fetch: (n: number) => (n === 1 ? '1 Seite abrufen' : `${n} Seiten abrufen`),
	fetching: (done: number, total: number) => `Seiten werden abgerufen: ${done} von ${total}`,
	stop: 'Stoppen',
	stopping: 'Wird gestoppt: Bereits angeforderte Seiten werden noch abgeschlossen.',
	stopped:
		'Gestoppt. Bereits abgerufene Seiten bleiben erhalten: Rufen Sie erneut ab, um dort fortzufahren.',
	failed: (n: number) =>
		n === 1
			? '1 Seite konnte nicht abgerufen werden:'
			: `${n} Seiten konnten nicht abgerufen werden:`,
	failedPage: (label: string) => `Seite „${label}“`,
	retry: 'Erneut abrufen',
	addFetched: (n: number) =>
		n === 1 ? 'Abgerufene Seite hinzufügen' : `${n} abgerufene Seiten hinzufügen`,
	cancel: 'Abbrechen',
	added: (n: number) =>
		n === 1
			? '1 Seite aus der Bibliothek hinzugefügt'
			: `${n} Seiten aus der Bibliothek hinzugefügt`
};

export const prepare: Messages['prepare'] = {
	open: 'Drehen oder zuschneiden…',
	openHint:
		'Eine Seite drehen, Ränder beschneiden oder den Falz zwischen zwei Seiten verschieben. Ihr Foto selbst wird nie verändert.',
	title: (name: string) => `${name} drehen oder zuschneiden`,
	pageOf: (page: number, pages: number) => `Seite ${page} von ${pages}`,
	previous: 'Vorherige Seite',
	next: 'Nächste Seite',
	turnLeft: 'Nach links drehen',
	turnRight: 'Nach rechts drehen',
	crop: 'Ränder beschneiden',
	cropBox: 'Behaltener Bereich',
	cropHint: (shift: string) =>
		`Ziehen Sie den Rahmen oder seine Ecken. Ist der Rahmen ausgewählt, verschieben die Pfeiltasten ihn, und ${shift} mit den Pfeiltasten ändert seine Größe.`,
	twoPages: 'Zwei Seiten nebeneinander',
	fold: 'Falz zwischen den Seiten',
	foldValue: (percent: number) => `${percent}\u00A0% von links`,
	photographed: 'Wie fotografiert',
	photographedHint: 'Diese Seite in den ursprünglichen Zustand zurücksetzen',
	keep: 'Übernehmen',
	what: 'Was gelesen wird, ist auf dem Foto eingezeichnet: der behaltene Bereich und der Falz zwischen zwei Seiten. Der abgeschnittene Teil bleibt hier ausgegraut sichtbar.',
	kept: 'Für dieses Foto gespeichert: Spätere Aufträge lesen es ebenso, und nur geänderte Seiten werden erneut gelesen.',
	picture: (name: string) => `${name}, wie fotografiert`,
	prepared: (n: number) =>
		n === 1 ? '1 Seite gedreht oder zugeschnitten' : `${n} Seiten gedreht oder zugeschnitten`,
	saved: (name: string) => `Änderungen für ${name} gespeichert`,
	same: 'Dasselbe anwenden auf Seiten',
	sameFirst: 'Erste Seite',
	sameLast: 'Letzte Seite',
	sameTo: 'bis',
	sameHint: (page: number, from: number, to: number) =>
		`Die Seiten ${from} bis ${to} werden wie Seite ${page} gedreht, zugeschnitten und geteilt. Seiten außerhalb dieses Bereichs behalten ihre eigenen Änderungen.`,
	sameAsPhotographed: (from: number, to: number) =>
		`Die Seiten ${from} bis ${to} werden wie fotografiert gelesen.`,
	sameOrder: 'Die erste Seite muss vor der letzten liegen.',
	sameOthers: (n: number) =>
		n === 1
			? 'Dasselbe für das andere Foto übernehmen'
			: `Dasselbe für die ${n} anderen Fotos übernehmen`,
	sameOthersHint: (n: number): string =>
		n === 1
			? 'Es wird wie die angezeigte Seite gedreht, zugeschnitten und geteilt und für sein eigenes Foto gespeichert.'
			: 'Sie werden wie die angezeigte Seite gedreht, zugeschnitten und geteilt und jeweils für ihr eigenes Foto gespeichert.',
	sameLying: (n: number) =>
		n === 1
			? 'Dasselbe für das andere quer liegende Foto übernehmen'
			: `Dasselbe für die ${n} anderen quer liegenden Fotos übernehmen`,
	sameLyingHint: (n: number): string =>
		n === 1
			? 'Prüfen Sie es nach dem Drehen: Lag es andersherum auf der Seite, steht es nun auf dem Kopf, was Kalamu nicht erkennt.'
			: 'Prüfen Sie sie nach dem Drehen: Fotos, die andersherum auf der Seite lagen, stehen nun auf dem Kopf, was Kalamu nicht erkennt.',
	sameOthersPhotographed: (n: number): string =>
		n === 1 ? 'Es wird wie fotografiert gelesen.' : 'Sie werden wie fotografiert gelesen.',
	savedOthers: (name: string, n: number) =>
		n === 1
			? `Änderungen für ${name} und 1 weiteres Foto gespeichert`
			: `Änderungen für ${name} und ${n} weitere Fotos gespeichert`
};

export const warning: Messages['warning'] = {
	double_page_spread: (pages: string) =>
		`Zwei Seiten nebeneinander (Seite ${pages}): Modelle lesen möglicherweise über beide Seiten hinweg. Teilen Sie sie vor dem Starten.`,
	low_resolution: (dpi: number, pages: string) =>
		`Niedrige Auflösung, rund ${dpi}\u00A0dpi (Seite ${pages}): Kleindruck und Handschrift können falsch gelesen werden. Scannen Sie nach Möglichkeit mit mindestens 300\u00A0dpi neu.`,
	low_resolution_prepared: (dpi: number, pages: string) =>
		`Niedrige Auflösung nach dem Zuschnitt, rund ${dpi}\u00A0dpi (Seite ${pages}): Kleindruck und Handschrift können falsch gelesen werden. Schneiden Sie unter Drehen oder zuschneiden… weniger weg oder fotografieren Sie näher.`,
	double_page_spread_prepared: (pages: string) =>
		`Zwei Seiten nebeneinander nach dem Drehen oder Zuschneiden (Seite ${pages}): Modelle lesen möglicherweise über beide Seiten hinweg. Aktivieren Sie unter Drehen oder zuschneiden… Zwei Seiten nebeneinander.`,
	has_text_layer: (n: number) =>
		`Dieses PDF enthält auf ${n} der ersten Seiten bereits eine Textschicht. Eine Extraktion ist möglicherweise nicht nötig, oder der vorhandene Text kann zum Vergleich dienen.`,
	unreadable_text_layer: (pages: string) =>
		`Textschicht nicht lesbar (Seite ${pages}): falsche Zeichenkodierung, zusammenklebende Wörter, fehlerhafte OCR oder als Formen gezeichnete Buchstaben. Korrigieren oder Übersetzen würde für unbrauchbaren Text kosten – nutzen Sie stattdessen Text extrahieren.`,
	useExtractText: 'Text extrahieren',
	not_utf8:
		'Dieser Text ist nicht als UTF-8 gespeichert. Kalamu liest ihn als Windows-1252, wie ältere Windows-Programme westeuropäische Sprachen speichern. Für andere Sprachen speichern Sie ihn als UTF-8 und fügen ihn erneut hinzu.',
	only_words: (pictures: number, comments: number) => {
		const held = [
			pictures > 0 && (pictures === 1 ? '1 Bild' : `${pictures} Bilder`),
			comments > 0 && (comments === 1 ? '1 Kommentar' : `${comments} Kommentare`)
		];
		return `${held.filter(Boolean).join(' und ')} nicht gelesen`;
	},
	unsupported_image: (detail: string) => detail,
	large_file: 'Diese Datei ist groß; sie wird vor dem Senden aufgeteilt.',
	tool_missing:
		'Zum Lesen dieser Datei wird FFmpeg benötigt, das neben der App nicht gefunden wurde. Installieren Sie Kalamu neu oder konvertieren Sie die Datei in MP3.',
	no_sound_track: 'Diese Datei hat keine Tonspur; es gibt nichts zu transkribieren.',
	long_recording: (length: string, pieces: number) =>
		`Lange Aufnahme (${length}): Sie wird in ${pieces} Abschnitten an Pausen geteilt gesendet. Sprecherbezeichnungen können von Abschnitt zu Abschnitt wechseln.`,
	quiet_recording: (db: number) =>
		`Sehr leise Aufnahme (rund ${db}\u00A0dB): Leises Sprechen könnte entgehen. Lautstärke ausgleichen hilft meist.`,
	same_page: (first: string, second: string) => `${first} und ${second} wirken wie dieselbe Seite`,
	blurred: (name: string) => `${name} wirkt unscharf`,
	sideways: (pages: string, lookedAt: number | null) =>
		`Wirkt seitlich gedreht (Seite ${pages}): Die Zeilen verlaufen von oben nach unten. Modelle verlesen solche Seiten mit scheinbar stimmigen Wörtern.${
			lookedAt === null
				? ''
				: ` ${lookedAt} Seiten der Datei wurden geprüft: Weitere könnten ebenfalls gedreht sein.`
		}`,
	sidewaysTurn:
		'Drehen Sie sie unter Drehen oder zuschneiden… aufrecht, sofern sie nicht so geschrieben ist.',
	sidewaysPdf:
		'Kalamu kann Seiten eines PDFs nicht drehen: Drehen Sie sie in einem PDF-Editor aufrecht und fügen Sie die Datei erneut hinzu, sofern sie nicht so geschrieben sind.',
	sidewaysChecking: 'Suche nach seitlich gedrehten Seiten…',
	photos: {
		checking: 'Suche nach doppelt fotografierten, unscharfen oder gedrehten Fotos…',
		sharper: (name: string) =>
			`${name} ist schärfer. Beide zu senden würde die Seite doppelt kosten.`,
		asSharp: 'Beide wirken etwa gleich scharf. Beide zu senden würde die Seite doppelt kosten.',
		blurredWhy:
			'Unscharfe Buchstaben werden oft falsch gelesen. Fotografieren Sie sie nach Möglichkeit neu.',
		stays:
			'Ein Foto wegzulassen ändert nur die Liste dieses Auftrags: Die Datei bleibt auf Ihrem Computer.',
		keepSharper: 'Schärferes behalten',
		keepOnly: (name: string) => `Nur ${name} behalten`,
		keepBoth: 'Beide behalten',
		keepIt: 'Behalten',
		leaveOut: 'Weglassen',
		sharperMark: 'Schärfer',
		closeUp: (name: string) => `${name}, Nahaufnahme`,
		whole: (name: string) => `${name}, ganzes Foto`,
		leftOut: (name: string) => `${name} aus diesem Auftrag weggelassen`
	}
};

export const tips: Messages['tips'] = {
	title: 'Tipps für bessere Ergebnisse',
	scanning:
		'Eine Seite pro Bild oder PDF-Seite, keine aufgeschlagene Doppelseite; aufrecht, plan und vollständig im Bild; gleichmäßiges Licht ohne Schatten oder Blitzreflexe; 300–400 dpi; Farbe oder Graustufen statt Schwarz-Weiß bei verblasstem oder handschriftlichem Material.',
	recording:
		'Mikrofon nah an den Sprechern, ruhiger Raum, eine Aufnahme pro Interview sowie eine kurze gesprochene Einleitung mit Namen und Datum.',
	youtubePublic:
		'Nur öffentliche Videos können ausgewertet werden: Private und nicht gelistete Videos werden abgelehnt. Beim Hinzufügen fragt Kalamu YouTube nach dem Titel; Google liest dann das Video selbst, ohne dass etwas auf diesen Computer heruntergeladen wird.',
	youtubePreview:
		'Das Auswerten von YouTube-Links ist eine Vorschaufunktion von Gemini, deren Grenzen Google ändern kann. Mit einem kostenlosen Schlüssel lassen sich bis zu 8 Stunden Video pro Tag lesen. Jedes Video wird unabhängig von der Aufgabe in einem Durchgang gelesen, was für Videos bis etwa zwei Stunden passt.',
	results:
		'Testen Sie erst eine Stichprobe statt eines ganzen Ordners, vergleichen Sie bei schwierigem Material zwei Modelle, prüfen Sie Namen, Zahlen und Daten an der Quelle und bewahren Sie die Originale auf.',
	analysisUnit:
		'Eine Datei pro Dokument: Ein mehrseitiges PDF wird als Ganzes gelesen und erhält einen Satz Antworten. Legen Sie jeden Artikel, Brief oder Bericht in einer eigenen Datei ab. Mehrere Dokumente in einer Datei ergeben vermischte Antworten, ein auf mehrere Dateien verteiltes Dokument mehrere unvollständige.',
	analysisInput:
		'Scans und Texte funktionieren beide: Das Modell liest PDF-Seiten selbst. Bei verblasstem Druck oder Handschrift sorgt vorheriges Extrahieren und Korrigieren dafür, dass jede Antwort auf einem geprüften Text beruht.',
	analysisFields:
		'Beschreiben Sie jedes Feld wie für eine Hilfskraft, wählen Sie überschneidungsfreie Optionen und bitten Sie um eine Begründung. Testen Sie zuerst wenige Dokumente und vergleichen Sie zwei Modelle bei Bewertungen wie der Tonalität.',
	referencesUnit:
		'Eine Datei pro Publikation: ein Artikel, ein Buch, eine Abschlussarbeit. Jedes Werk wird mit seiner Druckseite aufgeführt; ein in zwei Publikationen zitiertes Werk erscheint daher zweimal, einmal je Publikation.',
	referencesPages:
		'Lesen Sie möglichst nur die Seiten des Literaturverzeichnisses: Das spart Kosten, und Werke aus dem Fließtext oder Fußnoten werden nicht mit Einträgen der Liste verwechselt.',
	referencesCheck:
		'Beginnen Sie in der Prüfung mit den zu prüfenden Literaturangaben: denen mit Unsicherheit des Modells, fehlenden Angaben und Seitenumbrüchen.',
	contentsUnit:
		'Eine Datei pro Ausgabe, Archivakte oder Band: Sie wird Seite für Seite gelesen und dann zusammengeführt. Fügen Sie Fotos einer Archivakte zuvor zu einem einzigen PDF zusammen.',
	contentsCheck:
		'Testen Sie die ersten Seiten als Stichprobe und prüfen Sie anschließend Seitenbereiche und Artikel über mehrere Seiten: Die Prüfung zeigt jeden Eintrag neben seiner ersten Seite.',
	correctionInput:
		'Kalamu korrigiert bereits vorhandenen Text: die Textschicht eines PDFs oder eine Textdatei aus einer digitalen Bibliothek (Gallica, Europeana, Internet Archive…). Ein Scan ohne Textschicht erfordert stattdessen Text extrahieren.',
	correctionCheck:
		'Die Prüfung hebt jede Änderung gegenüber dem Originaltext hervor. Prüfen Sie besonders Namen, Zahlen und Daten, bei denen sich die automatische Erkennung am häufigsten irrt.',
	translationInput:
		'Kalamu übersetzt bereits vorhandenen Text: eine Text-, Word-, LibreOffice-, RTF-, EPUB- oder HTML-Datei, die Textschicht eines PDFs oder den Text einer früheren Extraktion, Transkription oder Korrektur über Diesen Text in einem neuen Auftrag verwenden. Korrigieren Sie maschinell gelesenen Text zuerst: Die Übersetzung ist nur so gut wie ihre Vorlage.',
	translationCheck:
		'Die Prüfung zeigt jede Textseite neben ihrer Übersetzung. Prüfen Sie Namen, Zahlen und Daten sowie Wörter, die das Modell als unsicher markiert hat, etwa [Wort?].'
};

export const pageBefore: Messages['pageBefore'] = {
	title: 'Seitenübergreifende Einträge',
	label: 'Jede Seite mit der vorherigen lesen',
	hint: 'Für Register oder Listen, deren Einträge von einer Seite auf die nächste übergehen. Jede Seite wird zusammen mit dem letzten Eintrag der Vorseite gesendet: Ein am Seitenumbruch getrennter Eintrag wird als Fortsetzung markiert, und eine Angabe wie „am 14. desselben Monats“ wird neben dem Wortlaut mit den Ausgangswörtern ergänzt. Die Seiten eines Dokuments werden dann nacheinander gelesen, was länger dauert.',
	bibliography:
		'Jede Seite wird stets mit der letzten Literaturangabe der Vorseite gesendet, damit eine durch den Seitenumbruch getrennte Angabe wieder zusammengesetzt werden kann. Die Seiten eines Dokuments werden nacheinander gelesen.',
	cost: (tokens: string, price: string | null) =>
		price
			? `Jede Seite sendet und schreibt etwa ${tokens} zusätzliche Tokens: rund ${price} mehr für diesen Auftrag.`
			: `Jede Seite sendet und schreibt etwa ${tokens} zusätzliche Tokens.`,
	pace: (names: string) =>
		`Bei ${names} werden Seiten, die mit der Vorseite gelesen werden, sofort zum üblichen Preis gesendet, da jede Seite die Antwort der vorigen benötigt.`,
	readWith: {
		first: 'Erste Seite des Dokuments: Es gibt keine Vorseite.',
		read: 'Mit dem letzten Eintrag der Vorseite gelesen.',
		no_entries: 'Die Vorseite hat keinen Eintrag: Diese Seite wurde allein gelesen.',
		not_in_job: 'Die Vorseite gehört nicht zu diesem Auftrag: Diese Seite wurde allein gelesen.',
		not_read: 'Die Vorseite konnte nicht gelesen werden: Diese Seite wurde allein gelesen.',
		cut_off: 'Die Vorseite wurde abgeschnitten: Diese Seite wurde allein gelesen.',
		alone: 'Diese Seite wurde allein gelesen.'
	},
	leftOut: (n: number) =>
		n === 1
			? '1 erschlossener Wert wurde weggelassen: Die Bezugswörter wurden nicht gefunden.'
			: `${n} erschlossene Werte wurden weggelassen: Die Bezugswörter wurden nicht gefunden.`,
	continues: (page: string) => `Setzt den letzten Eintrag von Seite ${page} fort`,
	notContinued: 'Keine Fortsetzung',
	markContinued: 'Als Fortsetzung der Vorseite markieren',
	inferred: 'Erschlossen',
	fromBefore: (page: string, words: string) => `von Seite ${page}: „${words}“`,
	fromHere: (words: string) => `von dieser Seite: „${words}“`,
	dropInferred: (column: string, row: number) =>
		`Erschlossenen Wert für ${column}, Zeile ${row} entfernen`
};
