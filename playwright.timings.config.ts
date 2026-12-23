// The built app timed (`e2e-app/*.time.ts`): how long it takes to start, to show its screens
// while a long job runs, and to turn a long document's pages. By hand, on the computer whose
// figures are wanted; nothing passes or fails on a time. See docs/development.md#the-app-timed.
//
//   npm run build
//   cargo build -p kalamu --features custom-protocol,test-overrides
//   npm run time:app

import { defineConfig } from '@playwright/test';

export default defineConfig({
	testDir: 'e2e-app',
	testMatch: '*.time.ts',
	workers: 1,
	retries: 0,
	timeout: 900_000,
	reporter: 'list',
	outputDir: 'test-results/timings'
});
