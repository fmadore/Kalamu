import { appWords } from '../../i18n.ts';
import { chapter } from '../../paths.ts';
import { DOWNLOADS, RELEASES, STORE, VERSION } from '../../site.ts';
import type { download as downloadEn, systems as systemsEn } from '../en/download.ts';
import { french } from '../french.ts';

const guide = (slug: string, anchor?: string) => chapter(slug, 'fr', anchor);
const { task } = appWords('fr');

export const systems: typeof systemsEn = french({
	windows: {
		name: 'Windows',
		needs: 'Windows 11, sur Intel, AMD ou Snapdragon',
		button: 'Microsoft Store',
		href: STORE,
		terminal: 'winget install 9MXT5555BZ1H -s msstore',
		note: 'Signé, et tenu à jour par le Store.',
		without: 'Sans le Store',
		intel: 'Installateur pour Intel et AMD',
		snapdragon: 'Installateur pour Snapdragon',
		unsigned:
			'Ces deux-là ne sont pas encore signés. <a href="#check">Vérifiez le fichier</a>. Quand Windows vous avertit ensuite, choisissez <b>Informations complémentaires</b>, puis <b>Exécuter quand même</b>.'
	},
	mac: {
		name: 'macOS',
		needs: 'macOS 14 ou plus récent, sur puce Apple',
		button: 'Image disque (.dmg)',
		terminal: 'brew install --cask fmadore/tap/kalamu',
		note: 'Signée, et vérifiée par Apple. Ouvrez-la et glissez Kalamu dans Applications.',
		homebrew:
			'<a href="https://brew.sh">Homebrew</a> installe aussi la ligne de commande, et <code>brew upgrade</code> suit chaque version.',
		intel: 'Kalamu ne fonctionne pas sur un Mac à processeur Intel.'
	},
	linux: {
		name: 'Linux',
		needs: 'x86-64 : Ubuntu 24.04, Debian 13 ou plus récent',
		button: 'Paquet (.deb)',
		or: 'AppImage',
		others: 'pour les autres distributions récentes',
		note: 'Ouvrez-le dans votre logithèque. Les systèmes dérivés d’Ubuntu ou de Debian le prennent aussi.',
		without: 'Une autre distribution',
		appImage:
			'Pour Fedora 41 et d’autres aussi récentes, avec une bibliothèque C (glibc) de version 2.39 au moins. Rendez le fichier exécutable, puis ouvrez-le.'
	},
	terminal: 'Depuis un terminal'
});

