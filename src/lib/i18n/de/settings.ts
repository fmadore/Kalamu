// The German interface: Settings: spending, the job database, its second place and storage.
// Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

const speechCpu = (missing: string) =>
	`Diesem Prozessor fehlt ${missing}, was für die Offline-Transkription benötigt wird. Verwenden Sie stattdessen ein Cloud-Modell.`;

export const settings: Messages['settings'] = {
	title: 'Einstellungen',
	lede: 'Schlüssel, Offline-Modelle, Ollama und andere Server, Verarbeitung, Darstellung und Sprache, Speicher, Ausgaben.',
	tabsLabel: 'Bereiche der Einstellungen',
	tabs: {
		keys: 'API-Schlüssel',
		offline: 'Offline-Modelle',
		servers: 'Ollama und andere Server',
		general: 'Allgemein',
		storage: 'Speicher',
		spending: 'Ausgaben',
		about: 'Über Kalamu'
	},
	searchLabel: 'Einstellung suchen',
	searchPlaceholder: 'Einstellung suchen…',
	searchClear: 'Suche leeren',
	searchResults: 'Passende Einstellungen',
	searchNoMatch: 'Keine passende Einstellung.',
	searchCount: (n: number) => (n === 1 ? '1 passende Einstellung' : `${n} passende Einstellungen`),
	searchKeywords: {
		keys: 'api schlüssel token zugangsdaten schlüsselbund anbieter cloud online',
		rateLimit: 'ratengrenze anfragen pro minute limit kontingent verlangsamen api',
		offline: 'offline lokal privat vertraulich herunterladen modell auf diesem computer',
		graphics: 'gpu grafikkarte grafikprozessor cuda vulkan metal hardwarebeschleunigung',
		ollama:
			'ollama lokaler server universität einrichtung selbstgehostet openai ssh tunnel adresse',
		addServer: 'server hinzufügen verbinden ollama openai kompatibel endpunkt',
		theme: 'darstellung dunkelmodus hellmodus design farbschema system',
		language: 'sprache benutzeroberfläche deutsch englisch französisch übersetzung',
		interfaceSize:
			'oberflächengröße textgröße schriftgröße zoom skalierung größer kleiner barrierefreiheit',
		readingSize: 'lesegröße textgröße schriftgröße prüfung transkription größer kleiner',
		concurrency: 'verarbeitung parallel gleichzeitig seiten pro aufruf geschwindigkeit',
		catalog: 'modellliste katalog aktualisieren preise start',
		commandLine: 'cli kalamu-cli befehlszeile terminal shell path automatisierung skript',
		storage: 'speicher speicherplatz datenordner dateien größe hörkopien audio cache',
		moveData: 'datenordner verschieben ordner wechseln externe festplatte verschlüsselt',
		storedAnswers:
			'gespeicherte antworten cache ungenutzte ergebnisse löschen datenbank bereinigen platz',
		safetyCopies: 'backup backups sicherungskopie sicherungskopien wiederherstellen datenbank',
		secondPlace:
			'backup zweiter ort synchronisieren cloud onedrive google drive icloud dropbox proton drive usb importieren wiederherstellen',
		currency: 'währung geld euro eur usd dollar pfund gbp cad chf aud wechselkurs',
		defaultCeiling: 'budget obergrenze limit grenze auftrag stoppen kosten ausgaben usd eur',
		monthCeiling:
			'budget monatsbudget obergrenze monatliche obergrenze limit monat ausgaben usd eur',
		pastEstimate: 'pausieren schätzung überschreitung kosten budget grenze',
		spendingReport:
			'ausgaben kosten verlauf übersicht bericht exportieren excel csv tabelle rechnung budget',
		about: 'über version aktualisierung update zitation doi lizenz datenschutz danksagung handbuch',
		diagnostics: 'diagnose protokolle logs fehlerbericht absturz problembehandlung zip problem',
		support: 'unterstützen entwicklung spende kaffee finanzierung'
	},
	welcomeTitle: 'Willkommen bei Kalamu',
	welcomeLede:
		'Wählen Sie Ihr Material, um zu sehen, welche Modelle es lesen können, wohin Ihre Daten gehen und was es kostet.',
	welcomeOffline: 'Modell auf diesem Computer verwenden',
	welcomeOfflineHint:
		'Kostenlos, ohne Konto. Nichts verlässt Ihren Computer. Das Modell wird einmalig heruntergeladen; es arbeitet langsamer als ein Online-Modell.',
	welcomeKey: 'Schlüssel eines Online-Anbieters hinzufügen',
	welcomeKeyHint:
		'Schneller und oft genauer. Sie legen ein Konto beim Anbieter an, der nach Nutzung abrechnet, und Ihre Dateien werden an ihn gesendet.',
	welcomeGuide: 'Neu bei diesen Werkzeugen? Das Handbuch erklärt jeden Schritt.',
	welcome: {
		startWith: 'Womit beginnen Sie?',
		intents: {
			recording: 'Aufnahme',
			scan: 'Scan oder Foto',
			text: 'Vorhandener Text',
			youtube: 'YouTube-Link'
		},
		formats: {
			recording: 'Audio- oder Videodateien auf diesem Computer: MP3, M4A, WAV, MP4…',
			scan: 'Gedruckte oder handgeschriebene Seiten: PDF, JPEG, PNG, TIFF…',
			text: 'Texte zum Analysieren, Korrigieren oder Übersetzen: TXT, Word, LibreOffice, RTF, EPUB, HTML, Markdown, CSV oder PDFs mit Textschicht.',
			youtube:
				'Öffentliche YouTube-Links (watch, youtu.be, Shorts, Live). Playlists und Kanäle werden nicht unterstützt.'
		},
		localTitle: 'Auf diesem Computer',
		onlineTitle: 'Online-Anbieter',
		filesLabel: 'Ziel',
		costLabel: 'Kosten',
		caveatLabel: 'Abwägung',
		localDestination: 'Ihre Dateien bleiben auf diesem Computer.',
		localCost: 'Kostenlos. Laden Sie das Modell einmalig herunter, um offline zu arbeiten.',
		localCaveats: {
			recording: 'Die Sprecherzuordnung erfordert einen zusätzlichen Download.',
			scan: 'Verwenden Sie Tesseract für sauberen Druck und ein OCR-Modell für beschädigte Seiten.',
			text: 'Die Geschwindigkeit hängt von Prozessor und verfügbarem Arbeitsspeicher ab.'
		},
		localUnavailableYoutube:
			'Kein Offline-Modell liest YouTube-Links, und Kalamu lädt keine YouTube-Videos herunter.',
		localYoutubeHint:
			'Wenn Sie bereits eine Audio- oder Videodatei auf diesem Computer haben, transkribieren Sie sie offline unter Aufnahme.',
		switchToRecording: 'Zu Aufnahme wechseln',
		onlineProviders: (names: string, count: number) =>
			count === 1 ? `Kompatibler Anbieter: ${names}` : `Kompatible Anbieter: ${names}`,
		onlineDestination: 'Ihre Dateien gehen direkt an den gewählten Anbieter.',
		onlineCost:
			'Abrechnung nach Nutzung. Vor dem Senden können Sie eine Ausgabenobergrenze festlegen.',
		onlineCaveats: {
			recording: 'Prüfen Sie die Unterstützung für Ihre Sprache und die Sprecherzuordnung.',
			scan: 'Testen Sie wenige Seiten, um zu prüfen, wie gut das Modell Handschrift liest.',
			text: 'Die maximale Textlänge hängt vom Modell ab.'
		},
		onlineDestinationYoutube:
			'Beim Hinzufügen eines Links fragt Kalamu YouTube nach dem Titel. Beim Start liest Google das öffentliche Video.',
		onlineCostYoutube:
			'Google rechnet nach Videolänge ab. Die Kosten erscheinen während des laufenden Auftrags.',
		onlineCaveatYoutube: 'Das Modell wertet Ton und Bild gemeinsam aus.',
		openSettings: 'Direkt zu den Einstellungen',
		collapsedNote: 'Noch kein Modell oder API-Schlüssel eingerichtet.',
		showWelcome: 'Einrichtungsoptionen anzeigen'
	},
	aboutGuide:
		'Schritt für Schritt, von der Installation von Kalamu bis zum Export geprüfter Ergebnisse.',
	aboutCite:
		'Um Kalamu in einer Publikation zu zitieren, geben Sie die obige Version und seine DOI an:',
	keysTitle: 'API-Schlüssel',
	keysHint: (keychain: string) =>
		`Schlüssel werden in ${keychain} gespeichert und ausschließlich an den jeweiligen Anbieter gesendet. Dateien gehen direkt von diesem Computer an den gewählten Anbieter.`,
	keySaved: 'Gespeichert',
	keyMissing: 'Kein Schlüssel',
	keyPlaceholder: 'Schlüssel einfügen',
	addKey: 'Schlüssel hinzufügen',
	save: 'Speichern',
	test: 'Testen',
	changeKey: 'Ändern',
	remove: 'Entfernen',
	removeKeyAsk: (provider: string, keychain: string) =>
		`Den Schlüssel für ${provider} entfernen? Der in ${keychain} gespeicherte Schlüssel wird gelöscht. Um ${provider} wieder zu nutzen, müssen Sie erneut einen Schlüssel einfügen.`,
	getKey: 'Schlüssel anfordern',
	testOk: (n: number) =>
		n === 1
			? 'Schlüssel funktioniert: 1 Modell verfügbar'
			: `Schlüssel funktioniert: ${n} Modelle verfügbar`,
	more: 'Weitere Optionen',
	perMinute: 'Anfragen pro Minute, höchstens',
	perMinuteNone: 'Kein Limit',
	perMinuteHint:
		'Für Konten, deren Tarif nur wenige Anfragen pro Minute erlaubt. Bleibt das Feld leer, sendet Kalamu so schnell, wie der Anbieter antwortet, und drosselt alle Aufträge automatisch, wenn der Anbieter darum bittet.',
	offlineTitle: 'Offline arbeiten',
	offlineIntro:
		'Jedes Modell unten läuft auf diesem Computer: Nichts wird gesendet, weder Schlüssel noch Konto sind nötig, und nach dem Herunterladen funktioniert es ohne Internetverbindung.',
	offlineSummary: (models: number, languages: number, size: string) => {
		const kept = [
			models === 0 ? '' : models === 1 ? '1 Modell' : `${models} Modelle`,
			languages === 0
				? ''
				: languages === 1
					? '1 Sprache für Tesseract'
					: `${languages} Sprachen für Tesseract`
		].filter(Boolean);
		return `Auf diesem Computer: ${kept.join(' und ')}, ${size}.`;
	},
	offlineNothing: 'Noch nichts heruntergeladen.',
	hardwareSummary: (ramGb: number, gpu: string) =>
		`Dieser Computer: ${ramGb}\u00A0GB Arbeitsspeicher · ${gpu}`,
	hardwareProcessorOnly: 'Nur Prozessor',
	hardwareGpuWithVram: (name: string, vramGb: number) => `${name} (${vramGb}\u00A0GB)`,
	usabilityGood: 'Komfortabel',
	usabilityTight: 'Langsam oder knapp',
	usabilityUnlikely: 'Zu groß',
	usabilityReasons: {
		fits_unified_memory: 'Passt problemlos in den gemeinsamen Speicher (Metal).',
		fits_graphics_memory: 'Passt problemlos in den Grafikspeicher.',
		fits_processor: 'Passt problemlos in den Arbeitsspeicher für den Prozessor.',
		partial_graphics_offload:
			'Überschreitet den Grafikspeicher: läuft teilweise auf dem Prozessor und ist daher langsamer.',
		processor_only: 'Kein Grafikprozessor aktiv: läuft auf dem Prozessor und ist daher langsamer.',
		tight_memory:
			'Passt mit wenig Spielraum in den Speicher: Schließen Sie während der Ausführung andere Programme.',
		not_enough_memory:
			'Überschreitet den Arbeitsspeicher dieses Computers: bricht voraussichtlich wegen Speichermangels ab oder stockt.',
		unknown_hardware: 'Der Arbeitsspeicher dieses Computers konnte nicht ermittelt werden.'
	},
	graphicsTitle: 'Grafikprozessor',
	ollamaTitle: 'Weitere Modelle mit Ollama',
	ollamaHint:
		'Die obigen Modelle wurden für Kalamu ausgewählt und vermessen. Für ein größeres oder anderes Modell betreibt Ollama viele weitere auf diesem Computer, während Ihre Dateien lokal bleiben: Fügen Sie es als Server hinzu. Kalamu prüft jedes dortige Modell mit drei kleinen Anfragen, bevor es angeboten wird; die Qualität beurteilen Sie selbst.',
	ollamaOpen: 'Ollama als Server hinzufügen',
	diarisationName: 'Sprecherzuordnung',
	engines: {
		whisper: {
			title: 'Transkription mit Whisper',
			hint: 'Langsamer als Cloud-Modelle. Large v3 Turbo eignet sich für die meisten Computer; laden Sie unten „Sprecherzuordnung“ herunter, um Sprecher offline zuzuordnen.',
			keywords: 'whisper audio sprache transkription aufnahme stimme interview lokal',
			cpu: speechCpu
		},
		cohere: {
			title: 'Transkription mit Cohere Transcribe 2',
			hint: 'Läuft auf dem Prozessor. In seinen vierzehn Sprachen ist es oft schneller und genauer als Whisper, akzeptiert aber keine Vokabelliste und übersetzt nicht ins Englische. Nano eignet sich für die meisten Computer.',
			noEngine:
				'Diese Kopie von Kalamu wurde ohne die Engine für Cohere Transcribe 2 erstellt: Die Installationspakete und die Store-Version enthalten sie.',
			keywords: 'cohere transcribe audio sprache transkription aufnahme interview',
			cpu: speechCpu
		},
		gigaam: {
			title: 'Transkription mit GigaAM Multilingual',
			hint: 'Läuft auf dem Prozessor. Es liest Kasachisch, Kirgisisch, Usbekisch, Tadschikisch und Turkmenisch, die Sprachen des Kaukasus sowie Russisch – dort, wo Whisper schwach ist oder versagt. Es akzeptiert keine Vokabelliste und übersetzt nicht ins Englische.',
			noEngine:
				'Diese Kopie von Kalamu wurde ohne die Engine für GigaAM erstellt: Die Installationspakete und die Store-Version enthalten sie.',
			keywords:
				'gigaam audio sprache transkription aufnahme interview zentralasien kaukasus kasachisch kirgisisch usbekisch tadschikisch turkmenisch aserbaidschanisch russisch',
			cpu: speechCpu
		},
		omnilingual: {
			title: 'Transkription mit Omnilingual ASR',
			hint: 'Läuft auf dem Prozessor. Von Meta für über 1.600 Sprachen entwickelt, liest es Mooré, Dioula, Fon, Fulfulde, Hausa, Yoruba, Wolof, Swahili und viele weitere afrikanische Sprachen, die Whisper kaum beherrscht. Es setzt weder Satzzeichen noch Großbuchstaben und unterstützt weder Vokabellisten noch Übersetzung ins Englische: Der Text ist ein Entwurf zur Nachbearbeitung.',
			keywords:
				'omnilingual meta audio sprache transkription aufnahme interview afrikanische sprachen westafrika mooré dioula fon fulfulde hausa yoruba wolof swahili bambara ewe',
			cpu: speechCpu
		},
		diarisation: {
			title: 'Sprecherzuordnung',
			hint: 'Zwei kleine Modelle, pyannote-segmentation-3.0 und WeSpeaker ResNet34-LM, die zusammen mit jedem der obigen Transkriptionsmodelle kennzeichnen, wer wann spricht. Sie laufen auf dem Prozessor.',
			keywords:
				'sprecher sprecherzuordnung sprechererkennung diarisation interview wer spricht pyannote'
		},
		tesseract: {
			title: 'Textextraktion mit Tesseract',
			keywords: 'tesseract ocr druck scan pdf sprachdaten textextraktion'
		},
		ocr: {
			title: 'Textextraktion mit OCR-Modellen',
			hint: 'Kleine Bild-Sprachmodelle, die auf das Lesen von Seiten trainiert sind. Sie lesen verblassten Druck, alte Zeitungen in Spalten, Tabellen und gemischte Layouts weitaus besser als Tesseract, sind aber deutlich langsamer: von einigen Dutzend Sekunden bis über eine Minute pro Seite auf dem Prozessor, auf einem Grafikprozessor mehrfach schneller. Wie jedes Sprachmodell können sie Text erfinden, der nicht auf der Seite steht; vergleichen Sie zweifelhafte Seiten mit Tesseract oder einem Cloud-Modell.',
			noEngine:
				'Diese Kopie von Kalamu wurde ohne die Engine für OCR-Modelle erstellt: Die Installationspakete und die Store-Version enthalten sie.',
			cpu: (missing: string) =>
				`Diesem Prozessor fehlt ${missing}, was für Offline-OCR-Modelle benötigt wird. Verwenden Sie stattdessen Tesseract oder ein Cloud-Modell.`,
			keywords: 'ocr htr vision scan handschrift zeitung spalten tabellen textextraktion'
		},
		language: {
			title: 'Analysen mit Sprachmodellen',
			hint: 'Ausgewählte Sprachmodelle (Gemma 4, Qwen 4 und Sunflower 9B unter Apache 2.0, AfriqueQwen 8B unter CC BY 4.0 sowie Mistral 5 Nano unter der Mistral 5 Ecosystem Open-Weight License) für Analysen, Inhaltsverzeichnisse, Korrekturen und Übersetzungen. Das Modell bleibt während eines Auftrags im Speicher geladen und wird bei Leerlauf wieder entladen. Selbst die größeren Stufen sind schwächer als führende Cloud-Modelle; prüfen Sie daher eine Stichprobe. Sie lesen Texte bis etwa 11.000 Wörter und fotografierte Seiten (Sunflower 9B und AfriqueQwen 8B lesen nur Text); für die Analyse eines PDFs extrahieren Sie zunächst dessen Text.',
			noEngine:
				'Diese Kopie von Kalamu wurde ohne die Engine für Offline-Sprachmodelle erstellt: Die Installationspakete und die Store-Version enthalten sie.',
			cpu: (missing: string) =>
				`Diesem Prozessor fehlt ${missing}, was für Offline-Sprachmodelle benötigt wird. Verwenden Sie stattdessen ein Cloud-Modell.`,
			keywords:
				'llm sprachmodell analyse inhaltsverzeichnis korrektur übersetzung afrikanische sprachen gemma qwen sunflower sunbird afriqueqwen mistral nemochonk lokale ki'
		},
		decision: {
			title: 'Schnellentscheidungen',
			hint: 'Beantwortet die geschlossenen Fragen einer Schnellentscheidung mit Wahrscheinlichkeiten auf diesem Computer: Nichts wird nach außen gesendet. Liquid AIs d1-2B (Texte, Bilder und PDF-Seiten) und d1-Omni-2B (zusätzlich Audio) eignen sich für Computer mit 8\u00A0GB Speicher; NVIDIAs Nemotron 3.5 Decision 8B (nur Text, freizügige Lizenz OpenMDW-1.1) ist viermal so groß und eignet sich ab 16\u00A0GB. Jedes liest bis zu etwa 4.000 Wörter am Stück, läuft auf dem Prozessor oder mit Metal auf dem Mac und bleibt während eines Auftrags geladen.',
			noEngine:
				'Diese Kopie von Kalamu wurde ohne die Engine für das Offline-Entscheidungsmodell erstellt: Die Installationspakete und die Store-Version enthalten sie.',
			cpu: (missing: string) =>
				`Diesem Prozessor fehlt ${missing}, was für das Offline-Entscheidungsmodell benötigt wird. Verwenden Sie stattdessen Gemini Decision 2.`,
			keywords:
				'schnellentscheidung sichtung triage klassifikation d1-2b liquid nemotron nvidia openmdw lizenz'
		},
		embedding: {
			title: 'Bedeutungssuche',
			hint: 'Ermöglicht der Projektsuche, Textstellen nach ihrer Bedeutung statt nur nach Wortlauten zu finden, und zeichnet die Karte der Dokumente. Sie arbeitet auch auf dem Prozessor rasch und benötigt im Betrieb weniger als ein Gigabyte freien Arbeitsspeicher.',
			noEngine:
				'Diese Kopie von Kalamu wurde ohne die Engine für die Offline-Bedeutungssuche erstellt: Die Installationspakete und die Store-Version enthalten sie.',
			cpu: (missing: string) =>
				`Diesem Prozessor fehlt ${missing}, was für die Offline-Bedeutungssuche benötigt wird. Wählen Sie stattdessen ein Cloud-Modell.`,
			keywords: 'bedeutungssuche semantische suche embeddings vektor karte embeddinggemma'
		}
	},
	tesseractHint: (version: string) =>
		`Tesseract ${version}, in Kalamu integriert, ist für sauberen Druck gedacht: Handschrift, verblasste oder beschädigte Seiten sowie komplexe Layouts liest ein Cloud-Modell besser. Es benötigt etwa eine bis mehrere Sekunden pro Seite. Die Sprache wird nicht automatisch erkannt: Laden Sie jede gewünschte Sprache herunter und wählen Sie sie dann in Neuer Auftrag aus.`,
	latinScript: (languages: string) =>
		`Sprachen in lateinischer Schrift ohne eigenes Modell: ${languages}`,
	noLanguageData: 'Noch keine Sprache heruntergeladen.',
	goodFor: 'Geeignet für:',
	licence: 'Lizenz:',
	languageDataNotes: {
		'he-x-oldprint':
			'HeOCR R8b (Apache 2.0). Ältere Bücher und Zeitungen in hebräischer Quadratschrift werden damit besser gelesen als mit dem Standardmodell für Hebräisch; Scans und Fotos neuerer Seiten etwas schlechter. Es gibt keine Vokalzeichen aus und liest keine lateinischen Buchstaben.'
	},
	ocrSpeed: (seconds: number, graphics: boolean) =>
		`Auf diesem Computer${graphics ? ', mit Grafikprozessor' : ''}: etwa ${seconds}\u00A0s pro Seite, nach den zuletzt gelesenen Seiten.`,
	ocrGraphics: (name: string) =>
		`Whisper, OCR- und Sprachmodelle auf dem Grafikprozessor ausführen (${name})`,
	ocrGraphicsHint:
		'Meist mehrfach schneller als der Prozessor – für Whisper, OCR-Modelle und Sprachmodelle gleichermaßen. Schlägt eine Seite oder Aufnahme dort fehl, wiederholt Kalamu sie auf dem Prozessor und bleibt bis zum Neustart beim Prozessor. Schalten Sie dies aus, um den Grafikprozessor für andere Programme freizuhalten.',
	graphicsDevice: 'Verwendeter Grafikprozessor',
	graphicsDeviceAuto: (name: string) => `Von Kalamu gewählt (${name})`,
	graphicsDeviceHint:
		'Kalamu bevorzugt eine dedizierte Grafikkarte vor einer integrierten Grafik und unter mehreren Karten die mit dem größten Speicher; wählen Sie eine andere, um diese freizuhalten oder wenn eine andere schneller ist. Die Änderung gilt ab der nächsten Seite, Aufnahme oder Anfrage. Wird die gewählte Karte nicht mehr gefunden, kehrt Kalamu zur eigenen Auswahl zurück.',
	ocrNotTimed: 'Auf diesem Computer noch nicht gemessen: Die ersten gelesenen Seiten zeigen es.',
	llmLicence: (name: string) =>
		`Keine freie Lizenz (Mistral 5 Nano): Mistral veröffentlicht es unter der ${name}. Jede Person darf es für Forschung, Lehre oder sonstige Arbeit nutzen, außer dass für Model-as-a-Service-Angebote oder Organisationen (einschließlich verbundener Unternehmen) mit einem Gesamtumsatz von über 1 Milliarde US-Dollar in einem beliebigen 12-Monats-Zeitraum eine kommerzielle Lizenz von Mistral erforderlich ist. Kalamu verteilt das Modell nicht: Es wird unter dieser Lizenz von Hugging Face (ggml-org) heruntergeladen. Gemma 4 und Qwen 4 stehen unter Apache 2.0, AfriqueQwen 8B unter CC BY 4.0.`,
	addLanguageModel: 'Weitere Sprachmodelle (für Computer mit mehr Arbeitsspeicher)',
	findLanguageModel: 'Größeres Sprachmodell wählen',
	noLanguageModelFound: 'Kein passendes Sprachmodell.',
	memoryTier: (gb: number) => `Empfohlen ab ${gb}\u00A0GB Arbeitsspeicher`,
	confirmLargeModel: (name: string, needGb: number, hasGb: number) =>
		`${name} wird ab ${needGb}\u00A0GB Arbeitsspeicher empfohlen; dieser Computer verfügt über ${hasGb}\u00A0GB. Es wird voraussichtlich wegen Speichermangels abbrechen oder stocken. Trotzdem herunterladen?`,
	downloadAnyway: 'Trotzdem herunterladen',
	cancel: 'Abbrechen',
	embeddingName: 'EmbeddingGemma 2',
	embeddingDescription:
		'Googles Modell, das bedeutungsgleiche Texte in mehr als hundert Sprachen nahe beieinander abbildet. Fügen Sie unten den multimodalen Projektor hinzu, um auch Bilder, Audio und Video im selben Raum zu verorten.',
	embeddingMediaName: 'EmbeddingGemma 2 – Bilder, Audio & Video',
	embeddingMediaDescription:
		'Optionale Bild- und Audio-Encoder für EmbeddingGemma 2 (erfordert EmbeddingGemma 2 oben). Bettet Bilder, Aufnahmen und Videobilder auf diesem Computer in denselben Vektorraum wie Text ein; benötigt im Betrieb etwa 1,5\u00A0GB freien Arbeitsspeicher.',
	decisionLicence: (name: string) =>
		`Keine freie Lizenz (d1-2B und d1-Omni-2B): Liquid AI veröffentlicht sie unter der ${name}. Jede Person darf sie für Forschung, Lehre oder sonstige nichtkommerzielle Arbeit nutzen. Kommerzielle Nutzung ist nur Personen und Organisationen (einschließlich verbundener Unternehmen) mit einem Jahresumsatz unter 10 Millionen US-Dollar erlaubt; für gemeinnützige Organisationen gilt diese Grenze bei nichtkommerzieller Nutzung oder Forschung nicht. Kalamu verteilt die Modelle nicht: Sie werden unter dieser Lizenz aus Liquid AIs eigenen Repositories heruntergeladen. Nemotron 3.5 Decision 8B steht unter NVIDIAs freizügiger Lizenz OpenMDW-1.1.`,
	decisionLicenceLink: 'Lizenz lesen',
	addLanguageData: 'Sprache für Tesseract herunterladen',
	askedByNewJob: 'Neuer Auftrag benötigt diese Sprache. Laden Sie sie hier herunter.',
	findLanguageData: 'Sprache nach Namen suchen',
	oneDownload: 'Ein Download zur Zeit: Der nächste kann starten, sobald dieser abgeschlossen ist.',
	modelInstalled: 'Heruntergeladen',
	modelMissing: 'Nicht heruntergeladen',
	modelDownloading: (pct: number) => `Wird heruntergeladen… ${pct}\u00A0%`,
	modelStarting: 'Download wird gestartet…',
	modelStopped: (pct: number) => `Bei ${pct}\u00A0% angehalten`,
	modelKept: (size: string) =>
		`Die bereits heruntergeladenen ${size} bleiben erhalten: Der Download wird dort fortgesetzt.`,
	continueDownload: 'Download fortsetzen',
	discardDownload: 'Verwerfen',
	modelInUse: 'Von einem Auftrag verwendet',
	download: 'Herunterladen',
	cancelDownload: 'Abbrechen',
	removeModel: 'Entfernen',
	size: (bytes: number) =>
		bytes >= 1e9
			? `${new Intl.NumberFormat('de', { maximumFractionDigits: 1, minimumFractionDigits: 1 }).format(bytes / 1e9)}\u00A0GB`
			: bytes > 0 && bytes < 5e5
				? 'weniger als 1\u00A0MB'
				: `${Math.round(bytes / 1e6)}\u00A0MB`,
	jobsTitle: 'Verarbeitung',
	concurrency: 'Gleichzeitig gesendete Seiten',
	concurrencyHint:
		'Wirkt beim nächsten Öffnen von Kalamu. Wenn ein Anbieter Kalamu zum Verlangsamen auffordert, drosseln alle Aufträge selbstständig; ein Minutenlimit pro Anbieter lässt sich unter API-Schlüssel festlegen.',
	catalogTitle: 'Modelle',
	catalogUpdated: (date: string) => `Modellliste vom ${date}`,
	catalogRefresh: 'Auf aktualisierte Modellliste prüfen',
	catalogAuto: 'Beim Start prüfen',
	catalogRefused:
		'Die neueste Modellliste aus dem Repository von Kalamu hat die Prüfungen nicht bestanden und wird daher nicht verwendet. Kalamu behält die obige Liste bei.',
	catalogNote:
		'Die Preise gelten in US-Dollar gemäß den veröffentlichten Preislisten der Anbieter am obigen Datum. Da sich Preise ändern, zeigt Kalamu nur Schätzungen. Ein als „Vorschau“ gekennzeichnetes Modell kann geändert oder eingestellt werden.',
	appearanceTitle: 'Darstellung und Sprache',
	theme: 'Erscheinungsbild',
	themeSystem: 'Wie im System',
	themeLight: 'Hell',
	themeDark: 'Dunkel',
	language: 'Sprache der Oberfläche',
	languageSystem: 'Wie im System',
	languageHint:
		'Prompts, Antworten der Modelle und von Kalamu erzeugte Dateien behalten ihre eigene Sprache: Wählen Sie die Sprache der Antworten in Neuer Auftrag.',
	aboutTitle: 'Über Kalamu',
	version: (v: string) => `Version ${v}`,
	dataFolder: 'Datenordner',
	credits:
		'Kalamu nutzt {ffmpeg} unter der LGPL v2.1 (sein {source} wird mit jeder Version veröffentlicht), {opus} (BSD), {whisper} (MIT), {transcribe} (MIT), {rten} (MIT), {tesseract} (Apache 2.0), {leptonica} (BSD), {hayro} (MIT) und {llama} (MIT). Die vollständigen Lizenzen liegen im Lizenzordner, der mit der Anwendung installiert wird. Jedes heruntergeladene Modell unterliegt seiner eigenen Lizenz, die daneben unter Offline-Modelle genannt wird.',
	creditNames: {
		ffmpeg: 'FFmpeg',
		source: 'Quellcode',
		opus: 'Opus',
		whisper: 'whisper.cpp',
		transcribe: 'transcribe.cpp',
		rten: 'RTen',
		tesseract: 'Tesseract',
		leptonica: 'Leptonica',
		hayro: 'hayro',
		llama: 'llama.cpp'
	},
	privacy:
		'An den Entwickler wird nichts gesendet: weder Dateien noch Schlüssel, Ergebnisse oder Nutzungsdaten. KI-Ausgaben können flüssig, aber fehlerhaft sein; prüfen Sie eine Stichprobe an der Quelle.',
	newerRelease: (version: string) => `Kalamu ${version} ist verfügbar.`,
	releasePage: 'Neuerungen und Download',
	hideRelease: 'Bis zur nächsten Version ausblenden',
	storageTitle: 'Gespeicherte Antworten',
	storageHint:
		'Kalamu bewahrt jede Antwort eines Modells auf, sodass eine erneute Anfrage desselben Inhalts nichts kostet. Beim Bereinigen werden Antworten gelöscht, die zu keinem Auftrag mehr gehören, um Speicherplatz freizugeben: Antworten gelöschter Aufträge sowie Antworten, die Ihre Projekte außerhalb eines Auftrags angefordert haben (eine Synthese, eine Interviewvorbereitung, eine Antwort aus gefundenen Textstellen). Eine erneute Anfrage würde dann wieder kosten.',
	clearUnused: 'Ungenutzte Ergebnisse löschen',
	clearUnusedBusy: 'Verfügbar, sobald kein Auftrag läuft.',
	clearUnusedOk: 'Löschen',
	clearUnusedDone: (count: number, answers: string, size: string) =>
		count === 0
			? 'Keine ungenutzten Antworten zu löschen.'
			: `${answers} ${count === 1 ? 'Antwort' : 'Antworten'} gelöscht, ${size} freigegeben.`,
	setAside: (path: string) =>
		`Ihre Einstellungen konnten nicht gelesen werden; Kalamu ist daher mit den Standardwerten gestartet. Die alte Datei bleibt unter ${path} erhalten.`,
	clearUnusedNothing: 'Nichts zu löschen: Jede gespeicherte Antwort gehört zu einem Auftrag.',
	clearUnusedAsk: (count: number, answers: string, bytes: number) =>
		`${answers} ${count === 1 ? 'Antwort' : 'Antworten'} löschen, die zu keinem Auftrag gehören – einschließlich Synthesen und Antworten Ihrer Projekte (${
			bytes < 1e6
				? 'weniger als 1\u00A0MB'
				: `etwa ${
						bytes >= 1e9
							? `${new Intl.NumberFormat('de', { maximumFractionDigits: 1, minimumFractionDigits: 1 }).format(bytes / 1e9)}\u00A0GB`
							: `${Math.round(bytes / 1e6)}\u00A0MB`
					}`
		})? Eine erneute Anfrage desselben Inhalts würde wieder kosten.`
};

