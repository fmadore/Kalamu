import { appWords } from '../../i18n.ts';
import { chapter } from '../../paths.ts';
import { DOWNLOADS, RELEASES, STORE, VERSION } from '../../site.ts';

const guide = (slug: string, anchor?: string) => chapter(slug, 'en', anchor);
const { task } = appWords('en');

export const systems = {
	windows: {
		name: 'Windows',
		needs: 'Windows 11, on Intel, AMD or Snapdragon',
		button: 'Microsoft Store',
		href: STORE,
		terminal: 'winget install 9MXT5555BZ1H -s msstore',
		note: 'Signed, and kept up to date by the Store.',
		without: 'Without the Store',
		intel: 'Installer for Intel and AMD',
		snapdragon: 'Installer for Snapdragon',
		unsigned:
			'These two are not signed yet. <a href="#check">Check the file</a>. When Windows then warns you, choose <b>More info</b> and <b>Run anyway</b>.'
	},
	mac: {
		name: 'macOS',
		needs: 'macOS 14 or later, on Apple silicon',
		button: 'Disk image (.dmg)',
		terminal: 'brew install --cask fmadore/tap/kalamu',
		note: 'Signed, and checked by Apple. Open it and drag Kalamu to Applications.',
		homebrew:
			'<a href="https://brew.sh">Homebrew</a> also installs the command line, and <code>brew upgrade</code> follows each version.',
		intel: 'Kalamu does not run on a Mac with an Intel processor.'
	},
	linux: {
		name: 'Linux',
		needs: 'x86-64: Ubuntu 24.04, Debian 13 or later',
		button: 'Package (.deb)',
		or: 'AppImage',
		others: 'for other recent distributions',
		note: 'Open it in your software centre. Systems built on Ubuntu or Debian take it too.',
		without: 'Another distribution',
		appImage:
			'For Fedora 41 and others as recent, with a C library (glibc) of version 2.39 or later. Make the file executable, then open it.'
	},
	terminal: 'From a terminal'
};

export const download = {
	heading: 'Download Kalamu for Windows, macOS or Linux',
	lede: 'Free, with every feature and without an account. Take the copy made for your system, then choose who does the reading.',
	version: (number: string) => `Version ${number}`,
	news: 'What is new in it',
	systems: 'Your system',

	reading: {
		heading: 'Then choose who does the reading',
		lede: 'Kalamu opens on this choice the first time. You can have several, and take one or the other for each job.',
		points: [
			[
				'A model on your computer',
				`Downloaded from inside Kalamu: 4 MB for French in Tesseract, 574 MB for Whisper Large v3 Turbo, 1.1 GB for LightOnOCR-3 1B. Nothing is sent and nothing is paid. <a href="${guide('offline')}">What runs offline</a>`
			],
			[
				'An online provider',
				`Open an account with Google, OpenAI, Anthropic or Mistral, and give Kalamu the key it creates. You pay the provider for what you use, often a few cents for a first job. <a href="${guide('install', 'add-an-api-key')}">Adding a key</a>`
			],
			[
				'A server you have access to',
				`Ollama on your computer or in your office, or the models your university runs for its members. <a href="${guide('other-servers')}">Adding a server</a>`
			]
		]
	},

	samples: {
		heading: 'Something to try it on',
		lede: 'A few files, free to use, to see what Kalamu does before you give it your own sources.',
		button: 'Sample files (.zip)',
		columns: ['File', 'What it is', 'What to try'],
		noKey: 'Without a key',
		rows: [
			[
				'interview.wav',
				'Twenty seconds of English, read aloud',
				`${task.audio_transcription}, with Whisper Base (about 60 MB)`,
				true
			],
			[
				'interview-two-speakers.wav',
				'An invented interview in French, with two voices',
				`${task.audio_transcription}, with Speaker labelling (33 MB)`,
				true
			],
			[
				'bulletin-page.jpg',
				'An invented newspaper page, printed in French',
				`${task.text_extraction}, with Tesseract and its French (4 MB)`,
				true
			],
			[
				'dodington-1755.jpg',
				'A French report on a shipwreck, handwritten in 1755',
				`${task.text_extraction}, with an online model`,
				false
			],
			[
				'daily-nebraskan-1911.pdf',
				'A front page of 1911 with the poor OCR of its library',
				task.text_correction,
				false
			],
			[
				'daily-nebraskan-1911-issue.pdf',
				'A whole issue of the same newspaper, scans only',
				task.contents,
				false
			],
			['bulletin.txt', 'The text of the invented page', task.analysis, false],
			[
				'cited-article.pdf',
				'An invented article of four pages, with its bibliography',
				task.references,
				false
			],
			[
				'cited-scan.jpg',
				'The scan of a page of numbered references, in French',
				task.references,
				false
			]
		] as [file: string, what: string, todo: string, noKey: boolean][],
		rights: `The letter comes from the Bibliothèque nationale de France and the newspaper from the Library of Congress; both are in the public domain. The others were made for Kalamu (CC0).`
	},

	check: {
		heading: 'New versions, and checking a file',
		updates:
			'The Microsoft Store updates Kalamu by itself. The other copies say when a version is available, at the foot of the sidebar and under <b>Settings › About</b>. Install it over the one you have: your jobs, corrections, settings and keys stay.',
		how: `Each version comes with <a href="${DOWNLOADS.checksums}">SHA256SUMS</a>, the list of its files’ fingerprints. Put it beside the file you downloaded, open a terminal in that folder, and run:`,
		commands: [
			['Windows', `Get-FileHash .\\Kalamu_${VERSION}_x64-setup.exe`],
			['macOS', 'shasum -a 256 -c SHA256SUMS --ignore-missing'],
			['Linux', 'sha256sum -c SHA256SUMS --ignore-missing']
		],
		compare:
			'Windows prints the fingerprint, to compare with the file’s line in the list. The two others answer <code>OK</code>.',
		built:
			'Every file also carries a statement, signed through GitHub, that it was built from Kalamu’s public source code. With the <a href="https://cli.github.com/">GitHub command line</a>:',
		attest: `gh attestation verify Kalamu_${VERSION}_x64-setup.exe --repo fmadore/Kalamu`,
		older: `<a href="${RELEASES}">Earlier versions</a> are on GitHub.`
	},

	guide: 'In the guide'
};
