// Die deutsche Oberfläche: Projekte, ihre Literaturangaben und die Projektdatei. Wird mit den
// übrigen Teilen in `index.ts` zusammengeführt.

import type { Messages } from '../en/index.js';

export const projects: Messages['projects'] = {
	title: 'Projekte',
	lede: 'Ihre Dokumente, nach Wunsch geordnet, mit allem, was daraus gelesen wurde.',
	newProject: 'Neues Projekt',
	name: 'Name',
	description: 'Beschreibung',
	descriptionHint: 'Worum es im Projekt geht, für Sie und für Kolleginnen und Kollegen.',
	create: 'Erstellen',
	cancel: 'Abbrechen',
	save: 'Speichern',
	empty:
		'Noch kein Projekt. Ein Projekt hält Ihre Dokumente in Sammlungen zusammen, samt jeder Transkription, Textextraktion und Analyse, die davon erstellt wurde.',
	showArchived: 'Archivierte Projekte anzeigen',
	archived: 'Archiviert',
	counts: (documents: number, collections: number, jobs: number) =>
		`${documents === 1 ? '1 Dokument' : `${documents} Dokumente`} · ${
			collections === 1 ? '1 Sammlung' : `${collections} Sammlungen`
		} · ${jobs === 1 ? '1 Auftrag' : `${jobs} Aufträge`}`,
	updated: (date: string) => `Geändert am ${date}`,
	back: 'Projekte',
	projectMenu: 'Projekt',
	projectMenuLabel: (name: string) => `Projektaktionen für „${name}“`,
	rename: 'Umbenennen',
	nameLabel: 'Projektname',
	edit: 'Bearbeiten',
	archive: 'Archivieren',
	restore: 'Wiederherstellen',
	archivedNotice:
		'Dieses Projekt ist archiviert. Darin hat sich nichts geändert; stellen Sie es wieder her, um es erneut aufzulisten.',
	keep: 'Auf diesem Computer behalten',
	lift: 'Sperre aufheben',
	keptBadge: 'Nur auf diesem Computer',
	keptNotice: (date: string) =>
		`Seit dem ${date} auf diesem Computer behalten: Nur Engines auf diesem Computer lesen seine Dokumente.`,
	liftConfirm: (name: string) =>
		`Die Sperre für „${name}“ aufheben? Seine Dokumente könnten dann an den Dienst eines Unternehmens oder an einen Server im Netzwerk gesendet werden, von Ihnen oder von anderen Personen an diesem Computer, sobald dort ein Modell gewählt wird. Was auf diesem Computer gelesen wurde, bleibt unverändert. Sie können es jederzeit wieder auf diesem Computer behalten.`,
	keptChoices:
		'Dieses Projekt wird auf diesem Computer behalten: Es werden nur Engines auf diesem Computer angeboten.',
	keptChoicesOf: (name: string) =>
		`Das Projekt „${name}“ wird auf diesem Computer behalten: Es werden nur Engines auf diesem Computer angeboten.`,
	keptNone:
		'Keine Engine auf diesem Computer kann diese Aufgabe ausführen, und die Dokumente des Projekts werden nirgendwohin gesendet. Ein eigener Server unter einer Adresse auf diesem Computer kann es möglicherweise: Fügen Sie ihn unter Einstellungen › Ollama und andere Server hinzu.',
	keptRestNone:
		'Das Modell der Stichprobe läuft nicht auf diesem Computer; das Lesen der übrigen Dokumente damit wird daher nicht angeboten.',
	keptSteps: (name: string) =>
		`Das Projekt „${name}“ wird auf diesem Computer behalten, und ein Schritt dieses Arbeitsablaufs sendet an ein Modell außerhalb dieses Computers. Ändern Sie den Arbeitsablauf so, dass jeder Schritt eine Engine auf diesem Computer verwendet, um ihn auf die Dokumente dieses Projekts anzuwenden.`,
	delete: 'Projekt löschen',
	deleteConfirm: (name: string, copied: number) =>
		copied === 0
			? `Das Projekt „${name}“ löschen? Seine Sammlungen und Dokumente werden aus Kalamu entfernt. Die Dateien auf Ihrem Computer bleiben erhalten, und die Aufträge samt Ergebnissen bleiben unter Aufträge.`
			: `Das Projekt „${name}“ löschen? Seine Sammlungen und Dokumente werden aus Kalamu entfernt, zusammen mit ${copied === 1 ? 'der Datei' : `den ${copied} Dateien`} in seinem eigenen Ordner im Datenordner von Kalamu: den Originaldateien, die beim Öffnen der Projektdatei dorthin kopiert wurden, sowie allen Ergebnisdateien, die Aufträge dort gespeichert haben. Ihre eigenen Dateien an anderen Orten bleiben erhalten, und die Aufträge samt Ergebnissen bleiben unter Aufträge, wo diese Originale als fehlend angezeigt werden.`,
	allDocuments: 'Alle Dokumente',
	collections: 'Sammlungen',
	newCollection: 'Neue Sammlung',
	collectionName: 'Name der Sammlung',
	renameCollection: 'Umbenennen',
	deleteCollection: 'Sammlung löschen',
	deleteCollectionConfirm: (name: string) =>
		`Die Sammlung „${name}“ löschen? Ihre Dokumente bleiben im Projekt erhalten.`,
	activity: 'Aktivität',
	activityLede: 'Die Aufträge, die Dokumente dieses Projekts gelesen haben, neueste zuerst.',
	noActivity:
		'Noch kein Auftrag hat diese Dokumente gelesen. Wählen Sie Dokumente aus und klicken Sie auf „Neuer Auftrag damit“.',
	activityFilters: 'Aufträge filtern',
	filterBy: {
		task: 'Aufgabe',
		status: 'Status',
		model: 'Modell',
		workflow: 'Arbeitsablauf',
		period: 'Gestartet'
	},
	anyTask: 'Alle Aufgaben',
	anyStatus: 'Alle Status',
	anyModel: 'Alle Modelle',
	anyWorkflow: 'Mit oder ohne Arbeitsablauf',
	period: {
		any: 'Beliebiger Zeitraum',
		week: 'Letzte 7 Tage',
		month: 'Letzte 30 Tage',
		year: 'Letztes Jahr'
	},
	clearFilters: 'Alle anzeigen',
	noActivityMatch: 'Kein Auftrag entspricht diesen Filtern.',
	activityShown: (shown: number, total: number) =>
		shown === total
			? total === 1
				? '1 Auftrag'
				: `${total} Aufträge`
			: `${shown} von ${total === 1 ? '1 Auftrag' : `${total} Aufträgen`}`,
	activityCost: (cost: string) => `${cost} ausgegeben`,
	activityUnpriced: (n: number) => `${n} ohne Preisangabe (offline oder noch ohne Antwort)`,
	addFiles: 'Dateien hinzufügen',
	addMenu: 'Hinzufügen',
	addMenuLabel: 'Zu diesem Projekt hinzufügen',
	addFolder: 'Ordner hinzufügen',
	addedFiles: (n: number) => (n === 1 ? '1 Dokument hinzugefügt' : `${n} Dokumente hinzugefügt`),
	dropHere: 'Hier ablegen, um sie zum Projekt hinzuzufügen',
	removedFromCollection: (n: number, collection: string) =>
		`${n === 1 ? '1 Dokument' : `${n} Dokumente`} aus „${collection}“ entfernt`,
	notReadable: (n: number) =>
		n === 1
			? '1 Datei konnte nicht gelesen werden und wurde ausgelassen.'
			: `${n} Dateien konnten nicht gelesen werden und wurden ausgelassen.`,
	attachJob: 'Bestehenden Auftrag hinzufügen',
	noDocuments:
		'Noch keine Dokumente hier. Fügen Sie Dateien hinzu oder einen früheren Auftrag: Seine Ergebnisse werden übernommen, ohne erneut bezahlt zu werden.',
	start: {
		title: 'Fügen Sie zuerst Ihre Dokumente hinzu',
		first: (files: string, folder: string, job: string, addMenu: string) =>
			`Wählen Sie zum Start „${files}“. Öffnen Sie „${addMenu}“, um „${folder}“ oder „${job}“ zu wählen. Das Wiederverwenden von Ergebnissen kostet nichts.`,
		rest: 'Weiter muss nichts ausgefüllt werden. Die übrigen Bereiche füllen sich von selbst, sobald Aufträge Ihre Dokumente lesen: die Suche, die Karte, was zu prüfen ist, das Wörterbuch und die Aktivität.',
		nothingToSearch:
			'In diesem Projekt wurde noch nichts gelesen. Sobald ein Auftrag seine Dokumente gelesen hat, kann ihr Text hier nach Wörtern oder nach Bedeutung durchsucht werden.'
	},
	search: 'Dokument suchen',
	clearDocumentFilters: 'Filter zurücksetzen',
	noMatch: 'Kein passendes Dokument.',
	sortBy: 'Sortieren nach',
	sortTitle: 'Titel',
	sortAdded: 'Hinzugefügt am',
	sortRun: 'Zuletzt gelesen',
	columnTitle: 'Dokument',
	columnKind: 'Art',
	columnCollections: 'Sammlungen und Etiketten',
	anyTag: 'Alle Etiketten',
	tagFilter: 'Etikett',
	tagCount: (tag: string, n: number) => `${tag} (${n})`,
	addTag: 'Etikett hinzufügen',
	addTagHint: 'Ein neues oder bereits verwendetes Etikett',
	tagButton: 'Etikettieren',
	removeTag: 'Etikett entfernen…',
	removeTagFrom: (tag: string) => `Etikett „${tag}“ entfernen`,
	renameTag: 'Etikett umbenennen',
	renameTagTo: (tag: string) => `Neuer Name für „${tag}“`,
	tagRenamed: (n: number) =>
		n === 1 ? 'Bei 1 Dokument umbenannt.' : `Bei ${n} Dokumenten umbenannt.`,
	describe: {
		title: 'Quellen- und Feldforschungsbeschreibung',
		lede: 'Archivarische Provenienz und Feldforschungskontext, von Ihnen verfasst und nie von einem Modell geändert. Ein leeres Feld übernimmt den gemeinsamen Wert des Projekts.',
		projectTitle: 'Gemeinsam für seine Dokumente',
		projectLede:
			'Angaben der Beschreibung, die alle Dokumente teilen, etwa Archiv, Bestand oder Erhebungsort. Ein eigener Wert am Dokument ersetzt sie.',
		archivalGroup: 'Archivarische Beschreibung',
		fieldworkGroup: 'Feldforschungs- und Interviewkontext',
		fields: {
			repository: 'Aufbewahrungsort',
			fonds: 'Bestand oder Sammlung',
			series: 'Serie',
			file: 'Karton oder Akte',
			shelfmark: 'Signatur',
			creator: 'Urheber',
			date: 'Datum',
			url: 'Webadresse',
			citation: 'Zitierweise',
			rights: 'Rechte',
			interlocutor: 'Gesprächspartner/in (oder Pseudonym)',
			interlocutor_role: 'Soziale Stellung oder Rolle',
			site: 'Erhebungsort',
			setting: 'Rahmen und Bedingungen',
			interview_languages: 'Gesprochene Sprachen',
			interpreter: 'Dolmetscher/in',
			consent: 'Einwilligung und Zugang',
			interview_number: 'Interviewnummer'
		},
		fromProject: 'Vom Projekt übernommen',
		save: 'Beschreibung speichern',
		saved: 'Beschreibung gespeichert.',
		export: 'Beschreibungen exportieren',
		exported:
			'Die Beschreibungen wurden als JSON gespeichert, zusammen mit einer Excel-Tabelle und einer CSV-Datei.'
	},
	profiles: {
		title: 'Beschreibungen exportieren',
		fileName: (project: string) => `${project} Beschreibungen`,
		lede: 'Der eigene Export von Kalamu enthält jedes Element jeder Beschreibung samt seiner Herkunft. Ein Profil schreibt die von Ihnen gewählten Spalten in Ihrer Reihenfolge und unter Ihren Überschriften für eine Tabellenkalkulation oder den Import in ein anderes Programm. Es gilt für alle Projekte und speichert keine Werte dieses Projekts.',
		columns: 'Spalten',
		kalamu: 'Alle Elemente samt Herkunft',
		newProfile: 'Neues Profil',
		starters: {
			every: 'Aus allen Spalten',
			dublin_core: 'Aus Dublin-Core-Feldern'
		},
		import: 'Profil importieren…',
		imported: (name: string) => `Profil „${name}“ importiert.`,
		edit: 'Bearbeiten',
		duplicate: 'Duplizieren',
		copyName: (name: string) => `${name} (Kopie)`,
		share: 'Teilen…',
		shareFixed:
			'Die festen Texte einschließen? Sie können zu diesem Projekt gehören. Ohne sie bleiben die Spalten erhalten und ihre Texte leer.',
		shared:
			'Das Profil wurde als Datei gespeichert, die eine andere Kalamu-Installation importieren kann.',
		delete: 'Löschen',
		deleteConfirm: (name: string) =>
			`Das Profil „${name}“ löschen? Bereits exportierte Dateien bleiben unverändert.`,
		name: 'Name',
		heading: 'Überschrift',
		value: 'Wert',
		fixedText: 'Text in jeder Zeile',
		groups: {
			document: 'Das Dokument',
			parts: 'Seine Beschreibung',
			from: 'Herkunft jedes Elements',
			result: 'Sein Ergebnis für eine Aufgabe',
			other: 'Sonstiges'
		},
		tasks: {
			text_extraction: 'Textextraktion',
			text_correction: 'Textkorrektur',
			translation: 'Übersetzung',
			audio_transcription: 'Transkription',
			analysis: 'Analyse',
			contents: 'Inhaltsverzeichnis',
			quick_decision: 'Schnellentscheidung'
		},
		resultValues: {
			status: (task: string) => `${task}: Stand der Prüfung`,
			model: (task: string) => `${task}: Modell`,
			text: (task: string) => `${task}: Text, wie korrigiert`
		},
		answer: 'Analyse: eine Antwort',
		labelled: 'Analyse: eine Antwort mit den Bezeichnungen des Wörterbuchs',
		answerKey: 'Feld',
		resultHint:
			'Eine Ergebnisspalte liest die bevorzugte Fassung des Dokuments für die Aufgabe oder sein einziges Ergebnis. Gibt es mehrere und keines ist bevorzugt, bleibt die Zelle leer: Wählen Sie eines auf der Dokumentseite. Mit den Bezeichnungen des Wörterbuchs wird jeder in einem Eintrag zusammengefasste Name unter dessen Bezeichnung geschrieben, und ein Name ohne Eintrag so, wie das Modell ihn angegeben hat.',
		values: {
			document_id: 'Dokument-ID',
			title: 'Titel',
			file_name: 'Dateiname',
			path: 'Pfad',
			project: 'Projektname',
			collections: 'Sammlungen',
			tags: 'Etiketten',
			citation_key: 'Zitierschlüssel',
			fixed: 'Ein fester Text'
		},
		fromPart: (part: string) => `${part}: Herkunft`,
		moveUp: (n: number) => `Spalte ${n} nach oben`,
		moveDown: (n: number) => `Spalte ${n} nach unten`,
		remove: (n: number) => `Spalte ${n} entfernen`,
		addColumn: 'Spalte hinzufügen',
		separator: 'Trennzeichen in Listen',
		separatorHint: 'In einer CSV-Zelle; JSON behält Listen als Listen bei.',
		missing: 'Wert für leere Zellen',
		missingHint: 'Leer lassen für keinen Text; JSON schreibt null.',
		joinLines: 'Zeilenumbrüche innerhalb eines Werts durch ein Leerzeichen ersetzen',
		problems: {
			no_name: 'Geben Sie dem Profil einen Namen.',
			no_columns: 'Fügen Sie mindestens eine Spalte hinzu.',
			unnamed: (column: number) => `Spalte ${column} braucht eine Überschrift.`,
			bad_heading: (column: number) =>
				`Die Überschrift von Spalte ${column} muss in eine Zeile passen.`,
			duplicate: (column: number, first: number) =>
				`Spalte ${column} hat dieselbe Überschrift wie Spalte ${first}; Groß- und Kleinschreibung werden nicht unterschieden.`,
			bad_separator:
				'Das Listentrennzeichen darf nicht leer sein und keinen Zeilenumbruch enthalten.',
			bad_value: (column: number) =>
				`Spalte ${column} verlangt etwas, das Kalamu nicht liefern kann: einen Text aus einer Aufgabe, die Text schreibt, oder eine über ihr Feld benannte Antwort.`
		},
		save: 'Profil speichern',
		saved: 'Profil gespeichert.',
		cancel: 'Abbrechen',
		export: 'Exportieren…',
		close: 'Schließen'
	},
	columnResults: 'Ergebnisse',
	columnDate: 'Hinzugefügt',
	selectAll: 'Alle angezeigten Dokumente auswählen',
	select: (title: string) => `${title} auswählen`,
	selected: (n: number) => `${n} ausgewählt`,
	clearSelection: 'Aufheben',
	organise: 'Ordnen',
	organiseTitle: (n: number) => (n === 1 ? '1 Dokument ordnen' : `${n} Dokumente ordnen`),
	moreActions: 'Mehr',
	moreActionsLabel: (n: number) =>
		n === 1
			? 'Weitere Aktionen für 1 ausgewähltes Dokument'
			: `Weitere Aktionen für ${n} ausgewählte Dokumente`,
	addTo: 'Zu einer Sammlung hinzufügen…',
	removeFromCollection: 'Aus dieser Sammlung entfernen',
	newJobWith: 'Neuer Auftrag damit',
	workflowWith: 'Arbeitsablauf starten',
	documentMenu: (title: string) => `Aktionen für „${title}“`,
	openDocument: 'Dokument öffnen',
	newJobForDocument: 'Neuer Auftrag',
	removeDocuments: 'Aus dem Projekt entfernen',
	removeDocumentConfirm: (title: string) =>
		`„${title}“ aus dem Projekt entfernen? Die Originaldatei, die Aufträge, die sie gelesen haben, und deren Ergebnisse bleiben erhalten.`,
	removeDocumentsConfirm: (n: number) =>
		`${n === 1 ? 'Dieses Dokument' : `Diese ${n} Dokumente`} aus dem Projekt entfernen? Die Dateien, die Aufträge, die sie gelesen haben, und deren Ergebnisse bleiben erhalten.`,
	missing: 'Datei fehlt',
	missingHint:
		'Die Datei befindet sich nicht mehr dort, wo sie hinzugefügt wurde, oder dieses Projekt stammt ohne seine Dateien von einem anderen Computer. Die Ergebnisse bleiben erhalten; legen Sie die Datei wieder an ihren Platz oder suchen Sie sie auf der Projektseite mit „Dateien finden…“, um sie erneut zu lesen.',
	sameContent: (n: number) =>
		n === 1 ? 'Gleicher Inhalt wie 1 anderes' : `Gleicher Inhalt wie ${n} andere`,
	noResults: 'Noch nicht gelesen',
	kind: {
		pdf: 'PDF',
		image: 'Bild',
		audio: 'Aufnahme',
		video: 'Video',
		text: 'Text',
		captions: 'Untertitel',
		ocr_xml: 'PAGE / ALTO XML',
		youtube: 'YouTube'
	},
	taskResults: (task: string, n: number, reviewed: number, preferred: boolean) =>
		`${task}: ${n === 1 ? '1 Ergebnis' : `${n} Ergebnisse`}${reviewed > 0 ? `, ${reviewed} geprüft` : ''}${preferred ? (n === 1 ? ', bevorzugt' : ', eines davon bevorzugt') : ''}`,
	resultCount: (n: number) => (n === 1 ? '1 Ergebnis' : `${n} Ergebnisse`),
	reviewedMark: (n: number) => `${n} geprüft`,
	preferredMark: 'Bevorzugt: das maßgebliche Ergebnis für dieses Dokument',
	fromProject: (name: string) =>
		`Aus dem Projekt „${name}“ gestartet: Die Dateien des Auftrags werden zu seinen Dokumenten und seine Ergebnisse zu ihren Ergebnissen.`,
	linkFailed: (name: string) =>
		`Der Auftrag wurde gestartet, konnte aber nicht zum Projekt „${name}“ hinzugefügt werden. Fügen Sie ihn im Projekt über „Bestehenden Auftrag hinzufügen“ hinzu.`,
	attach: {
		title: 'Bestehenden Auftrag hinzufügen',
		lede: 'Seine Ergebnisse werden den Dokumenten zugeordnet, aus denen sie gelesen wurden. Es wird nichts erneut gesendet.',
		job: 'Auftrag',
		chooseJob: 'Auftrag wählen',
		file: 'Datei',
		document: 'Dokument',
		newDocument: 'Ein neues Dokument',
		skip: 'Auslassen',
		proposed: (title: string) => `${title} (dieselbe Datei)`,
		sameContent: (title: string) => `${title} (gleicher Inhalt, andere Datei)`,
		already: (title: string) => `${title} (bereits hinzugefügt)`,
		sameContentHint:
			'Dateien mit identischem Inhalt können Kopien desselben Einzelstücks oder zwei zufällig übereinstimmende Stücke sein. Wählen Sie für jede Datei einzeln.',
		confirm: 'Hinzufügen',
		attached: (n: number) =>
			n === 1 ? '1 Datei zum Projekt hinzugefügt' : `${n} Dateien zum Projekt hinzugefügt`
	},
	document: {
		back: (project: string) => project,
		source: 'Original',
		reveal: 'Im Ordner anzeigen',
		collections: 'Sammlungen',
		notInCollection: 'In keiner Sammlung.',
		tags: 'Etiketten',
		noTags:
			'Noch kein Etikett. Etiketten sind Ihre eigenen Schlagwörter, um Dokumente sammlungsübergreifend zu finden.',
		rename: 'Umbenennen',
		title: 'Titel',
		results: 'Ergebnisse',
		noResults: 'Aus diesem Dokument wurde noch nichts gelesen.',
		job: 'Auftrag',
		setup: 'Modell',
		progress: 'Gelesen',
		reviewed: 'Geprüft',
		cost: 'Kosten',
		preferred: 'Bevorzugt',
		prefer: 'Bevorzugen',
		preferHint:
			'Das Ergebnis, auf das Sie sich für diese Aufgabe stützen. Ein neuerer Durchlauf ersetzt es niemals.',
		open: 'Prüfen',
		openDecision: 'Antworten ansehen',
		openJob: 'Auftragsseite',
		readingRegion: 'Prüfung',
		openReading: 'Prüfung öffnen',
		openReadingLabel: (task: string, model: string) => `Prüfung öffnen: ${task}, ${model}`,
		notReviewed: 'Ungeprüft',
		reviewedSummary: (reviewed: number, total: number, corrected: number) =>
			`${reviewed} von ${total} geprüft${corrected > 0 ? `, ${corrected} korrigiert` : ''}`,
		readSummary: (finished: number, total: number, failed: number) =>
			`${finished} von ${total} gelesen${failed > 0 ? `, ${failed} fehlgeschlagen` : ''}`,
		allResults: (n: number) => `Alle Ergebnisse (${n})`,
		seeResults: (n: number) => (n === 1 ? 'Ergebnis ansehen' : `Ergebnisse ansehen (${n})`),
		chooseReading: 'Fassung wählen',
		chooseReadingLabel: 'Fassung zur Prüfung wählen',
		severalPreferred: (n: number) =>
			`${n} bevorzugte Fassungen. Wählen Sie, welche Fassung geöffnet werden soll.`,
		severalReviewed: (n: number) =>
			`${n} geprüfte Ergebnisse, keines bevorzugt. Wählen Sie eine Fassung oder legen Sie unten eine als bevorzugt fest.`,
		severalUnreviewed: (n: number) =>
			`${n} Ergebnisse, keines bevorzugt oder geprüft. Wählen Sie eine Fassung oder vergleichen Sie sie unten.`,
		onlyDecisions: (n: number) =>
			n === 1 ? '1 Ergebnis aus Schnellentscheidung.' : `${n} Ergebnisse aus Schnellentscheidung.`,
		missingOriginalReview:
			'Das Original fehlt: Gespeicherte Fassungen lassen sich weiterhin öffnen, jedoch ohne die Quelle.',
		missingOriginalUnread:
			'Noch nicht gelesen. Das Original fehlt: Suchen Sie es auf der Projektseite, um es zu lesen.',
		detach: 'Lösen',
		detachConfirm:
			'Dieses Ergebnis vom Dokument lösen? Der Auftrag und seine Ergebnisse bleiben erhalten.',
		pieces: (finished: number, total: number, failed: number) =>
			`${finished} von ${total}${failed > 0 ? `, ${failed} fehlgeschlagen` : ''}`,
		reviewedCount: (reviewed: number, total: number, corrected: number) =>
			`${reviewed} von ${total}${corrected > 0 ? `, ${corrected} korrigiert` : ''}`,
		sameContentTitle: 'Gleicher Inhalt',
		sameContentLede:
			'Diese Dokumente haben exakt denselben Inhalt. Handelt es sich um dasselbe Einzelstück, führen Sie sie zusammen: Die Ergebnisse und Sammlungen werden vereinigt, und nichts wird erneut gelesen.',
		merge: 'In dieses zusammenführen',
		mergeConfirm: (other: string) =>
			`„${other}“ in dieses Dokument zusammenführen? Seine Ergebnisse, Sammlungen, Etiketten und Memos werden hierher übernommen, seine Beschreibung füllt hier leere Felder, und es wird entfernt.`
	}
};

