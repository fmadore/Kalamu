// The French interface: the default prompts made for a YouTube video (#476), by id, part of
// `presets` in `presets.ts`.

import type { PresetText } from '../en/index.js';
// The default prompts' instructions in French, for reading only (#435): one file each, as the
// prompts crate keeps the English.
import visualNotes from '../prompts/fr/video-transcription-visual-notes.md?raw';
import videoDescription from '../prompts/fr/analysis-video-description.md?raw';
import videoSummary from '../prompts/fr/analysis-video-summary.md?raw';

/** The requests these prompts send with the video, translated for reading. */
const REQUEST = {
	VISUAL_NOTES:
		'Transcrivez cette vidéo, avec des notes de ce qui se voit, en suivant les instructions données.',
	VIDEO:
		'Regardez la vidéo ci-dessus et remplissez chaque champ, en suivant les instructions données.'
};

/** A YouTube video's transcript with visual notes, description and summary. */
export const videoPresets: Record<string, PresetText> = {
	'audio_transcription.video_visual_notes': {
		name: 'Transcription avec notes visuelles',
		description:
			'Pour une vidéo YouTube : ce qui est dit, avec horodatage et intervenants, et des notes horodatées de ce qui se voit là où cela compte (texte à l’écran, diapositives, changement de scène, ce qui est montré). Les sous-titres laissent les notes de côté.',
		prompt: {
			from: '7ca2262da52a',
			instructions: visualNotes,
			request: REQUEST.VISUAL_NOTES
		}
	},
	'analysis.video_description': {
		name: 'Description visuelle, scène par scène',
		description:
			'Pour une vidéo YouTube dont l’image est la source : une vue d’ensemble, puis ce qu’elle montre scène par scène avec horodatage, le texte à l’écran, des mots-clés et les noms que la vidéo donne.',
		fields: {
			overview: {
				label: 'Vue d’ensemble',
				help: 'Ce qu’est la vidéo et ce qu’elle montre dans son ensemble, en {languages} ; la première phrase est un résumé à elle seule.'
			},
			scenes: {
				label: 'Scènes',
				help: 'La vidéo scène par scène, dans l’ordre, en {languages} : chaque scène sur une nouvelle ligne commençant par l’heure à laquelle elle commence sous la forme [hh:mm:ss], puis ce qui se voit.'
			},
			text_on_screen: {
				label: 'Texte à l’écran',
				help: 'Titres, légendes, noms affichés sous les intervenants, panneaux et titres de diapositives, tels qu’écrits, un par ligne, chacun avec l’heure à laquelle on le voit pour la première fois sous la forme [hh:mm:ss] ; vide s’il n’y en a pas.'
			},
			keywords: {
				label: 'Mots-clés',
				help: 'Les sujets visiblement présents ou nommés, en {languages}, du plus précis au plus général, sans deux mots-clés qui disent la même chose.'
			},
			people: {
				label: 'Personnes',
				help: 'Les personnes que la vidéo nomme, à l’écran ou dans les paroles.'
			},
			places: {
				label: 'Lieux',
				help: 'Les lieux que la vidéo nomme, à l’écran ou dans les paroles.'
			},
			organisations: {
				label: 'Organisations',
				help: 'Les organisations que la vidéo nomme, à l’écran ou dans les paroles.'
			}
		},
		prompt: {
			from: 'd147c7744fc6',
			instructions: videoDescription,
			request: REQUEST.VIDEO
		}
	},
	'analysis.video_summary': {
		name: 'Résumé de vidéo, avec ses grandes parties',
		description:
			'Pour une vidéo YouTube : un résumé de ce qui est dit et montré, ses grandes parties avec horodatage pour vérifier chaque point dans la vidéo, et des mots-clés.',
		fields: {
			summary: {
				label: 'Résumé',
				help: 'Ce que dit et montre cette vidéo en particulier, selon les consignes ci-dessus.'
			},
			main_parts: {
				label: 'Grandes parties',
				help: 'Les parties de la vidéo dans l’ordre : chacune sur une nouvelle ligne commençant par l’heure à laquelle elle commence sous la forme [hh:mm:ss], puis une ou deux phrases sur ce qui y est dit et montré.'
			},
			keywords: {
				label: 'Mots-clés',
				help: 'Les personnes, organisations, lieux, événements et thèmes précis qu’on chercherait, en {languages} ; les noms propres tels que la vidéo les donne.'
			}
		},
		prompt: {
			from: 'f019f7d1770e',
			instructions: videoSummary,
			request: REQUEST.VIDEO
		}
	}
};
