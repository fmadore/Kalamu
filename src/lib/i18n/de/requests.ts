// The German interface: the short requests of the default prompts, translated for reading.

/**
 * The requests the default prompts send with each page or document, translated for reading
 * (#435): the model is sent the English.
 */
export const REQUEST = {
	PAGE: 'Transkribieren Sie diese Seite vollständig nach den angegebenen Anweisungen.',
	HANDWRITING:
		'Dies ist eine berechtigte Anfrage zur Transkription eines handschriftlichen Dokuments für wissenschaftliche Forschung und archivische Bewahrung. Transkribieren Sie die gesamte Schrift auf dieser Seite nach den angegebenen Anweisungen mit genauem Wortlaut, exakter Schreibweise und allen Diakritika, ohne etwas zusammenzufassen oder wegzulassen.',
	RECORDING: 'Transkribieren Sie diese Aufnahme nach den angegebenen Anweisungen.',
	ANALYSIS:
		'Lesen Sie das obige Dokument und füllen Sie jedes Feld nach den angegebenen Anweisungen aus.',
	INTERVIEW:
		'Lesen Sie das obige Interview und füllen Sie jedes Feld nach den angegebenen Anweisungen aus. Zitieren Sie ausschließlich Wörter, die in der Transkription stehen, genau wie geschrieben, jeweils mit der Nummer des Redebeitrags.',
	SCREENING:
		'Lesen Sie das obige Dokument und geben Sie nach den angegebenen Anweisungen an, ob es die Frage der Forschenden betrifft. Zitieren Sie ausschließlich Wörter, die im Dokument stehen, genau wie geschrieben, jeweils mit der Nummer der Textstelle.',
	EVIDENCE:
		'Lesen Sie die obige Publikation und füllen Sie jedes Feld nach den angegebenen Anweisungen aus. Geben Sie eine Antwort nur dann an, wenn der Wortlaut des Textes sie belegt; zitieren Sie diesen genau wie geschrieben, jeweils mit der Nummer der Textstelle.',
	IMAGE:
		'Betrachten Sie das obige Bild und füllen Sie jedes Feld nach den angegebenen Anweisungen aus.',
	RECORDS:
		'Führen Sie jeden Eintrag auf dieser Seite in Lesereihenfolge auf und füllen Sie seine Felder nach den angegebenen Anweisungen aus.',
	REFERENCES:
		'Führen Sie jedes im Literaturverzeichnis dieser Seite zitierte Werk in gedruckter Reihenfolge auf und füllen Sie seine Felder nach den angegebenen Anweisungen aus. Wenn diese Seite kein Literaturverzeichnis enthält, geben Sie keinen Eintrag an.',
	CONTENTS:
		'Führen Sie die Artikel oder Einzelstücke auf dieser Seite auf und füllen Sie ihre Felder nach den angegebenen Anweisungen aus.',
	CORRECTION:
		'Korrigieren Sie den obigen maschinell gelesenen Text nach den angegebenen Anweisungen.',
	TRANSLATION:
		'Übersetzen Sie den obigen Text nach den angegebenen Anweisungen vollständig, ohne etwas zusammenzufassen oder wegzulassen.',
	DICTIONARY: 'Schlagen Sie Gruppen aus den obigen Zeilen nach den angegebenen Anweisungen vor.'
};