/** Literaturangaben aus einer aus Zotero exportierten Bibliografiedatei (#217), die Beschreibungen füllen. */
export const references: Messages['references'] = {
	open: 'Beschreibungen aus Zotero füllen',
	openHint:
		'Liest eine aus Zotero exportierte Bibliografiedatei ein und füllt die Beschreibungen der passenden Dokumente. Es wird nichts gesendet.',
	title: 'Beschreibungen aus Zotero füllen',
	lede: {
		windows:
			'Klicken Sie in Zotero mit der rechten Maustaste auf die Sammlung, wählen Sie „Sammlung exportieren…“ und dann das Format BibTeX, RIS oder CSL JSON. BibTeX eignet sich am besten: Es nennt die PDF-Datei jeder Literaturangabe, sodass Kalamu das Dokument über seinen Dateinamen findet. RIS nennt sie nur, wenn Sie „Dateien exportieren“ ankreuzen; CSL JSON wird nur über den Titel zugeordnet.',
		macos:
			'Klicken Sie in Zotero mit Ctrl-Klick auf die Sammlung, wählen Sie „Sammlung exportieren…“ und dann das Format BibTeX, RIS oder CSL JSON. BibTeX eignet sich am besten: Es nennt die PDF-Datei jeder Literaturangabe, sodass Kalamu das Dokument über seinen Dateinamen findet. RIS nennt sie nur, wenn Sie „Dateien exportieren“ ankreuzen; CSL JSON wird nur über den Titel zugeordnet.',
		linux:
			'Klicken Sie in Zotero mit der rechten Maustaste auf die Sammlung, wählen Sie „Sammlung exportieren…“ und dann das Format BibTeX, RIS oder CSL JSON. BibTeX eignet sich am besten: Es nennt die PDF-Datei jeder Literaturangabe, sodass Kalamu das Dokument über seinen Dateinamen findet. RIS nennt sie nur, wenn Sie „Dateien exportieren“ ankreuzen; CSL JSON wird nur über den Titel zugeordnet.'
	},
	privacy:
		'Kalamu liest die Datei auf diesem Computer. Nichts wird irgendwohin gesendet, und nichts wird gespeichert, bevor Sie bestätigen.',
	fileType: 'Bibliografie (BibTeX, RIS, CSL JSON)',
	choose: 'Datei wählen…',
	chooseAnother: 'Andere Datei wählen…',
	reading: 'Datei wird gelesen…',
	formats: { bibtex: 'BibTeX', csl_json: 'CSL JSON', ris: 'RIS' },
	summary: (matched: number, references: number, format: string) =>
		`${format}-Datei: ${references === 1 ? '1 Literaturangabe' : `${references} Literaturangaben`}, ${matched === 1 ? '1 passt zu einem Dokument' : `${matched} passen zu einem Dokument`}.`,
	none: 'Keine Literaturangabe in der Datei passt zu einem Dokument dieses Projekts. Prüfen Sie unten, was übrig blieb.',
	matchesTitle: 'Treffer',
	matchesLede:
		'Deaktivieren Sie, was Sie nicht übernehmen möchten. Bereits von Ihnen eingetragene Angaben bleiben erhalten; sonst ändert sich nichts am Projekt.',
	byFileName: 'Gleicher Dateiname',
	byTitle: 'Gleicher Titel',
	untitled: 'Literaturangabe ohne Titel',
	reference: (title: string, creator: string | null, year: string | null) =>
		[title, [creator, year].filter(Boolean).join(', ')].filter(Boolean).join(' – '),
	key: (key: string) => `Zitierschlüssel: ${key}`,
	kept: (value: string) => `Beibehalten: Ihr Eintrag („${value}“)`,
	replacesShared: 'Ersetzt den gemeinsamen Projektwert für dieses Dokument',
	titleLabel: 'Titel',
	wholeLabel: 'Literaturangabe',
	whole: 'Vollständig behalten, für Ihre Exporte',
	keptKey: (key: string) =>
		`Aus Ihrer Bibliothek übernommene Literaturangabe, Zitierschlüssel ${key}`,
	keptNoKey: 'Aus Ihrer Bibliothek übernommene Literaturangabe, ohne Zitierschlüssel',
	forget: 'Diese Literaturangabe vergessen',
	nothingNew: 'Nichts auszufüllen: Alle Felder sind bereits ausgefüllt.',
	severalTitle: (n: number) =>
		n === 1
			? '1 Dokument passt zu mehreren Literaturangaben'
			: `${n} Dokumente passen zu mehreren Literaturangaben`,
	severalLede:
		'Kalamu wählt nicht automatisch: Beschreiben Sie diese auf der jeweiligen Dokumentseite.',
	documentsAloneTitle: (n: number) =>
		n === 1 ? '1 Dokument ohne Literaturangabe' : `${n} Dokumente ohne Literaturangabe`,
	referencesAloneTitle: (n: number) =>
		n === 1 ? '1 Literaturangabe ohne Dokument' : `${n} Literaturangaben ohne Dokument`,
	setAsideTitle: (n: number) =>
		n === 1
			? '1 Eintrag konnte nicht gelesen werden'
			: `${n} Einträge konnten nicht gelesen werden`,
	entry: (place: number, line: number | null, key: string | null, reason: string) =>
		`Eintrag ${place}${line != null ? `, Zeile ${line}` : ''}${key ? ` (${key})` : ''}: ${reason}`,
	reasons: {
		not_an_item: 'keine Literaturangabe',
		empty: 'weder Titel noch Name',
		field: (field: string) => `das Feld „${field}“ ist nicht lesbar`,
		unclosed: 'geschweifte Klammer oder Anführungszeichen nicht geschlossen',
		unreadable: 'ab einer bestimmten Stelle nicht lesbar'
	},
	fill: (n: number) => (n === 1 ? '1 Beschreibung füllen' : `${n} Beschreibungen füllen`),
	filled: (n: number) => (n === 1 ? '1 Beschreibung gefüllt.' : `${n} Beschreibungen gefüllt.`),
	filledNone: 'Es gab nichts mehr auszufüllen.',
	undoLede:
		'„Rückgängig“ entfernt das eben Eingetragene, außer was Sie seitdem geändert haben. Sobald dieses Fenster geschlossen ist, bearbeiten Sie Beschreibungen auf der jeweiligen Dokumentseite.',
	undo: 'Rückgängig',
	undone: (n: number) =>
		n === 1
			? '1 Beschreibung in den vorherigen Zustand zurückgesetzt.'
			: `${n} Beschreibungen in den vorherigen Zustand zurückgesetzt.`,
	cancel: 'Abbrechen',
	close: 'Schließen'
};

