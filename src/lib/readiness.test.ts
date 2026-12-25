import { afterEach, describe, expect, it } from 'vitest';
import type { OfflineStatus } from './bindings/OfflineStatus.js';
import { hasKey, readyToWork } from './readiness.js';
import { app } from './state.svelte.js';

const offline = (can_work: boolean) => ({ can_work }) as unknown as OfflineStatus;

describe('whether Kalamu can work yet', () => {
	afterEach(() => {
		app.keys = [];
		app.offline = null;
	});

	it('an engine on this computer needs no key, and is not taken for one', () => {
		app.keys = [
			{ provider: 'gemini', saved: false, local: false },
			{ provider: 'tesseract', saved: true, local: true }
		];
		app.offline = offline(false);
		expect(hasKey('tesseract')).toBe(true);
		expect(readyToWork()).toBe(false);

		// Something downloaded for it, or a key saved elsewhere: Kalamu can work.
		app.offline = offline(true);
		expect(readyToWork()).toBe(true);
		app.offline = offline(false);
		app.keys = [{ provider: 'gemini', saved: true, local: false }];
		expect(readyToWork()).toBe(true);
	});
});
