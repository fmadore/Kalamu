// Die deutsche Oberfläche: Projektsuche nach Wörtern und nach Bedeutung. Wird mit den übrigen
// Teilen in `index.ts` zusammengeführt.

import type { Messages } from '../en/index.js';

export const search: Messages['search'] = {
	title: 'Suche',
	lede: 'Jede Textstelle in den Projektdokumenten, die Ihre Wörter enthält, im von Ihnen korrigierten Text – und jede öffnet direkt an ihrer Fundstelle. Groß-/Kleinschreibung, Akzente und arabische Vokalzeichen werden ignoriert. Nichts wird gesendet: Die Suche läuft auf diesem Computer.',
	query: 'Gesuchte Wörter',
	placeholder: 'Ein Name, eine Organisation, ein Ausdruck…',
	go: 'Suchen',
	tooShort: 'Geben Sie mindestens zwei Buchstaben ein.',
	mode: 'Finden',
	modes: {
		phrase: 'Genauer Wortlaut',
		all_words: 'Alle diese Wörter',
		near: 'Diese Wörter nahe beieinander'
	},
	near: 'Höchstens',
	nearWords: 'Wörter Abstand',
	quotesHint:
		'Jedes Wort wird auf derselben Seite oder in derselben Antwort gesucht. Setzen Sie zusammengehörige Wörter in Anführungszeichen und schreiben Sie ODER (oder OR) in Großbuchstaben zwischen zwei Wörter, wenn eines davon genügt: „katholische Mission“ Koupéla ODER Ouagadougou.',
	orHint:
		'Schreiben Sie ODER (oder OR) in Großbuchstaben zwischen zwei Ausdrücke, um einen davon zu finden: katholische Mission ODER protestantische Mission.',
	ignored: (words: string) => `Ausgelassen, zu kurz zum Suchen: ${words}.`,
	preparing: (done: number, total: number) =>
		`Text wird für die Suche vorbereitet: ${done} von ${total === 1 ? '1 Seite oder Abschnitt' : `${total} Seiten oder Abschnitten`}…`,
	scope: 'Dokumente',
	wholeProject: 'Gesamtes Projekt',
	filters: 'Filter',
	indexHelp: 'Wie Kalamu den Text für die Suche vorbereitet',
	activeFilters: 'Aktive Filter',
	activeNear: (n: number) =>
		n === 1 ? 'Nahe (höchstens 1 Wort Abstand)' : `Nahe (höchstens ${n} Wörter Abstand)`,
	activeGenerated: 'Analysen und Inhaltsverzeichnisse',
	resetFilters: 'Filter zurücksetzen',
	emptyTitle: 'Im gelesenen Text dieses Projekts suchen',
	emptyNote:
		'Durchsucht Ihren korrigierten Text auf diesem Computer: Es wird nichts gesendet. Groß-/Kleinschreibung, Akzente und arabische Vokalzeichen werden ignoriert.',
	noMatchesFiltered:
		'Aktive Filter grenzen diese Suche ein. Setzen Sie die Filter zurück, um Ihre Suchwörter und den Bereich beizubehalten.',
	noMatchesHint:
		'Versuchen Sie es mit weniger oder anderen Wörtern, stellen Sie „Finden“ unter „Filter“ auf „Alle diese Wörter“ um oder prüfen Sie die Abdeckung unten.',
	searchWholeProject: 'Gesamtes Projekt durchsuchen',
	tag: 'Etikett',
	anyTag: 'Alle Etiketten',
	task: 'Ergebnisse aus',
	anyTask: 'Allen Aufgaben',
	review: 'Seiten',
	reviewFilter: { any: 'Alle', reviewed: 'Geprüft', not_reviewed: 'Noch ungeprüft' },
	results: 'Fassungen',
	resultChoice: { preferred: 'Die bevorzugte Fassung, sofern gewählt', all: 'Alle Fassungen' },
	generated:
		'Auch durchsuchen, was Modelle darüber geschrieben haben: Analysen und Inhaltsverzeichnisse',
	searching:
		'Suche läuft… Die erste Suche in einem Projekt bereitet dessen Text vor; das kann einen Moment dauern.',
	matches: (matches: number, documents: number) =>
		`${matches === 1 ? '1 Treffer' : `${matches} Treffer`} in ${documents === 1 ? '1 Dokument' : `${documents} Dokumenten`}`,
	listedOnly: (listed: number, matches: number) =>
		`Die ersten ${listed} von ${matches} Treffern werden angezeigt. Grenzen Sie die Suche ein, um die übrigen zu sehen.`,
	none: 'Im durchsuchten Text nicht gefunden.',
	coverage: (searched: number, documents: number) =>
		`Text von ${searched} von ${documents === 1 ? '1 Dokument' : `${documents} Dokumenten`} durchsucht.`,
	unread: (n: number) =>
		n === 1
			? 'In 1 Dokument wurde noch nichts der gesuchten Arten gelesen: Der Inhalt wird nicht durchsucht.'
			: `In ${n} Dokumenten wurde noch nichts der gesuchten Arten gelesen: Der Inhalt wird nicht durchsucht.`,
	piecesUnread: (n: number) =>
		n === 1
			? '1 Seite oder Abschnitt der durchsuchten Ergebnisse steht noch aus oder konnte nicht gelesen werden.'
			: `${n} Seiten oder Abschnitte der durchsuchten Ergebnisse stehen noch aus oder konnten nicht gelesen werden.`,
	withoutPreference: (n: number) =>
		n === 1
			? '1 Dokument hat mehrere Fassungen ohne bevorzugte Fassung: Alle Fassungen wurden durchsucht.'
			: `${n} Dokumente haben mehrere Fassungen ohne bevorzugte Fassung: Alle Fassungen wurden durchsucht.`,
	absence:
		'Kein Treffer bedeutet nicht, dass die Dokumente es nie erwähnen: Es wird nur der gelesene und gespeicherte Text durchsucht, und ein Modell kann einen Namen falsch gelesen haben.',
	generatedResult: 'Von einem Modell geschrieben',
	writtenByYou: 'Von Ihnen geschrieben',
	writtenByYouHint:
		'Sie haben diesen Namen den Antworten hinzugefügt oder in eigener Form geschrieben.',
	stale: 'Veraltet',
	staleHint: 'Der Text, den diese Analyse gelesen hat, wurde seitdem korrigiert.',
	reason: 'Begründung',
	open: (place: string) => `${place} in der Prüfung öffnen`,
	rebuild: 'Text neu vorbereiten',
	rebuildHint:
		'Die Suche bewahrt eine für die Suche aufbereitete Kopie Ihrer Ergebnistexte im Datenordner von Kalamu auf. Das erneute Vorbereiten startet von Ihren Ergebnissen und Korrekturen; nichts geht verloren.',
	rebuilt: 'Der Text wird bei der nächsten Suche neu vorbereitet.',
	moved:
		'Die Wörter stehen nicht mehr dort, wo die Suche sie gefunden hat: Der Text wurde seitdem korrigiert. Die Suche in der Prüfung zeigt, wo sie sich jetzt befinden.'
};