/** Ein als einzelne Datei gespeichertes Projekt, zum Öffnen auf einem anderen Computer oder zur Weitergabe. */
export const projectFile: Messages['projectFile'] = {
	save: 'In eine Datei speichern…',
	title: 'Dieses Projekt in eine Datei speichern',
	lede: 'Eine einzige Datei mit diesem Projekt – zum Öffnen auf einem anderen Computer, zur Weitergabe an Kolleginnen und Kollegen oder zur sicheren Aufbewahrung.',
	reading: 'Prüfe, was die Datei enthalten wird…',
	inFile: 'In der Datei',
	documents: (documents: number, jobs: number) =>
		`${documents === 1 ? '1 Dokument' : `${documents} Dokumente`} und was ${
			jobs === 1 ? '1 Auftrag' : `${jobs} Aufträge`
		} daraus gelesen ${jobs === 1 ? 'hat' : 'haben'}`,
	yourWork:
		'Ihre Korrekturen und als geprüft markierten Stellen, die Sammlungen, Etiketten und Beschreibungen sowie das Wörterbuch',
	never:
		'Niemals in der Datei: Ihre API-Schlüssel, Ihre Einstellungen oder Daten aus anderen Projekten.',
	originals: 'Originaldateien einschließen (Scans, Aufnahmen)',
	originalsHint: (files: number, size: string) =>
		`${files === 1 ? '1 Datei' : `${files} Dateien`}, ${size}. Ohne sie enthält die Datei den Text und Ihre Arbeit daran; die Seiten und Aufnahmen bleiben auf diesem Computer.`,
	noOriginals: 'Dieses Projekt hat keine Originaldateien auf diesem Computer.',
	originalsMissing: (n: number) =>
		n === 1
			? '1 Originaldatei wird auf diesem Computer nicht mehr gefunden und wird ausgelassen.'
			: `${n} Originaldateien werden auf diesem Computer nicht mehr gefunden und werden ausgelassen.`,
	size: (size: string) => `Die Datei wird ${size} groß sein.`,
	bytes: (bytes: number) =>
		bytes < 1e6
			? 'weniger als 1\u00A0MB'
			: bytes < 1e9
				? `etwa ${Math.round(bytes / 1e6)}\u00A0MB`
				: `etwa ${(bytes / 1e9).toFixed(1).replace('.', ',')}\u00A0GB`,
	saveButton: 'Speichern…',
	cancel: 'Abbrechen',
	close: 'Schließen',
	saving: 'Projekt wird gespeichert…',
	leftOut: (n: number) =>
		n === 1
			? '1 Originaldatei wurde ausgelassen: Sie wurde nicht gefunden oder seit dem Lesen geändert.'
			: `${n} Originaldateien wurden ausgelassen: Sie wurden nicht gefunden oder seit dem Lesen geändert.`,
	show: {
		windows: 'Im Datei-Explorer anzeigen',
		macos: 'Im Finder anzeigen',
		linux: 'Im Dateimanager anzeigen'
	},
	fileType: 'Kalamu-Projekt',
	open: 'Projektdatei öffnen…',
	opening: 'Projektdatei wird geöffnet…',
	opened: (name: string, documents: number, jobs: number) =>
		`„${name}“ ist geöffnet, mit ${documents === 1 ? '1 Dokument' : `${documents} Dokumenten`} und ${
			jobs === 1 ? '1 Auftrag' : `${jobs} Aufträgen`
		}. Es ist ein neues Projekt neben Ihren anderen; an diesen wurde nichts geändert.`,
	openedWithout:
		'Die Originaldateien wurden nicht darin gespeichert: Der Text, Ihre Korrekturen und die Exporte sind vollständig vorhanden. Die Seiten und Aufnahmen erscheinen, sobald ihre Dateien auf diesem Computer gefunden werden („Dateien finden…“ auf der Projektseite) oder sobald das Projekt erneut mit seinen Originaldateien gespeichert wird.',
	openedPreparations: (n: number, kept: number) =>
		`${
			n === 1
				? 'Die Ausrichtung oder der Zuschnitt von 1 fotografierten Seite wurde mit übernommen'
				: `Die Ausrichtung oder der Zuschnitt von ${n} fotografierten Seiten wurde mit übernommen`
		}, für die nächsten Aufträge damit.${
			kept === 0
				? ''
				: kept === 1
					? ' Auf diesem Computer war 1 dieser Seiten bereits auf eigene Weise vorbereitet: Sie wurde unverändert behalten.'
					: ` Auf diesem Computer waren ${kept} dieser Seiten bereits auf eigene Weise vorbereitet: Sie wurden unverändert behalten.`
		}`,
	missingTexts: (n: number) =>
		n === 1
			? 'Ein korrigierter Text, den ein Auftrag gelesen hat, fehlte in der Datei: Der Auftrag und seine Ergebnisse sind da, ohne den gelesenen Text.'
			: `${n} korrigierte Texte, die Aufträge gelesen haben, fehlten in der Datei: Die Aufträge und ihre Ergebnisse sind da, ohne die gelesenen Texte.`,
	missingText: (what: string, jobs: string) => `${what}, gelesen von ${jobs}`,
	check: 'Projektdatei prüfen…',
	checkTitle: 'Projektdatei prüfen',
	checkLede:
		'Kalamu liest die Datei und prüft, ob alles darin unversehrt ist. Sie wird nicht als Projekt geöffnet und es wird nichts geändert.',
	checking: 'Datei wird geprüft…',
	verdict: {
		whole: 'Diese Datei ist vollständig: Alles darin lässt sich öffnen.',
		incomplete: 'Diese Datei lässt sich öffnen, es fehlen aber einige Texte.',
		damaged:
			'Diese Datei ist beschädigt: Teile davon stimmen nicht mehr mit dem Gespeicherten überein, weshalb sie nicht geöffnet werden kann. Bitten Sie erneut um die Datei oder speichern Sie sie noch einmal.'
	},
	checkedFile: (name: string, date: string, version: string) =>
		`„${name}“, gespeichert am ${date} mit Kalamu ${version}.`,
	textsWhole: (n: number) =>
		n === 1
			? 'Der korrigierte Text, den die Aufträge gelesen haben, ist unversehrt enthalten.'
			: `Die ${n} korrigierten Texte, die die Aufträge gelesen haben, sind unversehrt enthalten.`,
	checkMissingTexts: (n: number) =>
		n === 1
			? 'Ein korrigierter Text, den ein Auftrag gelesen hat, fehlt in der Datei: Beim Öffnen werden der Auftrag und seine Ergebnisse übernommen, ohne den gelesenen Text.'
			: `${n} korrigierte Texte, die Aufträge gelesen haben, fehlen in der Datei: Beim Öffnen werden die Aufträge und ihre Ergebnisse übernommen, ohne die gelesenen Texte.`,
	damagedParts: (n: number): string =>
		n === 1
			? 'Dieser Teil stimmt nicht mehr mit dem Gespeicherten überein:'
			: 'Diese Teile stimmen nicht mehr mit dem Gespeicherten überein:',
	originalsIn: (n: number) =>
		n === 1
			? '1 Originaldatei ist unversehrt enthalten.'
			: `${n} Originaldateien sind unversehrt enthalten.`,
	originalsNotChosen:
		'Sie wurde ohne die Originaldateien (Scans, Aufnahmen) gespeichert: Der Text und Ihre Arbeit daran sind vollständig enthalten.',
	originalsNotCarried: (n: number) =>
		n === 1
			? '1 Originaldatei konnte nicht aufgenommen werden: Sie wurde nicht gefunden oder seit dem Lesen geändert.'
			: `${n} Originaldateien konnten nicht aufgenommen werden: Sie wurden nicht gefunden oder seit dem Lesen geändert.`,
	toFind: (n: number, missing: string) =>
		n === 1
			? `Auf einem anderen Computer wird dieses Dokument als „${missing}“ angezeigt, bis seine Datei wiedergefunden wird:`
			: `Auf einem anderen Computer werden diese ${n} Dokumente als „${missing}“ angezeigt, bis ihre Dateien wiedergefunden werden:`,
	renamed: (n: number) =>
		n === 1
			? 'Beim Öffnen auf diesem Computer erhielte 1 Originaldatei einen anderen Namen, weil dieses System den ursprünglichen Namen nicht zulässt oder bereits eine andere Datei so heißt:'
			: `Beim Öffnen auf diesem Computer erhielten ${n} Originaldateien einen anderen Namen, weil dieses System ihre ursprünglichen Namen nicht zulässt oder bereits andere Dateien so heißen:`,
	renamedFile: (documents: string, from: string, to: string) =>
		`${documents ? `${documents}: ` : ''}${from} wird zu ${to}`,
	savedChecked: (path: string) =>
		`Das Projekt ist unter ${path} gespeichert und geprüft: Alles darin lässt sich öffnen.`
};

