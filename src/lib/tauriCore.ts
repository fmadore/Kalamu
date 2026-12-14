// What every part of the bridge stands on: whether this is the desktop app, a command invoked,
// and an event listened to, each failing gracefully outside it (a plain `npm run dev` in a
// browser). `tauri.ts` re-exports what callers use.

import type { AppError } from './bindings/AppError.js';

export const isTauri = (): boolean =>
	typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export type Unlisten = () => void;

export async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
	if (!isTauri()) {
		throw { id: 'app.notDesktop', detail: cmd } satisfies AppError;
	}
	const { invoke } = await import('@tauri-apps/api/core');
	return invoke<T>(cmd, args);
}

export async function listen<T>(event: string, handler: (payload: T) => void): Promise<Unlisten> {
	if (!isTauri()) return () => {};
	const { listen } = await import('@tauri-apps/api/event');
	return listen<T>(event, (e) => handler(e.payload));
}