export const spending: Messages['spending'] = {
	title: 'Ausgaben',
	lede: 'Was Ihre Arbeit Monat für Monat gekostet hat, nach den Aufzeichnungen aller bezahlten Aufrufe auf diesem Computer. Die Anbieter legen Preise in US-Dollar fest; die Beträge sind von Kalamu daraus berechnet und ersetzen nicht die Rechnungen der Anbieter.',
	currencyTitle: 'Währung',
	currency: 'Anzeigewährung',
	currencyHintUsd:
		'Anbieter veröffentlichen ihre Preise in US-Dollar. Wählen Sie eine andere Währung, um Schätzungen, Obergrenzen und Ausgaben mit den ungefähren Wechselkursen aus der Modellliste anzuzeigen.',
	currencyHintConverted: (date: string, rate: string) =>
		`Ungefähre Umrechnung aus US-Dollar zum Kurs der Modellliste vom ${date} (1\u00A0USD ≈ ${rate}). Gespeicherte Aufzeichnungen und Tabellenexporte bleiben in US-Dollar; maßgeblich ist die Rechnung des Anbieters.`,
	limitsTitle: 'Obergrenzen',
	defaultCeiling: (code: string) => `Auftrag stoppen bei (${code})`,
	defaultCeilingHint:
		'Wird beim Start in Neuer Auftrag vorgeschlagen und für jeden Auftrag ohne eigene Obergrenze übernommen: Schritte eines Arbeitsablaufs, der Rest einer Stichprobe. Leer für keine Obergrenze.',
	monthCeiling: (code: string) => `Alle Arbeiten im Monat stoppen bei (${code})`,
	monthCeilingHint:
		'Sobald alle Aufträge und die Bedeutungssuche in diesem Monat diesen Betrag erreichen, pausiert jeder Auftrag vor seinem nächsten bezahlten Aufruf und nennt den Grund. Bereits gesendete Aufrufe werden bezahlt. Monate richten sich nach dem Kalender dieses Computers. Leer für keine Obergrenze.',
	pastEstimate: 'Auftrag pausieren, wenn die Kosten seine Schätzung deutlich übersteigen',
	pastEstimateHint:
		'Ein Auftrag, der mindestens das Anderthalbfache seiner Schätzung und zugleich mindestens zehn Cent mehr gekostet hat, pausiert und nennt den Grund. Mit Fortsetzen läuft er weiter.',
	reportTitle: 'Bisherige Ausgaben',
	year: 'Jahr',
	allYears: 'Alle Jahre',
	month: 'Monat',
	cost: 'Kosten',
	notPriced: 'Ohne Preisangabe',
	here: 'Auf diesem Computer',
	hereShare: 'Auf diesem Computer, keine Kosten',
	byProvider: 'Nach Anbieter',
	byProject: 'Nach Projekt',
	noProject: 'Ohne Projekt',
	calls: (n: number) => (n === 1 ? '1 Aufruf' : `${n} Aufrufe`),
	total: (amount: string) => `${amount} insgesamt`,
	unpricedNote:
		'Aufrufe auf diesem Computer – an eine Engine von Kalamu oder an einen eigenen lokalen Server ohne Preisangabe – verursachen keine Kosten und werden gesondert gezählt. Aufrufe an einen eigenen Server im Netzwerk ohne Preisangabe gelten als „ohne Preisangabe“: Sie werden gesondert gezählt und nie als kostenlos eingerechnet.',
	earlierNote: (day: string) =>
		`Ausgaben vor dem ${day} wurden aus den Aufträgen und Projekten ermittelt, die Kalamu an jenem Tag gespeichert hatte; zuvor gelöschte Aufträge sind nicht enthalten.`,
	nothing: 'Noch keine Ausgaben.',
	export: 'Als Tabelle exportieren…',
	exportTitle:
		'Jeder bezahlte Aufruf des angezeigten Jahres als Excel-Arbeitsmappe mit begleitender CSV-Datei.',
	exportName: 'Kalamu-Ausgaben',
	exported: 'Ausgaben exportiert.',
	ceiling: (code: string) => `Stoppen bei (${code})`,
	ceilingHint:
		'Der Auftrag pausiert, sobald seine Kosten diesen Betrag erreichen; bereits gesendete Aufrufe werden bezahlt, ebenso ein bereits gesendeter Stapel bei seiner Rückkehr. Leer für keine Obergrenze.',
	ceilingAnalysis:
		'Sowohl der Leseauftrag als auch die anschließende Analyse übernehmen die Obergrenze aus Einstellungen › Ausgaben.',
	ceilingNotice: (limit: string, spent: string) =>
		`Von Kalamu pausiert: Dieser Auftrag hat ${spent} gekostet und damit seine Obergrenze von ${limit} erreicht. Es wurde nichts weiter gesendet; fertige Abschnitte sind gespeichert, und nichts wird doppelt gesendet oder bezahlt. Setzen Sie zum Fortfahren eine höhere Obergrenze oder heben Sie sie auf.`,
	newCeiling: (code: string) => `Neue Obergrenze (${code})`,
	resumeWith: 'Mit dieser Obergrenze fortsetzen',
	resumeWithout: 'Ohne Obergrenze fortsetzen',
	ceilingAbove: (spent: string) =>
		`Geben Sie eine Obergrenze über ${spent} an, den bisherigen Kosten des Auftrags.`,
	pastEstimateNotice: (estimate: string, spent: string) =>
		`Von Kalamu pausiert: Dieser Auftrag hat ${spent} gekostet und liegt deutlich über seiner Schätzung von ${estimate}. Prüfen Sie die Kosten der fertigen Abschnitte, bevor Sie fortfahren. Mit Fortsetzen läuft er weiter und pausiert aus diesem Grund nicht erneut.`,
	monthNotice: (limit: string, spent: string) =>
		`Von Kalamu pausiert: Ihre Arbeit hat in diesem Monat ${spent} gekostet und damit die monatliche Obergrenze von ${limit} aus Einstellungen › Ausgaben erreicht. Es wurde nichts weiter gesendet; fertige Abschnitte sind gespeichert, und nichts wird doppelt gesendet oder bezahlt. Erhöhen oder entfernen Sie die monatliche Obergrenze, um fortzufahren; sie gilt für alle Aufträge.`,
	monthWithBatchesNotice: (limit: string, spent: string, batches: string) =>
		`Von Kalamu pausiert: Ihre Arbeit hat in diesem Monat ${spent} gekostet, und noch ausstehende Stapel anderer Aufträge werden auf ${batches} geschätzt; zusammen erreichen sie die monatliche Obergrenze von ${limit} aus Einstellungen › Ausgaben. Es wurde nichts weiter gesendet; fertige Abschnitte sind gespeichert, und nichts wird doppelt gesendet oder bezahlt. Setzen Sie fort, sobald diese Stapel zurück sind, oder erhöhen bzw. entfernen Sie die monatliche Obergrenze; sie gilt für alle Aufträge.`,
	newMonthCeiling: (code: string) => `Neue monatliche Obergrenze (${code})`,
	resumeWithMonth: 'Mit dieser monatlichen Obergrenze fortsetzen',
	resumeWithoutMonth: 'Ohne monatliche Obergrenze fortsetzen',
	monthCeilingAbove: (spent: string) =>
		`Geben Sie eine monatliche Obergrenze über ${spent} an, den bisherigen Kosten dieses Monats.`,
	monthCeilingAboveBatches: (reached: string) =>
		`Geben Sie eine monatliche Obergrenze über ${reached} an, den bisherigen Kosten dieses Monats einschließlich dieser Stapel.`
};

