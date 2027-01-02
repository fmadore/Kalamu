// The French interface: errors, by the id the app sends. Assembled with the other parts in
// `index.ts`.

import type { Messages } from '../en/index.js';

/** Une taille en octets, envoyée en texte par les valeurs d’une erreur, écrite comme dans les Paramètres. */
function diskSize(bytes: string): string {
	const n = Number(bytes);
	return n >= 1e9
		? `${new Intl.NumberFormat('fr', { maximumFractionDigits: 1, minimumFractionDigits: 1 }).format(n / 1e9)} Go`
		: `${Math.round(n / 1e6)} Mo`;
}

export const error: Messages['error'] = {
	'library.address_empty': 'Collez l’adresse d’un manifeste IIIF.',
	'library.address_unreadable':
		'Kalamu ne peut pas lire cette adresse. Collez l’adresse entière du manifeste, commençant par https://.',
	'library.address_scheme': 'L’adresse d’une bibliothèque commence par https://.',
	'library.address_credentials': 'Retirez le nom d’utilisateur et le mot de passe de l’adresse.',
	'library.address_local':
		'Kalamu ne demande que des adresses sur internet, jamais cet ordinateur ni le réseau local.',
	'library.refused':
		'La bibliothèque a refusé la demande. Le volume est peut-être réservé, ou demande une connexion que Kalamu ne fait pas.',
	'library.not_found': 'La bibliothèque n’a plus rien à cette adresse.',
	'library.failed': 'Le serveur de la bibliothèque n’a pas répondu. Réessayez plus tard.',
	'library.busy':
		'La bibliothèque a demandé à Kalamu d’attendre plus longtemps qu’il n’attend. Réessayez plus tard : ce qui a été téléchargé est gardé.',
	'library.unreachable':
		'La bibliothèque n’a pas pu être jointe. Vérifiez la connexion, ou que le serveur de la bibliothèque répond en https.',
	'library.too_large': 'La réponse de la bibliothèque dépasse ce que Kalamu accepte.',
	'library.not_a_manifest':
		'Cette adresse ne donne aucun manifeste IIIF. Cherchez sur la page de la bibliothèque le lien IIIF, souvent marqué du logo IIIF.',
	'library.no_pages': 'Ce manifeste ne liste aucune page.',
	'library.too_many_pages':
		'Ce manifeste liste plus de pages que Kalamu n’en lit comme un seul volume.',
	'library.not_an_image':
		'La bibliothèque a répondu par autre chose qu’une image que Kalamu lit (JPEG, PNG, TIFF ou WebP).',
	'library.no_image': 'Aucune des pages choisies n’a d’image que Kalamu puisse télécharger.',
	'library.stopped': 'Arrêté.',
	'library.write_failed': 'La page n’a pas pu être gardée dans le dossier de données de Kalamu.',
	'library.confirm_many': (p: Record<string, string>) =>
		`Confirmez que Kalamu doit télécharger les ${p.count} pages.`,
	'references.empty': 'Le fichier est vide.',
	'references.too_large': 'Le fichier dépasse ce que Kalamu lit (50 Mo).',
	'references.too_many':
		'Le fichier contient plus de 20 000 références. Exportez de Zotero une collection plus petite.',
	'references.unknown_format':
		'Kalamu lit les formats BibTeX, RIS et CSL JSON. Dans Zotero, exportez de nouveau la collection dans l’un de ces trois formats.',
	'references.not_json':
		'Le fichier ressemble à du CSL JSON mais il est incomplet. Exportez-le de nouveau depuis Zotero.',
	'references.not_csl':
		'Ce fichier JSON n’est pas une liste de références. Dans Zotero, exportez la collection au format CSL JSON.',
	'references.none': 'Aucune référence du fichier n’a pu être lue.',
	'meaning.unavailable':
		'La recherche par le sens n’est pas disponible dans cette copie de Kalamu.',
	'meaning.no_model': 'Choisissez d’abord un modèle pour la recherche par le sens.',
	'meaning.unknown_model': 'Ce modèle n’est plus proposé. Choisissez-en un autre.',
	'meaning.no_consent':
		'Acceptez d’abord d’envoyer le texte de ce projet au fournisseur du modèle : rien n’a été envoyé.',
	'meaning.running': 'Le texte du projet est déjà en cours de préparation.',
	'meaning.model_changed':
		'Le modèle a changé sur son serveur depuis la préparation du texte de ce projet : un autre modèle répond désormais sous son nom, et ses nombres ne peuvent pas être comparés aux anciens. Préparez de nouveau le texte. Ce que l’ancien modèle a préparé est gardé jusqu’à ce que vous le retiriez.',
	'meaning.empty_query': 'Tapez une question ou une description.',
	'meaning.search_first': 'Relancez la recherche de cette question, puis demandez une réponse.',
	'meaning.cannot_answer':
		'Ce modèle ne peut pas écrire de réponse à partir d’un texte. Choisissez-en un autre.',
	'meaning.month_ceiling':
		'Les dépenses de ce mois ont atteint le plafond fixé dans Paramètres › Dépenses : la préparation s’est donc arrêtée. Ce qu’elle a préparé est conservé : relevez le plafond, puis choisissez Mettre à jour pour reprendre là où elle s’est arrêtée.',
	'spending.month_ceiling':
		'Les dépenses de ce mois ont atteint le plafond fixé dans Paramètres › Dépenses. Rien n’a été envoyé.',
	'search.too_short': 'Tapez un mot d’au moins deux lettres.',
	'search.no_word': 'Tapez un mot : une étoile ou de la ponctuation seule ne trouve rien.',
	'search.stopped': 'La recherche a été remplacée par une plus récente.',
	'search.date': (p: Record<string, string>) =>
		`« ${p.date} » n’a pas pu être lu comme une date. Écrivez une année, un mois et une année, ou un jour : 1985, mars 1985, 12 mars 1985.`,
	'reuse.undecided':
		'Ce document a plusieurs lectures et aucune retenue. Choisissez-en une sur la page du document, puis revenez.',
	'reuse.no_text': 'Aucun texte n’a encore été lu dans ce document. Lisez-le d’abord.',
	'reuse.passage_gone':
		'Ces mots ne figurent pas dans la lecture qui représente ce document : celle que vous avez retenue, ou la seule. Cherchez plutôt tout le document.',
	'reuse.passage_short': (p: Record<string, string>) =>
		`Kalamu cherche au moins ${p.least} mots en commun, et il n’y en a que ${p.words} ici. Choisissez un passage plus long, ou un nombre plus bas sous Options si vous en avez choisi un.`,
	'search.index':
		'La recherche n’a pas pu lire sa copie du texte de vos résultats. Préparez à nouveau le texte depuis la recherche ; vos résultats ne sont pas touchés.',
	'project.not_found': 'Ce projet, ou ce à quoi il renvoie, n’existe plus.',
	'project.elsewhere': 'Cet élément appartient à un autre projet, ou n’existe plus.',
	'project.no_name': 'Donnez-lui un nom.',
	'project.kept_here': (p: Record<string, string>) => {
		if (!p.project)
			return 'Ce projet, ou un autre qui contient l’un de ses documents, est gardé sur cet ordinateur : son texte ne peut pas être envoyé ailleurs. Choisissez un modèle sur cet ordinateur, ou levez le verrou.';
		if (!p.document)
			return `« ${p.project} » est gardé sur cet ordinateur : ${p.provider} enverrait ses fichiers ailleurs. Choisissez un moteur sur cet ordinateur, ou levez le verrou dans le projet. Rien n’a été envoyé.`;
		const more = Number(p.others ?? 0);
		const [also, read, them] =
			more === 0
				? ['est', 'ce document', 'retirez-le']
				: [
						more === 1 ? 'et un autre document sont' : `et ${more} autres documents sont`,
						'ces documents',
						'retirez-les'
					];
		return `« ${p.document} » ${also} aussi dans « ${p.project} », qui est gardé sur cet ordinateur : ${p.provider} recevrait du texte lu dans ${read}. Choisissez un moteur sur cet ordinateur, ${them} de l’un des deux projets, ou levez le verrou dans « ${p.project} ». Rien n’a été envoyé.`;
	},
	'project.no_tag': 'Tapez l’étiquette à ajouter.',
	'project.seed': 'Un numéro de tirage a six chiffres au plus.',
	'project.export': 'L’export n’a pas pu être écrit.',
	'dictionary.no_entry':
		'Cette entrée ne figure plus dans le dictionnaire. Elle a peut-être été fusionnée ou scindée.',
	'dictionary.no_label': 'Donnez un libellé à l’entrée.',
	'dictionary.namespaces':
		'Ces lignes proviennent de champs différents, des personnes et des lieux par exemple, et restent distinctes.',
	'dictionary.kept_apart':
		'Vous avez décidé de garder certaines de ces lignes distinctes. Revenez d’abord sur cette décision pour les fusionner.',
	'dictionary.too_few': 'Choisissez au moins deux lignes.',
	'dictionary.same_entry': 'Elles forment déjà une seule entrée. Retirez-en d’abord une.',
	'dictionary.nothing_to_compare': 'Ce champ compte moins de deux lignes à comparer.',
	'dictionary.no_replacement': 'Saisissez un remplacement.',
	'dictionary.replacement_is_a_name':
		'Le remplacement doit être différent des noms qu’il remplace.',
	'dictionary.copy_changed':
		'Le texte a changé depuis l’affichage de la copie. Revoyez la copie avant de l’exporter.',
	'dictionary.copy_dictionary_changed':
		'Le dictionnaire a changé depuis l’affichage de cette copie : le fichier ne serait pas la copie que vous avez lue. La copie est affichée de nouveau : relisez-la avant de l’exporter.',
	'unit.pages_empty': 'Indiquez au moins une page.',
	'unit.pages_unreadable':
		'Utilisez des numéros et des étendues de pages, comme 1, 3-5, 8 (gauche).',
	'unit.no_such_page': 'Ce document n’a pas de telle page.',
	'unit.not_contents': 'Seule une table des matières comporte des pièces.',
	'unit.already_made': 'Les pièces ont déjà été créées à partir de ces entrées.',
	'unit.no_pages': 'Indiquez d’abord les pages de cette pièce.',
	'unit.not_pdf': 'Pour l’instant, seules les pièces d’un PDF peuvent être lues séparément.',
	'unit.not_joinable':
		'Seules deux pièces différentes de la même table des matières peuvent être réunies.',
	'unit.other_result':
		'Cette pièce appartient à une autre table des matières. Ouvrez-la depuis celle-ci.',
	'unit.bad_split': 'Coupez une pièce entre deux de ses pages.',
	'unit.none_chosen': 'Choisissez au moins une pièce.',
	'job.not_found': 'Ce traitement n’existe plus.',
	'job.not_text':
		'Seuls le texte extrait, les transcriptions, le texte corrigé et les traductions peuvent être analysés de cette façon.',
	'job.nothing_read':
		'Rien n’a encore été lu : il n’y a donc rien à analyser. Lancez le traitement, ou attendez ses premières pages.',
	'passage.too_short': 'Sélectionnez au moins 3 lettres ou chiffres à corriger.',
	'passage.too_long':
		'Le passage est trop long pour être corrigé d’un coup ; corrigez un texte plus long avec un traitement de correction.',
	'passage.context': 'Le contexte autour du passage est trop long.',
	'passage.changed':
		'Le texte sélectionné a changé : rien n’a été envoyé ni appliqué. Sélectionnez de nouveau le passage.',
	'passage.empty': 'La réponse du modèle était vide.',
	'passage.too_different':
		'La réponse du modèle est trop différente du passage pour en être une correction.',
	'passage.not_waiting': 'Cette proposition n’attend plus de décision.',
	'region.not_finite': 'La zone n’a pas pu être mesurée. Tracez-la de nouveau.',
	'region.outside': 'La zone dépasse de la page. Tracez-la à l’intérieur de la page.',
	'region.too_small': 'La zone est trop petite. Tracez un cadre plus grand.',
	'region.no_page': 'Cette page n’est pas dans le fichier : on ne peut pas y tracer de zone.',
	'region.adjusts':
		'La zone que vous avez modifiée n’est plus sur cette page telle qu’elle a été lue. Tracez de nouveau le cadre.',
	'region.not_found': 'Cette zone n’existe plus.',
	'region_reading.changed':
		'Les mots où irait cette lecture ont changé : rien n’a été envoyé ni remplacé. Revoyez la page.',
	'region_reading.nowhere':
		'Cette lecture n’a pas de place sûre dans le texte de la page. Copiez-la plutôt.',
	'region_reading.empty': 'Le modèle n’a trouvé aucun texte dans cette zone.',
	'region_reading.cannot_read':
		'Ce modèle ne sait pas lire le texte d’une page. Choisissez-en un autre.',
	'region_reading.not_waiting': 'Cette lecture n’attend plus de décision.',
	'media.region_not_finite': 'La zone n’a pas pu être mesurée. Tracez-la de nouveau.',
	'media.region_outside_page':
		'La zone est en dehors de la page. Tracez-la de nouveau sur la partie à lire.',
	'media.region_too_small': 'La zone est trop petite pour être lue. Tracez un cadre plus grand.',
	'media.region_no_page': 'Seule une page d’un PDF ou une image peut être relue par zone.',
	'media.preparation_invalid':
		'Cette page ne peut pas être tournée ou recadrée ainsi. Gardez au moins un dixième de la page dans chaque sens, et la pliure loin des bords.',
	'media.region_no_images':
		'Ce modèle ne lit pas les images, et une zone est envoyée comme image. Choisissez un modèle qui lit les pages.',
	'job.database': 'La base de données des traitements n’a pas pu être lue ou écrite.',
	'job.running': 'Ce traitement est déjà en cours.',
	'job.imported': (p: Record<string, string>) =>
		`« ${p.name} » a été importé d’un fichier : aucun modèle ne l’a lu, il n’y a donc rien à relancer ni à comparer.`,
	'job.not_imported': (p: Record<string, string>) =>
		`${p.name} n’est pas une transcription importée : aucun enregistrement ne peut y être associé.`,
	'job.not_imported_ocr': (p: Record<string, string>) =>
		`${p.name} n’est pas une extraction PAGE ou ALTO XML importée : aucune numérisation ni aucun PDF ne peut y être associé.`,
	'job.no_recording': (p: Record<string, string>) =>
		`Aucun enregistrement n’est associé à ${p.name}. Associez-en un pour l’écouter.`,
	'job.empty': 'Ajoutez au moins un fichier et choisissez un modèle.',
	'job.no_language': 'Choisissez la langue dans laquelle traduire.',
	'job.same_setup':
		'Ce modèle figure déjà dans le traitement avec le même prompt et les mêmes réglages : il serait comparé à lui-même. Choisissez un autre modèle, ou changez son prompt ou ses réglages.',
	'job.mixed_reading':
		'Une analyse qui donne une ligne par entrée lit page par page : elle ne peut pas être comparée à une analyse qui répond une fois par document. Choisissez le même genre d’analyse pour chaque modèle.',
	'job.link_needs_folder':
		'Choisissez un dossier pour les résultats : une vidéo YouTube, ou des pages téléchargées d’une bibliothèque, n’ont pas de dossier à elles à côté duquel les écrire.',
	'source.private':
		'Cette vidéo est privée : elle ne peut pas être lue. Seules les vidéos publiques peuvent être transcrites.',
	'source.not_found': 'YouTube n’a pas de vidéo à ce lien : elle a peut-être été supprimée.',
	'source.not_youtube':
		'Ce n’est pas le lien d’une vidéo YouTube. Utilisez un lien watch, youtu.be, Shorts ou en direct ; les playlists et les chaînes ne peuvent pas être lues.',
	'source.not_a_recording': (p: Record<string, string>) =>
		`${p.name} n’est ni un fichier audio ni une vidéo que Kalamu sait lire.`,
	'source.not_a_scan': (p: Record<string, string>) =>
		`${p.name} n’est ni un PDF ni une image que Kalamu sait lire.`,
	'media.encrypted':
		'Ce PDF est protégé par un mot de passe. Retirez le mot de passe, puis ajoutez de nouveau le fichier.',
	'media.unsupported': 'Ce type de fichier n’est pas encore pris en charge.',
	'media.read': (p: Record<string, string>) =>
		p.file ? `${p.file} n’a pas pu être lu.` : 'Le fichier n’a pas pu être lu.',
	'media.pdf': 'Le PDF n’a pas pu être ouvert.',
	'media.image': 'L’image n’a pas pu être lue.',
	'media.no_such_page': (p: Record<string, string>) =>
		`La page ${p.page} n’existe pas dans ce fichier.`,
	'media.ffmpeg': 'FFmpeg n’a pas pu convertir ou découper ce fichier.',
	'media.changed':
		'Ce fichier a changé depuis son ajout au traitement. Lancez un nouveau traitement avec lui pour le lire tel qu’il est maintenant.',
	'media.page_changed': (p: Record<string, string>) =>
		`Le fichier de la page, ${p.file}, a changé depuis son ajout au traitement. Lancez un nouveau traitement avec lui pour le lire tel qu’il est maintenant.`,
	'media.no_text_to_correct':
		'Ce fichier ne contient aucun texte à corriger. Extrayez d’abord son texte, puis corrigez le résultat.',
	'media.no_text_for_model':
		'Ce modèle ne lit que du texte, et ce fichier n’en contient pas. Choisissez un modèle qui lit les PDF et les images.',
	'media.page_without_text': (p: Record<string, string>) =>
		`La page ${p.page} n’a pas de texte à lire : c’est une numérisation sans couche de texte. Extrayez d’abord son texte, ou choisissez un modèle qui lit les images de pages.`,
	'media.no_pdf_of_pages': 'Ce modèle ne lit pas les PDF de plusieurs pages.',
	'media.no_text_files': 'Ce modèle ne peut pas lire les fichiers texte.',
	'media.analysis_of_text_only':
		'Ce modèle ne lit que du texte. Extrayez d’abord le texte, puis analysez le résultat, ou choisissez un modèle qui lit les PDF et les images.',
	'media.no_whole_pdf':
		'Ce modèle ne lit pas les PDF en entier. Extrayez d’abord le texte, puis analysez le résultat, ou choisissez un modèle qui lit les PDF.',
	'media.no_images': 'Ce modèle n’accepte pas les images.',
	'media.image_format': (p: Record<string, string>) =>
		`Ce modèle n’accepte pas les images ${p.format}, et elles ne peuvent pas encore être converties. Convertissez-les en JPEG ou en PNG, ou choisissez Gemini, qui les lit directement.`,
	'media.no_pages_nor_images': 'Ce modèle ne lit ni les pages de PDF ni les images de pages.',
	'media.photograph_format':
		'Cette photographie ne peut pas être affichée : convertissez-la d’abord en JPEG ou en PNG.',
	'media.analysis_of_pages':
		'Une analyse lit un document comme un seul fichier. Extrayez d’abord le texte de ces pages, puis analysez le résultat.',
	'media.analysis_of_image_pages': (p: Record<string, string>) =>
		`Cette image contient ${p.pages} pages, et une analyse lit un document d’un seul tenant. Enregistrez les pages dans un seul PDF pour les analyser ensemble.`,
	'media.document_kind': 'Ce modèle ne peut pas lire ce type de document.',
	'media.no_youtube':
		'Ce modèle ne peut pas lire les vidéos YouTube. Choisissez un modèle Gemini qui les lit.',
	'media.captions': (p: Record<string, string>) =>
		`${p.file ? `${p.file} ne peut pas être importé : ` : ''}le minutage du sous-titre ${p.subtitle}, à la ligne ${p.line} du fichier, est illisible. Corrigez-le dans un éditeur de texte, puis importez-le de nouveau.`,
	'media.no_captions': (p: Record<string, string>) =>
		`${p.file ?? 'Ce fichier'} ne peut pas être importé : aucune de ses lignes ne donne le minutage d’un sous-titre.`,
	'media.ocr_xml': (p: Record<string, string>) =>
		`${p.file ? `${p.file} ne peut pas être importé : ` : ''}la ligne ${p.line ?? '?'}${p.element ? ` (<${p.element}>)` : ''} n’est pas un PAGE ou ALTO XML valide.`,
	'media.no_audio':
		'Ce modèle ne peut pas lire les enregistrements audio. Choisissez un modèle qui lit l’audio.',
	'media.no_video': 'Ce modèle ne peut pas lire les fichiers vidéo. Choisissez Gemini Decision 2.',
	'media.video_format': (p: Record<string, string>) =>
		`Ce modèle n’accepte pas directement les fichiers vidéo ${p.format}. Convertissez d’abord la vidéo en MP4 ou WebM.`,
	'media.video_too_large': (p: Record<string, string>) =>
		`Cette vidéo pèse ${p.mb} Mo, au-delà des ${p.max_mb} Mo que ce modèle accepte par requête. Raccourcissez-la ou compressez-la d’abord.`,
	'media.reading_needs_ffmpeg':
		'La lecture de ce fichier demande FFmpeg, qui n’a pas été trouvé à côté de l’application.',
	'media.converting_needs_ffmpeg':
		'Ce modèle demande que l’enregistrement soit converti ou découpé, ce qui demande FFmpeg ; il n’a pas été trouvé à côté de l’application.',
	'media.no_audio_format': 'Aucun format audio accepté par ce modèle ne peut être écrit.',
	'media.playing_needs_ffmpeg':
		'L’écoute de cet enregistrement demande FFmpeg, qui n’a pas été trouvé à côté de l’application.',
	'media.no_playing_format': 'Aucun format audio lu par le lecteur ne peut être écrit.',
	'source.no_such_page': (p: Record<string, string>) =>
		`${p.file} n’a pas de page ${p.pages}. Corrigez les pages choisies pour ce fichier.`,
	'source.pages_unreadable': (p: Record<string, string>) =>
		`« ${p.pages} » n’est pas une liste de pages. Écrivez des numéros et des étendues de pages, comme 24-31, 60.`,
	'source.read_whole': (p: Record<string, string>) =>
		`${p.file} est lu en entier pour cette tâche : ses pages ne peuvent pas être choisies.`,
	'source.lines_unreadable':
		'Les lignes horodatées de la transcription dont ce texte est tiré ne peuvent pas être lues. Renvoyez la transcription avec Utiliser ce texte dans un nouveau traitement.',
	'source.frozen_unreadable':
		'La transcription à partir de laquelle ce texte a été figé ne peut plus être lue. Renvoyez-la avec Utiliser ce texte dans un nouveau traitement.',
	'job.pages_unread':
		'Certaines pages n’ont pas pu être lues. Relancez-les, et les pages seront combinées.',
	'job.no_page_read': 'Aucune page n’a pu être lue.',
	'job.no_part_read':
		'Aucune partie du texte n’a pu être lue. Relancez-les, et elles seront rassemblées.',
	'job.batch_ended':
		'Le fournisseur a clos le lot sans répondre pour ces pages. Cliquez sur Relancer les pages en échec pour les envoyer à nouveau.',
	'job.batch_unreadable':
		'Le lot n’a pas pu être lu auprès du fournisseur. Cliquez sur Relancer les pages en échec pour les envoyer à nouveau.',
	'job.batch_overdue':
		'Le fournisseur est resté injoignable au sujet de ce lot longtemps après son échéance, et ses réponses sont donc abandonnées. Cliquez sur Relancer les pages en échec pour les envoyer à nouveau.',
	'prompt.invalid':
		'Le prompt n’a pas pu être enregistré : il lui faut un nom et des instructions.',
	'prompt.no_fields': 'Une analyse demande au moins un champ.',
	'prompt.unnamed_field': 'Chaque champ doit avoir un nom.',
	'prompt.no_answer_field':
		'Une réponse avec passages à l’appui demande un champ pour ce qui est répondu.',
	'prompt.duplicate_field': 'Deux champs portent le même nom.',
	'prompt.reserved_field':
		'Kalamu donne déjà ce nom aux citations : choisissez-en un autre pour le champ.',
	'job.cited_needs_text':
		'Les citations ne se trouvent que dans une transcription ou un texte. Transcrivez ou lisez d’abord ce fichier, puis choisissez Utiliser ce texte.',
	'job.text_too_long':
		'Ce texte est trop long pour être lu d’un coup par le modèle choisi. Choisissez un modèle qui en lit davantage.',
	'cited.not_cited': 'Cette réponse ne contient aucune citation à modifier.',
	'cited.no_entry': 'Cette entrée ne figure plus dans les réponses. Regardez-les à nouveau.',
	'cited.no_quotation': 'Cette citation ne figure plus dans les réponses. Regardez-les à nouveau.',
	'cited.no_field': 'Ce champ ne fait pas partie de l’entrée.',
	'cited.not_a_choice': 'Choisissez l’une des valeurs du champ, ou laissez-le vide.',
	'cited.nothing_to_confirm':
		'Il ne reste aucun passage pour confirmer cette entrée. Ajoutez-en d’abord un du texte.',
	'cited.not_in_turn':
		'Ce passage est trop long pour une citation, ou court sur deux pages. Sélectionnez-en un plus court.',
	'cited.invented':
		'Seules les citations que Kalamu a retrouvées mot pour mot dans le texte peuvent être gardées : celle-ci n’en fait pas partie.',
	'prompt.few_values': 'Un choix demande au moins deux valeurs entre lesquelles choisir.',
	'prompt.empty_group': 'Une ligne par entrée demande au moins une colonne.',
	'prompt.nested_group': 'Une colonne ne peut pas contenir elle-même des lignes.',
	'prompt.two_groups': 'Une analyse donne une ligne par entrée une seule fois, pas deux.',
	'prompt.two_parts': 'Deux colonnes contiennent la même partie d’une référence. Gardez-en une.',
	'prompt.group_alone':
		'Avec une ligne par entrée, chaque champ est une colonne de la ligne : placez-y les autres champs.',
	'records.not_records': 'Cette analyse n’a pas de lignes à corriger.',
	'records.no_row': 'Cette ligne n’est plus sur la page. Les lignes ont été relues.',
	'records.no_column': 'Cette colonne ne fait pas partie de l’analyse.',
	'records.not_a_choice': 'Choisissez l’une des valeurs de la colonne, ou laissez la case vide.',
	'records.no_page_before': 'Cette page n’a pas été lue avec la page précédente.',
	'reference.not_a_bibliography': 'Ces réponses ne sont pas une liste de références.',
	'reference.not_read': 'Cette page n’a pas été lue : elle n’a aucune référence à corriger.',
	'reference.none': 'Cette référence n’est plus sur la page. Les références ont été relues.',
	'reference.nothing_before':
		'Aucune référence ne précède celle-ci : il n’y en a pas à laquelle la joindre.',
	'reference.not_joined': 'Cette référence n’est pas jointe à la précédente.',
	'reference.words_not_found':
		'Ces mots ne figurent pas parmi ceux qui sont imprimés. Donnez les premiers mots de la seconde référence tels qu’ils sont imprimés.',
	'reference.no_words': 'Saisissez la référence telle qu’elle est imprimée.',
	'reference.not_added':
		'Seule une référence que vous avez ajoutée peut être supprimée. Écartez plutôt celle-ci.',
	'prompt.unnamed_pipeline': 'Une configuration demande un nom et au moins un modèle.',
	'prompt.pipeline_taken': (p: Record<string, string>) =>
		`Une configuration s’appelle déjà « ${p.name} ». Choisissez un autre nom.`,
	'workflow.incomplete':
		'Une chaîne de traitement demande un nom et au moins une étape, chacune avec un modèle.',
	'workflow.no_steps': 'Une chaîne de traitement demande au moins une étape.',
	'workflow.not_earlier': 'Une étape ne peut lire qu’une étape qui la précède.',
	'workflow.not_text':
		'Une étape ne peut lire que le texte d’une extraction, d’une transcription, d’une correction ou d’une traduction.',
	'workflow.cannot_read_text':
		'La tâche de cette étape ne lit pas de texte : faites-lui plutôt lire les fichiers.',
	'workflow.not_finished': 'Cette étape n’est pas encore terminée.',
	'profile.no_name': 'Un profil d’export a besoin d’un nom.',
	'profile.no_columns': 'Un profil d’export a besoin d’au moins une colonne.',
	'profile.unnamed_column': 'Chaque colonne d’un profil d’export a besoin d’un intitulé.',
	'profile.bad_heading': 'L’intitulé d’une colonne doit tenir sur une ligne.',
	'profile.duplicate_heading': 'Deux colonnes ont le même intitulé.',
	'profile.bad_separator':
		'Le séparateur de liste ne peut être vide ni contenir de retour à la ligne.',
	'profile.bad_value': 'Une colonne demande une valeur que Kalamu ne peut pas donner.',
	'prompt.invalid_file':
		'Ce n’est pas un fichier de prompts, de configuration ou de chaîne de traitement Kalamu, ou il provient d’une version plus récente de Kalamu.',
	'questions.invalid': 'Ces questions ne peuvent pas être posées telles quelles.',
	'decisions.sort':
		'Les fichiers ne peuvent pas être triés ainsi : vérifiez la question, l’option et les deux seuils.',
	'decisions.no_project':
		'Pour garder et écarter, les fichiers doivent être dans un projet : ajoutez ce traitement à un projet depuis la page du projet (Ajouter un traitement existant).',
	'decisions.sample_sheet':
		'Ce fichier n’a pas pu être lu comme des décisions sur l’échantillon : vérifiez qu’il contient une colonne de fichier et une colonne de décision (Gardé ou Écarté).',
	'handoff.blocked':
		'Cette sélection ne peut pas continuer telle quelle : ce qui l’en empêche est affiché ci-dessous. Rien n’a été créé ni envoyé.',
	'handoff.left_behind':
		'Certains des documents gardés ne peuvent pas continuer : choisissez une lecture pour eux, ou cochez qu’ils restent de côté. Rien n’a été créé ni envoyé.',
	'questions.unnamed': 'Une liste de questions demande un nom.',
	'questions.invalid_file':
		'Ce n’est pas un fichier de listes de questions Kalamu, ou il provient d’une version plus récente de Kalamu.',
	'provider.unknown': 'Fournisseur inconnu.',
	'provider.missing_key':
		'Aucune clé d’API n’est enregistrée pour ce fournisseur. Ajoutez-en une dans Paramètres.',
	'provider.consent':
		'Kalamu n’a pas l’autorisation d’envoyer vos fichiers à ce fournisseur. Recommencez et choisissez Envoyer quand la question est posée.',
	'provider.unsupported': 'Ce modèle ne sait pas effectuer cette tâche.',
	'provider.retired':
		'Son fournisseur ne sert plus ce modèle. Choisissez celui qui le remplace dans Nouveau traitement.',
	'provider.retired_unkept': (p: Record<string, string>) =>
		`Son fournisseur ne sert plus ${p.model}, et sa réponse précédente pour cette partie n’est plus conservée : elle ne peut donc pas être relue.`,
	'provider.cannot_read':
		'Ce modèle ne sait pas lire certains des fichiers : une image demande un modèle qui lit les images, et l’analyse d’un PDF un modèle qui lit les PDF. Choisissez un autre modèle, ou extrayez d’abord le texte puis analysez le résultat.',
	'source.unsupported':
		'L’un des fichiers ne peut pas être lu pour cette tâche. Retirez-le, ou choisissez une autre tâche.',
	'provider.auth': 'Le fournisseur a refusé la clé d’API. Vérifiez-la dans Paramètres.',
	'provider.quota': 'Votre compte chez ce fournisseur n’a plus de crédit ni de quota.',
	'provider.rate_limited':
		'La limite de débit du fournisseur a été atteinte, même après attente. Attendez quelques minutes, puis réessayez.',
	'provider.transient': 'Le fournisseur n’a pas pu être joint.',
	'provider.unreachable':
		'Kalamu n’a pas pu se connecter au fournisseur. Vérifiez la connexion à internet ; un traitement se met en pause et reprend de lui-même dès que la connexion revient.',
	'provider.proxy':
		'Un proxy ou un pare-feu de ce réseau a répondu à la place du fournisseur : le fournisseur n’a pas été joint et la clé d’API n’a pas été vérifiée. Adressez-vous aux administrateurs du réseau, ou connectez-vous par un autre réseau.',
	'provider.blocked': 'Le fournisseur a refusé de renvoyer le texte de cette page.',
	'provider.invalid_request': 'Le fournisseur a rejeté la requête.',
	'provider.other': 'Le fournisseur a envoyé une réponse inattendue.',
	'provider.unusable': 'La réponse du fournisseur n’a pas pu être utilisée.',
	'provider.invalid_answer':
		'La réponse du modèle ne donnait pas les champs de l’analyse, même après une nouvelle demande. Choisissez un niveau plus élevé sous Réflexion, ou un autre modèle.',
	'provider.cut_off':
		'La réponse s’est arrêtée à la limite de sortie du modèle avant d’être complète. Envoyez moins de pages par appel, demandez des champs moins nombreux ou plus courts, ou choisissez un modèle capable d’écrire une réponse plus longue.',
	'provider.cut_off_filter':
		'Le filtre du fournisseur a arrêté la réponse avant qu’elle soit complète, elle ne peut donc pas être lue : le fournisseur refuse d’écrire sur un passage de ce texte. Essayez un autre modèle ou un autre fournisseur.',
	'provider.cut_off_other':
		'Le fournisseur a arrêté la réponse avant qu’elle soit complète, pour une autre raison que la limite de sortie, elle ne peut donc pas être lue. Réessayez plus tard, ou choisissez un autre modèle.',
	'provider.cut_off_repetition':
		'Le modèle écrivait les mêmes mots encore et encore : Kalamu a arrêté sa réponse avant la réponse la plus longue et n’en a rien gardé. Essayez un autre modèle, ou faites pivoter ou recadrez la page pour qu’elle soit plus lisible, puis cliquez sur Relancer les pages en échec.',
	'provider.not_installed':
		'Ce modèle hors ligne ou ses données de langue n’ont pas encore été téléchargés. Téléchargez-les dans Paramètres.',
	'provider.interrupted': 'Arrêté avant la fin ; il reprendra quand le traitement reprendra.',
	'provider.out_of_memory':
		'L’ordinateur a manqué de mémoire, ou de mémoire graphique, pour le modèle hors ligne. Fermez d’autres applications, puis cliquez sur Relancer les pages en échec.',
	'offline.unknown_model': 'Ce modèle hors ligne est inconnu de cette version de Kalamu.',
	'offline.busy': 'Un autre modèle est en cours de téléchargement ; attendez qu’il se termine.',
	'offline.in_use': 'Un traitement en cours utilise ce modèle ; mettez-le d’abord en pause.',
	'offline.cancelled': 'Téléchargement annulé.',
	'offline.download':
		'Le modèle n’a pas pu être téléchargé. Vérifiez votre connexion internet et réessayez : le téléchargement reprendra là où il s’est arrêté.',
	'offline.integrity': 'Le modèle téléchargé était endommagé et a été supprimé. Réessayez.',
	'offline.io': 'Le fichier du modèle n’a pas pu être lu ou écrit.',
	'offline.no_space':
		'Il n’y a pas assez d’espace libre sur le disque qui contient les modèles. Libérez de la place et réessayez.',
	'output.write': 'Les fichiers de résultats n’ont pas pu être écrits.',
	'disk.full':
		'Le disque est plein. Libérez de la place, puis réessayez : Paramètres › Stockage montre ce que Kalamu garde.',
	'disk.short': (p: Record<string, string>) =>
		`Pas assez de place sur le disque : ${diskSize(p.free)} libres, quand il faudrait environ ${diskSize(p.needed)}. Rien n’a été écrit. Libérez de la place ou choisissez un autre disque, puis réessayez.`,
	'ollama.pull_not_here': (p: Record<string, string>) =>
		`Kalamu ne télécharge un modèle que pour Ollama sur cet ordinateur, jamais pour un serveur à ${p.host}.`,
	'ollama.pull_nothing_answers': (p: Record<string, string>) =>
		`Rien ne répond à ${p.host} : vérifiez qu’Ollama fonctionne, puis réessayez.`,
	'ollama.pull_refused': (p: Record<string, string>) => `Ollama n’a pas pu télécharger ${p.model}.`,
	'ollama.pull_silent': (p: Record<string, string>) =>
		`Ollama n’a rien envoyé pendant dix minutes en téléchargeant ${p.model}. Téléchargez de nouveau : le téléchargement reprend là où il s’est arrêté.`,
	'ollama.pull_unfinished': (p: Record<string, string>) =>
		`Le téléchargement de ${p.model} s’est terminé avant que le modèle soit complet. Téléchargez de nouveau : il reprend là où il s’est arrêté.`,
	'ollama.pull_not_suggested': (p: Record<string, string>) =>
		`${p.model} n’est pas parmi les modèles que Kalamu propose : téléchargez-le avec Ollama lui-même.`,
	'ollama.pull_busy':
		'Un modèle est déjà en cours de téléchargement : attendez la fin, ou arrêtez-le.',
	'ollama.pull_registry_lookup': (p: Record<string, string>) =>
		`Cet ordinateur n’a pas pu joindre ollama.com pour télécharger ${p.model} : il n’a pas trouvé son adresse. Vérifiez la connexion à Internet de cet ordinateur, puis réessayez.`,
	'ollama.pull_registry_unreachable': (p: Record<string, string>) =>
		`Cet ordinateur n’a pas pu joindre ollama.com pour télécharger ${p.model}. Vérifiez la connexion à Internet de cet ordinateur, puis réessayez.`,
	'ollama.pull_server_registry_lookup':
		'Le serveur n’a pas pu joindre ollama.com : il n’a pas trouvé son adresse. Le problème vient du serveur.',
	'ollama.pull_server_registry_unreachable':
		'Le serveur n’a pas pu joindre ollama.com. Le problème vient du serveur.',
	'storage.refused':
		'Ce dossier ne peut pas recevoir les données de Kalamu : choisissez-en un autre.',
	'storage.busy': 'Un déplacement du dossier des données est déjà en cours.',
	'storage.store_build': 'Le Kalamu du Mac App Store ne peut pas déplacer son dossier des données.',
	'command_line.unavailable':
		'Kalamu ne peut pas changer la façon dont un terminal trouve la ligne de commande dans cette copie.',
	'command_line.refused': 'Le système a refusé la modification : rien n’a été changé.',
	'keys.keychain': 'Le trousseau du système a refusé la demande.',
	'keys.no_keychain':
		'Aucun trousseau n’est ouvert sur ce bureau : la clé n’a pas été enregistrée. Créez ou déverrouillez-en un dans le gestionnaire de mots de passe du bureau (Mots de passe et clés sur GNOME, KWallet sur KDE), puis enregistrez de nouveau la clé. Kalamu ne garde jamais de clé dans un simple fichier.',
	'keys.format':
		'Cette clé contient un caractère qu’aucune clé d’API ne comporte : elle n’a pas été enregistrée.',
	'settings.write': 'Les paramètres n’ont pas pu être enregistrés.',
	'catalog.download': 'La liste des modèles n’a pas pu être téléchargée.',
	'catalog.invalid': 'La liste des modèles téléchargée n’a pas pu être lue.',
	'catalog.refused':
		'La liste des modèles téléchargée contient des erreurs : elle n’est pas utilisée. Kalamu garde celle qu’il a.',
	'file.read': 'Le fichier n’a pas pu être lu ou écrit.',
	'file.open': 'Ce fichier n’a pas pu être ouvert. Il a peut-être été déplacé ou supprimé.',
	'file.missing':
		'Le fichier n’est plus là où il a été ajouté : ses pages ne peuvent pas être affichées. Ses résultats sont conservés ; remettez-le à sa place pour le voir ici.',
	'file.other_kind':
		'Kalamu n’ouvre que les types de fichiers qu’il sait lire. Celui-ci est d’un autre type : il n’a pas été ouvert.',
	'app.internal': 'Une erreur s’est produite dans l’application.',
	'app.jobs_running':
		'Pas pendant qu’un traitement est en cours, qu’un projet est préparé pour la recherche par le sens ou qu’une réponse demandée est attendue : attendez que ce soit terminé, ou mettez-le en pause.',
	'app.notDesktop': 'Cette fonction n’est disponible que dans l’application de bureau.',
	'project.file_not_kalamu': 'Ce fichier n’est pas un fichier de projet Kalamu.',
	'project.file_damaged':
		'Ce fichier de projet est abîmé, peut-être coupé pendant sa copie. Demandez-le de nouveau, ou copiez-le de nouveau.',
	'project.file_newer':
		'Ce fichier de projet a été enregistré par une version plus récente de Kalamu. Mettez Kalamu à jour, puis ouvrez-le de nouveau.',
	'project.file_write':
		'Le fichier de projet n’a pas pu être écrit. Vérifiez qu’il reste assez de place, ou choisissez un autre endroit.',
	'project.file_read': 'Le fichier de projet n’a pas pu être lu.',
	'project.frozen_text_missing':
		'Le projet n’a pas été enregistré : le texte corrigé qu’un traitement a lu, que Kalamu avait gardé tel quel, ne se trouve plus dans son dossier de données. Un fichier enregistré auparavant sous ce nom n’a pas été modifié.',
	'project.frozen_text_changed':
		'Le projet n’a pas été enregistré : le texte corrigé qu’un traitement a lu, que Kalamu avait gardé tel quel, a été modifié depuis. Un fichier enregistré auparavant sous ce nom n’a pas été modifié.',
	'server.address_empty': (p: Record<string, string>) =>
		p.server
			? `Le serveur « ${p.server} » n’a pas d’adresse. Modifiez-le dans Paramètres › Ollama et autres serveurs.`
			: 'Indiquez l’adresse du serveur, par exemple http://localhost:11434.',
	'server.address_unreadable': (p: Record<string, string>) =>
		p.server
			? `L’adresse du serveur « ${p.server} » est illisible. Modifiez-la dans Paramètres › Ollama et autres serveurs.`
			: 'Kalamu ne sait pas lire cette adresse. Écrivez-la comme http://localhost:11434.',
	'server.address_scheme': (p: Record<string, string>) =>
		p.server
			? `L’adresse du serveur « ${p.server} » doit commencer par http:// ou https://.`
			: 'L’adresse doit commencer par http:// ou https://.',
	'server.address_credentials': (p: Record<string, string>) =>
		p.server
			? `L’adresse du serveur « ${p.server} » contient un nom d’utilisateur ou un mot de passe. Retirez-les, et indiquez une clé sous « Ce serveur demande une clé ».`
			: 'Retirez le nom d’utilisateur et le mot de passe de l’adresse. Si le serveur demande une clé, cochez « Ce serveur demande une clé » et indiquez-la là.',
	'server.address_query': (p: Record<string, string>) =>
		p.server
			? `L’adresse du serveur « ${p.server} » contient un ? ou un #. Retirez ce qui les suit.`
			: 'Retirez de l’adresse ce qui suit ? ou #.',
	'server.nothing_answers': (p: Record<string, string>) =>
		`Rien ne répond à l’adresse ${p.host}. Vérifiez l’adresse, et que le programme du serveur (Ollama, par exemple) tourne sur cet ordinateur. S’il s’agit d’un autre ordinateur, vérifiez qu’il a été réglé pour accepter les connexions venues du réseau : Ollama n’accepte que celles de son propre ordinateur tant qu’on ne lui dit pas le contraire.`,
	'server.not_ready': (p: Record<string, string>) =>
		`Le serveur à l’adresse ${p.host} est là, mais n’est pas prêt : il démarre, ou il est occupé. Un serveur qui ne démarre qu’à la demande peut mettre plusieurs minutes. Réessayez dans quelques minutes.`,
	'server.not_a_server': (p: Record<string, string>) =>
		`Quelque chose répond à l’adresse ${p.host}, mais ce n’est pas un serveur que Kalamu connaît : Ollama, ou un serveur de type OpenAI. Vérifiez l’adresse auprès de la personne qui le gère.`,
	'server.key_needed': (p: Record<string, string>) =>
		`Le serveur à l’adresse ${p.host} demande une clé. Cochez « Ce serveur demande une clé » et indiquez-la.`,
	'server.key_refused': (p: Record<string, string>) =>
		`Le serveur à l’adresse ${p.host} a refusé la clé. Vérifiez-la auprès de la personne qui gère le serveur.`,
	'server.unreadable': (p: Record<string, string>) =>
		`Le serveur à l’adresse ${p.host} a répondu, mais Kalamu n’a pas pu lire sa réponse.`,
	'server.not_found':
		'Ce serveur n’est plus dans la liste. Fermez le formulaire et regardez de nouveau.',
	'server.not_tried': (p: Record<string, string>) =>
		`${p.model} n’a pas été essayé à cette adresse. Essayez-le d’abord.`,
	'server.did_nothing': (p: Record<string, string>) =>
		`${p.model} n’a ni lu l’image de l’essai, ni rempli son formulaire, ni transcrit son enregistrement, ni transformé son texte en nombres, ni répondu à sa décision rapide : il est laissé de côté.`,
	'server.key_empty':
		'Saisissez la clé que ce serveur demande, ou décochez « Ce serveur demande une clé ».',
	'server.key_missing': (p: Record<string, string>) =>
		`« ${p.server} » demande une clé : saisissez-la, ou décochez « Ce serveur demande une clé ».`,
	'server.bad_id': (p: Record<string, string>) =>
		`Le serveur « ${p.server} » est enregistré sous un identifiant que Kalamu n’accepte pas. Retirez-le et ajoutez-le de nouveau.`,
	'server.same_id': (p: Record<string, string>) =>
		`Le serveur « ${p.server} » est enregistré deux fois sous le même identifiant. Retirez-le et ajoutez-le de nouveau.`,
	'server.no_name': 'Donnez un nom au serveur.',
	'server.same_name': (p: Record<string, string>) =>
		`Un serveur s’appelle déjà « ${p.name} ». Choisissez un autre nom.`,
	'server.at_once': (p: Record<string, string>) =>
		`Les requêtes simultanées pour « ${p.server} » doivent aller de 1 à ${p.most}.`,
	'server.model_no_name': (p: Record<string, string>) =>
		`Un modèle du serveur « ${p.server} » n’a pas de nom.`,
	'server.model_twice': (p: Record<string, string>) =>
		`${p.model} figure deux fois pour le serveur « ${p.server} ».`,
	'server.no_answer_room': (p: Record<string, string>) =>
		`La réponse la plus longue de ${p.model} sur « ${p.server} » doit dépasser 0 jeton.`,
	'server.context_too_small': (p: Record<string, string>) =>
		`${p.model} sur « ${p.server} » doit lire plus de jetons que sa réponse la plus longue : augmentez « Lit jusqu’à » ou réduisez « Réponse la plus longue ».`,
	'server.price': (p: Record<string, string>) =>
		`Un prix de ${p.model} sur « ${p.server} » n’est pas un nombre égal ou supérieur à 0.`,
	'server.trial_day': (p: Record<string, string>) =>
		`Le jour où ${p.model} a été essayé sur « ${p.server} » est illisible. Essayez-le de nouveau.`,
	'server.memory': (p: Record<string, string>) =>
		`La mémoire de « ${p.server} » doit aller de ${p.least} à ${p.most} Go.`,
	'server.picture_side': (p: Record<string, string>) =>
		`Le plus grand côté d’une image envoyée à ${p.model} sur « ${p.server} » doit être de ${p.least} à ${p.most} pixels.`,
	'server.write': 'La liste de vos serveurs n’a pas pu être enregistrée.',
	'server.key_elsewhere':
		'La clé d’un serveur se règle avec le serveur, dans Paramètres › Ollama et autres serveurs.',
	'server.trial_stopped': (p: Record<string, string>) => `L’essai de ${p.model} a été arrêté.`,
	'server.search_stopped': 'La recherche du serveur a été arrêtée.',
	'server.in_use': (p: Record<string, string>) =>
		`« ${p.server} » est utilisé par un traitement en cours, ou par une préparation de la recherche par le sens. Mettez-le en pause, ou laissez-le se terminer, puis modifiez ou retirez le serveur.`,
	'server.removed':
		'Ceci utilise un serveur retiré dans Paramètres › Ollama et autres serveurs. Ajoutez le serveur de nouveau, puis lancez un nouveau traitement avec lui : un serveur ajouté de nouveau est un nouveau serveur, que les traitements précédents ne nomment pas.',
	'register_checks.unnamed': 'Donnez un nom au jeu de contrôles.',
	'register_checks.empty': 'Ajoutez au moins une règle au jeu de contrôles.',
	'register_checks.unnamed_rule': 'Donnez un libellé à chaque règle.',
	'register_checks.duplicate_rule': 'Deux règles partagent le même identifiant.',
	'register_checks.missing_column': 'Indiquez une colonne pour chaque règle.',
	'register_checks.empty_allowed': 'Indiquez au moins une valeur autorisée.',
	'register_checks.invalid_step': 'Le pas d’une suite doit être supérieur ou égal à 1.',
	'register_checks.sequence_empty':
		'Une règle de suite doit vérifier les sauts, les doublons ou les deux.',
	'register_checks.subtotal_marker':
		'Une règle de sous-total demande à la fois une colonne de type de ligne et un marqueur de total, ou ni l’un ni l’autre.',
	'register_checks.missing_unit': 'Indiquez une unité explicite pour chaque règle de sous-total.',
	'register_checks.too_many_decimals': 'Un sous-total accepte au plus 9 décimales.',
	'register_checks.invalid_tolerance': 'Indiquez une tolérance positive ou nulle.',
	'register_checks.note_required':
		'Ajoutez une courte note expliquant pourquoi cette valeur est conservée telle quelle.',
	'register_checks.invalid_file': 'Ce fichier n’est pas un fichier de contrôles de registre Kalamu.'
};