export const meaningAnswer: Messages['meaningAnswer'] = {
	open: 'Antwort aus diesen Textstellen schreiben',
	openHint:
		'Ein Modell schreibt einige Sätze aus den gefundenen Textstellen, jeder verknüpft mit den zugrunde liegenden Stellen. Nichts wird gesendet, bevor Sie auf „Antwort schreiben“ klicken.',
	title: 'Eine Antwort aus den gefundenen Textstellen',
	sentCloud: (provider: string, passages: number, documents: number, chars: string) =>
		`An ${provider} gesendet: Ihre Frage und ${passages === 1 ? 'die nächstliegende Textstelle' : `die ${passages} nächstliegenden Textstellen`} aus ${documents === 1 ? '1 Dokument' : `${documents} Dokumenten`}, nummeriert (${chars} Zeichen). Weder Titel noch Dateiname werden gesendet.`,
	sentServer: (server: string, host: string, passages: number, chars: string) =>
		`An den Server „${server}“ unter ${host} gesendet: Ihre Frage und ${passages === 1 ? 'die nächstliegende Textstelle' : `die ${passages} nächstliegenden Textstellen`}, nummeriert (${chars} Zeichen). Weder Titel noch Dateiname werden gesendet.`,
	sentOffline: (model: string) =>
		`Auf diesem Computer von ${model} geschrieben; es wird nichts gesendet.`,
	costAbout: (usd: string) => `Etwa ${usd}`,
	costStored: 'Bereits gefragt: Die gespeicherte Antwort wird ohne Kosten erneut angezeigt.',
	costOffline: 'Auf diesem Computer, ohne Kosten.',
	costUnknown: 'Dieses Modell hat keinen veröffentlichten Preis.',
	noKey: (provider: string) =>
		`Fügen Sie zuerst unter Einstellungen einen Schlüssel für ${provider} hinzu.`,
	notInstalled: (model: string) => `Laden Sie ${model} zuerst unter Einstellungen herunter.`,
	write: 'Antwort schreiben',
	waiting: (model: string) => `Warte auf ${model}…`,
	stop: 'Nicht weiter warten',
	stopped:
		'Warten beendet. Trifft die Antwort dennoch ein, wird sie gespeichert, und eine erneute Abfrage kostet nichts.',
	ready: 'Antwort bereit.',
	close: 'Schließen',
	heading: 'Antwort',
	note: (passages: number) =>
		`Ausschließlich auf Grundlage ${passages === 1 ? 'der folgenden Textstelle' : `der ${passages} folgenden Textstellen`} verfasst – nicht aus allen Projektdokumenten und nicht aus dem Weltwissen des Modells. Kalamu hat geprüft, dass jedes Zitat Wort für Wort in seiner Textstelle vorkommt.`,
	notAnswered: (model: string) =>
		`Laut ${model} beantworten die gefundenen Textstellen diese Frage nicht.`,
	notAnsweredHint:
		'Das bedeutet nicht, dass die Dokumente nie davon handeln: Versuchen Sie andere Wörter, eine Wortsuche oder „Welche Dokumente betreffen meine Frage?“ in den Projektdokumenten, damit jedes Dokument gelesen wird.',
	noneChecked: (model: string) =>
		`${model} hat eine Antwort geschrieben, doch keines seiner Zitate steht Wort für Wort in den Textstellen; daher wird nichts davon angezeigt.`,
	noneCheckedHint:
		'Kalamu zeigt nur an, was geprüft werden konnte. Ein anderes Modell oder eine anders formulierte Frage liefert möglicherweise eine prüfbare Antwort.',
	unchecked: 'Sätze, die nicht geprüft werden konnten',
	uncheckedNote:
		'Das Modell hat diese ohne Wortlaut geschrieben, der in den Textstellen wiederzufinden wäre. Sie gehören nicht zur Antwort: Stützen Sie sich nicht darauf.',
	leftOut: (n: number) =>
		n === 1
			? '1 Zitat wurde in den Textstellen nicht gefunden und wurde ausgelassen.'
			: `${n} Zitate wurden in den Textstellen nicht gefunden und wurden ausgelassen.`,
	passages: 'Gesendete Textstellen',
	passage: (n: number) => `Textstelle ${n}`,
	openPassage: (n: number, place: string) => `Textstelle ${n}, ${place}, in der Prüfung öffnen`,
	openQuote: (n: number) => `Diese Worte aus Textstelle ${n} in der Prüfung öffnen`,
	cost: (usd: string) => `Kosten: ${usd}`,
	cached: 'Bereits gefragt: ohne Kosten erneut angezeigt.',
	copy: 'Antwort kopieren',
	copied: 'Die Antwort und ihre Textstellen wurden kopiert.',
	copyQuestion: (question: string) => `Frage: ${question}`,
	copyPassages: 'Textstellen',
	copyNote:
		'Das Modell hat nur diese Textstellen gelesen; Kalamu hat geprüft, dass jedes Zitat in seiner Textstelle vorkommt.'
};

