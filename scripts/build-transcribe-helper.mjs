// Builds the Cohere Transcribe 2 and GigaAM helper (helpers/transcribe-helper) for one target and puts it
// where a release build looks for it: src-tauri/binaries/transcribe-helper-<target>(.exe), the
// sidecar tauri.ffmpeg*.conf.json declares (docs/decisions/2026-12-14-cohere-transcribe-2.md).
//
//   node scripts/build-transcribe-helper.mjs x86_64-pc-windows-msvc|aarch64-pc-windows-msvc|aarch64-apple-darwin|x86_64-unknown-linux-gnu
//
// Needs CMake and a C++ compiler, as the app's own Whisper build does; no GPU SDK. The portable
// instruction-set flags come from TRANSCRIBE_CMAKE_ARGS in .cargo/config.toml.

import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync } from 'node:fs';
import { join, resolve } from 'node:path';

const target = process.argv[2];
const windowsTargets = ['x86_64-pc-windows-msvc', 'aarch64-pc-windows-msvc'];
const targets = [...windowsTargets, 'aarch64-apple-darwin', 'x86_64-unknown-linux-gnu'];
if (!targets.includes(target)) {
	console.error(`Usage: node scripts/build-transcribe-helper.mjs ${targets.join('|')}`);
	process.exit(1);
}

// transcribe-cpp-sys builds through a short junction of its own on Windows, so the workspace's
// usual target folder works everywhere. TRANSCRIBE_HELPER_TARGET_DIR chooses another.
const targetDir = process.env.TRANSCRIBE_HELPER_TARGET_DIR ?? 'target';
const exe = windowsTargets.includes(target) ? '.exe' : '';

execFileSync(
	'cargo',
	['build', '--release', '--locked', '-p', 'transcribe-helper', '--target', target],
	{ stdio: 'inherit', env: { ...process.env, CARGO_TARGET_DIR: resolve(targetDir) } }
);
mkdirSync('src-tauri/binaries', { recursive: true });
const sidecar = `src-tauri/binaries/transcribe-helper-${target}${exe}`;
copyFileSync(join(targetDir, target, 'release', `transcribe-helper${exe}`), sidecar);
console.log(sidecar);
