// The German interface: errors, by the id the app sends. Assembled with the other parts in
// `index.ts`.

import type { Messages } from '../en/index.js';

/** Eine Größe in Bytes, übergeben als Text in Fehlerwerten, formatiert wie in den Einstellungen. */
function diskSize(bytes: string): string {
	const n = Number(bytes);
	return n >= 1e9
		? `${new Intl.NumberFormat('de', { maximumFractionDigits: 1, minimumFractionDigits: 1 }).format(n / 1e9)}\u00A0GB`
		: `${Math.round(n / 1e6)}\u00A0MB`;
}

export const error: Messages['error'] = {
	'library.address_empty': 'Fügen Sie die Adresse eines IIIF-Manifests ein.',
	'library.address_unreadable':
		'Diese Adresse kann Kalamu nicht lesen. Fügen Sie die vollständige Adresse des Manifests ein, beginnend mit https://.',
	'library.address_scheme': 'Die Adresse einer Bibliothek beginnt mit https://.',
	'library.address_credentials': 'Lassen Sie Benutzername und Passwort aus der Adresse weg.',
	'library.address_local':
		'Kalamu ruft nur Adressen im Internet ab, niemals diesen Computer oder das lokale Netzwerk.',
	'library.refused':
		'Die Bibliothek hat die Anfrage abgelehnt. Der Band ist möglicherweise gesperrt oder erfordert eine Anmeldung, die Kalamu nicht durchführt.',
	'library.not_found': 'Die Bibliothek stellt unter dieser Adresse nichts mehr bereit.',
	'library.failed':
		'Der Server der Bibliothek hat nicht geantwortet. Versuchen Sie es später erneut.',
	'library.busy':
		'Die Bibliothek hat Kalamu gebeten, länger zu warten als vorgesehen. Versuchen Sie es später erneut: Bereits geladene Seiten bleiben erhalten.',
	'library.unreachable':
		'Die Bibliothek konnte nicht erreicht werden. Prüfen Sie die Verbindung oder ob der Bibliotheksserver über https antwortet.',
	'library.too_large': 'Die Antwort der Bibliothek ist größer, als Kalamu verarbeitet.',
	'library.not_a_manifest':
		'Diese Adresse liefert kein IIIF-Manifest. Suchen Sie auf der Bibliotheksseite nach dem IIIF-Link, oft am IIIF-Logo erkennbar.',
	'library.no_pages': 'Dieses Manifest enthält keine Seiten.',
	'library.too_many_pages':
		'Dieses Manifest enthält mehr Seiten, als Kalamu als einen einzelnen Band lädt.',
	'library.not_an_image':
		'Die Bibliothek hat kein von Kalamu lesbares Bildformat geliefert (JPEG, PNG, TIFF oder WebP).',
	'library.no_image': 'Keine der ausgewählten Seiten besitzt ein Bild, das Kalamu abrufen kann.',
	'library.stopped': 'Gestoppt.',
	'library.write_failed': 'Die Seite konnte nicht im Datenordner von Kalamu gespeichert werden.',
	'library.confirm_many': (p: Record<string, string>) =>
		`Bestätigen Sie, dass Kalamu alle ${p.count} Seiten abrufen soll.`,
	'references.empty': 'Die Datei ist leer.',
	'references.too_large': 'Die Datei ist größer, als Kalamu einliest (50\u00A0MB).',
	'references.too_many':
		'Die Datei enthält mehr als 20.000 Literaturangaben. Exportieren Sie aus Zotero eine kleinere Sammlung.',
	'references.unknown_format':
		'Kalamu liest BibTeX, RIS und CSL JSON. Exportieren Sie die Sammlung in Zotero erneut in einem dieser drei Formate.',
	'references.not_json':
		'Die Datei sieht wie CSL JSON aus, ist aber unvollständig. Exportieren Sie sie erneut aus Zotero.',
	'references.not_csl':
		'Diese JSON-Datei ist keine Liste von Literaturangaben. Exportieren Sie die Sammlung in Zotero als CSL JSON.',
	'references.none': 'Keine einzige Literaturangabe in der Datei konnte gelesen werden.',
	'meaning.unavailable': 'Die Bedeutungssuche ist in dieser Kopie von Kalamu nicht verfügbar.',
	'meaning.no_model': 'Wählen Sie zuerst ein Modell für die Bedeutungssuche.',
	'meaning.unknown_model': 'Dieses Modell wird nicht mehr angeboten. Wählen Sie ein anderes.',
	'meaning.no_consent':
		'Stimmen Sie zuerst zu, den Text dieses Projekts an den Anbieter des Modells zu senden: Es wurde noch nichts gesendet.',
	'meaning.running': 'Der Text des Projekts wird bereits vorbereitet.',
	'meaning.model_changed':
		'Das Modell wurde auf seinem Server geändert, seit der Text dieses Projekts vorbereitet wurde: Unter diesem Namen antwortet nun ein anderes Modell, dessen Werte nicht mit den bisherigen vergleichbar sind. Bereiten Sie den Text erneut vor. Die bisherigen Daten bleiben erhalten, bis Sie sie entfernen.',
	'meaning.empty_query': 'Geben Sie eine Frage oder Beschreibung ein.',
	'meaning.search_first':
		'Suchen Sie erneut nach dieser Frage und fordern Sie dann eine Antwort an.',
	'meaning.cannot_answer':
		'Dieses Modell kann keine Antwort aus Text verfassen. Wählen Sie ein anderes Modell.',
	'meaning.month_ceiling':
		'Die Ausgaben dieses Monats haben die Obergrenze aus Einstellungen › Ausgaben erreicht; die Vorbereitung wurde daher angehalten. Das bisher Vorbereitete bleibt erhalten: Erhöhen Sie die Obergrenze und wählen Sie dann Aktualisieren, um dort fortzufahren.',
	'spending.month_ceiling':
		'Die Ausgaben dieses Monats haben die Obergrenze aus Einstellungen › Ausgaben erreicht. Es wurde nichts gesendet.',
	'search.too_short': 'Geben Sie ein Wort mit mindestens zwei Buchstaben ein.',
	'search.no_word': 'Geben Sie ein Wort ein: Ein Sternchen oder Satzzeichen allein findet nichts.',
	'search.stopped': 'Die Suche wurde durch eine neuere ersetzt.',
	'search.date': (p: Record<string, string>) =>
		`„${p.date}“ konnte nicht als Datum gelesen werden. Geben Sie ein Jahr, Monat und Jahr oder einen Tag an: 1985, März 1985, 12. März 1985.`,
	'reuse.undecided':
		'Dieses Dokument hat mehrere Fassungen und keine bevorzugte. Wählen Sie eine auf der Dokumentseite und kehren Sie dann zurück.',
	'reuse.no_text': 'Für dieses Dokument wurde noch kein Text gelesen. Lesen Sie es zuerst ein.',
	'reuse.passage_gone':
		'Diese Wörter stehen nicht in der maßgeblichen Fassung dieses Dokuments (Ihrer bevorzugten oder der einzigen). Suchen Sie stattdessen nach dem gesamten Dokument.',
	'reuse.passage_short': (p: Record<string, string>) =>
		`Kalamu sucht nach mindestens ${p.least} gemeinsamen Wörtern; hier stehen nur ${p.words}. Wählen Sie eine längere Textstelle oder eine kleinere Zahl unter Optionen.`,
	'search.index':
		'Die Suche konnte ihre Kopie Ihrer Ergebnistexte nicht lesen. Bereiten Sie den Text aus der Suche heraus erneut vor; Ihre Ergebnisse bleiben unberührt.',
	'project.not_found': 'Dieses Projekt oder das, worauf es verweist, existiert nicht mehr.',
	'project.elsewhere': 'Dies gehört zu einem anderen Projekt oder existiert nicht mehr.',
	'project.no_name': 'Geben Sie einen Namen an.',
	'project.kept_here': (p: Record<string, string>) => {
		if (!p.project)
			return 'Dieses Projekt – oder ein anderes, das eines seiner Dokumente ebenfalls enthält – wird auf diesem Computer behalten: Sein Text darf nicht nach außen gesendet werden. Wählen Sie ein Modell auf diesem Computer oder heben Sie die Sperre auf.';
		if (!p.document)
			return `„${p.project}“ wird auf diesem Computer behalten: ${p.provider} würde dessen Dateien nach außen senden. Wählen Sie eine Engine auf diesem Computer oder heben Sie die Sperre im Projekt auf. Es wurde nichts gesendet.`;
		const more = Number(p.others ?? 0);
		const [also, fromThem, removeThem] =
			more === 0
				? ['befindet sich', 'diesem Dokument', 'entfernen Sie es']
				: [
						more === 1
							? 'und ein weiteres Dokument befinden sich'
							: `und ${more} weitere Dokumente befinden sich`,
						'diesen Dokumenten',
						'entfernen Sie sie'
					];
		return `„${p.document}“ ${also} auch in „${p.project}“, das auf diesem Computer behalten wird: ${p.provider} würde Text aus ${fromThem} erhalten. Wählen Sie eine Engine auf diesem Computer, ${removeThem} aus einem der beiden Projekte oder heben Sie die Sperre in „${p.project}“ auf. Es wurde nichts gesendet.`;
	},
	'project.no_tag': 'Geben Sie das hinzuzufügende Etikett ein.',
	'project.seed': 'Ein Startwert darf höchstens sechs Ziffern haben.',
	'project.export': 'Der Export konnte nicht geschrieben werden.',
	'dictionary.no_entry':
		'Dieser Eintrag befindet sich nicht mehr im Wörterbuch. Er wurde möglicherweise zusammengeführt oder geteilt.',
	'dictionary.no_label': 'Geben Sie dem Eintrag eine Bezeichnung.',
	'dictionary.namespaces':
		'Diese stammen aus verschiedenen Feldern – etwa Personen und Orte – und bleiben getrennt.',
	'dictionary.kept_apart':
		'Sie haben entschieden, einige davon getrennt zu halten. Heben Sie diese Entscheidung zuerst auf, um sie zusammenzuführen.',
	'dictionary.too_few': 'Wählen Sie mindestens zwei Zeilen aus.',
	'dictionary.same_entry':
		'Diese gehören bereits zu demselben Eintrag. Nehmen Sie zuerst eine heraus.',
	'dictionary.nothing_to_compare': 'Dieses Feld enthält weniger als zwei Zeilen zum Vergleichen.',
	'dictionary.no_replacement': 'Geben Sie eine Ersetzung ein.',
	'dictionary.replacement_is_a_name':
		'Eine Ersetzung muss sich von den Namen unterscheiden, die sie ersetzt.',
	'dictionary.copy_changed':
		'Der Text hat sich geändert, seit die Kopie angezeigt wurde. Prüfen Sie die Kopie vor dem Export erneut.',
	'dictionary.copy_dictionary_changed':
		'Das Wörterbuch hat sich geändert, seit diese Kopie angezeigt wurde; die Datei entspräche daher nicht der von Ihnen gelesenen Kopie. Die Kopie wird erneut angezeigt: Lesen Sie sie vor dem Export.',
	'unit.pages_empty': 'Geben Sie mindestens eine Seite an.',
	'unit.pages_unreadable': 'Verwenden Sie Seitenzahlen und Bereiche, etwa 1, 3-5, 8 (links).',
	'unit.no_such_page': 'Dieses Dokument hat keine solche Seite.',
	'unit.not_contents': 'Nur ein Inhaltsverzeichnis besitzt Einzelstücke.',
	'unit.already_made': 'Aus diesen Einträgen wurden die Einzelstücke bereits erstellt.',
	'unit.no_pages': 'Weisen Sie diesem Einzelstück zuerst seine Seiten zu.',
	'unit.not_pdf': 'Derzeit lassen sich nur Einzelstücke eines PDFs einzeln lesen.',
	'unit.not_joinable':
		'Nur zwei verschiedene Einzelstücke desselben Inhaltsverzeichnisses können verbunden werden.',
	'unit.other_result':
		'Dieses Einzelstück gehört zu einem anderen Inhaltsverzeichnis. Öffnen Sie es dort.',
	'unit.bad_split': 'Teilen Sie ein Einzelstück zwischen zwei seiner Seiten.',
	'unit.none_chosen': 'Wählen Sie mindestens ein Einzelstück aus.',
	'job.not_found': 'Dieser Auftrag existiert nicht mehr.',
	'job.not_text':
		'Auf diese Weise lassen sich nur extrahierter Text, Transkriptionen, korrigierter Text und Übersetzungen analysieren.',
	'job.nothing_read':
		'Es wurde noch nichts gelesen, sodass noch nichts analysiert werden kann. Starten Sie den Auftrag oder warten Sie auf die ersten Seiten.',
	'passage.too_short': 'Markieren Sie mindestens 3 Buchstaben oder Ziffern zur Korrektur.',
	'passage.too_long':
		'Die Textstelle ist zu lang für eine Einzelkorrektur; korrigieren Sie einen längeren Abschnitt mit einem Korrekturauftrag.',
	'passage.context': 'Der Kontext um die Textstelle ist zu lang.',
	'passage.changed':
		'Der Text unter der Markierung hat sich geändert; es wurde nichts gesendet oder angewendet. Markieren Sie die Textstelle erneut.',
	'passage.empty': 'Die Antwort des Modells war leer.',
	'passage.too_different':
		'Die Antwort des Modells weicht zu stark von der Textstelle ab, um als Korrektur zu gelten.',
	'passage.not_waiting': 'Dieser Vorschlag wartet nicht mehr auf eine Entscheidung.',
	'region.not_finite': 'Der Bereich konnte nicht vermessen werden. Zeichnen Sie ihn erneut.',
	'region.outside': 'Der Bereich ragt über die Seite hinaus. Zeichnen Sie ihn innerhalb der Seite.',
	'region.too_small': 'Der Bereich ist zu klein. Zeichnen Sie einen größeren Rahmen.',
	'region.no_page':
		'Diese Seite ist nicht in der Datei enthalten, daher lässt sich dort kein Bereich zeichnen.',
	'region.adjusts':
		'Der geänderte Bereich befindet sich auf dieser Seite in der gelesenen Form nicht mehr. Zeichnen Sie den Rahmen erneut.',
	'region.not_found': 'Dieser Bereich existiert nicht mehr.',
	'region_reading.changed':
		'Die Wörter an der Stelle dieses Ergebnisses haben sich geändert; es wurde nichts gesendet oder ersetzt. Prüfen Sie die Seite erneut.',
	'region_reading.nowhere':
		'Dieses Ergebnis hat keine eindeutige Stelle im Seitentext. Kopieren Sie es stattdessen.',
	'region_reading.empty': 'Das Modell hat in diesem Bereich keinen Text gefunden.',
	'region_reading.cannot_read':
		'Dieses Modell kann keinen Seitentext lesen. Wählen Sie ein anderes.',
	'region_reading.not_waiting': 'Dieses Ergebnis wartet nicht mehr auf eine Entscheidung.',
	'media.region_not_finite': 'Der Bereich konnte nicht vermessen werden. Zeichnen Sie ihn erneut.',
	'media.region_outside_page':
		'Der Bereich liegt außerhalb der Seite. Zeichnen Sie ihn erneut über dem zu lesenden Ausschnitt.',
	'media.region_too_small':
		'Der Bereich ist zum Lesen zu klein. Zeichnen Sie einen größeren Rahmen.',
	'media.region_no_page': 'Nur eine PDF-Seite oder ein Bild lässt sich bereichsweise erneut lesen.',
	'media.preparation_invalid':
		'Diese Seite lässt sich nicht auf diese Weise drehen oder zuschneiden. Behalten Sie in jeder Richtung mindestens ein Zehntel der Seite und halten Sie den Falz von den Rändern fern.',
	'media.region_no_images':
		'Dieses Modell liest keine Bilder, und ein Bereich wird als Bild gesendet. Wählen Sie ein Modell, das Seiten liest.',
	'job.database': 'Die Auftragsdatenbank konnte nicht gelesen oder geschrieben werden.',
	'job.running': 'Dieser Auftrag läuft bereits.',
	'job.imported': (p: Record<string, string>) =>
		`„${p.name}“ wurde aus einer Datei importiert: Kein Modell hat es gelesen, daher gibt es nichts erneut auszuführen oder zu vergleichen.`,
	'job.not_imported': (p: Record<string, string>) =>
		`${p.name} ist keine importierte Transkription: Es lässt sich keine Aufnahme zuordnen.`,
	'job.not_imported_ocr': (p: Record<string, string>) =>
		`${p.name} ist keine importierte PAGE- oder ALTO-XML-Extraktion: Es lässt sich kein Scan oder PDF zuordnen.`,
	'job.no_recording': (p: Record<string, string>) =>
		`${p.name} ist keine Aufnahme zugeordnet. Ordnen Sie eine zu, um sie anzuhören.`,
	'job.empty': 'Fügen Sie mindestens eine Datei hinzu und wählen Sie ein Modell.',
	'job.no_language': 'Wählen Sie die Zielsprache der Übersetzung.',
	'job.same_setup':
		'Dieses Modell steht bereits mit demselben Prompt und denselben Einstellungen im Auftrag und würde mit sich selbst verglichen. Wählen Sie ein anderes Modell oder ändern Sie Prompt oder Einstellungen.',
	'job.mixed_reading':
		'Eine Analyse mit einer Zeile pro Eintrag liest Seite für Seite und lässt sich nicht mit einer Analyse vergleichen, die einmal pro Dokument antwortet. Wählen Sie für jedes Modell dieselbe Analyseart.',
	'job.link_needs_folder':
		'Wählen Sie einen Ordner für die Ergebnisse: Ein YouTube-Video oder aus einer Bibliothek geladene Seiten haben keinen eigenen Ordner, neben dem Ergebnisse gespeichert werden könnten.',
	'source.private':
		'Dieses Video ist privat und kann nicht ausgewertet werden. Nur öffentliche Videos lassen sich transkribieren.',
	'source.not_found':
		'Unter diesem Link findet YouTube kein Video: Es wurde möglicherweise entfernt.',
	'source.not_youtube':
		'Dies ist kein Link zu einem YouTube-Video. Verwenden Sie einen watch-, youtu.be-, Shorts- oder Live-Link; Playlists und Kanäle können nicht ausgewertet werden.',
	'source.not_a_recording': (p: Record<string, string>) =>
		`${p.name} ist weder eine Audiodatei noch ein Video, das Kalamu liest.`,
	'source.not_a_scan': (p: Record<string, string>) =>
		`${p.name} ist weder ein PDF noch ein Bild, das Kalamu liest.`,
	'media.encrypted':
		'Dieses PDF ist passwortgeschützt. Entfernen Sie das Passwort und fügen Sie die Datei erneut hinzu.',
	'media.unsupported': 'Dieser Dateityp wird noch nicht unterstützt.',
	'media.read': (p: Record<string, string>) =>
		p.file ? `${p.file} konnte nicht gelesen werden.` : 'Die Datei konnte nicht gelesen werden.',
	'media.pdf': 'Das PDF konnte nicht geöffnet werden.',
	'media.image': 'Das Bild konnte nicht gelesen werden.',
	'media.no_such_page': (p: Record<string, string>) =>
		`Seite ${p.page} ist in dieser Datei nicht vorhanden.`,
	'media.ffmpeg': 'FFmpeg konnte diese Datei nicht umwandeln oder teilen.',
	'media.changed':
		'Diese Datei hat sich geändert, seit sie dem Auftrag hinzugefügt wurde. Starten Sie einen neuen Auftrag, um sie im aktuellen Zustand zu lesen.',
	'media.page_changed': (p: Record<string, string>) =>
		`Die Seitendatei ${p.file} hat sich geändert, seit sie dem Auftrag hinzugefügt wurde. Starten Sie einen neuen Auftrag, um sie im aktuellen Zustand zu lesen.`,
	'media.no_text_to_correct':
		'Diese Datei enthält keinen Text zum Korrigieren. Extrahieren Sie zuerst ihren Text und korrigieren Sie dann das Ergebnis.',
	'media.no_text_for_model':
		'Dieses Modell liest nur Text, und diese Datei enthält keinen. Wählen Sie ein Modell, das PDFs und Bilder liest.',
	'media.page_without_text': (p: Record<string, string>) =>
		`Seite ${p.page} enthält keinen lesbaren Text: Es ist ein Scan ohne Textschicht. Extrahieren Sie zuerst den Text oder wählen Sie ein Modell, das Seitenbilder liest.`,
	'media.no_pdf_of_pages': 'Dieses Modell liest keine mehrseitigen PDFs.',
	'media.no_text_files': 'Dieses Modell kann keine Textdateien lesen.',
	'media.analysis_of_text_only':
		'Dieses Modell liest nur Text. Extrahieren Sie zuerst den Text und analysieren Sie das Ergebnis oder wählen Sie ein Modell, das PDFs und Bilder liest.',
	'media.no_whole_pdf':
		'Dieses Modell liest keine ganzen PDFs. Extrahieren Sie zuerst den Text und analysieren Sie das Ergebnis oder wählen Sie ein Modell, das PDFs liest.',
	'media.no_images': 'Dieses Modell akzeptiert keine Bilder.',
	'media.image_format': (p: Record<string, string>) =>
		`Dieses Modell akzeptiert keine ${p.format}-Bilder, und sie können noch nicht umgewandelt werden. Wandeln Sie sie in JPEG oder PNG um oder wählen Sie Gemini, das sie direkt liest.`,
	'media.no_pages_nor_images': 'Dieses Modell liest weder PDF-Seiten noch Seitenbilder.',
	'media.photograph_format':
		'Dieses Foto kann nicht angezeigt werden: Wandeln Sie es zuerst in JPEG oder PNG um.',
	'media.analysis_of_pages':
		'Eine Analyse liest ein Dokument als einzelne Datei. Extrahieren Sie zuerst den Text dieser Seiten und analysieren Sie dann das Ergebnis.',
	'media.analysis_of_image_pages': (p: Record<string, string>) =>
		`Dieses Bild enthält ${p.pages} Seiten, eine Analyse liest ein Dokument jedoch als Einheit. Speichern Sie die Seiten als einzelnes PDF, um sie zusammen zu analysieren.`,
	'media.document_kind': 'Dieses Modell kann diese Dokumentart nicht lesen.',
	'media.no_youtube':
		'Dieses Modell kann keine YouTube-Videos auswerten. Wählen Sie ein Gemini-Modell, das sie unterstützt.',
	'media.captions': (p: Record<string, string>) =>
		`${p.file ? `${p.file} kann nicht importiert werden: ` : ''}Die Zeitangaben von Untertitel ${p.subtitle} in Zeile ${p.line} sind unlesbar. Korrigieren Sie die Datei in einem Texteditor und importieren Sie sie erneut.`,
	'media.no_captions': (p: Record<string, string>) =>
		`${p.file ?? 'Diese Datei'} kann nicht importiert werden: Keine Zeile enthält Zeitangaben eines Untertitels.`,
	'media.ocr_xml': (p: Record<string, string>) =>
		`${p.file ? `${p.file} kann nicht importiert werden: ` : ''}Zeile ${p.line ?? '?'}${p.element ? ` (<${p.element}>)` : ''} ist kein gültiges PAGE- oder ALTO-XML.`,
	'media.no_audio': 'Dieses Modell kann keine Aufnahmen lesen. Wählen Sie ein Modell für Audio.',
	'media.no_video': 'Dieses Modell kann keine Videodateien lesen. Wählen Sie Gemini Decision 2.',
	'media.video_format': (p: Record<string, string>) =>
		`Dieses Modell akzeptiert ${p.format}-Videodateien nicht direkt. Wandeln Sie das Video zuerst in MP4 oder WebM um.`,
	'media.video_too_large': (p: Record<string, string>) =>
		`Dieses Video ist ${p.mb}\u00A0MB groß und übersteigt die ${p.max_mb}\u00A0MB, die dieses Modell pro Anfrage akzeptiert. Kürzen oder komprimieren Sie es zuerst.`,
	'media.reading_needs_ffmpeg':
		'Zum Lesen dieser Datei wird FFmpeg benötigt, das neben der Anwendung nicht gefunden wurde.',
	'media.converting_needs_ffmpeg':
		'Für dieses Modell muss die Aufnahme umgewandelt oder geteilt werden, wofür FFmpeg nötig ist; es wurde neben der Anwendung nicht gefunden.',
	'media.no_audio_format':
		'Kein von diesem Modell akzeptiertes Audioformat konnte geschrieben werden.',
	'media.playing_needs_ffmpeg':
		'Zum Abspielen dieser Aufnahme wird FFmpeg benötigt, das neben der Anwendung nicht gefunden wurde.',
	'media.no_playing_format': 'Kein vom Player lesbares Audioformat konnte geschrieben werden.',
	'source.no_such_page': (p: Record<string, string>) =>
		`${p.file} hat keine Seite ${p.pages}. Korrigieren Sie die ausgewählten Seiten.`,
	'source.pages_unreadable': (p: Record<string, string>) =>
		`„${p.pages}“ ist keine gültige Seitenliste. Geben Sie Seitenzahlen und Bereiche an, etwa 24-31, 60.`,
	'source.read_whole': (p: Record<string, string>) =>
		`${p.file} wird für diese Aufgabe als Ganzes gelesen; einzelne Seiten lassen sich nicht auswählen.`,
	'source.lines_unreadable':
		'Die zeitcodierten Zeilen der Transkription, aus der dieser Text stammt, können nicht gelesen werden. Übergeben Sie die Transkription erneut über „Diesen Text in einem neuen Auftrag verwenden“.',
	'source.frozen_unreadable':
		'Die Transkription, aus der dieser Text eingefroren wurde, kann nicht mehr gelesen werden. Übergeben Sie sie erneut über „Diesen Text in einem neuen Auftrag verwenden“.',
	'job.pages_unread':
		'Einige Seiten konnten nicht gelesen werden. Wiederholen Sie sie, damit die Seiten zusammengeführt werden.',
	'job.no_page_read': 'Keine Seite konnte gelesen werden.',
	'job.no_part_read':
		'Kein Teil des Textes konnte gelesen werden. Wiederholen Sie die Teile, damit sie zusammengeführt werden.',
	'job.batch_ended':
		'Der Anbieter hat den Stapel beendet, ohne diese Seiten zu beantworten. Klicken Sie auf Fehlgeschlagene Seiten wiederholen, um sie erneut zu senden.',
	'job.batch_unreadable':
		'Der Stapel konnte beim Anbieter nicht gelesen werden. Klicken Sie auf Fehlgeschlagene Seiten wiederholen, um sie erneut zu senden.',
	'job.batch_overdue':
		'Der Anbieter war lange nach Ablauf der Frist für diesen Stapel nicht erreichbar; die Antworten wurden daher aufgegeben. Klicken Sie auf Fehlgeschlagene Seiten wiederholen, um sie erneut zu senden.',
	'prompt.invalid':
		'Der Prompt konnte nicht gespeichert werden: Er benötigt einen Namen und Anweisungen.',
	'prompt.no_fields': 'Eine Analyse benötigt mindestens ein Feld.',
	'prompt.unnamed_field': 'Jedes Feld benötigt einen Namen.',
	'prompt.no_answer_field':
		'Eine Antwort mit Textbelegen benötigt ein Feld für die eigentliche Antwort.',
	'prompt.duplicate_field': 'Zwei Felder tragen denselben Namen.',
	'prompt.reserved_field':
		'Diesen Namen verwendet Kalamu für Zitate: Geben Sie dem Feld einen anderen Namen.',
	'job.cited_needs_text':
		'Zitate lassen sich nur in einer Transkription oder einem Text finden. Transkribieren oder lesen Sie diese Datei zuerst und wählen Sie dann „Diesen Text verwenden“.',
	'job.text_too_long':
		'Dieser Text ist zu lang, um vom gewählten Modell auf einmal gelesen zu werden. Wählen Sie ein Modell mit größerem Kontext.',
	'cited.not_cited': 'Diese Antwort enthält keine Zitate zum Bearbeiten.',
	'cited.no_entry':
		'Dieser Eintrag ist nicht mehr in den Antworten enthalten. Prüfen Sie sie erneut.',
	'cited.no_quotation':
		'Dieses Zitat ist nicht mehr in den Antworten enthalten. Prüfen Sie sie erneut.',
	'cited.no_field': 'Dieses Feld gehört nicht zum Eintrag.',
	'cited.not_a_choice': 'Wählen Sie einen der Werte des Feldes oder lassen Sie es leer.',
	'cited.nothing_to_confirm':
		'Es ist keine Textstelle mehr vorhanden, um dies zu bestätigen. Fügen Sie zuerst eine aus dem Text hinzu.',
	'cited.not_in_turn':
		'Diese Textstelle ist zu lang für ein Zitat oder erstreckt sich über zwei Seiten. Wählen Sie eine kürzere.',
	'cited.invented':
		'Nur Zitate, die Kalamu Wort für Wort im Text gefunden hat, können behalten werden: Dieses gehört nicht dazu.',
	'prompt.few_values': 'Eine Auswahl benötigt mindestens zwei Werte.',
	'prompt.empty_group': '„Eine Zeile pro Eintrag“ benötigt mindestens eine Spalte.',
	'prompt.nested_group': 'Eine Spalte kann nicht selbst Zeilen enthalten.',
	'prompt.two_groups':
		'Eine Analyse kann „Eine Zeile pro Eintrag“ nur einmal enthalten, nicht zweimal.',
	'prompt.two_parts':
		'Zwei Spalten enthalten denselben Bestandteil einer Literaturangabe. Behalten Sie nur eine davon.',
	'prompt.group_alone':
		'Bei „Eine Zeile pro Eintrag“ ist jedes Feld eine Spalte der Zeile: Verschieben Sie die anderen Felder hinein.',
	'records.not_records': 'Diese Analyse hat keine Zeilen zum Korrigieren.',
	'records.no_row': 'Diese Zeile ist nicht mehr auf der Seite. Die Zeilen wurden neu geladen.',
	'records.no_column': 'Diese Spalte gehört nicht zu dieser Analyse.',
	'records.not_a_choice': 'Wählen Sie einen der Werte der Spalte oder lassen Sie die Zelle leer.',
	'records.no_page_before': 'Diese Seite wurde nicht zusammen mit der vorherigen Seite gelesen.',
	'reference.not_a_bibliography': 'Diese Antworten sind keine Liste von Literaturangaben.',
	'reference.not_read':
		'Diese Seite wurde nicht gelesen und enthält keine Literaturangabe zur Korrektur.',
	'reference.none':
		'Diese Literaturangabe ist nicht mehr auf der Seite. Die Literaturangaben wurden neu geladen.',
	'reference.nothing_before':
		'Vor dieser Literaturangabe steht keine andere, mit der sie verbunden werden könnte.',
	'reference.not_joined': 'Diese Literaturangabe ist nicht mit der vorherigen verbunden.',
	'reference.words_not_found':
		'Diese Wörter stehen nicht im gedruckten Text. Geben Sie die ersten Wörter der zweiten Literaturangabe genau wie gedruckt an.',
	'reference.no_words': 'Geben Sie die Literaturangabe ein, wie sie gedruckt ist.',
	'reference.not_added':
		'Nur eine selbst hinzugefügte Literaturangabe kann entfernt werden. Lassen Sie diese stattdessen weg.',
	'prompt.unnamed_pipeline': 'Eine Pipeline benötigt einen Namen und mindestens ein Modell.',
	'prompt.pipeline_taken': (p: Record<string, string>) =>
		`Eine Pipeline trägt bereits den Namen „${p.name}“. Wählen Sie einen anderen Namen.`,
	'workflow.incomplete':
		'Ein Arbeitsablauf benötigt einen Namen und mindestens einen Schritt, jeweils mit einem Modell.',
	'workflow.no_steps': 'Ein Arbeitsablauf benötigt mindestens einen Schritt.',
	'workflow.not_earlier': 'Ein Schritt kann nur das Ergebnis eines früheren Schritts lesen.',
	'workflow.not_text':
		'Ein Schritt kann nur den Text einer Extraktion, Transkription, Korrektur oder Übersetzung lesen.',
	'workflow.cannot_read_text':
		'Die Aufgabe dieses Schritts liest keinen Text: Lassen Sie ihn stattdessen die Dateien lesen.',
	'workflow.not_finished': 'Dieser Schritt ist noch nicht abgeschlossen.',
	'profile.no_name': 'Ein Exportprofil benötigt einen Namen.',
	'profile.no_columns': 'Ein Exportprofil benötigt mindestens eine Spalte.',
	'profile.unnamed_column': 'Jede Spalte eines Exportprofils benötigt eine Überschrift.',
	'profile.bad_heading': 'Eine Spaltenüberschrift muss in eine Zeile passen.',
	'profile.duplicate_heading': 'Zwei Spalten tragen dieselbe Überschrift.',
	'profile.bad_separator':
		'Das Listentrennzeichen darf weder leer sein noch einen Zeilenumbruch enthalten.',
	'profile.bad_value': 'Eine Spalte fordert einen Wert an, den Kalamu nicht liefern kann.',
	'prompt.invalid_file':
		'Dies ist keine Kalamu-Datei für Prompts, Pipelines oder Arbeitsabläufe, oder sie stammt aus einer neueren Version von Kalamu.',
	'questions.invalid': 'Diese Fragen können in dieser Form nicht gestellt werden.',
	'decisions.sort':
		'Die Dateien lassen sich so nicht sortieren: Prüfen Sie Frage, Auswahl und beide Schwellenwerte.',
	'decisions.no_project':
		'Zum Behalten und Zurückstellen müssen die Dateien zu einem Projekt gehören: Fügen Sie diesen Auftrag auf der Projektseite hinzu („Bestehenden Auftrag hinzufügen“).',
	'decisions.sample_sheet':
		'Diese Datei konnte nicht als Stichprobenentscheidungen gelesen werden: Prüfen Sie, ob sie eine Datei- und eine Entscheidungsspalte (Behalten oder Zurückgestellt) enthält.',
	'handoff.blocked':
		'Diese Auswahl kann so nicht weitergegeben werden: Die Gründe stehen unten. Es wurde nichts erstellt und nichts gesendet.',
	'handoff.left_behind':
		'Einige der behaltenen Dokumente können nicht weitergegeben werden: Wählen Sie für sie eine Fassung oder haken Sie an, dass sie zurückbleiben. Es wurde nichts erstellt und nichts gesendet.',
	'questions.unnamed': 'Ein Fragensatz benötigt einen Namen.',
	'questions.invalid_file':
		'Dies ist keine Kalamu-Datei mit Fragensätzen, oder sie stammt aus einer neueren Version von Kalamu.',
	'provider.unknown': 'Unbekannter Anbieter.',
	'provider.missing_key':
		'Für diesen Anbieter ist kein API-Schlüssel gespeichert. Fügen Sie einen in den Einstellungen hinzu.',
	'provider.consent':
		'Kalamu darf Ihre Dateien noch nicht an diesen Anbieter senden. Starten Sie erneut und wählen Sie auf Nachfrage Senden.',
	'provider.unsupported': 'Dieses Modell beherrscht diese Aufgabe nicht.',
	'provider.retired':
		'Der Anbieter stellt dieses Modell nicht mehr bereit. Wählen Sie in Neuer Auftrag das Nachfolgemodell.',
	'provider.retired_unkept': (p: Record<string, string>) =>
		`${p.model} wird von seinem Anbieter nicht mehr bereitgestellt, und seine frühere Antwort für diesen Abschnitt ist nicht mehr gespeichert, sodass er nicht erneut gelesen werden kann.`,
	'provider.cannot_read':
		'Dieses Modell kann einige der Dateien nicht lesen: Bilder erfordern ein bildfähiges Modell und die Analyse eines PDFs ein PDF-fähiges Modell. Wählen Sie ein anderes Modell oder extrahieren Sie zuerst den Text und analysieren Sie das Ergebnis.',
	'source.unsupported':
		'Eine der Dateien kann für diese Aufgabe nicht gelesen werden. Entfernen Sie sie oder wählen Sie eine andere Aufgabe.',
	'provider.auth':
		'Der Anbieter hat den API-Schlüssel abgelehnt. Prüfen Sie ihn in den Einstellungen.',
	'provider.quota':
		'Ihr Konto bei diesem Anbieter verfügt über kein Guthaben oder Kontingent mehr.',
	'provider.rate_limited':
		'Die Anfragengrenze des Anbieters wurde auch nach Warten erreicht. Warten Sie einige Minuten und versuchen Sie es erneut.',
	'provider.transient': 'Der Anbieter konnte nicht erreicht werden.',
	'provider.unreachable':
		'Kalamu konnte keine Verbindung zum Anbieter herstellen. Prüfen Sie die Internetverbindung; ein Auftrag pausiert und läuft selbstständig weiter, sobald die Verbindung zurück ist.',
	'provider.proxy':
		'Ein Proxy oder eine Firewall in diesem Netzwerk hat anstelle des Anbieters geantwortet; der Anbieter wurde nicht erreicht und der API-Schlüssel nicht geprüft. Wenden Sie sich an die Netzwerkadministration oder nutzen Sie ein anderes Netzwerk.',
	'provider.blocked': 'Der Anbieter hat es abgelehnt, Text für diese Seite zurückzugeben.',
	'provider.invalid_request': 'Der Anbieter hat die Anfrage abgelehnt.',
	'provider.other': 'Der Anbieter hat eine unerwartete Antwort gesendet.',
	'provider.unusable': 'Die Antwort des Anbieters war nicht verwertbar.',
	'provider.invalid_answer':
		'Die Antwort des Modells enthielt auch nach erneuter Nachfrage nicht die Felder der Analyse. Wählen Sie eine höhere Stufe unter Denktiefe oder ein anderes Modell.',
	'provider.cut_off':
		'Die Antwort brach am Ausgabelimit des Modells ab, bevor sie vollständig war. Senden Sie weniger Seiten pro Aufruf, fordern Sie weniger oder kürzere Felder an oder wählen Sie ein Modell mit längerer Ausgabe.',
	'provider.cut_off_filter':
		'Der Filter des Anbieters hat die Antwort vorzeitig abgebrochen, sodass sie nicht lesbar ist: Der Anbieter lehnt die Ausgabe zu einem Inhalt dieses Textes ab. Versuchen Sie ein anderes Modell oder einen anderen Anbieter.',
	'provider.cut_off_other':
		'Der Anbieter hat die Antwort aus einem anderen Grund als dem Ausgabelimit vorzeitig abgebrochen, sodass sie nicht lesbar ist. Versuchen Sie es später erneut oder wählen Sie ein anderes Modell.',
	'provider.cut_off_repetition':
		'Das Modell wiederholte fortlaufend dieselben Wörter; Kalamu hat die Antwort daher vor dem Limit abgebrochen und verworfen. Versuchen Sie ein anderes Modell oder drehen bzw. beschneiden Sie die Seite für bessere Lesbarkeit und klicken Sie dann auf Fehlgeschlagene Seiten wiederholen.',
	'provider.not_installed':
		'Dieses Offline-Modell oder die benötigten Sprachdaten wurden noch nicht heruntergeladen. Laden Sie sie in den Einstellungen herunter.',
	'provider.interrupted':
		'Vor dem Ende angehalten; wird fortgesetzt, sobald der Auftrag weiterläuft.',
	'provider.out_of_memory':
		'Dem Computer fehlte Arbeitsspeicher oder Grafikspeicher für das Offline-Modell. Schließen Sie andere Programme und klicken Sie dann auf Fehlgeschlagene Seiten wiederholen.',
	'offline.unknown_model': 'Dieses Offline-Modell ist dieser Version von Kalamu nicht bekannt.',
	'offline.busy': 'Ein anderes Modell wird bereits heruntergeladen; warten Sie, bis es fertig ist.',
	'offline.in_use': 'Ein laufender Auftrag verwendet dieses Modell; pausieren Sie ihn zuerst.',
	'offline.cancelled': 'Download abgebrochen.',
	'offline.download':
		'Das Modell konnte nicht heruntergeladen werden. Prüfen Sie Ihre Internetverbindung und versuchen Sie es erneut: Der Download wird dort fortgesetzt, wo er angehalten hat.',
	'offline.integrity':
		'Das heruntergeladene Modell war beschädigt und wurde verworfen. Versuchen Sie es erneut.',
	'offline.io': 'Die Modelldatei konnte nicht gelesen oder geschrieben werden.',
	'offline.no_space':
		'Auf dem Laufwerk für die Modelle ist nicht genug Speicherplatz frei. Geben Sie Platz frei und versuchen Sie es erneut.',
	'output.write': 'Die Ergebnisdateien konnten nicht geschrieben werden.',
	'disk.full':
		'Das Laufwerk ist voll. Geben Sie Speicherplatz frei und versuchen Sie es erneut: Einstellungen › Speicher zeigt, was Kalamu belegt.',
	'disk.short': (p: Record<string, string>) =>
		`Nicht genug freier Speicherplatz auf dem Laufwerk: ${diskSize(p.free)} frei, benötigt werden etwa ${diskSize(p.needed)}. Es wurde nichts geschrieben. Geben Sie Platz frei oder wählen Sie ein anderes Laufwerk und versuchen Sie es erneut.`,
	'ollama.pull_not_here': (p: Record<string, string>) =>
		`Kalamu lädt ein Modell nur für Ollama auf diesem Computer herunter, niemals für einen Server unter ${p.host}.`,
	'ollama.pull_nothing_answers': (p: Record<string, string>) =>
		`Unter ${p.host} antwortet nichts: Prüfen Sie, ob Ollama läuft, und versuchen Sie es erneut.`,
	'ollama.pull_refused': (p: Record<string, string>) =>
		`Ollama konnte ${p.model} nicht herunterladen.`,
	'ollama.pull_silent': (p: Record<string, string>) =>
		`Ollama hat beim Herunterladen von ${p.model} zehn Minuten lang nichts gesendet. Starten Sie den Download erneut: Er setzt dort fort, wo er angehalten hat.`,
	'ollama.pull_unfinished': (p: Record<string, string>) =>
		`Der Download von ${p.model} endete, bevor das Modell vollständig war. Starten Sie den Download erneut: Er setzt dort fort, wo er angehalten hat.`,
	'ollama.pull_not_suggested': (p: Record<string, string>) =>
		`${p.model} gehört nicht zu den von Kalamu vorgeschlagenen Modellen: Laden Sie es direkt über Ollama herunter.`,
	'ollama.pull_busy':
		'Ein Modell wird bereits heruntergeladen: Warten Sie den Abschluss ab oder stoppen Sie es.',
	'ollama.pull_registry_lookup': (p: Record<string, string>) =>
		`Dieser Computer konnte ollama.com zum Herunterladen von ${p.model} nicht erreichen: Die Namensauflösung schlug fehl. Prüfen Sie die Internetverbindung dieses Computers und versuchen Sie es erneut.`,
	'ollama.pull_registry_unreachable': (p: Record<string, string>) =>
		`Dieser Computer konnte ollama.com zum Herunterladen von ${p.model} nicht erreichen. Prüfen Sie die Internetverbindung dieses Computers und versuchen Sie es erneut.`,
	'ollama.pull_server_registry_lookup':
		'Der Server konnte ollama.com nicht erreichen: Die Namensauflösung schlug fehl. Die Ursache liegt auf Seiten des Servers.',
	'ollama.pull_server_registry_unreachable':
		'Der Server konnte ollama.com nicht erreichen. Die Ursache liegt auf Seiten des Servers.',
	'storage.refused':
		'Dieser Ordner kann die Daten von Kalamu nicht aufnehmen: Wählen Sie einen anderen.',
	'storage.busy': 'Der Datenordner wird bereits verschoben.',
	'storage.store_build': 'Kalamu aus dem Mac App Store kann seinen Datenordner nicht verschieben.',
	'command_line.unavailable':
		'Kalamu kann in dieser Kopie nicht ändern, wie ein Terminal die Befehlszeile findet.',
	'command_line.refused': 'Das System hat die Änderung abgelehnt; nichts wurde geändert.',
	'keys.keychain': 'Der Schlüsselbund des Systems hat die Anfrage abgelehnt.',
	'keys.no_keychain':
		'Auf dieser Desktop-Umgebung ist kein Schlüsselbund entsperrt; der Schlüssel wurde daher nicht gespeichert. Erstellen oder entsperren Sie einen im Passwortmanager Ihrer Desktop-Umgebung (Passwörter und Schlüssel unter GNOME, KWallet unter KDE) und speichern Sie den Schlüssel erneut. Kalamu speichert Schlüssel niemals in einer ungeschützten Datei.',
	'keys.format':
		'Dieser Schlüssel enthält ein Zeichen, das in keinem API-Schlüssel vorkommt, und wurde nicht gespeichert.',
	'settings.write': 'Die Einstellungen konnten nicht gespeichert werden.',
	'catalog.download': 'Die Modellliste konnte nicht heruntergeladen werden.',
	'catalog.invalid': 'Die heruntergeladene Modellliste konnte nicht gelesen werden.',
	'catalog.refused':
		'Die heruntergeladene Modellliste hat die Prüfungen von Kalamu nicht bestanden und wird nicht verwendet. Kalamu behält die bisherige Liste bei.',
	'file.read': 'Die Datei konnte nicht gelesen oder geschrieben werden.',
	'file.open':
		'Diese Datei konnte nicht geöffnet werden. Sie wurde möglicherweise verschoben oder gelöscht.',
	'file.missing':
		'Die Datei befindet sich nicht mehr an dem Ort, von dem sie hinzugefügt wurde; ihre Seiten können daher nicht angezeigt werden. Ihre Ergebnisse bleiben erhalten; legen Sie die Datei wieder dorthin, um sie hier zu sehen.',
	'file.other_kind':
		'Kalamu öffnet nur Dateitypen, die es selbst liest; diese Datei ist von einem anderen Typ und wurde nicht geöffnet.',
	'app.internal': 'In der Anwendung ist ein Fehler aufgetreten.',
	'app.jobs_running':
		'Nicht möglich, solange ein Auftrag läuft, ein Projekt für die Bedeutungssuche vorbereitet wird oder eine angeforderte Antwort aussteht: Warten Sie den Abschluss ab oder pausieren Sie den Vorgang.',
	'app.notDesktop': 'Dies funktioniert nur in der Desktop-Anwendung.',
	'project.file_not_kalamu': 'Diese Datei ist keine Kalamu-Projektdatei.',
	'project.file_damaged':
		'Diese Projektdatei ist beschädigt – möglicherweise wurde sie beim Kopieren abgeschnitten. Fordern Sie sie erneut an oder kopieren Sie sie noch einmal.',
	'project.file_newer':
		'Diese Projektdatei wurde mit einer neueren Version von Kalamu gespeichert. Aktualisieren Sie Kalamu und öffnen Sie sie dann erneut.',
	'project.file_write':
		'Die Projektdatei konnte nicht geschrieben werden. Prüfen Sie, ob genug Speicherplatz frei ist, oder wählen Sie einen anderen Ort.',
	'project.file_read': 'Die Projektdatei konnte nicht gelesen werden.',
	'project.frozen_text_missing':
		'Das Projekt wurde nicht gespeichert: Der korrigierte Text, den ein Auftrag gelesen und den Kalamu in jenem Stand aufbewahrt hat, liegt nicht mehr im Datenordner von Kalamu. Eine früher unter diesem Namen gespeicherte Datei bleibt unverändert.',
	'project.frozen_text_changed':
		'Das Projekt wurde nicht gespeichert: Der korrigierte Text, den ein Auftrag gelesen und den Kalamu in jenem Stand aufbewahrt hat, wurde seither verändert. Eine früher unter diesem Namen gespeicherte Datei bleibt unverändert.',
	'server.address_empty': (p: Record<string, string>) =>
		p.server
			? `Der Server „${p.server}“ hat keine Adresse. Ändern Sie ihn unter Einstellungen › Ollama und andere Server.`
			: 'Geben Sie die Adresse des Servers an, zum Beispiel http://localhost:11434.',
	'server.address_unreadable': (p: Record<string, string>) =>
		p.server
			? `Die Adresse des Servers „${p.server}“ kann nicht gelesen werden. Ändern Sie sie unter Einstellungen › Ollama und andere Server.`
			: 'Diese Adresse kann Kalamu nicht lesen. Schreiben Sie sie im Format http://localhost:11434.',
	'server.address_scheme': (p: Record<string, string>) =>
		p.server
			? `Die Adresse des Servers „${p.server}“ muss mit http:// oder https:// beginnen.`
			: 'Die Adresse muss mit http:// oder https:// beginnen.',
	'server.address_credentials': (p: Record<string, string>) =>
		p.server
			? `Die Adresse des Servers „${p.server}“ enthält einen Benutzernamen oder ein Passwort. Lassen Sie diese weg und tragen Sie den Schlüssel unter „Dieser Server erfordert einen Schlüssel“ ein.`
			: 'Lassen Sie Benutzername und Passwort aus der Adresse weg. Wenn der Server einen Schlüssel erfordert, aktivieren Sie „Dieser Server erfordert einen Schlüssel“ und geben Sie ihn dort ein.',
	'server.address_query': (p: Record<string, string>) =>
		p.server
			? `Die Adresse des Servers „${p.server}“ enthält ein ? oder #. Lassen Sie alles danach weg.`
			: 'Lassen Sie alles nach ? oder # in der Adresse weg.',
	'server.nothing_answers': (p: Record<string, string>) =>
		`Unter ${p.host} antwortet nichts. Prüfen Sie die Adresse und ob das Serverprogramm (etwa Ollama) auf jenem Computer läuft. Bei einem anderen Computer prüfen Sie, ob Netzwerkverbindungen zugelassen sind: Ollama nimmt standardmäßig nur Verbindungen vom eigenen Computer an.`,
	'server.not_ready': (p: Record<string, string>) =>
		`Der Server unter ${p.host} ist erreichbar, aber noch nicht bereit: Er startet oder ist ausgelastet. Ein Server, der erst auf Anfrage startet, kann mehrere Minuten brauchen. Versuchen Sie es in einigen Minuten erneut.`,
	'server.not_a_server': (p: Record<string, string>) =>
		`Unter ${p.host} antwortet etwas, aber kein Server, den Kalamu kennt (Ollama oder ein OpenAI-kompatibler Server). Prüfen Sie die Adresse bei den Betreibern.`,
	'server.key_needed': (p: Record<string, string>) =>
		`Der Server unter ${p.host} erfordert einen Schlüssel. Aktivieren Sie „Dieser Server erfordert einen Schlüssel“ und geben Sie ihn ein.`,
	'server.key_refused': (p: Record<string, string>) =>
		`Der Server unter ${p.host} hat den Schlüssel abgelehnt. Prüfen Sie ihn bei den Betreibern des Servers.`,
	'server.unreadable': (p: Record<string, string>) =>
		`Der Server unter ${p.host} hat geantwortet, aber Kalamu konnte die Antwort nicht lesen.`,
	'server.not_found':
		'Dieser Server ist nicht mehr in der Liste. Schließen Sie das Formular und prüfen Sie die Liste erneut.',
	'server.not_tried': (p: Record<string, string>) =>
		`${p.model} wurde unter dieser Adresse noch nicht getestet. Testen Sie es zuerst.`,
	'server.did_nothing': (p: Record<string, string>) =>
		`${p.model} hat weder das Testbild gelesen noch das Formular ausgefüllt, die Aufnahme transkribiert, den Text in Zahlen umgewandelt oder die Schnellentscheidung beantwortet und wird daher ausgelassen.`,
	'server.key_empty':
		'Geben Sie den von diesem Server verlangten Schlüssel ein oder deaktivieren Sie „Dieser Server erfordert einen Schlüssel“.',
	'server.key_missing': (p: Record<string, string>) =>
		`„${p.server}“ erfordert einen Schlüssel: Geben Sie ihn ein oder deaktivieren Sie „Dieser Server erfordert einen Schlüssel“.`,
	'server.bad_id': (p: Record<string, string>) =>
		`Der Server „${p.server}“ ist unter einer Kennung gespeichert, die Kalamu nicht akzeptiert. Entfernen Sie ihn und fügen Sie ihn erneut hinzu.`,
	'server.same_id': (p: Record<string, string>) =>
		`Der Server „${p.server}“ ist zweimal unter derselben Kennung gespeichert. Entfernen Sie ihn und fügen Sie ihn erneut hinzu.`,
	'server.no_name': 'Geben Sie dem Server einen Namen.',
	'server.same_name': (p: Record<string, string>) =>
		`Ein Server trägt bereits den Namen „${p.name}“. Wählen Sie einen anderen Namen.`,
	'server.at_once': (p: Record<string, string>) =>
		`Gleichzeitige Anfragen für „${p.server}“ müssen zwischen 1 und ${p.most} liegen.`,
	'server.model_no_name': (p: Record<string, string>) =>
		`Ein Modell des Servers „${p.server}“ hat keinen Namen.`,
	'server.model_twice': (p: Record<string, string>) =>
		`${p.model} ist für den Server „${p.server}“ doppelt aufgeführt.`,
	'server.no_answer_room': (p: Record<string, string>) =>
		`Die längste Antwort von ${p.model} auf „${p.server}“ muss größer als 0 Tokens sein.`,
	'server.context_too_small': (p: Record<string, string>) =>
		`${p.model} auf „${p.server}“ muss mehr Tokens lesen als seine längste Antwort umfasst: Erhöhen Sie „Liest bis zu“ oder verringern Sie „Längste Antwort“.`,
	'server.price': (p: Record<string, string>) =>
		`Ein Preis für ${p.model} auf „${p.server}“ ist keine Zahl größer oder gleich 0.`,
	'server.trial_day': (p: Record<string, string>) =>
		`Das Testdatum von ${p.model} auf „${p.server}“ konnte nicht gelesen werden. Testen Sie es erneut.`,
	'server.memory': (p: Record<string, string>) =>
		`Der Speicher von „${p.server}“ muss zwischen ${p.least} und ${p.most}\u00A0GB liegen.`,
	'server.picture_side': (p: Record<string, string>) =>
		`Die längste Seite eines an ${p.model} auf „${p.server}“ gesendeten Bildes muss zwischen ${p.least} und ${p.most} Pixeln liegen.`,
	'server.write': 'Die Liste Ihrer Server konnte nicht gespeichert werden.',
	'server.key_elsewhere':
		'Der Schlüssel eines Servers wird direkt beim Server unter Einstellungen › Ollama und andere Server festgelegt.',
	'server.trial_stopped': (p: Record<string, string>) => `Der Test von ${p.model} wurde gestoppt.`,
	'server.search_stopped': 'Die Suche nach dem Server wurde gestoppt.',
	'server.in_use': (p: Record<string, string>) =>
		`„${p.server}“ wird von einem laufenden Auftrag oder einer Vorbereitung für die Bedeutungssuche verwendet. Pausieren Sie den Vorgang oder warten Sie den Abschluss ab, bevor Sie den Server ändern oder entfernen.`,
	'server.removed':
		'Hierfür wird ein Server genutzt, der unter Einstellungen › Ollama und andere Server entfernt wurde. Fügen Sie den Server erneut hinzu und starten Sie einen neuen Auftrag damit: Ein erneut hinzugefügter Server gilt als neuer Server, den frühere Aufträge nicht kennen.',
	'register_checks.unnamed': 'Geben Sie dem Prüfsatz einen Namen.',
	'register_checks.empty': 'Fügen Sie dem Prüfsatz mindestens eine Regel hinzu.',
	'register_checks.unnamed_rule': 'Geben Sie jeder Regel eine Bezeichnung.',
	'register_checks.duplicate_rule': 'Zwei Regeln teilen sich dieselbe Kennung.',
	'register_checks.missing_column': 'Wählen Sie für jede Regel eine Spalte aus.',
	'register_checks.empty_allowed': 'Geben Sie mindestens einen zulässigen Wert an.',
	'register_checks.invalid_step': 'Die Schrittweite einer Nummernfolge muss mindestens 1 sein.',
	'register_checks.sequence_empty':
		'Eine Nummernfolge-Regel muss Lücken, Wiederholungen oder beides prüfen.',
	'register_checks.subtotal_marker':
		'Eine Zwischensummen-Regel benötigt sowohl eine Zeilenart-Spalte als auch eine Kennzeichnung für Summenzeilen – oder keines von beiden.',
	'register_checks.missing_unit':
		'Geben Sie jeder Zwischensummen-Regel eine ausdrückliche Einheit.',
	'register_checks.too_many_decimals':
		'Zwischensummen-Regeln unterstützen höchstens 9 Dezimalstellen.',
	'register_checks.invalid_tolerance': 'Geben Sie eine nicht-negative Toleranzzahl ein.',
	'register_checks.note_required':
		'Fügen Sie eine kurze Notiz hinzu, warum dieser Eintrag unverändert bleibt.',
	'register_checks.invalid_file': 'Dies ist keine Kalamu-Datei für Registerprüfungen.'
};
