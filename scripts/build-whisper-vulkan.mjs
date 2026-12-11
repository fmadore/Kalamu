// Builds Whisper's Vulkan helper (helpers/whisper-vulkan) for one Windows or Linux target and puts
// it where a release build looks for it: src-tauri/binaries/whisper-vulkan-<target>(.exe), the
// sidecar tauri.ffmpeg.windows-<arch>.conf.json declares, or the resource
// tauri.ffmpeg.linux.conf.json ships (docs/decisions/2026-11-08-whisper-graphics-processor.md).
//
//   node scripts/build-whisper-vulkan.mjs x86_64-pc-windows-msvc|aarch64-pc-windows-msvc|x86_64-unknown-linux-gnu
//
// Needs LunarG's Vulkan SDK (VULKAN_SDK set, its bin on PATH for the shader compiler; on Linux
// also the system's Vulkan loader to link, libvulkan-dev on Ubuntu: .github/actions/vulkan-sdk)
// and, on Windows, the same Clang setup as the app's own Whisper build.

import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync } from 'node:fs';
import { join, parse } from 'node:path';

const target = process.argv[2];
const targets = ['x86_64-pc-windows-msvc', 'aarch64-pc-windows-msvc', 'x86_64-unknown-linux-gnu'];
if (!targets.includes(target)) {
	console.error(`Usage: node scripts/build-whisper-vulkan.mjs ${targets.join('|')}`);
	process.exit(1);
}
if (!process.env.VULKAN_SDK) {
	console.error('VULKAN_SDK is not set: install LunarG’s Vulkan SDK first.');
	process.exit(1);
}

// A short target folder: ggml configures its Vulkan shader generator as a nested CMake project
// deep inside Cargo's build folder, and under target/<triple>/release its paths pass Windows'
// 260-character limit (rc.exe then cannot write its files; seen in Live Translation's CI). So a
// folder at the root of the drive, on CI too: under the runner's temporary folder
// (C:\a\_temp\wv) the shader generator's compiler check wrote an object file 261 characters long
// on ARM64 and 260 on x64, and MSVC's cl.exe failed on the first with "C1083: Cannot open compiler
// generated file: ''" (v1.6.0's first release run). C:\wv is 8 characters shorter.
// WHISPER_VULKAN_TARGET_DIR chooses another.
// Linux has no such limit, and the drive's root is not the user's to write: the usual target folder.
const windows = target.includes('windows');
const targetDir =
	process.env.WHISPER_VULKAN_TARGET_DIR ??
	(windows ? join(parse(process.cwd()).root, 'wv') : join(process.cwd(), 'target'));
const exe = windows ? '.exe' : '';

execFileSync(
	'cargo',
	['build', '--release', '--locked', '-p', 'whisper-vulkan', '--target', target],
	{ stdio: 'inherit', env: { ...process.env, CARGO_TARGET_DIR: targetDir } }
);
mkdirSync('src-tauri/binaries', { recursive: true });
copyFileSync(
	join(targetDir, target, 'release', `whisper-vulkan${exe}`),
	`src-tauri/binaries/whisper-vulkan-${target}${exe}`
);
console.log(`src-tauri/binaries/whisper-vulkan-${target}${exe}`);
