// The German interface: the Glossary, reports, diagnostics and support. Assembled with the other
// parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const glossary: Messages['glossary'] = {
	title: 'Glossar',
	lede: 'Die Begriffe, die Kalamu verwendet – für Kolleginnen und Kollegen, die diese Werkzeuge neu kennenlernen – sowie wofür sich jedes Exportformat eignet.',
	guideLead: 'Um Kalamu Schritt für Schritt kennenzulernen, vom ersten Auftrag bis zum Export:',
	wordsTitle: 'Begriffe',
	formatsTitle: 'Exportformate',
	keysTitle: 'Tastatur',
	keysLede:
		'Die Tastenkürzel, geordnet nach dem Bereich, in dem sie gelten. Solange ein Dialog geöffnet ist, bleiben Kürzel des dahinterliegenden Bildschirms inaktiv.',
	keysOr: 'oder',
	keyPlaces: {
		everywhere: 'Überall',
		newJob: 'Neuer Auftrag',
		review: 'In der Prüfung',
		search: 'In der Suche der Prüfung',
		scan: 'Auf einem Scan'
	},
	keys: {
		newJob: 'Neuer Auftrag öffnen',
		sidebar: 'Seitenleiste ein- oder ausklappen',
		find: 'Zum Filter- oder Suchfeld springen (in Alle Aufträge, Dokumenten, Suche oder Wörterbuch eines Projekts sowie im Glossar)',
		back: (pageBack: string) =>
			`Zum vorherigen Bildschirm zurückkehren, wie mit der Zurück-Taste der Maus. In der Prüfung blättert ${pageBack} stattdessen zur vorherigen Seite.`,
		escape: 'Ein Menü oder einen Dialog schließen oder eine fokussierte Fehlermeldung ausblenden',
		undo: 'Die unten im Fenster gemeldete Aktion rückgängig machen, solange Rückgängig angeboten wird (außerhalb eines Textfelds)',
		interfaceLarger:
			'Die gesamte Oberfläche vergrößern (bei der Prüfung eines Scans: in den Scan hineinzoomen)',
		interfaceSmaller:
			'Die gesamte Oberfläche verkleinern (bei der Prüfung eines Scans: aus dem Scan herauszoomen)',
		interfaceUsual:
			'Oberfläche auf Standardgröße zurücksetzen (bei der Prüfung eines Scans: Seite an den Bereich anpassen)',
		start: 'Auftrag starten',
		addLinks: 'Eingefügte YouTube-Links hinzufügen',
		newLine: 'Eine neue Zeile unter den Links beginnen',
		reviewed:
			'Seite als geprüft oder ungeprüft markieren; während einer Korrektur die Korrektur speichern (markiert die Seite als geprüft, wie Korrektur speichern)',
		nextPage:
			'Nächste Seite oder nächster Teil; Bild ↓ scrollt stattdessen einen fokussierten Bereich',
		previousPage:
			'Vorherige Seite oder vorheriger Teil; Bild ↑ scrollt stattdessen einen fokussierten Bereich',
		differenceSteps: 'Auf einer Abweichung im Text: zur vorherigen oder nächsten springen',
		differenceEnds: 'Auf einer Abweichung im Text: zur ersten oder letzten springen',
		openReadings: 'Auf einer Abweichung im Text: die Lesarten öffnen und fokussieren',
		nameSteps:
			'Auf einem Namen in einer Analyse: zum vorherigen oder nächsten springen (Pos1 und Ende: erster oder letzter)',
		nameMenu: 'Auf einem Namen in einer Analyse: Menü zum Umbenennen oder Entfernen öffnen',
		nextDifference:
			'Nächste Stelle, an der Modelle voneinander abweichen, mit geöffneten Lesarten; in einer Bibliografie nächste zu prüfende Literaturangabe',
		previousDifference:
			'Vorherige Stelle, an der Modelle voneinander abweichen; in einer Bibliografie vorherige zu prüfende Literaturangabe',
		closeReadings: 'Lesarten schließen, auch aus ihrem eigenen Feld heraus',
		moveReadings:
			'Lesarten am Griff links verschieben; zusammen mit Umschalt in größeren Schritten',
		splitter:
			'Trennlinie zwischen zwei Bereichen verschieben, sobald sie fokussiert ist; mit Umschalt in größeren Schritten',
		search: 'Im Text suchen oder zum Suchfeld zurückkehren',
		nextMatch: 'Nächster Treffer',
		previousMatch: 'Vorheriger Treffer',
		closeSearch: 'Trefferliste schließen, danach die Suche',
		zoomIn: 'Vergrößern',
		zoomOut: 'Verkleinern',
		fit: 'Seite an die Breite des Bereichs anpassen',
		pan: 'Auf dem Seitenbild: Ausschnitt verschieben; mit Umschalt fast um eine ganze Bereichsbreite'
	},
	filter: 'Begriff suchen',
	noMatch: 'Kein Begriff mit diesem Namen.',
	seeAlso: 'Siehe auch',
	whatIs: (word: string) => `Was „${word}“ bedeutet`,
	openGlossary: 'Glossar öffnen',
	openPrompts: 'Prompts ansehen und bearbeiten',
	terms: {
		ocr: {
			word: 'OCR und HTR',
			text: 'Die optische Zeichenerkennung (OCR) wandelt gedruckten Text in einem Bild in durchsuchbaren und bearbeitbaren Text um; die Handschriftenerkennung (HTR) leistet dasselbe für Handschriften. Kalamu nutzt für beides KI-Modelle, die die gesamte Seite im Zusammenhang lesen statt Zeichen für Zeichen wie ältere OCR-Verfahren. Sie kommen besser mit Spalten, verblasstem Druck und schwierigen Händen zurecht, können aber auf neue Weise irren (siehe Halluzination). Für sauberen Druck bietet Kalamu außerdem Tesseract auf dem eigenen Computer an.'
		},
		llm: {
			word: 'LLM (großes Sprachmodell)',
			text: 'Ein auf sehr großen Textmengen trainiertes Modell, das die wahrscheinlichste Fortsetzung einer Eingabe erzeugt. Die Modelle von Gemini, GPT, Claude und Mistral sind LLMs, die auch Bilder und Ton verarbeiten. Ihre Ausgaben lesen sich flüssig und treffen oft zu, sind aber nie verbürgt: Es handelt sich um wahrscheinlichen Text, nicht um eine Abschrift.'
		},
		whisper: {
			word: 'Offline-Transkription (Whisper)',
			text: 'Whisper ist ein offenes Spracherkennungsmodell, das Kalamu nach einmaligem Herunterladen in den Einstellungen auf Ihrem eigenen Computer ausführt. Nichts wird nach außen gesendet und nichts berechnet. Es arbeitet langsamer als Cloud-Modelle und kann Sprecher lokal zuordnen, sobald die Sprecherzuordnung in den Einstellungen heruntergeladen wurde.'
		},
		tesseract: {
			word: 'Offline-Textextraktion (Tesseract)',
			text: 'Tesseract ist eine offene OCR-Engine, die Kalamu auf Ihrem eigenen Computer ausführt. Laden Sie jede benötigte Sprache einmalig in den Einstellungen herunter; danach wird nichts nach außen gesendet und nichts berechnet. Es liest sauberen Druck zuverlässig und hält die Position jedes Wortes auf der Seite fest, woraus ALTO- und PAGE-XML-Dateien sowie durchsuchbare PDFs entstehen. Handschrift, verblasste oder beschädigte Seiten und komplexe Layouts liest ein KI-Modell besser. Da Tesseract die Sprache nicht selbst erkennt, wählen Sie sie aus; die Geschwindigkeit hängt vom Prozessor Ihres Computers ab.'
		},
		apiKey: {
			word: 'API-Schlüssel',
			text: 'Ein Zugangsschlüssel eines KI-Anbieters (Google, OpenAI, Anthropic, Mistral), mit dem Kalamu Aufträge über Ihr Konto ausführt; der Anbieter rechnet nach Verbrauch ab. Kalamu bewahrt Schlüssel im Schlüsselbund des Systems auf (Windows-Anmeldeinformationsverwaltung unter Windows, macOS-Schlüsselbund auf dem Mac) und sendet jeden Schlüssel ausschließlich an den ausstellenden Anbieter.'
		},
		prompt: {
			word: 'Prompt',
			text: 'Die Anweisungen, die mit jeder Seite, Aufnahme oder Textdatei an das Modell gesendet werden: was zu transkribieren ist, wie es gegliedert wird, in welcher Sprache und was auszulassen ist. Kalamu bringt erprobte Prompts für gängige Quellentypen mit. Unter Prompts (im linken Menü) sind sie nach Aufgabe geordnet: Lesen Sie nach, was gesendet wird, passen Sie sie an Ihre Quellen an oder verfassen Sie über Neuer Prompt einen eigenen. Neuer Auftrag bietet die Prompts der gewählten Aufgabe an. Spezialisierte OCR- und Sprachmodelle wie Mistral OCR, Voxtral und Whisper nehmen keinen Prompt entgegen.'
		},
		setup: {
			word: 'Konfiguration und Vergleich',
			text: 'Eine Konfiguration bezeichnet die Kombination aus Anbieter, Modell und Prompt, die auf die Dateien eines Auftrags angewendet wird. Ein Auftrag mit zwei oder mehr Konfigurationen vergleicht diese: In der Prüfung erhält jede ein Kennbuchstaben-Sigel, und Stellen mit abweichenden Lesarten werden hervorgehoben – ähnlich einem textkritischen Apparat, der die Lesarten seiner Zeugen verzeichnet.'
		},
		pipeline: {
			word: 'Pipeline',
			text: 'Unter einem Namen gespeicherte Einstellungen eines Auftrags – Aufgabe, Modelle, Prompts, Sprachen, Formate und Ziel –, sodass der nächste Auftrag mit einem Klick startet. Exportiert enthält eine Pipeline alle vollständigen Prompts sowie eine Markdown-Dokumentation zum Zitieren im Methodenteil oder zum Teilen mit Kolleginnen und Kollegen. Mehrere nacheinander ausgeführte Pipelines bilden einen Arbeitsablauf.'
		},
		workflow: {
			word: 'Arbeitsablauf',
			text: 'Mehrere Aufträge, die nacheinander auf denselben Dateien laufen, jeder als eigener Schritt: etwa den Text aus Scans extrahieren, ihn prüfen und anschließend Personen und Orte darin erfassen. Ein Schritt arbeitet auf den Dateien oder auf dem Text eines früheren Schritts in Ihrer korrigierten Fassung. Wo Sie eine Prüfung vorsehen, wartet Kalamu, bis Sie auf der Auftragsseite oder in der Prüfung auf Fortsetzen klicken, sodass der nächste Schritt Ihren freigegebenen Text liest. Für einen einfachen zweistufigen Ablauf wählen Sie unten in Neuer Auftrag „Danach“; längere Abläufe erstellen Sie unter Arbeitsabläufe.'
		},
		tokens: {
			word: 'Tokens',
			text: 'Die Einheiten, in denen Modelle Text zählen und Anbieter ihn abrechnen. Ein Token ist ein Wortteil, im Englischen im Schnitt etwa vier Zeichen; andere Sprachen und Schriften benötigen häufig mehr. Auch Bilder und Ton werden in Tokens gezählt. Die Kostenschätzung vor einem Auftrag und die abgerechneten Kosten danach beruhen auf dem Anbieterpreis pro Million gelesener und geschriebener Tokens.'
		},
		reasoning: {
			word: 'Denktiefe (Denkaufwand)',
			text: 'Wie ausführlich manche Modelle eine Frage durcharbeiten, bevor sie antworten. Die Zwischenschritte werden als geschriebene Tokens berechnet, aber nicht angezeigt. Mehr Denkaufwand kann bei anspruchsvollen Urteilen helfen – etwa bei einer Analyse oder einer schwierigen Handschrift –, kostet aber mehr und dauert länger. Jedes Modell bietet eigene Stufen; Neuer Auftrag schlägt für das Lesen von Seiten und Aufnahmen die niedrigste vor, und unter Denktiefe können Sie für jedes Modell eine andere wählen. Die verwendete Stufe wird in der Provenienz festgehalten.'
		},
		tier: {
			word: 'Stufe',
			text: 'Die Einordnung eines Modells innerhalb des Angebots seines Anbieters: leistungsfähig (langsamer und teurer, für besonders schwierige Handschriften und Dokumente), ausgewogen oder schlank (schnell und günstig, für sauberen Druck). Eine Stufe vergleicht nur die Modelle desselben Anbieters untereinander, nicht zwischen verschiedenen Anbietern: Ein ausgewogenes Modell des einen kann besser lesen als das leistungsfähigste eines anderen. Modelle auf diesem Computer werden innerhalb ihrer eigenen Familie eingeordnet. Neuer Auftrag ordnet Modelle nach Stufe oder nach Anbieter; Preis und ein Test an wenigen Seiten zeigen das Übrige.'
		},
		economy: {
			word: 'Sparmodus (Stapelverarbeitung)',
			text: 'Sendet einen Auftrag an die Stapelverarbeitung des Anbieters, die innerhalb eines Tages etwa zum halben Preis antwortet. Kalamu holt die Ergebnisse beim nächsten Öffnen ab; die Anwendung muss dazwischen nicht geöffnet bleiben. Eine Analyse, die aus dem Text zitiert, sowie eine zeilenweise übersetzte Transkription werden dennoch sofort zum regulären Preis gesendet, damit Kalamu jede Antwort am Text prüfen kann.'
		},
		groundTruth: {
			word: 'Referenztext',
			text: 'Ein als korrekt gesicherter Text, an dem die Ausgabe eines Modells gemessen wird. In Kalamu wird jede Seite, die Sie korrigieren oder unverändert als geprüft markieren, zum Referenztext dieser Seite.'
		},
		errorRates: {
			word: 'Zeichen- und Wortfehlerrate (CER, WER)',
			text: 'Der Anteil der Zeichen beziehungsweise Wörter, die ein Modell gegenüber dem Referenztext falsch wiedergegeben hat: eingefügte, ausgelassene oder ersetzte Zeichen bzw. Wörter geteilt durch die Länge des korrekten Textes. Eine Zeichenfehlerrate von 2\u00A0% entspricht etwa einem falschen Zeichen auf fünfzig. Kalamu berechnet sie nur für geprüfte Seiten; sie zeigen also die gefundenen Fehler, nicht übersehene. Bei Transkriptionen zählen nur die gesprochenen Wörter, nicht Zeitstempel oder Sprechernamen. Ein Vergleich aus einem abgeschlossenen Auftrag misst gegen den damals eingefrorenen Stand der korrigierten oder geprüften Seiten; spätere Korrekturen verändern ihn nicht.'
		},
		agreement: {
			word: 'Übereinstimmung zwischen Modellen (Kappa)',
			text: 'Wie häufig zwei Modelle bei denselben Dokumenten zu derselben Analyseantwort gelangt sind. Bei einer Auswahl aus einer Liste zeigt Kalamu den Anteil der Dokumente mit übereinstimmendem Wert sowie Cohens Kappa, das zufällige Übereinstimmung herausrechnet: Zwei Modelle, die fast immer „Neutral“ antworten, stimmen oft überein, ohne dass dies viel aussagt. Ein Kappa von 1 bedeutet volle Übereinstimmung, 0 nicht besser als Zufall. Bei einer Liste von Namen oder Themen zeigt es, wie viele der insgesamt gefundenen Namen beide Modelle genannt haben. Die Auftragsseite zeigt diese Werte beim Modellvergleich einer Analyse; verglichen werden die ursprünglichen Modellantworten vor Ihren Korrekturen.'
		},
		hallucination: {
			word: 'Halluzination',
			text: 'Text, den ein Modell erzeugt, obwohl er nicht in der Quelle steht: ein plausibles Wort an einer unleserlichen Stelle, ein Satz, den niemand gesprochen hat, oder ein Name, den eine Analyse von anderswo einträgt. Ein flüssiger Text ist kein Beweis für Richtigkeit. Die Prüfung einer Stichprobe an der Quelle – wie sie die Prüfansicht ermöglicht – ist die wichtigste Absicherung.'
		},
		provenance: {
			word: 'Provenienz',
			text: 'Die Dokumentation, wie ein Ergebnis entstanden ist. Neben jeder Ausgabe schreibt Kalamu eine Datei provenance.json mit Modell und genauer Version, Prompt, den Einstellungen jeder Anfrage, Daten, Kosten, dem Prüf- und Korrekturstatus jeder Seite sowie – bei Projektdokumenten – Titel und Quellenbeschreibung, sodass das Vorgehen nachvollziehbar beschrieben und wiederholt werden kann.'
		},
		machineReadable: {
			word: 'Maschinenlesbar',
			text: 'In einer Form, die andere Programme ohne menschliches Mitlesen weiterverarbeiten können. JSON und CSV sind maschinenlesbar, ein Word-Dokument nur sehr eingeschränkt und ein Scan überhaupt nicht. Wählen Sie solche Formate, wenn Ergebnisse ausgezählt, durchsucht oder in eine Datenbank übernommen werden sollen.'
		},
		openModels: {
			word: 'Offene Modelle (Open Weights)',
			text: 'Modelle, deren Hersteller das Modell selbst – seine Gewichte – zum Herunterladen und eigenen Betrieb veröffentlichen: Whisper, Googles Gemma, die OCR- und Bedeutungssuche-Modelle unter Einstellungen › Offline-Modelle sowie die meisten über Ollama betriebenen Modelle. Auf dem eigenen Computer oder einem eigenen Server ausgeführt, senden sie nichts an ein Unternehmen, verursachen keine Nutzungsgebühren und arbeiten nach dem Herunterladen offline. Modelle, die auf einen Laptop passen, sind langsamer und schwächer als große Cloud-Modelle und können Text auslassen oder hinzuerfinden; prüfen Sie ihre Ausgaben. „Offen“ bedeutet Unterschiedliches: Veröffentlicht werden die Gewichte, selten die Trainingsdaten, und jedes Modell hat eine eigene Lizenz.'
		},
		ownServer: {
			word: 'Eigener Server (Ollama)',
			text: 'Ein Computer, der Modelle für Sie oder Ihre Einrichtung statt für einen kommerziellen Anbieter ausführt: Ollama auf diesem Computer oder einem anderen im Büro oder ein Dienst Ihrer Universität bzw. Ihres Rechenzentrums unter einer OpenAI-kompatiblen Adresse. Fügen Sie ihn unter Einstellungen › Ollama und andere Server hinzu. Kalamu testet jedes Modell mit drei kleinen Anfragen (eine Antwort, ein gelesenes Bild, ein ausgefülltes Formular) und bietet es nur für bestandene Aufgaben an. Ihre Dateien gehen nur an diesen Server, kein Anbieter rechnet ab, und ein etwaiger Schlüssel liegt im Systemschlüsselbund. Ein Server im Netzwerk ist nicht dieser Computer: Ein Projekt mit „Auf diesem Computer behalten“ nutzt nur Server mit lokaler Adresse, niemals solche, bei denen Sie angegeben haben, dass sie zu einem anderen Computer führen.'
		},
		iiif: {
			word: 'IIIF (digitale Bibliotheken)',
			text: 'IIIF (International Image Interoperability Framework) ist ein verbreiteter Standard, über den digitale Bibliotheken, Archive und Museen ihre Digitalisate bereitstellen. Jeder Band wird durch ein Manifest beschrieben: eine kleine Datei unter eigener Adresse, die Seiten, Bilder sowie Angaben wie Titel und Rechte aufführt. Fügen Sie diese Adresse in Neuer Auftrag oder einem Projekt unter „Aus digitaler Bibliothek hinzufügen (IIIF)“ ein; Kalamu listet die Seiten auf und lädt Ihre Auswahl als ein Dokument in seinen Datenordner. Die Bibliothek sieht Ihre Abrufe wie bei einem Websitebesuch; eigene Dateien werden nicht gesendet. Die Rechteangabe regelt die zulässige Nutzung der Bilder.'
		},
		meaning: {
			word: 'Bedeutungssuche (Embeddings)',
			text: 'Eine Suche, die Textstellen mit ähnlicher Bedeutung zu Ihrer Frage findet – auch wenn sie andere Wörter oder eine andere Sprache verwenden. Ein spezielles Embedding-Modell wandelt beim Vorbereiten eines Projekts jede Textstelle des korrigierten Textes einmalig in eine Zahlenliste um und ebenso jede eingegebene Frage; Textstellen mit den nächstliegenden Zahlen erscheinen zuerst. Ein Cloud-Modell erhält Text und Fragen nach Ihrer Zustimmung und rechnet nach Tokens ab; das Modell unter Einstellungen › Offline-Modelle sendet nichts. Die Zahlen liegen im Datenordner von Kalamu und kosten bei Verlust nur eine erneute Vorbereitung. Ähnlichkeit ist nicht gleich Relevanz, und das Modell kann übersehen, was die Wortsuche findet. Erreichbar in der Projektsuche unter Bedeutung.'
		},
		pseudonym: {
			word: 'Pseudonymisierte Kopie',
			text: 'Eine Kopie eines Dokumenttextes, in der alle Namen, für die Sie im Projektwörterbuch unter Pseudonyme eine Ersetzung hinterlegt haben, überall dort ersetzt werden, wo der Text dieselbe Schreibweise nutzt. Das Dokument selbst, sein Text und Ihre Korrekturen bleiben unverändert. Dies ist keine vollständige Anonymisierung: Kalamu erkennt weder abweichende Schreibweisen noch Namen außerhalb des Wörterbuchs noch indirekte Merkmale wie Beruf, Dorf oder Datum. Lesen Sie jede Kopie vor der Weitergabe vollständig gegen und bewahren Sie die Zuordnungstabelle getrennt davon auf.'
		},
		keptHere: {
			word: 'Auf diesem Computer behalten',
			text: 'Eine Sperre für ein Projekt, sodass dessen Dokumente ausschließlich von lokalen Engines auf diesem Computer verarbeitet werden: Tesseract, Whisper, von Kalamu heruntergeladene Modelle sowie ein eigener Server unter einer Adresse auf diesem Computer – sofern Sie nicht angegeben haben, dass sie zu einem anderen Computer führt. Aktivieren Sie dies über „Auf diesem Computer behalten“ auf der Projektseite. Neuer Auftrag, Arbeitsabläufe, Wörterbuchvorschläge, Prüfung und Bedeutungssuche bieten dann nichts anderes an, und Kalamu blockiert jeden anderen Dienst, sodass kein Cloud-Modell versehentlich gewählt werden kann. Heben Sie die Sperre auf, wenn Dokumente wieder extern verarbeitet werden dürfen.'
		}
	},
	formats: {
		txt: 'Reiner Text, überall lesbar und am einfachsten zu durchsuchen oder in andere Werkzeuge zu übernehmen. Eine Markierung zeigt den Beginn jeder Seite.',
		markdown:
			'Text mit leichter Auszeichnung für Überschriften und Listen, direkt lesbar und gut geeignet für Notizwerkzeuge wie Obsidian.',
		docx: 'Ein Word-Dokument mit einer Überschrift pro Seite – zum Lesen, Kommentieren oder Teilen mit Kolleginnen und Kollegen, die mit Word arbeiten.',
		json: 'Jede Seite, jeder Abschnitt, jede Antwort oder jeder Eintrag mit allen Einzelheiten, maschinenlesbar für Skripte und Datenbanken.',
		xlsx: 'Eine Tabelle mit einer Zeile pro Seite, Abschnitt, Dokument oder Eintrag (bei Analysen eine Spalte pro Feld), die sich per Doppelklick in Excel, LibreOffice oder Numbers unabhängig von deren Sprache öffnet. Jede Zelle enthält Text exakt wie geschrieben. Ideal zum Lesen, Sortieren und Filtern in einer Tabellenkalkulation.',
		csv: 'Dieselbe Tabelle als kommagetrennter Klartext für R, Python, Statistikprogramme oder Datenbankimporte. Deutsch- oder französischsprachiges Excel zeigt sie mitunter in einer einzigen Spalte an: Öffnen Sie dort stattdessen die .xlsx-Datei.',
		srt: 'Untertitel mit Zeitstempeln für Videoplayer und Schnittprogramme.',
		vtt: 'Untertitel für das Web (WebVTT), wie sie Web-Videoplayer verwenden.',
		searchable_pdf:
			'Das Original-PDF mit unsichtbarer Textschicht, sodass es durchsuchbar und der Text kopierbar ist. Nur bei Modellen, die Textpositionen auf der Seite ausgeben: Tesseract, Mistral OCR, LightOnOCR-3 und Soma-1X Lite.',
		alto: 'Der Text jeder Seite mit den Positionen von Blöcken, Zeilen und Wörtern im ALTO-Standard, den digitale Bibliotheken, eScriptorium und Transkribus lesen. Nur bei Modellen mit Textpositionen: Tesseract verortet jedes Wort; Mistral OCR, LightOnOCR-3 und Soma-1X Lite verorten Absätze, deren Zeilen und Wörter anschließend geschätzt werden. Korrekturen behalten ihre Wortpositionen.',
		page_xml:
			'Der Text jeder Seite in einer eigenen Datei (name.p0001.page.xml) mit Positionen von Bereichen, Zeilen und Wörtern im PAGE-Format für Transkribus, eScriptorium und Aletheia. Nur bei Modellen mit Textpositionen: Tesseract verortet jedes Wort; Mistral OCR, LightOnOCR-3 und Soma-1X Lite verorten Blöcke, deren Zeilen geschätzt und entsprechend gekennzeichnet werden. Korrekturen behalten ihre Wortpositionen.',
		tei: 'Der Text in TEI P5, dem Standard für wissenschaftliche Editionen, zur Weiterbearbeitung in Oxygen, FairCopy oder TEI Publisher: Seiten, Absätze und Zeilen bzw. Redebeiträge mit Sprecher und Zeitstempel sowie ein Header mit Ihrer Quellenbeschreibung, dem Modell und dem Prüfstatus. Regelbasiert erzeugt, ohne Modellaufruf und ohne Raten.',
		bibtex:
			'Aus einer Bibliografie extrahierte Literaturangaben für LaTeX, Zotero oder JabRef: ein Eintrag pro Titel mit einem Zitierschlüssel, der über Exporte hinweg stabil bleibt. Enthält nur zitierte Werke; zurückgestellte Einträge werden ausgelassen.',
		ris: 'Dieselben Literaturangaben für Zotero, EndNote, Mendeley und die meisten Bibliothekskataloge.',
		csl_json:
			'Dieselben Literaturangaben für Zotero, Pandoc und Werkzeuge, die Zitate in einem gewählten Stil formatieren. Von den drei Formaten bewahrt es die meisten Angaben.',
		provenance:
			'Wird stets neben den Ergebnissen gespeichert: wie sie erzeugt wurden (siehe Provenienz).'
	}
};