export const database: Messages['database'] = {
	title: 'Sicherungskopien',
	hint: 'Kalamu legt Kopien seiner Auftragsdatenbank an, die Ihre Aufträge, Korrekturen, Projekte und bezahlten Antworten enthält: eine an jedem Tag, an dem Sie Kalamu öffnen (die letzten drei bleiben erhalten), sowie eine vor jeder Aktualisierung, die das Datenbankformat ändert. Sie bleiben auf diesem Computer in diesem Ordner:',
	show: {
		windows: 'Im Datei-Explorer anzeigen',
		macos: 'Im Finder anzeigen',
		linux: 'Im Dateimanager anzeigen'
	},
	none: 'Noch keine Kopie: Die erste wird kurz nach dem Öffnen von Kalamu angelegt.',
	listLabel: 'Aufbewahrte Kopien',
	kinds: {
		daily: 'Tageskopie',
		before_update: 'Vor einer Aktualisierung',
		set_aside: 'Zurückgelegt',
		brought_in: 'Aus einem anderen Ordner'
	},
	line: (date: string, kind: string, size: string) => `${date} · ${kind} · ${size}`,
	setAsideHint:
		'Eine zurückgelegte Datei ist Ihre Auftragsdatenbank in dem Zustand, bevor eine Kopie an ihre Stelle trat oder als sie nicht gelesen werden konnte. Kalamu löscht sie nie: Sie können sie selbst löschen, sobald Sie sie nicht mehr benötigen.',
	open: 'Diese Kopie öffnen…',
	openBusy: 'Verfügbar, sobald kein Auftrag läuft.',
	openAsk: (date: string) =>
		`Die Kopie vom ${date} anstelle Ihrer Auftragsdatenbank öffnen? Kalamu wird neu gestartet. Ihre aktuelle Datenbank bleibt im Ordner für Sicherungskopien erhalten, sodass nichts gelöscht wird; Änderungen nach dem ${date} erscheinen jedoch nicht.`,
	openOk: 'Öffnen und neu starten',
	skipped: (free: string) =>
		`Diesmal wurde keine Kopie angelegt: Auf dem Laufwerk wäre zu wenig freier Speicherplatz geblieben (${free} frei). Geben Sie etwas Speicherplatz frei, damit Kalamu wieder Kopien anlegen kann.`,
	damaged:
		'Kalamu hat kurz nach dem Öffnen einen Schaden in seiner Auftragsdatenbank festgestellt. Öffnen Sie unten die neueste Kopie, um zu diesem Stand zurückzukehren.',
	damagedAsk: (date: string) =>
		`Kalamu hat einen Schaden in seiner Auftragsdatenbank festgestellt. Die Kopie vom ${date} an ihrer Stelle öffnen? Kalamu wird neu gestartet. Die beschädigte Datei bleibt im Ordner für Sicherungskopien erhalten, sodass nichts gelöscht wird; Änderungen nach dem ${date} erscheinen jedoch nicht.`,
	damagedNoCopy:
		'Kalamu hat einen Schaden in seiner Auftragsdatenbank festgestellt, und es gibt noch keine Kopie davon. Exportieren Sie jetzt, was Ihnen wichtig ist; die Protokolle von Kalamu enthalten nähere Angaben.',
	later: 'Später',
	restored: (date: string) =>
		`Die Kopie vom ${date} ist anstelle Ihrer Auftragsdatenbank geöffnet. Die ersetzte Datenbank bleibt im Ordner für Sicherungskopien erhalten.`,
	restoreFailed:
		'Die gewählte Kopie konnte nicht geöffnet werden; Kalamu hat daher Ihre bisherige Auftragsdatenbank geöffnet. Die Protokolle von Kalamu nennen den Grund.',
	startedEmpty:
		'Ihre Auftragsdatenbank konnte nicht gelesen werden; Kalamu ist daher mit einer leeren Liste gestartet. Die beschädigte Datei bleibt im Ordner für Sicherungskopien erhalten.',
	unreadable: (names: string, count: number) =>
		count === 1
			? `Ein Auftrag konnte von dieser Version von Kalamu nicht gelesen werden und wird daher nicht aufgelistet: ${names}. Der Datensatz bleibt unverändert erhalten; eine neuere Version von Kalamu kann ihn möglicherweise lesen.`
			: `${count} Aufträge konnten von dieser Version von Kalamu nicht gelesen werden und werden daher nicht aufgelistet: ${names}. Die Datensätze bleiben unverändert erhalten; eine neuere Version von Kalamu kann sie möglicherweise lesen.`
};

