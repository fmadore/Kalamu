import { STORE } from '../../site.ts';

export const systems = {
	windows: {
		name: 'Windows',
		needs: 'Windows 11, on Intel, AMD or Snapdragon',
		button: 'Microsoft Store',
		href: STORE,
		terminal: 'winget install 9MXT5555BZ1H -s msstore'
	},
	mac: {
		name: 'macOS',
		needs: 'macOS 14 or later, on Apple silicon',
		button: 'Disk image (.dmg)',
		terminal: 'brew install --cask fmadore/tap/kalamu'
	},
	linux: {
		name: 'Linux',
		needs: 'x86-64: Ubuntu 24.04, Debian 13 or later',
		button: 'Package (.deb)',
		or: 'AppImage',
		others: 'for other recent distributions'
	},
	terminal: 'From a terminal'
};
