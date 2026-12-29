// The French interface: the ready-made reading of a publication's bibliography, whose columns are
// the parts of a reference.

import recordsReferences from '../prompts/fr/records-references.md?raw';
import type { PresetText } from '../en/index.js';
import { REQUEST } from './requests.js';

/** The bibliography's default prompt, part of `presets` in `presets.ts`. */
export const referencePresets: Record<string, PresetText> = {
	'analysis.references': {
		name: 'Références bibliographiques, une ligne par ouvrage cité',
		description:
			'La bibliographie d’un article, d’un livre ou d’une thèse : chaque ouvrage cité, dans l’ordre imprimé, tel qu’imprimé et partie par partie (auteurs, date, titre, lieu de publication, pages, DOI), à vérifier sur la page et à verser dans Zotero.',
		fields: {
			references: {
				label: 'Références',
				help: 'Chaque ouvrage cité dans la bibliographie de cette page, une ligne chacun, dans l’ordre imprimé.',
				fields: {
					reference_as_printed: {
						label: 'Référence telle qu’imprimée',
						help: 'L’entrée entière, mot pour mot, avec son numéro, ses accents et sa ponctuation.'
					},
					kind_of_work: {
						label: 'Nature de l’ouvrage',
						help: 'Ce que décrit l’entrée ; Autre quand ce n’est aucun d’eux ou que cela ne peut se dire.',
						values: {
							'Journal article': 'Article de revue',
							Book: 'Livre',
							'Book chapter': 'Chapitre de livre',
							Thesis: 'Thèse ou mémoire',
							Report: 'Rapport',
							'Conference paper': 'Communication de colloque',
							'Newspaper article': 'Article de presse',
							'Magazine article': 'Article de magazine',
							'Web page': 'Page web',
							'Manuscript or archive': 'Manuscrit ou archive',
							Other: 'Autre'
						}
					},
					authors: {
						label: 'Auteurs',
						help: 'Chaque auteur dans l’ordre imprimé, nom de famille, virgule, prénoms ou initiales tels qu’imprimés ; une institution telle qu’elle est nommée ; un tiret tel qu’imprimé quand il remplace les auteurs.'
					},
					date: {
						label: 'Date',
						help: 'La date telle qu’imprimée ; vide s’il n’y en a pas.'
					},
					title: {
						label: 'Titre',
						help: 'Le titre de l’ouvrage lui-même, avec son sous-titre.'
					},
					published_in: {
						label: 'Publié dans',
						help: 'La revue, le journal, le livre ou le site qui le contient ; vide pour un livre.'
					},
					editors: {
						label: 'Directeurs',
						help: 'Chaque directeur d’ouvrage, écrit comme les auteurs ; aucun quand l’entrée n’en nomme pas.'
					},
					translators: {
						label: 'Traducteurs',
						help: 'Chaque traducteur, écrit comme les auteurs ; aucun quand l’entrée n’en nomme pas.'
					},
					volume: {
						label: 'Volume',
						help: 'Le numéro du volume seul ; vide s’il n’y en a pas.'
					},
					issue: {
						label: 'Numéro',
						help: 'Le numéro de la livraison seul ; vide s’il n’y en a pas.'
					},
					pages: {
						label: 'Pages',
						help: 'Les pages de l’article ou du chapitre ; vide s’il n’y en a pas.'
					},
					edition: {
						label: 'Édition',
						help: 'L’édition telle qu’imprimée ; vide s’il n’y en a pas.'
					},
					series: {
						label: 'Collection',
						help: 'La collection à laquelle appartient l’ouvrage ; vide s’il n’y en a pas.'
					},
					place: {
						label: 'Lieu',
						help: 'Le lieu de publication tel qu’imprimé ; vide s’il n’y en a pas.'
					},
					publisher_or_institution: {
						label: 'Éditeur ou institution',
						help: 'L’éditeur, ou l’université d’une thèse, ou l’institution d’un rapport ; vide s’il n’y en a pas.'
					},
					doi: {
						label: 'DOI',
						help: 'Le DOI imprimé dans l’entrée ; vide s’il n’y en a pas.'
					},
					isbn: {
						label: 'ISBN',
						help: 'L’ISBN imprimé dans l’entrée ; vide s’il n’y en a pas.'
					},
					issn: {
						label: 'ISSN',
						help: 'L’ISSN imprimé dans l’entrée ; vide s’il n’y en a pas.'
					},
					web_address: {
						label: 'Adresse web',
						help: 'L’adresse imprimée dans l’entrée ; vide s’il n’y en a pas.'
					},
					consulted_on: {
						label: 'Consulté le',
						help: 'La date de consultation de l’adresse, telle qu’imprimée ; vide s’il n’y en a pas.'
					},
					language: {
						label: 'Langue',
						help: 'La langue de l’ouvrage, seulement quand l’entrée le dit elle-même (« en arabe »), telle qu’imprimée ; vide sinon.'
					},
					to_check: {
						label: 'À vérifier',
						help: 'Ce dont vous n’êtes pas sûr, en quelques mots ; vide s’il n’y a rien.'
					}
				}
			}
		},
		prompt: {
			from: '7485e80796bc',
			instructions: recordsReferences,
			request: REQUEST.REFERENCES
		}
	}
};
