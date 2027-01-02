// The German interface: the researcher’s own servers, and Ollama on this computer. Assembled with
// the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const servers: Messages['servers'] = {
	title: 'Ollama und andere Server',
	intro:
		'Nutzen Sie Modelle auf einem Server, den Sie oder Ihre Einrichtung betreiben: einen Dienst Ihrer Universität oder Ihres Rechenzentrums oder Ollama auf diesem oder einem anderen Computer im Büro. Kalamu testet jedes Modell, bevor es angeboten wird, und Ihre Dateien gehen ausschließlich an den von Ihnen hinzugefügten Server.',
	guide: 'Wie man einen Server hinzufügt',
	empty: 'Noch kein Server hinzugefügt.',
	setAside: (path: string) =>
		`Die Liste Ihrer Server konnte nicht gelesen werden; derzeit wird daher keiner verwendet. Die alte Datei bleibt unter ${path} erhalten. Fügen Sie Ihre Server unter Einstellungen › Ollama und andere Server erneut hinzu.`,
	add: 'Server hinzufügen',
	addTitle: 'Server hinzufügen',
	editTitle: (name: string) => `„${name}“ bearbeiten`,
	name: 'Name',
	nameHint: 'Ihr eigener Name dafür, angezeigt überall dort, wo ein Anbietername steht.',
	address: 'Adresse',
	addressHint:
		'Wo der Server antwortet. Ollama auf diesem Computer antwortet unter http://localhost:11434.',
	anotherComputer: 'Diese Adresse führt zu einem anderen Computer (zum Beispiel ein SSH-Tunnel)',
	anotherComputerHint:
		'Aktivieren Sie dies, wenn diese Adresse Ollama auf einem anderen Computer erreicht, etwa über einen SSH-Tunnel. Kalamu behandelt den Server dann wie einen Netzwerkserver: Es fragt vor dem Senden Ihrer Dateien nach, und Projekte, die auf diesem Computer behalten werden, werden nicht dorthin gesendet.',
	memory: 'Speicher des Servers',
	memoryHint:
		'In GB, falls bekannt: Kalamu schlägt passende Modelle dafür vor, da Ollama den Speicher nicht meldet. Geben Sie bei einem Mac den gesamten Speicher an, bei einem PC mit Grafikkarte den Speicher der Grafikkarte.',
	memoryOut: (least: string, most: string) => `Von ${least} bis ${most}\u00A0GB.`,
	asksKey: 'Dieser Server erfordert einen Schlüssel',
	key: 'Schlüssel',
	keyHint: (keychain: string) =>
		`In ${keychain} gespeichert und ausschließlich an diesen Server gesendet.`,
	keyKept: (keychain: string) =>
		`Ein Schlüssel ist in ${keychain} gespeichert. Lassen Sie das Feld leer, um ihn beizubehalten.`,
	keyRetype:
		'Der gespeicherte Schlüssel galt für die bisherige Adresse: Geben Sie ihn für diese Adresse erneut ein.',
	connect: 'Verbinden',
	connecting: 'Verbinde…',
	stillConnecting:
		'Noch keine Antwort. Ein Server, der erst auf Anfrage startet, kann einige Minuten brauchen.',
	foundOllama: (version: string, where: string) => `Ollama ${version}, ${where}.`,
	foundOpenAi: (where: string) => `Ein OpenAI-kompatibler Server, ${where}.`,
	thisComputer: 'auf diesem Computer',
	anotherComputerWhere: 'auf einem anderen Computer',
	network: (host: string) => `im Netzwerk unter ${host}`,
	unencrypted:
		'Diese Adresse beginnt mit http://: Ihre Dateien werden unverschlüsselt über das Netzwerk übertragen. Nutzen Sie sie nur in einem vertrauenswürdigen Netzwerk oder fragen Sie die Betreiber des Servers nach einer https://-Adresse.',
	unencryptedKey:
		'Diese Adresse beginnt mit http://: Ihre Dateien und der Schlüssel werden unverschlüsselt über das Netzwerk übertragen. Nutzen Sie sie nur in einem vertrauenswürdigen Netzwerk oder fragen Sie die Betreiber des Servers nach einer https://-Adresse.',
	modelsTitle: 'Modelle auf diesem Server',
	modelsHint:
		'Wählen Sie die gewünschten Modelle aus. Kalamu testet jedes Modell, bevor es angeboten wird.',
	selectAll: 'Alle Modelle auswählen',
	noModels:
		'Auf diesem Server gibt es noch keine Modelle. Fügen Sie dort eines hinzu und verbinden Sie sich dann erneut.',
	readsImages: 'liest Bilder, laut Server',
	noImages: 'liest keine Bilder, laut Server',
	imagesUnknown: 'der Server gibt nicht an, ob es Bilder liest',
	elsewhere: (host: string) =>
		`Läuft unter ${host}, nicht auf diesem Server, und kann daher nicht hinzugefügt werden.`,
	parameters: (size: string) => `${size} Parameter`,
	loaded: 'geladen',
	notLoaded: 'nicht geladen',
	apartTitle: 'Für Aufträge nicht angeboten',
	apartHint:
		'Laut Server erzeugen diese Modelle keine Textantworten; sie können daher weder Seiten lesen noch Formulare ausfüllen.',
	apart: {
		embeddings: 'Ein Embedding-Modell: Es wandelt Texte für die Suche in Zahlen um.',
		speech: 'Ein Sprachmodell für Audio: Es verarbeitet Aufnahmen und erzeugt keine Textantwort.',
		other: 'Erzeugt laut Server keine Textantwort.'
	},
	added: 'Hinzugefügt',
	more: 'Weitere Optionen',
	serverMore: 'Weitere Optionen für diesen Server',
	context: 'Liest bis zu',
	maxOutput: 'Längste Antwort',
	tokens: 'Tokens',
	contextHint:
		'In Tokens, einschließlich der Antwort. Mehr erfordert mehr Speicher auf dem Server.',
	maxOutputHint: 'In Tokens.',
	contextTrained: (tokens: string) => `Trainiert für bis zu ${tokens} Tokens.`,
	pictureSide: 'Längste Seite eines Bildes',
	pictureSideHint: (least: string, most: string) =>
		`In Pixeln, von ${least} bis ${most}. Eine Seite wird vor dem Senden auf diese Größe verkleinert: Kleiner spart Speicher auf dem Server, aber kleine Schrift kann unleserlich werden.`,
	pictureSideOut: (least: string, most: string) => `Von ${least} bis ${most} Pixel.`,
	limitsNoAnswer: '„Längste Antwort“ muss größer als 0 Tokens sein.',
	limitsTooSmall:
		'Dieses Modell muss mehr Tokens lesen als seine längste Antwort umfasst: Erhöhen Sie „Liest bis zu“ oder verringern Sie „Längste Antwort“.',
	changedSince: (day: string | null) =>
		day
			? `Auf dem Server seit dem Test vom ${day} geändert: „Testen und speichern“ prüft es daher erneut.`
			: 'Auf dem Server seit dem Test geändert: „Testen und speichern“ prüft es daher erneut.',
	priceIn: 'Preis pro Million gelesener Tokens',
	priceOut: 'Preis pro Million geschriebener Tokens',
	priceHint:
		'In US-Dollar. Wird nur einer der beiden Werte eingetragen, gilt der andere als 0. Bleiben beide leer, erscheinen die Auftragskosten bei einem Server auf diesem Computer als „keine Kosten“ und bei einem Netzwerkserver als „ohne Preisangabe“ (es können dennoch Kosten anfallen).',
	atOnce: 'Gleichzeitige Anfragen',
	atOnceHint: (most: string) =>
		`Von 1 bis ${most}. Mehr beschleunigt nur, wenn der Server mehrere Anfragen gleichzeitig beantwortet.`,
	tryAndAdd: 'Testen und hinzufügen',
	tryAndSave: 'Testen und speichern',
	trying: 'Wird getestet… Beim ersten Laden kann ein Modell einige Minuten brauchen.',
	waiting: 'Wartet auf den Test.',
	stop: 'Stoppen',
	stopped: 'Gestoppt und daher nicht hinzugefügt.',
	readsPages: 'Liest Seiten',
	fillsForms: 'Füllt ein Analyseformular aus',
	yes: 'Ja',
	no: 'Nein',
	readsPagesYes: 'angeboten für Textextraktion',
	readsPagesNo: 'nicht angeboten für Textextraktion',
	placesText: 'Gibt Textpositionen an',
	placesTextYes:
		'seine Seiten lassen sich auch als ALTO XML, PAGE XML und durchsuchbares PDF speichern',
	fillsFormsYes: 'angeboten für Analysen, Korrekturen und Übersetzungen',
	fillsFormsNo: 'nicht angeboten für Analysen, Korrekturen und Übersetzungen',
	both: 'Mit beidem wird es auch für Inhaltsverzeichnisse angeboten.',
	neither: 'Nicht angeboten: Es hat keines von beiden bestanden.',
	transcribesAudio: 'Transkribiert Aufnahmen',
	transcribesAudioYes: 'angeboten für Audiotranskription',
	decides: 'Beantwortet Schnellentscheidungen',
	decidesYes: 'angeboten für Schnellentscheidungen bei Texten',
	decidesPicturesYes: 'angeboten für Schnellentscheidungen bei Texten, Bildern und PDF-Seiten',
	decidesAbout:
		'Laut Server ein Entscheidungsmodell: wird auch für Schnellentscheidungen getestet.',
	embeds: 'Für die Bedeutungssuche',
	embedsYes: (n: number) =>
		`hat den Testtext in ${n} Zahlen umgewandelt: angeboten für die Bedeutungssuche, ähnliche Dokumente und deren Karte, und für nichts anderes`,
	embedsAbout: (n: number | null) =>
		n
			? `Ein Embedding-Modell: wandelt Texte laut Server in ${n} Zahlen um. Wird nur für die Bedeutungssuche getestet.`
			: 'Ein Embedding-Modell: wandelt Texte in Zahlen um. Wird nur für die Bedeutungssuche getestet.',
	embedsContextHint:
		'In Tokens: die längste Textstelle, die auf einmal gesendet wird. Kalamu teilt den Text entsprechend auf und rechnet zwei Tokens pro Zeichen.',
	noAnswer: (reason: string) => `Keine Antwort vom Modell. ${reason}`,
	said: 'Antwort des Servers:',
	kept: (day: string) => `Am ${day} unter dieser Adresse getestet: unverändert übernommen.`,
	notSaved:
		'Der Server wurde nicht gespeichert: Keines seiner Modelle hat das Testbild gelesen, das Formular ausgefüllt, die Aufnahme transkribiert, den Text in Zahlen umgewandelt oder die Schnellentscheidung beantwortet. Wählen Sie andere Modelle aus oder prüfen Sie sie auf dem Server und versuchen Sie es erneut.',
	saved: (name: string) =>
		`„${name}“ wurde gespeichert. Seine Modelle werden in Neuer Auftrag für die im Test bestandenen Aufgaben angeboten.`,
	done: 'Fertig',
	listTitle: 'Ihre Server',
	onThisComputer: 'Auf diesem Computer',
	onNetwork: 'Im Netzwerk',
	onAnotherComputer: 'Auf einem anderen Computer',
	keySaved: 'Schlüssel gespeichert',
	offered: {
		pages: 'Textextraktion',
		forms: 'Analysen, Korrekturen und Übersetzungen',
		both: 'Textextraktion, Analysen, Inhaltsverzeichnisse, Korrekturen und Übersetzungen',
		audio: 'Audiotranskription',
		meaning: 'Bedeutungssuche',
		decisions: 'Schnellentscheidungen'
	},
	offeredFor: (what: string) => `Angeboten für ${what}`,
	triedOn: (day: string) => `getestet am ${day}`,
	tryAgain: 'Erneut testen',
	tryAgainLabel: (model: string) => `${model} erneut testen`,
	edit: 'Bearbeiten',
	remove: 'Entfernen',
	removeAsk: (name: string) =>
		`Den Server „${name}“ entfernen? Seine Aufträge und Ergebnisse bleiben erhalten. Ein darauf pausierter oder unterbrochener Auftrag kann nicht abgeschlossen werden, und gespeicherte Pipelines sowie Arbeitsabläufe, die ihn nutzen, schlagen fehl: Ein erneut hinzugefügter Server gilt als neuer Server, dessen Modelle neu gewählt werden.`,
	removed: (name: string) => `„${name}“ entfernt.`,
	gone: (model: string) =>
		`${model} ist auf diesem Server nicht mehr vorhanden und wurde daher nicht getestet.`,
	changedList: (day: string | null) =>
		day
			? `Auf dem Server seit dem Test am ${day} geändert: Das Modell unter diesem Namen ist nicht mehr das getestete. Wählen Sie vor der Verwendung „Erneut testen“.`
			: 'Auf dem Server seit dem Test geändert: Das Modell unter diesem Namen ist nicht mehr das getestete. Wählen Sie vor der Verwendung „Erneut testen“.',
	wasChanged:
		'Das Modell unter diesem Namen wurde auf dem Server seit dem letzten Test geändert: Dieser Test gilt dem nun vorhandenen Modell.',
	reasons: {
		no_pictures: () => 'Der Server gibt an, dass dieses Modell keine Bilder liest.',
		picture_misread: (words: string) =>
			`Es hat die Zahl im Bild nicht gelesen; seine Antwort lautete: „${words}“`,
		picture_failed: (words: string) => `Es konnte das Bild nicht lesen: ${words}`,
		form_wrong: (words: string) =>
			`Es hat das Formular nicht richtig ausgefüllt; seine Antwort lautete: „${words}“`,
		form_failed: (words: string) => `Es konnte das Formular nicht ausfüllen: ${words}`,
		text_failed: (words: string) =>
			`Es hat die Textfrage nicht beantwortet (${words}), liest aber Seiten.`,
		page_failed: (words: string) =>
			`Es konnte die Testseite nicht blockweise lesen, um Textpositionen anzugeben: ${words}`,
		decision_failed: (words: string) =>
			`Es hat die Schnellentscheidung nicht beantwortet: ${words}`,
		decision_wrong: (words: string) =>
			`Es hat die Fragen der Schnellentscheidung nicht wie erwartet beantwortet; seine Antwort lautete: „${words}“`,
		decision_no_pictures: () =>
			'Der Server gibt nicht an, dass es Bilder liest; daher wird es nur für Schnellentscheidungen bei Texten angeboten.',
		decision_picture_wrong: (words: string) =>
			`Es hat die Fragen zum Testbild nicht wie erwartet beantwortet; seine Antwort lautete: „${words}“. Nur für Schnellentscheidungen bei Texten angeboten.`,
		decision_picture_failed: (words: string) =>
			`Es konnte die Fragen zum Testbild nicht beantworten: ${words}. Nur für Schnellentscheidungen bei Texten angeboten.`
	},
	removedAfterTrial: (model: string) =>
		`${model} wurde nach dem erneuten Test von der Liste dieses Servers genommen. Ergebnis des Tests:`,
	changedBeforeJob: (models: string, count: number) =>
		count === 1
			? `${models} wurde auf dem Server seit dem Test geändert: Das Modell unter diesem Namen ist nicht mehr das getestete und liest Seiten oder füllt Formulare möglicherweise nicht mehr wie im Test. Testen Sie es zuerst unter Einstellungen › Ollama und andere Server erneut oder starten Sie trotzdem.`
			: `${models} wurden auf dem Server seit den Tests geändert: Die Modelle unter diesen Namen sind nicht mehr die getesteten und lesen Seiten oder füllen Formulare möglicherweise nicht mehr wie im Test. Testen Sie sie zuerst unter Einstellungen › Ollama und andere Server erneut oder starten Sie trotzdem.`,
	startAnyway: 'Trotzdem starten',
	tryFirst: 'Zuerst erneut testen',
	changedFailed: (models: string, count: number) =>
		count === 1
			? `${models} wurde auf dem Server seit dem Test geändert: Das Modell unter diesem Namen ist nicht mehr das getestete, was die fehlgeschlagenen Seiten erklären kann. Testen Sie es unter Einstellungen › Ollama und andere Server erneut, bevor Sie es wiederholen.`
			: `${models} wurden auf dem Server seit den Tests geändert: Die Modelle unter diesen Namen sind nicht mehr die getesteten, was die fehlgeschlagenen Seiten erklären kann. Testen Sie sie unter Einstellungen › Ollama und andere Server erneut, bevor Sie es wiederholen.`,
	openServers: 'Ollama und andere Server öffnen',
	modelOn: (model: string, server: string) => `„${model}“ auf „${server}“`,
	raiseContext: (model: string, server: string) =>
		`Damit ${model} mehr liest, erhöhen Sie „Liest bis zu“ unter Einstellungen › Ollama und andere Server: „${server}“ bearbeiten, Verbinden, dann Weitere Optionen.`,
	summaryOllama: (where: string) => `Ollama ${where}`,
	summaryOpenAi: (where: string) => `OpenAI-kompatibler Server ${where}`,
	noPrice: 'Ohne Preisangabe: Für dieses Modell ist kein Preis hinterlegt.'
};

