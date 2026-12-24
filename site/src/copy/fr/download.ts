import { STORE } from '../../site.ts';
import type { systems as en } from '../en/download.ts';

export const systems: typeof en = {
	windows: {
		name: 'Windows',
		needs: 'Windows 11, sur Intel, AMD ou Snapdragon',
		button: 'Microsoft Store',
		href: STORE,
		terminal: 'winget install 9MXT5555BZ1H -s msstore'
	},
	mac: {
		name: 'macOS',
		needs: 'macOS 14 ou plus récent, sur puce Apple',
		button: 'Image disque (.dmg)',
		terminal: 'brew install --cask fmadore/tap/kalamu'
	},
	linux: {
		name: 'Linux',
		needs: 'x86-64 : Ubuntu 24.04, Debian 13 ou plus récent',
		button: 'Paquet (.deb)',
		or: 'AppImage',
		others: 'pour les autres distributions récentes'
	},
	terminal: 'Depuis un terminal'
};
