// The words of the guide's reference pages. The names, prices, shortcuts and definitions
// themselves come from the app.

import type { Language } from '../paths.ts';
import { french } from './french.ts';

const en = {
	models: {
		intro: (day: string) =>
			`Prices are the providers’ own, in US dollars, checked on ${day}. Kalamu reads the same list, looks for a newer one when it starts, and shows the estimate for your own files before anything is sent. The figures here are worked out in the same way and lean to the high side.`,
		pages: {
			title: 'Reading pages',
			lede: 'A hundred pages read into text: ordinary ones, such as letters or a book, and newspaper pages in close columns, which hold far more text.',
			columns: ['Model', '100 pages', '100 newspaper pages']
		},
		cheaper: 'The cheaper mode, which answers within a day, halves every price in this table.',
		audio: {
			title: 'Transcribing recordings',
			lede: 'An hour of recording. A YouTube video is read by the Gemini models only, sound and picture, and costs more than its sound alone.',
			columns: ['Model', 'An hour']
		},
		texts: {
			title: 'Analysing, correcting and translating texts',
			lede: 'A hundred texts of about a page, each summarised with keywords. A long text costs more, by its length.',
			columns: ['Model', '100 short texts']
		},
		local: {
			title: 'Models on this computer',
			lede: 'Free, with nothing sent: each is downloaded once, from the app, and works without a connection afterwards.',
			link: 'Working offline',
			columns: ['Model', 'Good for', 'Download', 'Licence'],
			memory: (gb: number) => `for ${gb} GB of memory or more`,
			byLanguage: 'by language',
			groups: { audio: 'Recordings', pages: 'Pages', texts: 'Texts', decisions: 'Quick decisions' }
		},
		decisions: {
			title: 'Quick decisions',
			text: (name: string, price: string) =>
				`${name} answers closed questions about pages, texts, recordings and videos, and writes no text, so it is billed only for what it reads: about ${price} for a thousand pages. The smaller models that answer on this computer are listed above.`
		},
		meaning: {
			title: 'Search by meaning',
			lede: 'A project is prepared once, then searched. The price of preparing a thousand pages:',
			columns: ['Model', '1,000 pages'],
			free: 'free, on this computer'
		},
		replaced: {
			title: 'Models since replaced',
			lede: 'Kalamu keeps them for the work saved with them, and offers the newer model in their place.',
			by: 'replaced by',
			gone: 'withdrawn by its provider'
		},
		own: ['Models on a server of your own', 'cost nothing unless its owner charges.'],
		free: 'free'
	},
	shortcuts: {
		intro:
			'Kalamu shows them for your own system in its Glossary, under Keyboard. A shortcut of the screen behind waits while a dialog is open.',
		columns: ['What it does', 'Windows and Linux', 'Mac'],
		or: 'or',
		onMac: (keys: string) => `(${keys} on a Mac)`
	},
	glossary: {
		intro:
			'These are the definitions the app gives, in its Glossary and beside the words themselves.',
		seeAlso: 'See also',
		formats: 'Export formats',
		formatsIntro: 'What each file suits. Where to choose them is in',
		formatsLink: 'Exporting and citing'
	},
	prompts: {
		intro:
			'Kalamu sends these prompts in English, which the models follow best, whatever the language of the interface. You can read, change or copy each of them in the app, under Prompts; `provenance.json` records the one a result was made with.',
		variables:
			'`{languages}` and `{speakers}` are filled in from what you say of the document when you start the job.',
		sent: 'Sent to the model',
		translation: 'French translation, for reading',
		request: 'With each page or document',
		merge: 'Then, to combine the pages',
		read: 'Read the prompt'
	}
};

type Words = typeof en;

