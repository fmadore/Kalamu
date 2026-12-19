// Puts the bundled llama.cpp programs, which run the offline OCR and language models, where
// `tauri build` expects them with the bundling configuration (src-tauri/tauri.ffmpeg.conf.json,
// tauri.ffmpeg.windows-<arch>.conf.json on Windows, tauri.ffmpeg.linux.conf.json on Linux):
// src-tauri/binaries/llama-mtmd-cli-<target> and llama-completion-<target> (with `.exe` on
// Windows), on Windows and Linux also llama-mtmd-cli-vulkan-<target>,
// llama-completion-vulkan-<target> and llama-server-vulkan-<target>, which use the graphics
// processor, and on Windows ARM64 llama-mtmd-cli-opencl-<target>.exe, for Snapdragon's
// Adreno, plus their licences. The processor build also brings llama-embedding-<target>, which
// runs the offline search by meaning's model, and llama-server-<target>, llama.cpp's server, which
// runs the offline language, decision and multimodal embedding models on this computer. Downloads only the
// archives pinned in scripts/llama.json and checks their SHA-256 first.
//
//   node scripts/fetch-llama.mjs [target-triple]    (default: this machine's system and architecture)

import { createHash } from 'node:crypto';
import {
	chmodSync,
	copyFileSync,
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { hostTarget, unzip } from './host.mjs';
import { releaseAsset } from './release-asset.mjs';

const pin = JSON.parse(readFileSync('scripts/llama.json', 'utf8'));
const target = process.argv[2] ?? hostTarget();
const windows = target.includes('windows');
const exe = windows ? '.exe' : '';

// The processor build everywhere; the Vulkan build on Windows and Linux (a Mac's build already
// uses the graphics processor through Metal); the OpenCL build on Windows ARM64 only.
// `text`: the build's text program, for the language models; the OpenCL build has none.
// `embedding`: the embedding program, for the search by meaning; the processor build's only.
// `server`: llama.cpp's server, for offline language, decision and multimodal embedding models;
// the processor and Vulkan builds carry it (OpenCL has none).
const builds = [
	{
		archive: 'llama',
		program: 'llama-mtmd-cli',
		text: 'llama-completion',
		embedding: 'llama-embedding',
		server: 'llama-server',
		pins: pin.archives,
		build: ''
	}
];
if (windows || target.includes('linux')) {
	builds.push({
		archive: 'llama-vulkan',
		program: 'llama-mtmd-cli-vulkan',
		text: 'llama-completion-vulkan',
		server: 'llama-server-vulkan',
		pins: pin.vulkan ?? {},
		build: '-vulkan'
	});
}
if (target === 'aarch64-pc-windows-msvc') {
	builds.push({
		archive: 'llama-opencl',
		program: 'llama-mtmd-cli-opencl',
		pins: pin.opencl ?? {},
		build: '-opencl'
	});
}

mkdirSync('src-tauri/binaries/licenses', { recursive: true });
for (const { archive, program, text, embedding, server, pins, build } of builds) {
	const expected = pins[target]?.sha256;
	if (!expected) {
		console.error(
			`No pinned ${archive} archive for ${target} yet: run the llama.cpp workflow and fill scripts/llama.json.`
		);
		process.exit(1);
	}
	const name = `${archive}-${pin.version}-${target}.zip`;
	const bytes = await releaseAsset(pin.release, name);
	const actual = createHash('sha256').update(bytes).digest('hex');
	if (actual !== expected) throw new Error(`${name}: SHA-256 ${actual}, expected ${expected}`);

	const work = mkdtempSync(join(tmpdir(), 'kalamu-llama-'));
	const programs = [program, text, embedding, server].filter(Boolean);
	try {
		writeFileSync(join(work, name), bytes);
		unzip(join(work, name), work);

		for (const name of programs) {
			if (!existsSync(join(work, `${name}${exe}`))) {
				throw new Error(
					`${archive}-${pin.version}-${target}.zip has no ${name}: run the llama.cpp workflow again and pin its archives.`
				);
			}
			const installed = `src-tauri/binaries/${name}-${target}${exe}`;
			copyFileSync(join(work, `${name}${exe}`), installed);
			chmodSync(installed, 0o755);
		}
		copyFileSync(
			join(work, 'licenses', 'llama.cpp-MIT.txt'),
			'src-tauri/binaries/licenses/llama.cpp-MIT.txt'
		);
		copyFileSync(
			join(work, 'BUILD.txt'),
			`src-tauri/binaries/licenses/llama.cpp${build}-BUILD.txt`
		);
		// What llama.cpp compiles in from its vendor folder (since 1.2.0's archives), the headers
		// compiled into the graphics-processor builds, and the Vulkan build's Shaderc, glslang and
		// SPIRV-Tools, linked in.
		for (const licence of [
			'llama.cpp-vendored.txt',
			'Vulkan-Headers-MIT.txt',
			'OpenCL-Headers-Apache-2.0.txt',
			'Shaderc-glslang-SPIRV.txt'
		]) {
			const path = join(work, 'licenses', licence);
			if (existsSync(path)) copyFileSync(path, `src-tauri/binaries/licenses/${licence}`);
		}
	} finally {
		rmSync(work, { recursive: true, force: true });
	}
	console.log(
		`${programs.join(', ')} (llama.cpp ${pin.version}) for ${target} installed in src-tauri/binaries.`
	);
}