export const ollamaHere: Messages['ollamaHere'] = {
	running: 'Ollama läuft auf diesem Computer.',
	add: 'Hinzufügen',
	name: 'Ollama auf diesem Computer',
	install: 'Ollama auf diesem Computer: Installationsanleitung',
	/** Uses the English guide section slug until a German guide exists. */
	installSection: 'before-you-start',
	downloadTitle: 'Modell herunterladen',
	downloadIntro:
		'Modelle, die Kalamu passend zum Arbeitsspeicher dieses Computers vorschlägt. Ollama lädt das Modell von ollama.com herunter – nicht Kalamu – und speichert es auf diesem Computer; Kalamu testet es anschließend wie jedes andere Modell.',
	memory: (about: string) =>
		`Kalamu kennt den Arbeitsspeicher dieses Computers nicht: ${about}. Wählen Sie ein Modell, das ausreichend Spielraum lässt.`,
	allThere: 'Alle von Kalamu vorgeschlagenen Modelle sind bereits auf diesem Computer vorhanden.',
	downloadIntroServer:
		'Modelle, die Kalamu vorschlägt. Das Ollama des Servers lädt das Modell von ollama.com herunter – nicht Kalamu – und speichert es auf der Festplatte des Servers; Kalamu sieht nicht, wie viel Platz dort frei ist. Anschließend testet Kalamu es wie jedes andere Modell.',
	serverMemory: (gb: number) =>
		`Ausgewählt für die oben angegebenen ${gb}\u00A0GB Speicher des Servers. Wählen Sie ein Modell, das ausreichend Spielraum lässt.`,
	serverMemoryUnknown:
		'Ollama meldet den Speicher des Servers nicht; Kalamu spricht daher keine Empfehlung aus. Geben Sie den Speicher des Servers oben an oder wählen Sie ein Modell mit ausreichend Spielraum.',
	fits: 'passt in den Speicher des Servers',
	tooBig: 'benötigt mehr Speicher, als der Server hat',
	allThereServer: 'Alle von Kalamu vorgeschlagenen Modelle sind bereits auf dem Server vorhanden.',
	pulledServer: (model: string) => `${model} befindet sich auf dem Server. Kalamu testet es jetzt.`,
	pulledTriedServer: (model: string) =>
		`${model} befindet sich auf dem Server und wurde getestet: Die Liste oben zeigt, wofür es geeignet ist.`,
	forTasks: (list: string) => `Empfohlen für ${list}`,
	tasks: {
		read_pages: 'Seiten lesen',
		analyse: 'Analysen, Korrekturen und Übersetzungen',
		search_by_meaning: 'die Bedeutungssuche',
		quick_decision: 'Schnellentscheidungen'
	},
	downloadSize: (size: string) => `${size} Download`,
	forMemory: (gb: number) => `für einen Computer ab ${gb}\u00A0GB Arbeitsspeicher`,
	thinks: 'überlegt vor der Antwort und ist daher langsamer',
	download: 'Herunterladen',
	downloadLabel: (model: string) => `${model} herunterladen`,
	stop: 'Stoppen',
	stage: {
		starting: 'Modell wird bei ollama.com angefordert…',
		downloading: (done: string, total: string) => `Wird heruntergeladen… ${done} von ${total}`,
		checking: 'Ollama prüft die heruntergeladenen Daten…',
		finishing: 'Ollama schließt den Vorgang ab…',
		done: 'Heruntergeladen.'
	},
	stopped:
		'Gestoppt. Ollama behält das bereits Heruntergeladene: Ein erneutes Herunterladen setzt an dieser Stelle fort.',
	pulled: (model: string) => `${model} befindet sich auf diesem Computer. Kalamu testet es jetzt.`,
	pulledTried: (model: string) =>
		`${model} befindet sich auf diesem Computer und wurde getestet: Die Liste oben zeigt, wofür es geeignet ist.`
};
