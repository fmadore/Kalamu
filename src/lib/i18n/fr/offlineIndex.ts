// The French interface: Settings › Offline models: task index, filters, active and interrupted
// downloads summary, and authoritative per-task suggestion metadata. Assembled in `index.ts`.

import type { offlineIndex as EnOfflineIndex } from '../en/offlineIndex.js';

export const offlineIndex: typeof EnOfflineIndex = {
	downloadsLabel: 'Téléchargements en cours et interrompus',
	downloadsTitle: 'Téléchargements',
	bytesOf: (received: string, total: string) => `${received} sur ${total}`,
	showInList: 'Afficher',
	showInListLabel: (name: string) => `Afficher ${name} dans la liste`,
	interruptedCount: (n: number) =>
		n === 1 ? '1 téléchargement interrompu' : `${n} téléchargements interrompus`,
	navLabel: 'Aller à une tâche',
	filterLabel: 'Filtrer les modèles hors ligne',
	filters: {
		all: 'Tous',
		installed: 'Installés',
		available: 'Disponibles',
		interrupted: 'Interrompus'
	},
	indexTitle: 'Par tâche',
	suggested: 'Conseillé',
	installedCount: (n: number) => (n === 1 ? '1 installé' : `${n} installés`),
	interruptedShort: (n: number) => (n === 1 ? '1 interrompu' : `${n} interrompus`),
	tasks: {
		audio_transcription: 'Transcrire un enregistrement',
		text_extraction: 'Extraire le texte',
		analysis: 'Analyser des textes',
		quick_decision: 'Décision rapide',
		meaning: 'Recherche par le sens'
	},
	hardwareLink: 'Processeur graphique',
	ollamaLink: 'Ollama',
	sizeRange: (min: string, max: string) => `${min} à ${max} par langue`,
	speedTimed: (seconds: number, graphics: boolean) =>
		`env. ${seconds}\u00a0s/page (${graphics ? 'processeur graphique' : 'processeur'})`,
	speedUntimed: (graphics: boolean) =>
		`Pas encore mesuré (${graphics ? 'processeur graphique' : 'processeur'})`,
	device: {
		cpu: 'Processeur',
		graphics: 'Processeur graphique'
	},
	limits: {
		languages: (n: number) => (n === 1 ? '1 langue' : `${n} langues`),
		multilingual: 'Multilingue',
		maxWords: (words: string) => `Jusqu’à env. ${words} mots`,
		maxChars: (chars: string) => `Jusqu’à ${chars} caractères`,
		maxQuestions: (n: number) => (n === 1 ? 'Jusqu’à 1 question' : `Jusqu’à ${n} questions`),
		maxAudioMinutes: (n: number) => `Jusqu’à ${n}\u00a0min`,
		maxPages: (n: number) => (n === 1 ? 'Jusqu’à 1 page' : `Jusqu’à ${n} pages`),
		noPdf: 'Texte et images (extraire d’abord les PDF)',
		noLanguageDetect: 'Langue à choisir',
		licence: (name: string) => `Licence\u00a0: ${name}`,
		blockedCpu: (missing: string) => `Il manque ${missing} au processeur`,
		blockedEngine: 'Moteur non inclus'
	},
	emptyInstalled: 'Aucun modèle ni aucune langue hors ligne téléchargés pour l’instant.',
	emptyAvailable: 'Tous les modèles hors ligne de cette page sont déjà téléchargés.',
	emptyInterrupted: 'Aucun téléchargement interrompu.',
	showAll: 'Tout afficher'
};