export const secondPlace: Messages['secondPlace'] = {
	title: 'Eine Kopie an einem zweiten Ort',
	hint: 'Diese Kopien liegen auf diesem Computer; geht er verloren, wird gestohlen oder fällt aus, sind sie ebenfalls weg. Kalamu kann die neueste Kopie zusätzlich in einem Ordner Ihrer Wahl ablegen: etwa in einem von OneDrive, Google Drive, iCloud Drive, Dropbox oder Proton Drive synchronisierten Ordner oder auf einem USB-Laufwerk.',
	choose: 'Kopie zusätzlich in einem anderen Ordner speichern…',
	refused: {
		not_absolute: 'Wählen Sie einen Ordner.',
		missing: 'Dieser Ordner wurde nicht gefunden. Wählen Sie einen anderen.',
		inside_data:
			'Dieser Ordner liegt im Datenordner von Kalamu und ginge mit diesem Computer ebenfalls verloren. Wählen Sie einen anderen.',
		redirected:
			'Dieser Ordner gehört zum Bereich, den dieser Computer für Kalamu selbst reserviert und den kein Dienst synchronisiert. Wählen Sie einen anderen.'
	},
	keptHere: (names: string, count: number) =>
		count === 1
			? `Das Projekt ${names} wird auf diesem Computer behalten; daher darf keine Kopie Ihrer Auftragsdatenbank ihn verlassen, denn eine Kopie enthält alle Projekte.`
			: `Die Projekte ${names} werden auf diesem Computer behalten; daher darf keine Kopie Ihrer Auftragsdatenbank ihn verlassen, denn eine Kopie enthält alle Projekte.`,
	askWhere: (folder: string) =>
		`An jedem Tag, an dem Sie Kalamu öffnen, legt es die neueste Kopie Ihrer Auftragsdatenbank in diesem Ordner ab und entfernt die zuvor dort abgelegte Kopie:\n\n${folder}`,
	askService: (service: string) =>
		`${service} synchronisiert diesen Ordner; die Kopie wird daher auch auf den Servern von ${service} gespeichert.`,
	askUnnamed:
		'Ein Cloud-Dienst synchronisiert diesen Ordner; die Kopie wird daher auch auf dessen Servern gespeichert.',
	askMaybe: (service: string) =>
		`${service} synchronisiert diesen Ordner möglicherweise, falls Sie das aktiviert haben. Die Kopie wird dann auch auf dessen Servern gespeichert.`,
	askUnknown:
		'Kalamu kann nicht feststellen, ob ein Dienst diesen Ordner synchronisiert. Liegt er auf der internen Festplatte dieses Computers und wird nicht synchronisiert, geht die Kopie mit dem Computer verloren.',
	askWhat:
		'Die Kopie enthält alles: den Text Ihrer Quellen, Ihre Transkriptionen und Korrekturen, Ihre Projekte und Ihr Wörterbuch.',
	ok: 'Kopie dort speichern',
	sending: 'Neueste Kopie wird dort abgelegt…',
	done: 'Eine Kopie wird nun auch dort aufbewahrt.',
	chosenNoCopy: (why: string) => `Kalamu legt seine Kopien künftig in diesem Ordner ab. ${why}`,
	on: 'Die neueste Kopie wird auch in diesem Ordner aufbewahrt:',
	there: (date: string, size: string) => `Dortige Kopie: ${date} · ${size}`,
	noneYet: 'Dort noch keine Kopie: Die nächste wird kurz nach dem Öffnen von Kalamu dort abgelegt.',
	unreachable:
		'Dieser Ordner ist derzeit nicht erreichbar (Laufwerk nicht angeschlossen oder Dienst abgemeldet), daher wurde keine Kopie abgelegt. Kalamu versucht es beim nächsten Öffnen erneut.',
	skipped: (needed: string, free: string) =>
		`Keine Kopie dort abgelegt: Auf dem Laufwerk muss über die Kopie (${needed}) hinaus 1\u00A0GB frei bleiben, verfügbar sind jedoch nur ${free}.`,
	failed:
		'Es konnte keine Kopie dort abgelegt werden. Die Protokolle von Kalamu nennen den Grund; Kalamu versucht es beim nächsten Öffnen erneut.',
	earlierLeft:
		'Eine ältere von Kalamu dort abgelegte Kopie konnte noch nicht entfernt werden (der Synchronisationsdienst greift möglicherweise noch darauf zu). Kalamu versucht es beim nächsten Öffnen erneut.',
	heldBack: (names: string, count: number) =>
		count === 1
			? `Solange das Projekt ${names} auf diesem Computer behalten wird, wird dort keine Kopie abgelegt. Eine bereits dort liegende Kopie bleibt bestehen: Löschen Sie sie selbst, falls sie dort nicht bleiben darf.`
			: `Solange die Projekte ${names} auf diesem Computer behalten werden, wird dort keine Kopie abgelegt. Eine bereits dort liegende Kopie bleibt bestehen: Löschen Sie sie selbst, falls sie dort nicht bleiben darf.`,
	stop: 'Keine Kopie mehr dort speichern',
	stopAsk: (folder: string) =>
		`Keine Kopien mehr in ${folder} ablegen? Die bereits dort liegende Kopie bleibt bestehen: Löschen Sie sie selbst, wenn Sie sie dort nicht mehr behalten möchten.`,
	stopOk: 'Beenden',
	bringIn: 'Kopie aus einem anderen Ordner öffnen…',
	bringInHint:
		'Auf einem neuen Computer oder nach einem Datenverlust: Öffnen Sie die Kopie aus einem anderen Ordner. Kalamu prüft sie, bevor es das Öffnen anbietet.',
	bringing: 'Kopie wird geprüft…',
	bringRefused: {
		not_kalamu: 'Diese Datei ist keine Kopie einer Kalamu-Auftragsdatenbank.',
		newer:
			'Diese Kopie wurde mit einer neueren Version von Kalamu erstellt. Aktualisieren Sie Kalamu und öffnen Sie sie dann erneut.',
		damaged:
			'Diese Kopie lässt sich nicht vollständig lesen: Möglicherweise ist sie noch nicht fertig heruntergeladen oder sie ist beschädigt. Versuchen Sie es erneut, sobald Ihr Dienst die Synchronisation abgeschlossen hat, oder wählen Sie eine andere Kopie.',
		too_little_room: (needed: string, free: string) =>
			`Nicht genug freier Speicherplatz zum Übernehmen dieser Kopie: Sie benötigt ${needed}, und darüber hinaus muss 1\u00A0GB frei bleiben (${free} frei).`
	}
};

