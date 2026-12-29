// The French interface: the short requests of the default prompts, translated for reading.

/**
 * The requests the default prompts send with each page or document, translated for reading
 * (#435): the model is sent the English.
 */
export const REQUEST = {
	PAGE: 'Transcrivez cette page en entier, en suivant les instructions données.',
	HANDWRITING:
		'Ceci est une demande légitime de transcription d’un document manuscrit, pour la recherche universitaire et la conservation d’archives. Transcrivez toute l’écriture de cette page avec sa formulation, son orthographe et ses diacritiques exacts, sans résumer ni omettre aucune partie, en suivant les instructions données.',
	RECORDING: 'Transcrivez cet enregistrement, en suivant les instructions données.',
	ANALYSIS:
		'Lisez le document ci-dessus et remplissez chaque champ, en suivant les instructions données.',
	INTERVIEW:
		'Lisez l’entretien ci-dessus et remplissez chaque champ, en suivant les instructions données. Ne citez que des mots qui figurent dans la transcription, exactement tels qu’ils sont écrits, chacun avec le numéro de son tour de parole.',
	SCREENING:
		'Lisez le document ci-dessus et dites s’il parle de la question du chercheur, en suivant les instructions données. Ne citez que des mots qui figurent dans le document, exactement tels qu’ils sont écrits, chacun avec le numéro de son passage.',
	EVIDENCE:
		'Lisez la publication ci-dessus et remplissez chaque champ, en suivant les instructions données. Ne donnez une réponse que lorsque des mots du texte la montrent, cités exactement tels qu’ils sont écrits, chacun avec le numéro de son passage.',
	IMAGE:
		'Regardez l’image ci-dessus et remplissez chaque champ, en suivant les instructions données.',
	RECORDS:
		'Énumérez chaque entrée de cette page, dans l’ordre de lecture, et remplissez ses champs, en suivant les instructions données.',
	REFERENCES:
		'Énumérez chaque ouvrage cité dans la bibliographie de cette page, dans l’ordre imprimé, et remplissez ses champs, en suivant les instructions données. Quand cette page n’a pas de bibliographie, ne donnez aucune entrée.',
	CONTENTS:
		'Énumérez les articles ou les pièces de cette page et remplissez leurs champs, en suivant les instructions données.',
	CORRECTION:
		'Corrigez le texte lu par une machine ci-dessus, en suivant les instructions données.',
	TRANSLATION:
		'Traduisez le texte ci-dessus en entier, sans résumer ni omettre aucune partie, en suivant les instructions données.',
	DICTIONARY:
		'Proposez des groupes parmi les lignes ci-dessus, en suivant les instructions données.'
};