export const download: typeof downloadEn = french({
	heading: 'Télécharger Kalamu pour Windows, macOS ou Linux',
	lede: 'Gratuit, avec toutes ses fonctions et sans compte. Prenez la copie faite pour votre système, puis choisissez qui fera la lecture.',
	version: (number: string) => `Version ${number}`,
	news: 'Ce qu’elle apporte (en anglais)',
	systems: 'Votre système',

	reading: {
		heading: 'Choisissez ensuite qui fait la lecture',
		lede: 'Kalamu s’ouvre sur ce choix la première fois. Vous pouvez en avoir plusieurs, et prendre l’un ou l’autre à chaque traitement.',
		points: [
			[
				'Un modèle sur votre ordinateur',
				`Téléchargé depuis Kalamu : 4 Mo pour le français de Tesseract, 574 Mo pour Whisper Large v3 Turbo, 1,1 Go pour LightOnOCR-3 1B. Rien n’est envoyé et rien n’est payé. <a href="${guide('offline')}">Ce qui fonctionne hors ligne</a>`
			],
			[
				'Un fournisseur en ligne',
				`Ouvrez un compte chez Google, OpenAI, Anthropic ou Mistral, et donnez à Kalamu la clé qu’il crée. Vous payez au fournisseur ce que vous utilisez, souvent quelques centimes pour un premier traitement. <a href="${guide('install', 'ajouter-une-clé-dapi')}">Ajouter une clé</a>`
			],
			[
				'Un serveur auquel vous avez accès',
				`Ollama sur votre ordinateur ou au bureau, ou les modèles que votre université héberge pour ses membres. <a href="${guide('other-servers')}">Ajouter un serveur</a>`
			]
		]
	},

	samples: {
		heading: 'De quoi faire un essai',
		lede: 'Quelques fichiers libres, pour voir ce que fait Kalamu avant de lui confier vos propres sources.',
		button: 'Fichiers d’essai (.zip)',
		columns: ['Fichier', 'Ce que c’est', 'À essayer'],
		noKey: 'Sans clé',
		rows: [
			[
				'interview.wav',
				'Vingt secondes d’anglais, lues à voix haute',
				`${task.audio_transcription}, avec Whisper Base (environ 60 Mo)`,
				true
			],
			[
				'interview-two-speakers.wav',
				'Un entretien inventé, en français, à deux voix',
				`${task.audio_transcription}, avec Identification des locuteurs (33 Mo)`,
				true
			],
			[
				'bulletin-page.jpg',
				'Une page de journal inventée, imprimée en français',
				`${task.text_extraction}, avec Tesseract et son français (4 Mo)`,
				true
			],
			[
				'dodington-1755.jpg',
				'Un rapport sur un naufrage, écrit à la main en 1755',
				`${task.text_extraction}, avec un modèle en ligne`,
				false
			],
			[
				'daily-nebraskan-1911.pdf',
				'Une une de 1911, avec le mauvais OCR de sa bibliothèque',
				task.text_correction,
				false
			],
			[
				'daily-nebraskan-1911-issue.pdf',
				'Un numéro entier du même journal, images seules',
				task.contents,
				false
			],
			['bulletin.txt', 'Le texte de la page inventée', task.analysis, false],
			[
				'cited-article.pdf',
				'Un article inventé de quatre pages, avec sa bibliographie',
				task.references,
				false
			],
			[
				'cited-scan.jpg',
				'Le scan d’une page de références numérotées, en français',
				task.references,
				false
			]
		] as [file: string, what: string, todo: string, noKey: boolean][],
		rights: `La lettre vient de la Bibliothèque nationale de France et le journal de la Library of Congress ; tous deux sont dans le domaine public. Les autres ont été faits pour Kalamu (CC0).`
	},

	check: {
		heading: 'Nouvelles versions, et vérifier un fichier',
		updates:
			'Le Microsoft Store met Kalamu à jour tout seul. Les autres copies vous disent quand une version est disponible, au bas de la barre latérale et sous <b>Paramètres › À propos</b>. Installez-la par-dessus celle que vous avez : vos traitements, vos corrections, vos réglages et vos clés restent.',
		how: `Chaque version vient avec <a href="${DOWNLOADS.checksums}">SHA256SUMS</a>, la liste des empreintes de ses fichiers. Placez-la à côté du fichier téléchargé, ouvrez un terminal dans ce dossier, et lancez :`,
		commands: [
			['Windows', `Get-FileHash .\\Kalamu_${VERSION}_x64-setup.exe`],
			['macOS', 'shasum -a 256 -c SHA256SUMS --ignore-missing'],
			['Linux', 'sha256sum -c SHA256SUMS --ignore-missing']
		],
		compare:
			'Windows affiche l’empreinte, à comparer avec la ligne du fichier dans la liste. Les deux autres répondent <code>OK</code>.',
		built:
			'Chaque fichier porte aussi une déclaration, signée par GitHub, qu’il a été construit à partir du code source public de Kalamu. Avec la <a href="https://cli.github.com/">ligne de commande de GitHub</a> :',
		attest: `gh attestation verify Kalamu_${VERSION}_x64-setup.exe --repo fmadore/Kalamu`,
		older: `Les <a href="${RELEASES}">versions précédentes</a> sont sur GitHub.`
	},

	guide: 'Dans le guide'
});
