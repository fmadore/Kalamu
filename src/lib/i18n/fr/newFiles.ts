// The French interface: what is new in the folders a project's documents came from, the same keys
// as `../en/newFiles.ts`. Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

const fresh = (n: number) => (n === 1 ? '1 nouveau fichier' : `${n} nouveaux fichiers`);

export const newFiles: Messages['newFiles'] = {
	notice: (folders) => {
		const [first, second] = folders;
		if (!first) return '';
		if (!second) return `${fresh(first.files)} dans « ${first.name} ».`;
		if (folders.length === 2)
			return `${fresh(first.files)} dans « ${first.name} » et ${second.files} dans « ${second.name} ».`;
		return `${fresh(folders.reduce((n, f) => n + f.files, 0))} dans ${folders.length} dossiers.`;
	},
	open: 'Ajouter les nouveaux fichiers…',
	openHint: 'Les fichiers arrivés dans les dossiers d’où viennent les documents du projet.',
	title: 'Ce qu’il y a de nouveau dans les dossiers du projet',
	lede: 'Kalamu cherche, dans les dossiers d’où viennent les documents du projet, les fichiers qu’il sait lire et que le projet n’a pas. Un fichier renommé ou déplacé est reconnu à son contenu et n’est pas proposé de nouveau. Rien n’est ajouté sans votre accord.',
	looking: (n: number) =>
		n === 1 ? 'Recherche… 1 fichier examiné' : `Recherche… ${n} fichiers examinés`,
	stop: 'Arrêter',
	stopped: 'Vous avez arrêté la recherche : voici ce qu’elle avait trouvé jusque-là.',
	noFolder:
		'Kalamu ne cherche encore dans aucun dossier pour ce projet. Choisissez-en un : les fichiers qu’il contient et que le projet n’a pas sont proposés, et Kalamu y cherche de nouveau chaque fois que vous ouvrez le projet.',
	new: fresh,
	nothing: 'Rien de nouveau',
	withSubFolders: 'avec ses sous-dossiers',
	file: 'Fichier',
	changed: 'Modifié le',
	tick: (name: string) => `Ajouter « ${name} »`,
	tickAll: (folder: string) => `Ajouter tous les nouveaux fichiers de « ${folder} »`,
	tickAllLeftOut: (folder: string) =>
		`Ajouter tous les fichiers laissés de côté dans « ${folder} »`,
	leftOut: (n: number) => (n === 1 ? '1 fichier laissé de côté' : `${n} fichiers laissés de côté`),
	showLeftOut: 'Afficher les fichiers laissés de côté',
	noneLeftOut: 'Aucun fichier n’a été laissé de côté.',
	away: 'Kalamu ne peut pas chercher dans ce dossier : il n’est pas là (disque débranché, dossier déplacé ou renommé), ou la lecture en est interdite.',
	choose: 'Indiquer où il est…',
	cutShort:
		'Ce dossier contient trop de fichiers, ou des dossiers trop profonds, pour être parcouru d’un coup : certains n’ont pas été examinés.',
	stopLooking: 'Ne plus chercher ici',
	stopLookingIn: (folder: string) => `Ne plus chercher dans « ${folder} »`,
	notLookedIn: 'Dossiers où Kalamu ne cherche pas',
	youStopped: 'Vous avez demandé à Kalamu de ne pas chercher ici.',
	mostlyOthers: 'La plupart des fichiers qu’il contient ne sont pas ceux du projet.',
	look: 'Chercher ici',
	lookIn: (folder: string) => `Chercher dans « ${folder} »`,
	another: 'Chercher dans un autre dossier…',
	joins: (collection: string) => `Les fichiers sont ajoutés à la collection « ${collection} ».`,
	willLeave: (n: number) =>
		n === 1
			? 'Le fichier décoché reste où il est, et n’est plus signalé comme nouveau.'
			: `Les ${n} fichiers décochés restent où ils sont, et ne sont plus signalés comme nouveaux.`,
	then: 'Une fois les fichiers ajoutés',
	stay: 'Rester sur cette page',
	read: (some: number, all: number, job: string) =>
		`Ouvrir Nouveau traitement avec ${
			some < all ? `${some} d’entre eux` : all === 1 ? 'ce fichier' : 'ces fichiers'
		}, réglé comme « ${job} »`,
	add: (n: number) => (n === 1 ? 'Ajouter 1 fichier' : `Ajouter ${n} fichiers`),
	leave: (n: number) => (n === 1 ? 'Laisser 1 fichier de côté' : `Laisser ${n} fichiers de côté`),
	left: (n: number) => (n === 1 ? '1 fichier laissé de côté.' : `${n} fichiers laissés de côté.`),
	unread: (n: number) =>
		n === 1
			? '1 fichier n’a pas pu être lu : il reste parmi les nouveaux fichiers.'
			: `${n} fichiers n’ont pas pu être lus : ils restent parmi les nouveaux fichiers.`,
	close: 'Fermer'
};
