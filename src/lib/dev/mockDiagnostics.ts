// The pretend back end's diagnostics file (#289): what it would hold, as Rust lists it once cut
// down, and the save, which keeps where it went on `window.__kalamuDiagnosticsSaved` for the
// tests. The save dialog answers with a path when it asks for a zip.

import type { DiagnosticsEntry } from '../bindings/DiagnosticsEntry.js';

declare global {
	interface Window {
		__kalamuDiagnosticsSaved?: string;
	}
}

const SAVED_AT = 'C:\\Users\\me\\Desktop\\kalamu-diagnostics.zip';

const ENTRIES: DiagnosticsEntry[] = [
	{ name: 'README.txt', part: 'readme', bytes: 1_480 },
	{ name: 'about.json', part: 'about', bytes: 1_920 },
	{ name: 'settings.json', part: 'settings', bytes: 610 },
	{ name: 'logs/kalamu.log.2026-11-28', part: 'log', bytes: 48_200 },
	{ name: 'logs/kalamu.log.2026-11-27', part: 'log', bytes: 112_400 },
	{ name: 'panic.log', part: 'panic', bytes: 5_300 }
];

export function diagnosticsCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'diagnostics_contents':
			return ENTRIES;
		case 'save_diagnostics':
			window.__kalamuDiagnosticsSaved = String(a.path);
			return ENTRIES;
		case 'plugin:dialog|save':
			return JSON.stringify(a).includes('.zip') ? SAVED_AT : undefined;
		default:
			return undefined;
	}
}
