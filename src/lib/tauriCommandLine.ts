// The bridge's commands for Settings › General › Command line: where `kalamu-cli` is in this
// copy, and its folder put on the PATH (Windows) or a link made to it (macOS), and undone
// (docs/decisions/2026-12-15-the-command-line-in-the-app.md). Spread into `api` in `tauri.ts`,
// which callers import.

import type { CommandLine } from './bindings/CommandLine.js';
import { invoke } from './tauriCore.js';

export const commandLineApi = {
	/** The command line in this copy, and whether a terminal reaches it by name. */
	commandLine: () => invoke<CommandLine>('command_line'),
	/** Makes it reachable by name; `prompt` is what macOS's password dialog says. */
	putCommandLineOnPath: (prompt: string) =>
		invoke<CommandLine>('put_command_line_on_path', { prompt }),
	/** Undoes it: the folder taken off the PATH, or the link removed. */
	takeCommandLineOffPath: (prompt: string) =>
		invoke<CommandLine>('take_command_line_off_path', { prompt })
};