export const report: Messages['report'] = {
	link: 'Problem melden',
	review: 'Problem melden',
	note: 'Ein Fehler, eine Idee oder eine anstößige Ausgabe eines Modells: Melden Sie es uns auf GitHub. Die Seite öffnet sich in Ihrem Browser; Kalamu sendet nichts von selbst – teilen Sie daher nur, was öffentlich sichtbar sein darf.'
};

export const diagnostics: Messages['diagnostics'] = {
	button: 'Diagnosedatei speichern…',
	title: 'Diagnosedatei speichern',
	lede: 'Eine einzelne ZIP-Datei zum Anhängen an einen Fehlerbericht, damit die Ursache gefunden werden kann. Kalamu sendet sie nicht: Sie wählen den Speicherort und können vorab hineinschauen.',
	reading: 'Inhalt der Datei wird zusammengestellt…',
	inFile: 'In der Datei enthalten',
	parts: {
		readme: 'Erläuterung jeder Datei, auf Englisch',
		about:
			'Die Versionen von Kalamu, Betriebssystem, Webview, FFmpeg, llama.cpp und Tesseract, die installierten Offline-Modelle sowie die erkannten Grafikprozessoren und die aktuelle Auswahl',
		settings: 'Ihre Einstellungen, ohne die von Ihnen gewählten Ordner',
		log: (day: string) => `Das Protokoll vom ${day}`,
		panic: 'Was Kalamu bei einem Absturz aufgezeichnet hat'
	},
	never:
		'Niemals in der Datei enthalten: Ihre Dokumente oder daraus gelesener Text, Ihre Prompts und Antworten, Ihre API-Schlüssel, Ihr Benutzername sowie Namen und Adressen Ihrer eigenen Server. Jeder Pfad behält nur seine letzten beiden Bestandteile.',
	size: (size: string) => `Die Datei wird ${size} groß sein.`,
	bytes: (bytes: number) =>
		bytes < 1e6
			? `${Math.max(1, Math.round(bytes / 1e3))}\u00A0kB`
			: `${(bytes / 1e6).toFixed(1).replace('.', ',')}\u00A0MB`,
	saveButton: 'Speichern…',
	cancel: 'Abbrechen',
	close: 'Schließen',
	saving: 'Datei wird gespeichert…',
	saved: (path: string) =>
		`Gespeichert unter ${path}. Hängen Sie die Datei an Ihren Bericht auf GitHub an.`,
	show: {
		windows: 'Im Datei-Explorer anzeigen',
		macos: 'Im Finder anzeigen',
		linux: 'Im Dateimanager anzeigen'
	},
	fileType: 'ZIP-Archiv'
};

export const unexpected: Messages['unexpected'] = {
	screenTitle: 'Diese Ansicht reagiert nicht mehr',
	screenBody:
		'Beim Anzeigen dieser Ansicht ist in Kalamu ein Fehler aufgetreten. Alles Gespeicherte bleibt erhalten, und laufende Aufträge arbeiten weiter. Gehen Sie zurück oder wählen Sie eine andere Ansicht in der Seitenleiste.',
	back: 'Zurück',
	reload: 'Fenster neu laden',
	message:
		'In Kalamu ist ein Fehler aufgetreten. Alles Gespeicherte bleibt erhalten. Falls die Ansicht fehlerhaft aussieht, öffnen Sie sie erneut über die Seitenleiste.',
	retry: 'Erneut versuchen'
};

export const support: Messages['support'] = {
	title: 'Entwicklung unterstützen',
	note: 'Kalamu ist ein Projekt von {author} (Universität Bayreuth). Wenn es Ihnen nützlich ist, können Sie helfen, seine Weiterentwicklung zu finanzieren. Eine Unterstützung ist völlig freiwillig und schaltet keine zusätzlichen Funktionen frei.',
	link: 'Einen Kaffee spendieren'
};