/** Fehlende Originaldateien eines Projekts in einem Ordner anhand ihres Inhalts wiederfinden (#213). */
export const originals: Messages['originals'] = {
	notice: (n: number) =>
		n === 1
			? '1 Datei fehlt: Ergebnisse bleiben erhalten, Seiten können nicht angezeigt oder erneut gelesen werden.'
			: `${n} Dateien fehlen: Ergebnisse bleiben erhalten, Seiten können nicht angezeigt oder erneut gelesen werden.`,
	find: 'Dateien finden…',
	title: 'Fehlende Dateien finden',
	lede: 'Wählen Sie einen Ordner: Kalamu sucht darin und in seinen Unterordnern nach Dateien mit exakt demselben Inhalt wie die fehlenden, unabhängig vom Dateinamen. Nichts wird verschoben, kopiert oder geändert.',
	choose: 'Ordner wählen…',
	another: 'Anderen Ordner wählen…',
	looking: (n: number) =>
		n === 1 ? 'Suche… 1 Datei untersucht' : `Suche… ${n} Dateien untersucht`,
	stop: 'Stoppen',
	looked: (folder: string, n: number) =>
		`In ${folder}: ${n === 1 ? '1 Datei' : `${n} Dateien`} untersucht.`,
	stopped: 'Sie haben die Suche gestoppt: Hier ist, was bis dahin gefunden wurde.',
	cutShort:
		'Der Ordner enthält zu viele Dateien oder zu tief verschachtelte Unterordner, um ihn auf einmal zu durchsuchen: Einige wurden nicht untersucht. Wählen Sie einen Ordner näher bei den Dateien.',
	found: (n: number) => (n === 1 ? 'Gefunden: 1 Datei' : `Gefunden: ${n} Dateien`),
	foundAt: (documents: string, path: string) => `${documents}: ${path}`,
	different: 'Gleicher Name, anderer Inhalt: nicht verwendet',
	differentHint:
		'Diese Dateien tragen den Namen einer fehlenden Datei, ihr Inhalt stimmt jedoch nicht überein, weshalb Kalamu sie nicht verwendet.',
	missing: (n: number) =>
		n === 1 ? 'Weiterhin fehlend: 1 Datei' : `Weiterhin fehlend: ${n} Dateien`,
	none: 'Keine der fehlenden Dateien befindet sich in diesem Ordner.',
	use: (n: number) => (n === 1 ? 'Diese Datei verwenden' : `Diese ${n} Dateien verwenden`),
	used: (n: number) =>
		n === 1
			? '1 Dokument verwendet die gefundene Datei: Die Seiten werden wieder angezeigt.'
			: `${n} Dokumente verwenden die gefundenen Dateien: Die Seiten werden wieder angezeigt.`,
	close: 'Schließen'
};
