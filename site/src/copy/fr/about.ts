import { DOI } from '../../data/doi.ts';
import { chapter, ENGLISH_ONLY } from '../../paths.ts';
import { AUTHOR, ISSUES, REPOSITORY, SUPPORT } from '../../site.ts';
import type { about as en } from '../en/about.ts';
import { french } from '../french.ts';
import type { Row } from '../row.ts';

const guide = (slug: string, anchor?: string) => chapter(slug, 'fr', anchor);

export const about: typeof en = french({
	heading: 'À propos de Kalamu',
	lede: '<i lang="sw">Kalamu</i> signifie plume en swahili, de l’arabe <i lang="ar-Latn">qalam</i>. C’est un logiciel gratuit qui lit documents et enregistrements pour la recherche, et vous laisse vérifier ce qu’il a lu.',
	toCite: 'Comment le citer',

	author: {
		heading: 'Qui le développe',
		text: [
			`Kalamu est développé par <a href="${AUTHOR.url}">${AUTHOR.name}</a> (<a href="${AUTHOR.orcid}">ORCID</a>), de l’université de Bayreuth, comme projet indépendant.`,
			'Il s’adresse aux historiens et aux chercheurs en sciences sociales qui ont des scans, des enregistrements ou des textes à traiter. Il ne demande aucune programmation.',
			'Deux principes le guident. La source est toujours à côté du texte, parce qu’un modèle peut écrire avec aisance et se tromper. Et ce qu’un modèle a écrit est gardé tel quel, à côté de ce que vous avez corrigé, pour que chacun puisse distinguer l’un de l’autre.',
			`Il est gratuit, et toutes ses fonctions le restent. Si Kalamu sert à votre travail, vous pouvez <a href="${SUPPORT}">soutenir son développement</a>.`
		]
	},

	cite: {
		heading: 'Citer Kalamu',
		before:
			'Citez la version que vous avez utilisée. <b>Paramètres › À propos</b> l’indique, avec le DOI.',
		reference: (version: string, year: number) =>
			`Madore, F. (${year}). <i>Kalamu</i> (version ${version}) [Logiciel]. https://doi.org/${DOI}`,
		after: `Ce DOI vaut pour toutes les versions. Sa <a href="https://doi.org/${DOI}">page sur Zenodo</a> donne celui de chacune.`
	},

	method: {
		heading: 'Citer un texte qu’il a produit',
		before: 'Nommez le modèle, et dites combien de pages vous avez vérifiées. Par exemple :',
		sentence:
			'Les pages ont été transcrites avec [modèle] ([fournisseur], [mois et année]) dans Kalamu [version], avec le prompt donné en annexe. [N] pages sur [M] ont été vérifiées face aux scans et corrigées par l’auteur ; le texte non corrigé et le texte corrigé sont tous deux conservés.',
		after: `Chaque export vient avec ces précisions dans un fichier, <code>provenance.json</code>. Le modèle, les réglages et les prompts complets s’exportent aussi en un document, pour l’annexe : <a href="${guide('export', 'citer-votre-méthode')}">Citer votre méthode</a>.`
	},

	licence: {
		heading: 'Licence',
		text: [
			`Kalamu est un logiciel libre, sous <a href="${REPOSITORY}/blob/main/LICENSE">licence MIT</a> : vous pouvez l’utiliser, le modifier et le partager, à toute fin. Le code est <a href="${REPOSITORY}">sur GitHub</a>.`,
			`Les modèles ont leurs propres conditions. Pour un modèle en ligne, ce sont celles de son fournisseur. Pour un modèle que vous téléchargez, la <a href="${guide('models', 'on-this-computer')}">liste des modèles</a> indique la licence.`
		]
	},

	help: {
		heading: 'Problèmes et contributions',
		rows: [
			[
				'Quelque chose ne va pas',
				`L’<a href="${guide('help')}">aide</a> couvre les cas courants. Pour le reste, <a href="${ISSUES}">ouvrez un ticket</a> sur GitHub.`
			],
			[
				'Un modèle a écrit un texte blessant',
				`<a href="${REPOSITORY}/issues/new?template=output.yml">Signalez-le</a>, pour que d’autres soient prévenus. Une erreur de lecture se corrige à la relecture, sans signalement.`
			],
			[
				'Une faille de sécurité',
				`<a href="${REPOSITORY}/security/advisories/new">Signalez-la en privé</a>, sur GitHub.`
			],
			[
				'Vous voulez aider',
				`Une traduction, un prompt ou le récit de ce que Kalamu a donné sur vos propres archives sont bienvenus. <a href="${REPOSITORY}/blob/main/CONTRIBUTING.md">Comment contribuer</a> (en anglais)`
			]
		] as Row[]
	},

	sources: {
		heading: 'Les documents de ce site',
		lede: 'Les lectures montrées sont ce que des modèles ont répondu dans Kalamu, erreurs comprises.',
		rows: [
			[
				'Le rapport de 1755',
				'Sur le naufrage du <i>Dodington</i>. Bibliothèque nationale de France, <a href="https://gallica.bnf.fr/ark:/12148/btv1b53168804x">btv1b53168804x</a>. Domaine public.'
			],
			[
				'Le journal de 1911',
				'<i>The Daily Nebraskan</i>, Lincoln. Library of Congress, Chronicling America, <a href="https://www.loc.gov/item/sn96080312/">sn96080312</a>, par l’University of Nebraska–Lincoln. Domaine public.'
			],
			['L’entretien', 'Inventé pour Kalamu, et lu par deux voix de synthèse. CC0.'],
			[
				'Les caractères',
				'Instrument Sans, Source Serif 4 et IBM Plex Mono, sous <a href="/fonts.txt" lang="en">SIL Open Font License</a>.'
			]
		] as Row[]
	},

	site: {
		heading: 'Ce que ce site enregistre',
		text: [
			'Ces pages ne déposent aucun cookie, ne comptent pas les visites et ne chargent rien d’une autre entreprise. La recherche se fait dans votre navigateur.',
			'GitHub, qui les héberge, <a href="https://docs.github.com/fr/pages/getting-started-with-github-pages/what-is-github-pages#data-collection">consigne l’adresse IP des visiteurs</a> pour des raisons de sécurité.',
			`Ce que l’application envoie, et à qui, est dans sa <a href="${ENGLISH_ONLY.privacy}">politique de confidentialité</a> (en anglais).`
		]
	}
});
