// The French interface: the literature review's default prompts, by id, part of `presets` in
// `presets.ts`.

import type { PresetText } from '../en/index.js';
// The default prompts' instructions in French, for reading only (#435): one file each, as the
// prompts crate keeps the English.
import literatureEvidence from '../prompts/fr/analysis-literature-evidence.md?raw';
import { REQUEST } from './requests.js';

/** The literature review's default prompts, among `presets`. */
export const literaturePresets: Record<string, PresetText> = {
	'analysis.literature_evidence': {
		name: 'État de l’art : réponses avec leurs passages',
		description:
			'L’argument central, les sources employées, les résultats et les limites qu’énonce un article, un chapitre ou un livre, chacun avec les passages qui le montrent, retrouvés mot pour mot dans le texte avec leur page.',
		fields: {
			type: {
				label: 'Type de publication',
				help: 'Le genre de publication dont il s’agit.',
				values: {
					'Journal article': 'Article de revue',
					'Book chapter': 'Chapitre d’ouvrage',
					Book: 'Livre',
					Thesis: 'Thèse',
					'Working paper or report': 'Document de travail ou rapport',
					Review: 'Compte rendu',
					Other: 'Autre'
				}
			},
			central_argument: {
				label: 'Argument central',
				help: 'L’argument que les auteurs défendent eux-mêmes, non un argument qu’ils rapportent ou auquel ils répondent ; aucun quand le texte n’en énonce pas.',
				fields: {
					argument: {
						label: 'Argument',
						help: 'Ce que soutiennent les auteurs, en une ou deux phrases, en {languages}.'
					}
				}
			},
			sources_and_data: {
				label: 'Sources et données',
				help: 'Ce sur quoi repose la publication, une réponse par genre de matériau ; un matériau qu’elle ne fait que discuter quand il compte pour l’argument, marqué comme tel.',
				fields: {
					source: {
						label: 'Source',
						help: 'Le matériau, avec qui ou sur quoi, où, quand et en quelle quantité, autant que le texte le dit, en {languages}.'
					},
					kind: {
						label: 'Nature',
						help: 'La nature du matériau.',
						values: {
							Interviews: 'Entretiens',
							'Fieldwork or observation': 'Terrain ou observation',
							Archives: 'Archives',
							'Press or media': 'Presse ou médias',
							'Survey or statistics': 'Enquête ou statistiques',
							'Published works': 'Travaux publiés',
							Other: 'Autre'
						}
					},
					role: {
						label: 'Rôle',
						help: 'Si les auteurs ont travaillé dessus pour cette publication, ou ne font qu’en parler.',
						values: {
							'Used by the authors': 'Employée par les auteurs',
							'Only discussed': 'Seulement discutée'
						}
					}
				}
			},
			findings: {
				label: 'Résultats',
				help: 'Ce que montre la publication, ou ce qu’elle rapporte que d’autres ont montré, le plus important d’abord ; pas ses questions, ses objectifs ni ses hypothèses.',
				fields: {
					finding: {
						label: 'Résultat',
						help: 'Le résultat, en une ou deux phrases, en {languages}.'
					},
					whose: {
						label: 'De qui',
						help: 'Si les auteurs l’ont trouvé eux-mêmes, ou le rapportent du travail de quelqu’un d’autre.',
						values: {
							"The authors' own": 'Des auteurs eux-mêmes',
							'Reported from others': 'Rapporté d’autres travaux'
						}
					},
					reported_from: {
						label: 'Rapporté de',
						help: 'Pour un résultat rapporté d’autres travaux, l’auteur et l’année tels que le texte les donne ; vide sinon.'
					}
				}
			},
			limitations: {
				label: 'Limites',
				help: 'Les limites que les auteurs reconnaissent à leur propre travail ; aucune quand ils n’en énoncent pas.',
				fields: {
					limitation: {
						label: 'Limite',
						help: 'La limite, en une ou deux phrases, en {languages}.'
					}
				}
			}
		},
		prompt: {
			from: '1af4a77c2ba9',
			instructions: literatureEvidence,
			request: REQUEST.EVIDENCE
		}
	}
};
