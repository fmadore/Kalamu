// The French interface: placed extractions imported from PAGE XML and ALTO XML (#699), and
// the scans or PDFs optionally paired with them, the same keys as `../en/ocrXml.ts`. Assembled
// with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

const pages = (n: number) => (n === 1 ? '1 page' : `${n} pages`);
const regions = (n: number) => (n === 1 ? '1 zone' : `${n} zones`);
const lines = (n: number) => (n === 1 ? '1 ligne' : `${n} lignes`);

export const ocrXml: Messages['ocrXml'] = {
	open: 'Importer PAGE / ALTO XML…',
	openHint:
		'Un fichier PAGE XML ou ALTO XML issu d’eScriptorium, de Transkribus ou d’une bibliothèque numérique, importé avec son texte et ses zones. Aucun modèle ne le lit et rien n’est envoyé.',
	title: 'Importer PAGE / ALTO XML',
	lede: 'Les fichiers PAGE XML et ALTO XML deviennent un traitement d’extraction terminé, avec leurs zones et leur ordre de lecture conservés, à vérifier, corriger, traduire, analyser et exporter comme les autres. Aucun modèle ne les lit, rien n’est envoyé, et vos fichiers ne sont pas modifiés.',
	choose: 'Choisir des fichiers XML…',
	more: 'Ajouter des fichiers…',
	drop: 'Ou déposez-les sur cette fenêtre.',
	dropHere: 'Déposez-les ici pour les importer',
	noneFound: 'Aucun de ces fichiers n’est un fichier PAGE XML ou ALTO XML.',
	looking: 'Lecture des fichiers XML…',
	takeOut: (file: string) => `Retirer ${file}`,
	formats: { page_xml: 'PAGE XML', alto_xml: 'ALTO XML' },
	holds: (p: number, r: number, l: number) => `${pages(p)} · ${regions(r)} · ${lines(l)}`,
	schema: (version: string) => `Schéma ${version}`,
	creator: (name: string) => `Produit par ${name}`,
	readingOrder: {
		explicit: 'Ordre de lecture explicite',
		document: 'Ordre du fichier'
	},
	rtl: 'Droite à gauche',
	first: 'Première ligne',
	last: 'Dernière ligne',

	combine: 'Réunir les fichiers XML d’une page en un seul document ordonné',
	combineHint: (n: number) =>
		`Les ${n} fichiers d’une page seront importés comme les pages d’un seul document, dans l’ordre de la liste.`,
	moveUp: (file: string) => `Monter ${file}`,
	moveDown: (file: string) => `Descendre ${file}`,
	documentName: 'Nom du document',

	scan: 'Numérisation ou PDF',
	noScan:
		'Aucune. Associez un PDF ou des images de pages pour afficher les zones sur la numérisation et exporter en PDF recherchable. La numérisation reste où elle est, n’est pas envoyée, et peut être associée plus tard.',
	beside: 'Trouvée à côté du fichier.',
	liesBeside: (scan: string) => `${scan} se trouve à côté du fichier.`,
	pair: 'Associer une numérisation ou un PDF…',
	pairThis: 'L’associer quand même',
	pairOther: 'En choisir une autre…',
	unpair: 'Retirer',
	pairFor: (file: string) => `Associer une numérisation ou un PDF à ${file}…`,
	pairOtherFor: (file: string) => `Choisir une autre numérisation ou un autre PDF pour ${file}…`,
	unpairFor: (scan: string, file: string) => `Retirer ${scan} de ${file}`,
	paired: (scan: string) => `${scan} est associée.`,
	unpaired: 'La numérisation n’est plus associée. Son fichier n’a pas été touché.',
	scanPages: (n: number) => pages(n),
	doubts: {
		page_count: (xml: number, scan: number) =>
			`Le XML compte ${pages(xml)}, alors que la numérisation compte ${pages(scan)} : vérifiez la correspondance avant de les associer.`,
		dimensions: (page: number, xw: number, xh: number, sw: number, sh: number) =>
			`La page ${page} a des proportions différentes dans le XML (${xw} × ${xh}) et la numérisation (${sw} × ${sh}) : les zones risquent d’être décalées.`,
		unmeasured:
			'Kalamu n’a pas pu mesurer les pages de la numérisation : leurs proportions n’ont donc pas été comparées au XML.'
	},

	notes: {
		polygons_simplified: (n: number) =>
			n === 1
				? '1 polygone a été simplifié en cadre rectangulaire.'
				: `${n} polygones ont été simplifiés en cadres rectangulaires.`,
		baselines_omitted: (n: number) =>
			n === 1
				? '1 ligne de base courbe n’est pas gardée : Kalamu enregistre des cadres rectangulaires.'
				: `${n} lignes de base ne sont pas gardées : Kalamu enregistre des cadres rectangulaires.`,
		words_estimated: (n: number) =>
			n === 1
				? '1 ligne n’avait pas de cadres par mot : ses mots ont été répartis le long de la ligne.'
				: `${n} lignes n’avaient pas de cadres par mot : leurs mots ont été répartis le long de chaque ligne.`,
		region_only_text: (n: number) =>
			n === 1
				? '1 zone contenait du texte par bloc sans découpage en lignes.'
				: `${n} zones contenaient du texte par bloc sans découpage en lignes.`,
		non_pixel_units: (n: number) =>
			n === 1
				? '1 page utilisait des unités ALTO hors pixels (mm10 ou inch1200), converties en fractions de page.'
				: `${n} pages utilisaient des unités ALTO hors pixels (mm10 ou inch1200), converties en fractions de page.`,
		empty_pages: (n: number) =>
			n === 1 ? '1 page ne contient aucun texte.' : `${n} pages ne contiennent aucun texte.`
	},
	notePages: (list: number[]) =>
		list.length === 1 ? `Page ${list[0]}.` : `Pages ${list.join(', ')}.`,

	cannot: 'Ce fichier ne peut pas être importé',
	refusedAt: (line: number, element: string | null) =>
		element ? `Ligne ${line}, <${element}>` : `Ligne ${line}`,
	mend: 'Vérifiez que le fichier est un PAGE XML (2013 ou 2019) ou un ALTO XML (v2–v4) bien formé, puis ajoutez-le de nouveau.',

	languages: 'Langues (facultatif)',
	languagesHint:
		'Notées avec l’extraction, et dites au modèle à qui vous demanderiez ensuite de la corriger ou de la traduire.',
	jobName: 'Nom du traitement',
	import: (n: number) => (n > 1 ? `Importer ${n} documents` : 'Importer l’extraction'),
	importing: 'Importation…',
	leftOut: (n: number) =>
		n === 1
			? 'Le fichier illisible est laissé de côté.'
			: `Les ${n} fichiers illisibles sont laissés de côté.`,
	imported: (n: number) => (n === 1 ? 'Extraction importée.' : `${n} extractions importées.`),

	setAside: (n: number) =>
		n === 1
			? '1 fichier PAGE ou ALTO XML n’a pas été ajouté : il contient déjà du texte extrait.'
			: `${n} fichiers PAGE ou ALTO XML n’ont pas été ajoutés : ils contiennent déjà du texte extrait.`,
	setAsideHint:
		'Importez-le d’abord. Son texte peut ensuite être corrigé, traduit ou analysé, depuis sa page, avec Utiliser ce texte dans un nouveau traitement.',
	importThem: (n: number) => (n === 1 ? 'Importer le XML…' : 'Importer les fichiers XML…'),
	see: 'L’ouvrir',

	format: 'Format d’origine',
	madeBy: 'Créé avec',
	byNoModel: 'Importée de PAGE ou ALTO XML ; aucun modèle ne l’a lue.',
	export: 'Exporter l’extraction',
	useItsText:
		'Un fichier PAGE ou ALTO XML contient déjà son texte. Ouvrez le document, puis choisissez Utiliser ce texte dans un nouveau traitement.',
	noneHere: 'Aucune numérisation ni aucun PDF ne lui est associé.',
	pageMeta: (width: number, height: number, r: number, l: number) =>
		`${width} × ${height} · ${regions(r)} · ${lines(l)}`,
	pageFile: (name: string) => `De ${name}`,
	expectedScan: (name: string) => `Indique ${name}`,
	regionsHint:
		'Choisissez une zone pour retrouver ses mots dans le texte. Associez une numérisation ou un PDF ci-dessus pour voir ces zones directement sur la page.',
	regionImported: 'Issu du fichier XML importé.',
	backToImported: 'Revenir au texte importé'
};