export const storage: Messages['storage'] = {
	title: 'Speicher',
	hint: 'Alles, was Kalamu speichert, liegt in seinem Datenordner auf diesem Computer:',
	show: {
		windows: 'Im Datei-Explorer anzeigen',
		macos: 'Im Finder anzeigen',
		linux: 'Im Dateimanager anzeigen'
	},
	measuring: 'Speicherbelegung wird ermittelt…',
	total: (size: string, files: string) => `${size} in ${files} Dateien.`,
	free: (size: string) => `${size} frei auf diesem Laufwerk.`,
	unreadable: (count: number) =>
		count === 1
			? 'Ein Ordner oder eine Datei konnte nicht gelesen werden und wurde ausgelassen.'
			: `${count} Ordner oder Dateien konnten nicht gelesen werden und wurden ausgelassen.`,
	listLabel: 'Speicherbelegung nach Bereich',
	parts: {
		models: 'Offline-Modelle',
		originals: 'Originaldateien aus Projektdateien',
		job_database: 'Aufträge, Antworten und Korrekturen',
		frozen: 'Eingefrorene Texte und Seiten von Einzelstücken',
		libraries: 'Aus einer Bibliothek geladene Seiten',
		search_index: 'Index der Wortsuche',
		vectors: 'Bedeutungssuche',
		safety_copies: 'Sicherungskopien',
		logs: 'Protokolle',
		working: 'Arbeitskopien',
		other: 'Einstellungen, Prompts und Übriges'
	},
	costs: {
		models:
			'Entfernen Sie ein Modell unter Einstellungen › Offline-Modelle; ein erneutes Herunterladen kostet nur Zeit.',
		originals:
			'Werden zusammen mit dem Projekt entfernt, das sie mitgebracht hat. Dessen Aufträge zeigen diese Dateien danach als fehlend an.',
		job_database:
			'Ihre Arbeit: wird hier nie geleert. „Ungenutzte Ergebnisse löschen“ weiter unten verkleinert sie; das Löschen eines Auftrags entfernt dessen Korrekturen.',
		frozen:
			'Werden behalten: Aufträge, die sie gelesen haben, würden ihren Text sonst nicht mehr finden. Werden bei der Deinstallation von Kalamu entfernt.',
		libraries:
			'Werden behalten: Aufträge, die sie gelesen haben, würden ihre Seiten sonst nicht mehr finden.',
		search_index:
			'Wird auf diesem Computer kostenlos aus Ihren Ergebnissen neu aufgebaut: „Text neu vorbereiten“ in der Projektsuche.',
		vectors:
			'Lässt sich nur durch erneutes Senden des Textes zur Vektorisierung wiederherstellen, was wieder kostet: bleibt erhalten, solange Sie die Vorbereitung eines Projekts nicht entfernen.',
		safety_copies:
			'Die letzten drei Tageskopien und eine Kopie vor einer Aktualisierung werden automatisch behalten und ersetzt. Eine zurückgelegte Datei können Sie löschen, sobald Sie sie nicht mehr brauchen.',
		logs: 'Werden nach dreißig Tagen automatisch entfernt.',
		working:
			'Zum Anhören umgewandelte Aufnahmekopien werden bei der Wiedergabe neu erzeugt; der Rest wird nach Abschluss entfernt.',
		other: 'Klein: Ihre Einstellungen, Prompts, Pipelines, Arbeitsabläufe und Fensterdaten.'
	},
	clearListening: 'Hörkopien löschen',
	clearListeningDone: (size: string) => `${size} freigegeben.`,
	moveTitle: 'Datenordner verschieben',
	moveHint:
		'Auf ein größeres oder verschlüsseltes Laufwerk. Kalamu kopiert alle Dateien, prüft jede einzelne und nutzt den neuen Ordner ab dem nächsten Start. Der alte Ordner bleibt unverändert, bis Sie ihn entfernen.',
	move: 'Verschieben…',
	moveBusy: 'Verfügbar, sobald kein Auftrag läuft.',
	moveStoreBuild:
		'Kalamu aus dem Mac App Store speichert seine Daten in dem von macOS vorgegebenen Ordner und kann ihn nicht verschieben. Die Version aus dem Disk-Image von Kalamu kann dies.',
	moveAsk: (to: string, size: string, free: string) =>
		`${size} nach ${to} kopieren? Auf diesem Laufwerk sind ${free} frei. Kalamu prüft jede Datei und verwendet den neuen Ordner ab dem nächsten Öffnen; bis dahin ändert sich nichts, und Sie können abbrechen.`,
	moveWarning: (service: string) =>
		`${service} synchronisiert diesen Ordner möglicherweise. Ein synchronisierter Ordner kann die Auftragsdatenbank beschädigen, während Kalamu darin schreibt: Wählen Sie einen Ordner außerhalb, sofern Sie nicht sicher wissen, dass er nicht synchronisiert wird.`,
	moveOk: 'Kopieren',
	refused: {
		not_absolute: 'Wählen Sie einen Ordner.',
		same: 'Dies ist bereits der Datenordner.',
		inside_current: 'Dieser Ordner liegt im Datenordner: Wählen Sie einen anderen Ort.',
		holds_current: 'Dieser Ordner enthält den Datenordner: Wählen Sie einen anderen Ort.',
		synced: (service: string | null) =>
			`${service ?? 'Ein Cloud-Dienst'} synchronisiert diesen Ordner. Ein synchronisierter Ordner kann die Auftragsdatenbank beschädigen, während Kalamu darin schreibt: Wählen Sie einen Ordner außerhalb.`,
		redirected:
			'Windows reserviert diesen Ordner für Apps aus dem Microsoft Store und entfernt ihn zusammen mit ihnen: Wählen Sie einen Ordner außerhalb von AppData.',
		moved_from: (folder: string) =>
			`In ${folder} lagen die Daten von Kalamu vor dem Verschieben und wurden unverändert belassen. Um an diesen Ort zurückzukehren, benennen Sie diesen Ordner um oder verschieben Sie ihn (bewahren Sie ihn auf, bis Sie sicher sind, ihn nicht mehr zu benötigen: Alles, was dort entstand, während der verschobene Ordner nicht gefunden wurde, befindet sich nur darin), und wählen Sie diesen Ort dann erneut. Kalamu kopiert den aktiven Datenordner dorthin und nutzt ihn ab dem nächsten Öffnen.`,
		not_empty: (folder: string) =>
			`${folder} enthält bereits Dateien: Wählen Sie einen leeren Ordner oder einen anderen Ort.`,
		too_little_room: (needed: string, free: string) =>
			`Auf diesem Laufwerk sind ${free} frei; die Kopie benötigt ${needed} einschließlich eines Gigabytes Reserve.`,
		unreachable: (detail: string) => `Dieser Ordner ist nicht erreichbar (${detail}).`,
		unreadable: (path: string, detail: string) =>
			`${path} kann nicht gelesen werden (${detail}) und würde beim Verschieben zurückbleiben. Es wurde nichts verschoben: Machen Sie die Datei lesbar oder löschen Sie sie, falls Sie sie nicht mehr benötigen, und versuchen Sie es erneut.`
	},
	copying: (done: string, total: string, files: string, totalFiles: string) =>
		`Kopieren und Prüfen: ${done} von ${total}, ${files} von ${totalFiles} Dateien…`,
	stop: 'Stoppen',
	copied: (to: string) => `Kopiert und geprüft. Kalamu verwendet ab dem nächsten Öffnen ${to}.`,
	restart: 'Jetzt neu starten',
	cancelMove: 'Verschieben abbrechen',
	stopped: 'Der Kopiervorgang wurde angehalten und die Kopie entfernt. Nichts wurde geändert.',
	copyFailed: (reason: string) =>
		`Das Kopieren ist fehlgeschlagen, und die Kopie wurde entfernt; nichts wurde geändert. (${reason})`,
	copyFull:
		'Das Laufwerk ist während des Kopierens vollgelaufen; die Kopie wurde entfernt. Nichts wurde geändert.',
	movedFrom: (from: string) =>
		`Der Datenordner wurde beim Öffnen von Kalamu verschoben. Der alte Ordner (${from}) blieb unverändert: Entfernen Sie ihn, sobald Sie geprüft haben, dass Ihre Arbeit vollständig vorhanden ist.`,
	previous: (from: string) =>
		`Der frühere Datenordner (${from}) wird nicht mehr verwendet. Sie können ihn entfernen.`,
	failed: (to: string) =>
		`Das Verschieben nach ${to} konnte beim Öffnen von Kalamu nicht abgeschlossen werden; der alte Ordner bleibt daher in Gebrauch, und die Kopie wurde entfernt. Die Protokolle von Kalamu nennen den Grund.`,
	missing: (folder: string) =>
		`Der verschobene Datenordner (${folder}) wurde beim Öffnen von Kalamu nicht gefunden; Kalamu hat daher den Ordner auf diesem Computer geöffnet. Schließen Sie das Laufwerk an und starten Sie Kalamu neu, um ihn wieder zu verwenden.`
};

