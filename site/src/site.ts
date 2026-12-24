// What the site says once: its address, where Kalamu is got, and the version published. Read by
// the configuration as well as the pages, so it imports nothing of Astro's.

import catalog from '../../crates/catalog/catalog.json' with { type: 'json' };
import { KALAMU_DOI } from '../../src/lib/citation.ts';

export const SITE_URL = 'https://kalamu.frederickmadore.com';
export const REPOSITORY = 'https://github.com/fmadore/Kalamu';
export const ISSUES = `${REPOSITORY}/issues`;
export const RELEASES = `${REPOSITORY}/releases`;
export const STORE = 'https://apps.microsoft.com/detail/9MXT5555BZ1H';
export const DOI = KALAMU_DOI!;
export const SUPPORT = 'https://buymeacoffee.com/fmadore';
export const AUTHOR = {
	name: 'Frédérick Madore',
	url: 'https://www.frederickmadore.com/',
	orcid: 'https://orcid.org/0000-0003-0959-2092'
};

/** The version published, as the app's own model list says it (`latest_version`, raised once a
 * release is out): the site never names a version nobody can download yet. */
export const VERSION: string = catalog.latest_version;

/** A file of the published release. */
const file = (name: string): string => `${RELEASES}/download/v${VERSION}/${name}`;

export const DOWNLOADS = {
	windowsX64: file(`Kalamu_${VERSION}_x64-setup.exe`),
	windowsArm64: file(`Kalamu_${VERSION}_arm64-setup.exe`),
	mac: file(`Kalamu_${VERSION}_aarch64.dmg`),
	deb: file(`Kalamu_${VERSION}_amd64.deb`),
	appImage: file(`Kalamu_${VERSION}_amd64.AppImage`),
	checksums: file('SHA256SUMS'),
	samples: file('kalamu-samples.zip')
};