export const meaning: Messages['meaning'] = {
	kind: 'Suchen nach',
	kinds: {
		words: 'Wörter',
		context: 'Wörter im Kontext',
		quotations: 'Zitate',
		reuse: 'Übernommene Textstellen',
		meaning: 'Bedeutung'
	},
	lede: 'Textstellen, die einer Frage oder Beschreibung inhaltlich nahekommen – auch mit anderen Wörtern oder in einer anderen Sprache – im aus den Dokumenten gelesenen, von Ihnen korrigierten Text. Ein Modell wandelt beim Vorbereiten des Projekts jede Textstelle einmalig in Zahlen um, ebenso jede Frage, die Sie damit eingeben. Sie erhalten Textstellen zum Lesen; eine Antwort wird erst auf Ihren Wunsch daraus verfasst.',
	query: 'Frage oder Beschreibung',
	placeholder: 'Streit darüber, wer das Freitagsgebet leitet…',
	go: 'Suchen',
	searching: 'Suche läuft…',
	similarity: 'Ähnlichkeit',
	similarityHint:
		'Wie nahe eine Textstelle Ihrer Frage aus Sicht dieses Modells kommt, von −1 bis 1. Dies ist weder eine Wahrscheinlichkeit noch ein Relevanzmaß: Vergleichen Sie Textstellen untereinander, nicht mit einem Schwellenwert.',
	found: (listed: number, compared: number) =>
		`${listed === 1 ? 'Das ähnlichste Dokument' : `Die ${listed} ähnlichsten Dokumente`} von ${compared === 1 ? '1 verglichenen' : `${compared} verglichenen`}, ähnlichste zuerst`,
	none: 'Keine Textstelle wurde verglichen: Bereiten Sie zuerst den Text des Projekts vor.',
	open: (place: string) => `${place} in der Prüfung öffnen`,
	likeThis: 'Ähnliche Dokumente wie dieses',
	includeMedia: 'Bilder, Audio & Video einbeziehen',
	mediaKind: {
		image: 'Bild',
		audio: 'Audio',
		video: 'Video'
	},
	mediaPage: (n: number) => `Seite ${n}`,
	mediaPart: (n: number) => `Abschnitt ${n}`,
	coverage: {
		compared: (compared: number, documents: number) =>
			`Text von ${compared} von ${documents === 1 ? '1 Dokument' : `${documents} Dokumenten`} verglichen.`,
		mediaCompared: (n: number) =>
			n === 1
				? 'Außerdem 1 Bild, Audio- oder Videoabschnitt verglichen.'
				: `Außerdem ${n} Bilder, Audio- oder Videoabschnitte verglichen.`,
		notPrepared: (n: number) =>
			n === 1
				? '1 Dokument enthält Text, der für dieses Modell noch nicht vorbereitet ist: Es wurde nicht verglichen.'
				: `${n} Dokumente enthalten Text, der für dieses Modell noch nicht vorbereitet ist: Sie wurden nicht verglichen.`,
		missing: (n: number) =>
			n === 1
				? '1 Seite oder Abschnitt ist für dieses Modell noch nicht vorbereitet.'
				: `${n} Seiten oder Abschnitte sind für dieses Modell noch nicht vorbereitet.`,
		changed: (n: number) =>
			n === 1
				? '1 Seite oder Abschnitt wurde seit der Vorbereitung korrigiert und wird bis zur Aktualisierung ausgelassen.'
				: `${n} Seiten oder Abschnitte wurden seit der Vorbereitung korrigiert und werden bis zur Aktualisierung ausgelassen.`,
		absence:
			'Dass eine Textstelle nicht aufgeführt wird, bedeutet nicht, dass die Dokumente nie davon handeln: Verglichen wird nur vorbereiteter Text, und das Modell kann übersehen, was eine Wortsuche findet.'
	},
	setup: {
		title: 'Einrichtung',
		show: 'Einrichtung anzeigen',
		hide: 'Einrichtung ausblenden',
		noModels:
			'In dieser Installation von Kalamu steht noch kein Modell für die Bedeutungssuche zur Verfügung. Die Wortsuche funktioniert wie gewohnt.',
		model: 'Modell',
		chooseModel: 'Modell wählen…',
		local: 'Auf diesem Computer: Es wird nichts gesendet',
		cloud: (provider: string) => `Wird an ${provider} gesendet`,
		onServer: (model: string, server: string) => `${model} (${server})`,
		serverHere: (server: string) => `Auf diesem Computer über ${server}: Nichts verlässt ihn`,
		serverElsewhere: (server: string) =>
			`Wird an ${server} gesendet, einen Server auf einem anderen Computer`,
		serverAway: (server: string, host: string) =>
			`Wird an ${server} gesendet, einen Server unter ${host}`,
		price: (usd: string) => `${usd} pro Million Tokens`,
		languages: { many: 'viele Sprachen', english: 'vorwiegend Englisch' },
		gone: 'Das für dieses Projekt gewählte Modell wird nicht mehr angeboten. Wählen Sie ein anderes: Was das alte vorbereitet hat, bleibt erhalten, bis Sie es unten entfernen.',
		notInstalled:
			'Dieses Modell ist noch nicht heruntergeladen. Laden Sie es unter Einstellungen › Offline-Modelle herunter und kehren Sie dann zurück.',
		missingKey:
			'Für diesen Anbieter ist kein API-Schlüssel gespeichert. Speichern Sie einen unter Einstellungen › API-Schlüssel.',
		openOffline: 'Offline-Modelle öffnen',
		openKeys: 'API-Schlüssel öffnen',
		consentTitle: (provider: string) => `Den Text dieses Projekts an ${provider} senden?`,
		consentBody: (provider: string) =>
			`Um die Bedeutungssuche vorzubereiten, sendet Kalamu den korrigierten Text der Dokumente dieses Projekts an ${provider}, wo er in Zahlen umgewandelt wird. Danach wird auch jede Frage, die Sie in der Bedeutungssuche eingeben, an ${provider} gesendet. Was ${provider} aufbewahrt, regeln dessen eigene Bedingungen. Es wird nichts gesendet, bevor Sie die Vorbereitung starten.`,
		consentServerTitle: (server: string, host: string) =>
			`Den Text dieses Projekts an ${server} unter ${host} senden?`,
		consentServerBody: (server: string, host: string) =>
			`Um die Bedeutungssuche vorzubereiten, sendet Kalamu den korrigierten Text der Dokumente dieses Projekts an ${server}, einen Server unter ${host}, der ihn in Zahlen umwandelt. Danach wird auch jede Frage, die Sie in der Bedeutungssuche eingeben, dorthin gesendet. Der Server wird von der Person betrieben, die ihn eingerichtet hat, nach deren Regeln, nicht von einem Unternehmen unter Ihrem Konto. Ändert sich seine Adresse, werden Sie erneut gefragt. Es wird nichts gesendet, bevor Sie die Vorbereitung starten.`,
		consentedServer: (server: string, host: string, when: string) =>
			`Am ${when} haben Sie zugestimmt, Text und Fragen dieses Projekts an ${server} unter ${host} zu senden.`,
		consent: 'Dem Versand zustimmen',
		consented: (provider: string, when: string) =>
			`Am ${when} haben Sie zugestimmt, Text und Fragen dieses Projekts an ${provider} zu senden.`,
		estimate: 'Was die Vorbereitung tut',
		pieces: (n: number) =>
			n === 1 ? '1 Seite oder Abschnitt gelesen' : `${n} Seiten oder Abschnitte gelesen`,
		prepared: (n: number) => `${n} bereits vorbereitet`,
		missing: (n: number) => `${n} noch nicht vorbereitet`,
		changed: (n: number) => `${n} seit der Vorbereitung korrigiert`,
		chunks: (n: number) => (n === 1 ? '1 Textstelle zu senden' : `${n} Textstellen zu senden`),
		chunksLocal: (n: number) =>
			n === 1 ? '1 Textstelle vorzubereiten' : `${n} Textstellen vorzubereiten`,
		chars: (n: string) => `${n} Zeichen`,
		tokens: (n: string) => `etwa ${n} Tokens`,
		cost: (usd: string) => `etwa ${usd}`,
		under: (usd: string) => `weniger als ${usd}`,
		noPrice: 'Der Preis dieses Modells ist nicht bekannt.',
		estimateNote:
			'Eine Schätzung: Der Anbieter zählt Tokens nach eigener Methode. Was tatsächlich berechnet wird, wird während der Vorbereitung protokolliert.',
		localNote:
			'Auf diesem Computer: Es wird nichts gesendet und nichts berechnet. Dies kann eine Weile dauern.',
		skipped: (n: number) =>
			n === 1
				? '1 Textstelle mit fast keinen Buchstaben (Seitenzahl, Stempel) wird ausgelassen.'
				: `${n} Textstellen mit fast keinen Buchstaben (Seitenzahl, Stempel) werden ausgelassen.`,
		nothingRead: 'In diesem Projekt wurde noch nichts gelesen, das vorbereitet werden könnte.',
		prepare: 'Text vorbereiten',
		media: {
			title: 'Bilder, Audio & Video',
			notDownloaded:
				'Um Bilder, Aufnahmen und Videos zusammen mit Text auf diesem Computer zu durchsuchen, laden Sie EmbeddingGemma 2 – Bilder, Audio & Video (555\u00A0MB) unter Einstellungen › Offline-Modelle herunter.',
			counts: (prepared: number, total: number, missing: number) =>
				missing === 0
					? total === 0
						? 'Noch keine Bilder, Aufnahmen oder Videos in diesem Projekt.'
						: total === 1
							? '1 Medium auf diesem Computer vorbereitet.'
							: `Alle ${total} Medien auf diesem Computer vorbereitet.`
					: `${prepared} von ${total === 1 ? '1 Medium' : `${total} Medien`} vorbereitet (${missing} noch auf diesem Computer vorzubereiten).`,
			missingFiles: (n: number) =>
				n === 1
					? '1 Originaldatei fehlt auf dem Laufwerk und wurde übersprungen.'
					: `${n} Originaldateien fehlen auf dem Laufwerk und wurden übersprungen.`,
			prepare: 'Bilder, Audio & Video vorbereiten'
		},
		update: 'Aktualisieren',
		resume: 'Fortsetzen',
		ready: (when: string) => `Alles Gelesene ist vorbereitet. Zuletzt abgeschlossen am ${when}.`,
		readyNever: 'Alles Gelesene ist vorbereitet.',
		running: (done: number, total: number) =>
			`Vorbereitung: ${done} von ${total === 1 ? '1 Textstelle' : `${total} Textstellen`}…`,
		pause: 'Pausieren',
		cancel: 'Abbrechen',
		runs: 'Vorbereitungen',
		state: {
			running: 'Läuft',
			paused: 'Pausiert',
			cancelled: 'Abgebrochen',
			interrupted: 'Unterbrochen',
			failed: 'Fehlgeschlagen',
			done: 'Abgeschlossen'
		},
		run: (chunks: number, tokens: string) =>
			`${chunks === 1 ? '1 Textstelle' : `${chunks} Textstellen`}, ${tokens} Tokens berechnet`,
		spent: (usd: string) => `Bisher für dieses Projekt erfasst, Fragen eingeschlossen: ${usd}.`,
		queries: (n: number) => (n === 1 ? '1 Frage gestellt' : `${n} Fragen gestellt`),
		kept: 'Auf diesem Computer gespeichert',
		keptLine: (chunks: number, size: string) =>
			`${chunks === 1 ? '1 Textstelle' : `${chunks} Textstellen`}, ${size}`,
		inUse: 'In Verwendung',
		remove: 'Entfernen',
		removed: 'Entfernt. Ein erneutes Vorbereiten mit diesem Modell würde den Text erneut senden.',
		lostNote:
			'Diese Zahlen liegen im Datenordner von Kalamu. Werden sie entfernt oder gehen verloren, kostet das nur das erneute Vorbereiten des Texts: Ihre Ergebnisse und Korrekturen bleiben unberührt.',
		size: (bytes: number) =>
			bytes >= 1e9
				? `${(bytes / 1e9).toFixed(1).replace('.', ',')}\u00A0GB`
				: bytes >= 1e6
					? `${(bytes / 1e6).toFixed(1).replace('.', ',')}\u00A0MB`
					: `${Math.max(1, Math.round(bytes / 1e3))}\u00A0kB`
	},
	map: {
		title: 'Karte',
		lede: 'Jedes Dokument als ein Punkt, platziert nach seinem Text aus Sicht des Modells: Nahe beieinanderliegende Dokumente ähneln sich in Wortwahl und Thema. Die Positionen sind Näherungen und die Achsen haben keine feste Bedeutung. Der Punkt eines langen Dokuments ist der Durchschnitt seines gesamten Inhalts.',
		made: (model: string, when: string) =>
			`Erstellt mit ${model} aus dem am ${when} vorbereiteten Text.`,
		madeNever: (model: string) => `Erstellt mit ${model}.`,
		shown: (share: string) =>
			`Die beiden Richtungen zeigen etwa ${share} der Unterschiede zwischen den Dokumenten; die Liste der ähnlichsten Dokumente daneben berücksichtigt alle.`,
		placed: (placed: number, documents: number) =>
			`${placed} von ${documents === 1 ? '1 Dokument' : `${documents} Dokumenten`} platziert.`,
		unread: (n: number) => `${n} noch ohne gelesenen Text.`,
		notPrepared: (n: number) => `${n} noch nicht für dieses Modell vorbereitet.`,
		changed: (n: number) => `${n} seit der Vorbereitung korrigiert.`,
		withoutPreference: (n: number) =>
			`${n} mit mehreren Fassungen ohne bevorzugte Fassung: Die erste Fassung wird platziert.`,
		tooFew: (placed: number) =>
			`Eine Karte benötigt mindestens fünf platzierte Dokumente; bisher ${placed === 0 ? 'ist keines platziert' : placed === 1 ? 'ist nur 1 platziert' : `sind nur ${placed} platziert`}. Bereiten Sie mehr Text des Projekts vor oder fügen Sie Dokumente hinzu.`,
		noModel:
			'Die Karte entsteht aus dem für die Bedeutungssuche vorbereiteten Text. Wählen Sie ein Modell und bereiten Sie den Text unter Suche › Bedeutung vor.',
		openSetup: 'Bedeutungssuche öffnen',
		groupBy: 'Gruppieren nach',
		groups: { collection: 'Sammlung', tag: 'Etikett' },
		inNone: 'In keiner',
		others: 'Übrige',
		legend: 'Legende',
		zoomIn: 'Vergrößern',
		zoomOut: 'Verkleinern',
		whole: 'Ganze Karte anzeigen',
		canvas:
			'Karte der Dokumente. Pfeiltasten wechseln von Punkt zu Punkt, die Eingabetaste öffnet das Dokument, Plus und Minus vergrößern und verkleinern.',
		point: (title: string, group: string) => (group ? `${title}, ${group}` : title),
		documents: 'Platzierte Dokumente',
		selected: 'Ausgewählt',
		nearest: 'Ähnlichste Dokumente',
		noneSelected:
			'Wählen Sie einen Punkt oder ein Dokument aus der Liste, um die ähnlichsten Dokumente zu sehen.',
		noNeighbours: 'Kein weiteres Dokument ist platziert.',
		openDocument: 'Dokument öffnen',
		chunks: (n: number) => (n === 1 ? '1 Textstelle gemittelt' : `${n} Textstellen gemittelt`)
	}
};