const fr: Words = french({
	models: {
		intro: (day: string) =>
			`Les prix sont ceux des fournisseurs, en dollars américains, vérifiés le ${day}. Kalamu lit la même liste, en cherche une plus récente à son ouverture, et montre l’estimation pour vos propres fichiers avant tout envoi. Les chiffres donnés ici sont calculés de la même façon, plutôt vers le haut.`,
		pages: {
			title: 'Lire des pages',
			lede: 'Cent pages mises en texte : des pages ordinaires, comme des lettres ou un livre, et des pages de journal en colonnes serrées, qui contiennent bien plus de texte.',
			columns: ['Modèle', '100 pages', '100 pages de journal']
		},
		cheaper:
			'Le mode moins cher, qui répond dans la journée, divise par deux tous les prix de ce tableau.',
		audio: {
			title: 'Transcrire des enregistrements',
			lede: 'Une heure d’enregistrement. Une vidéo YouTube n’est lue que par les modèles Gemini, son et image, et coûte plus que son seul son.',
			columns: ['Modèle', 'Une heure']
		},
		texts: {
			title: 'Analyser, corriger et traduire des textes',
			lede: 'Cent textes d’environ une page, chacun résumé avec des mots-clés. Un texte long coûte davantage, selon sa longueur.',
			columns: ['Modèle', '100 textes courts']
		},
		local: {
			title: 'Les modèles sur cet ordinateur',
			lede: 'Gratuits, sans rien envoyer : chacun se télécharge une fois, depuis l’application, et fonctionne ensuite sans connexion.',
			link: 'Travailler hors ligne',
			columns: ['Modèle', 'Pour', 'Téléchargement', 'Licence'],
			memory: (gb: number) => `pour ${gb} Go de mémoire ou plus`,
			byLanguage: 'par langue',
			groups: {
				audio: 'Enregistrements',
				pages: 'Pages',
				texts: 'Textes',
				decisions: 'Décisions rapides'
			}
		},
		decisions: {
			title: 'Décisions rapides',
			text: (name: string, price: string) =>
				`${name} répond à des questions fermées sur des pages, des textes, des enregistrements et des vidéos. Il n’écrit aucun texte et n’est facturé que pour ce qu’il lit : environ ${price} pour mille pages. Les modèles plus petits qui répondent sur cet ordinateur figurent dans le tableau ci-dessus.`
		},
		meaning: {
			title: 'Recherche par le sens',
			lede: 'Un projet est préparé une fois, puis interrogé. Le prix de la préparation de mille pages :',
			columns: ['Modèle', '1 000 pages'],
			free: 'gratuit, sur cet ordinateur'
		},
		replaced: {
			title: 'Les modèles remplacés depuis',
			lede: 'Kalamu les garde pour les travaux enregistrés avec eux, et propose à leur place le modèle plus récent.',
			by: 'remplacé par',
			gone: 'retiré par son fournisseur'
		},
		own: [
			'Les modèles d’un serveur à vous',
			'ne coûtent rien, sauf si son propriétaire les facture.'
		],
		free: 'gratuit'
	},
	shortcuts: {
		intro:
			'Kalamu les montre pour votre propre système dans son Glossaire, sous Clavier. Un raccourci de l’écran du dessous attend tant qu’une boîte de dialogue est ouverte.',
		columns: ['Ce qu’il fait', 'Windows et Linux', 'Mac'],
		or: 'ou',
		onMac: (keys: string) => `(${keys} sur un Mac)`
	},
	glossary: {
		intro:
			'Ce sont les définitions que donne l’application, dans son Glossaire et à côté des mots eux-mêmes.',
		seeAlso: 'Voir aussi',
		formats: 'Formats d’export',
		formatsIntro: 'À quoi convient chaque fichier. Où les choisir est expliqué dans',
		formatsLink: 'Exporter et citer'
	},
	prompts: {
		intro:
			'Kalamu envoie ces prompts en anglais, la langue que les modèles suivent le mieux, quelle que soit la langue de l’interface. Vous pouvez lire, modifier ou copier chacun d’eux dans l’application, sous Prompts ; `provenance.json` garde celui avec lequel un résultat a été fait.',
		variables:
			'`{languages}` et `{speakers}` sont remplis d’après ce que vous dites du document en lançant le traitement.',
		sent: 'Envoyé au modèle, en anglais',
		translation: 'Traduction pour la lecture',
		request: 'Avec chaque page ou document',
		merge: 'Puis, pour rassembler les pages',
		read: 'Lire le prompt'
	}
});

export const referenceWords: Record<Language, Words> = { en, fr };
