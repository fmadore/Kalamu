// Builds kalamu-cli (crates/cli) for one target and puts it where the direct packages look for it
// (docs/decisions/2026-12-15-the-command-line-in-the-app.md):
//
//   Windows  src-tauri/binaries/cli/kalamu-cli.exe        the installer's resource, in a folder
//                                                          of its own (tauri.cli.windows.conf.json)
//   macOS    src-tauri/binaries/kalamu-cli-<target>       a sidecar (tauri.cli.macos.conf.json)
//   Linux    src-tauri/binaries/kalamu-cli-<target>       the .deb's /usr/bin/kalamu-cli
//                                                          (tauri.ffmpeg.linux.conf.json)
//
//   node scripts/build-kalamu-cli.mjs x86_64-pc-windows-msvc|aarch64-pc-windows-msvc|aarch64-apple-darwin|x86_64-unknown-linux-gnu [--debug]
//   (npm run build:kalamu-cli -- <target>)
//
// --debug builds the debug profile, as the packaging dry run's app is. The Microsoft Store's
// package and the Mac App Store's build do not carry it.

import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';

const [target, ...flags] = process.argv.slice(2);
const windowsTargets = ['x86_64-pc-windows-msvc', 'aarch64-pc-windows-msvc'];
const targets = [...windowsTargets, 'aarch64-apple-darwin', 'x86_64-unknown-linux-gnu'];
const unknown = flags.filter((f) => f !== '--debug');
if (!targets.includes(target) || unknown.length > 0) {
	console.error(`Usage: node scripts/build-kalamu-cli.mjs ${targets.join('|')} [--debug]`);
	process.exit(1);
}
const debug = flags.includes('--debug');
const windows = windowsTargets.includes(target);

const targetDir = process.env.CARGO_TARGET_DIR ?? 'target';
execFileSync(
	'cargo',
	['build', ...(debug ? [] : ['--release']), '--locked', '-p', 'kalamu-cli', '--target', target],
	{ stdio: 'inherit', env: { ...process.env, CARGO_TARGET_DIR: resolve(targetDir) } }
);

const built = join(
	targetDir,
	target,
	debug ? 'debug' : 'release',
	`kalamu-cli${windows ? '.exe' : ''}`
);
const placed = windows
	? 'src-tauri/binaries/cli/kalamu-cli.exe'
	: `src-tauri/binaries/kalamu-cli-${target}`;
mkdirSync(dirname(placed), { recursive: true });
copyFileSync(built, placed);
console.log(placed);
