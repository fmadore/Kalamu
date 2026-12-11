// What the fetch scripts need to know of the machine they run on: its target triple, as Rust
// names it, and how to open a zip archive there.

import { execFileSync } from 'node:child_process';
import { join } from 'node:path';

/** This machine's system and architecture as a Rust target triple. */
export function hostTarget() {
	const arch = process.arch === 'arm64' ? 'aarch64' : 'x86_64';
	if (process.platform === 'darwin') return `${arch}-apple-darwin`;
	if (process.platform === 'linux') return `${arch}-unknown-linux-gnu`;
	return `${arch}-pc-windows-msvc`;
}

/** Unpacks the zip archive `archive` into `folder`: with bsdtar, which Windows 10 and later and
 *  macOS ship, named by its full path on Windows (from Git Bash, `tar` is GNU tar, which reads
 *  `C:` as a remote host); with `unzip` on Linux, whose GNU tar reads no zip. */
export function unzip(archive, folder) {
	if (process.platform === 'linux') {
		execFileSync('unzip', ['-q', '-o', archive, '-d', folder]);
	} else if (process.platform === 'win32') {
		const tar = join(process.env.SystemRoot ?? 'C:\\Windows', 'System32', 'tar.exe');
		execFileSync(tar, ['-xf', archive, '-C', folder]);
	} else {
		execFileSync('tar', ['-xf', archive, '-C', folder]);
	}
}
