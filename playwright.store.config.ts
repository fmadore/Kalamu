// The stores' screenshots, taken from the built app on Windows or on a Mac (`e2e-store/`). Started
// by `npm run screenshots:store`, never on its own: see scripts/store-screenshots.mjs.

import { defineConfig } from '@playwright/test';

export default defineConfig({
	testDir: 'e2e-store',
	workers: 1,
	fullyParallel: false,
	retries: 0,
	timeout: 180_000,
	expect: { timeout: 20_000 },
	use: { actionTimeout: 20_000 },
	reporter: 'list',
	outputDir: 'test-results/store'
});