/** Einstellungen › Allgemein › Befehlszeile: wo `kalamu-cli` liegt und wie ein Terminal es findet
 * (docs/decisions/2026-12-15-the-command-line-in-the-app.md). */
export const commandLine: Messages['commandLine'] = {
	title: 'Befehlszeile',
	intro:
		'kalamu-cli führt gespeicherte Pipelines für Dateien aus, verfolgt Aufträge und exportiert Ergebnisse im Terminal – ohne Programmfenster. Es verwendet diesen Datenordner und funktioniert auch parallel zum geöffneten Kalamu.',
	guide: 'Die Befehlszeile im Handbuch',
	program: 'Programm',
	copyPath: 'Pfad kopieren',
	copied: 'Der Pfad von kalamu-cli wurde kopiert.',
	absent: {
		store: {
			windows:
				'Diese Kopie von Kalamu aus dem Microsoft Store enthält die Befehlszeile nicht. Aktualisieren Sie Kalamu im Microsoft Store oder installieren Sie es von der Website von Kalamu.',
			macos:
				'Die Sandbox des Mac App Store erlaubt kein Befehlszeilenwerkzeug neben der App. Installieren Sie Kalamu aus dem Disk-Image auf der Website von Kalamu oder über Homebrew, um kalamu-cli zu erhalten.',
			linux: 'Diese Kopie von Kalamu enthält die Befehlszeile nicht.'
		},
		app_image:
			'Das AppImage enthält die Befehlszeile nicht: Ein darin liegendes Programm lässt sich nicht aus einem Terminal aufrufen. Installieren Sie stattdessen das .deb-Paket oder kompilieren Sie kalamu-cli aus dem Quellcode.',
		development:
			'Neben dieser Kopie von Kalamu liegt keine Befehlszeile, wie beim Kompilieren aus dem Quellcode üblich. Erstellen Sie sie mit cargo build -p kalamu-cli.'
	},
	onPath: 'Das Paket hat es in PATH eingetragen: Geben Sie kalamu-cli in einem Terminal ein.',
	added: {
		windows: (at: string) =>
			`Sein Ordner (${at}) steht in Ihrem PATH: Neu geöffnete Terminals finden kalamu-cli über seinen Namen. Bereits offene Terminals noch nicht.`,
		macos: (at: string) =>
			`Ein Link (${at}) sorgt dafür, dass jedes Terminal kalamu-cli über seinen Namen findet.`,
		linux: (at: string) => `Aus einem Terminal über ${at} erreichbar.`
	},
	addable: {
		windows: (at: string) =>
			`Fügen Sie seinen Ordner (${at}) zu Ihrem PATH hinzu, damit Terminals kalamu-cli über seinen Namen finden. Geändert wird nur der PATH Ihres Benutzerkontos, und Sie können den Eintrag hier wieder entfernen.`,
		macos: (at: string) =>
			`Legen Sie einen Link (${at}) an, damit jedes Terminal kalamu-cli über seinen Namen findet. Sie können ihn hier wieder entfernen.`,
		linux: (at: string) => `Kann über ${at} erreichbar gemacht werden.`
	},
	elsewhere: (at: string) =>
		`Der Link ${at} verweist auf eine andere Kopie von Kalamu oder auf eine verschobene bzw. gelöschte Kopie.`,
	taken: (at: string) =>
		`${at} gehört zu einem anderen Programm und wird von Kalamu nicht verändert. Rufen Sie kalamu-cli über den obigen Pfad auf.`,
	manual:
		'Nicht im PATH enthalten: Rufen Sie es über den obigen Pfad auf oder fügen Sie seinen Ordner selbst zu Ihrem PATH hinzu.',
	password: 'macOS fragt zunächst nach Namen und Passwort eines Administrators.',
	put: { windows: 'Zum PATH hinzufügen', macos: 'Link anlegen', linux: 'Zum PATH hinzufügen' },
	putAgain: 'Auf diese Kopie verweisen',
	take: {
		windows: 'Aus dem PATH entfernen',
		macos: 'Link entfernen',
		linux: 'Aus dem PATH entfernen'
	},
	promptPut: 'Kalamu möchte kalamu-cli in /usr/local/bin verlinken, damit ein Terminal es findet.',
	promptTake: 'Kalamu möchte seinen kalamu-cli-Link aus /usr/local/bin entfernen.',
	putDone: {
		windows: 'Hinzugefügt. Öffnen Sie ein neues Terminal und geben Sie kalamu-cli --help ein.',
		macos: 'Verlinkt. Geben Sie kalamu-cli --help in einem Terminal ein.',
		linux: 'Hinzugefügt.'
	},
	takeDone: {
		windows: 'Aus Ihrem PATH entfernt.',
		macos: 'Der Link wurde entfernt.',
		linux: 'Entfernt.'
	}
};
