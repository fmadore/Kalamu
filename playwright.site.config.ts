// The website as it is published (`site/dist`), in Chromium: what `site/scripts/check.ts` cannot
// read in the files. Build it first. See docs/development.md.
//
//   npm --prefix site run build
//   npm run test:site

import { defineConfig, devices } from '@playwright/test';

// KALAMU_SITE_PORT serves another port, so checkouts side by side do not test each other's site.
const port = Number(process.env.KALAMU_SITE_PORT ?? 4321);

export default defineConfig({
	testDir: 'e2e-site',
	fullyParallel: true,
	forbidOnly: !!process.env.CI,
	retries: process.env.CI ? 1 : 0,
	reporter: process.env.CI ? [['github'], ['list']] : 'list',
	use: { ...devices['Desktop Chrome'], baseURL: `http://localhost:${port}` },
	outputDir: 'test-results/site',
	webServer: {
		// In the foreground even when an agent runs it: Astro would otherwise leave it running.
		command: `npm run preview -- --port ${port} --ignore-lock`,
		cwd: 'site',
		url: `http://localhost:${port}`,
		reuseExistingServer: !process.env.CI
	}
});
