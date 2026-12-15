// Settings › General › Command line in the browser preview: the installer's copy, its folder not
// yet on the PATH. `?cli=added`: on the PATH; `=password`: a Mac whose /usr/local/bin asks for an
// administrator; `=elsewhere`: a link to a moved copy; `=taken`: the name is another program's;
// `=deb`: on the PATH by the package; `=manual`: a build from the source code; `=store`,
// `=appimage`, `=development`: a copy without it.

import type { CommandLine } from '#lib/bindings/CommandLine.js';

const PROGRAM = 'C:\\Users\\you\\AppData\\Local\\Kalamu\\cli\\kalamu-cli.exe';
const FOLDER = 'C:\\Users\\you\\AppData\\Local\\Kalamu\\cli';
let added: boolean | null = null;

function mode(): string | null {
	return new URLSearchParams(location.search).get('cli');
}

function state(): CommandLine {
	const m = mode() ?? '';
	switch (m) {
		case 'store':
		case 'development':
			return { kind: 'absent', why: m };
		case 'appimage':
			return { kind: 'absent', why: 'app_image' };
		case 'deb':
			return { kind: 'here', program: '/usr/bin/kalamu-cli', reach: { kind: 'on_path' } };
		case 'manual':
			return {
				kind: 'here',
				program: '/home/you/Kalamu/target/release/kalamu-cli',
				reach: { kind: 'manual' }
			};
		case 'taken':
			return {
				kind: 'here',
				program: '/Applications/Kalamu.app/Contents/MacOS/kalamu-cli',
				reach: { kind: 'taken', at: '/usr/local/bin/kalamu-cli' }
			};
		case 'elsewhere':
		case 'password': {
			const at = '/usr/local/bin/kalamu-cli';
			const program = '/Applications/Kalamu.app/Contents/MacOS/kalamu-cli';
			if (added ?? false)
				return { kind: 'here', program, reach: { kind: 'added', at, password: true } };
			return {
				kind: 'here',
				program,
				reach: {
					kind: m === 'elsewhere' && added === null ? 'elsewhere' : 'addable',
					at,
					password: true
				}
			};
		}
	}
	const on = added ?? m === 'added';
	return {
		kind: 'here',
		program: PROGRAM,
		reach: on
			? { kind: 'added', at: FOLDER, password: false }
			: { kind: 'addable', at: FOLDER, password: false }
	};
}

export function commandLineCommand(cmd: string): unknown {
	switch (cmd) {
		case 'command_line':
			return state();
		case 'put_command_line_on_path':
			added = true;
			return state();
		case 'take_command_line_off_path':
			added = false;
			return state();
		default:
			return undefined;
	}
}
