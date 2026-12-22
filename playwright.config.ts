// The interface against the dev server's sample data (`?mock`), in the two engines it runs in:
// WebKit, the engine of macOS's webview, which CI runs on a Mac (`npm run test:webkit`) since the
// maintainers build on Windows; and Chromium, the engine of Windows' WebView2
// (`npm run test:chromium`). See docs/development.md.

import { defineConfig, devices } from '@playwright/test';

// KALAMU_E2E_PORT serves another port, so checkouts side by side do not test each other's server.
const port = Number(process.env.KALAMU_E2E_PORT ?? 5173);

// On CI, and here with KALAMU_E2E_BUILT=1, the tests open a built copy of the interface: the dev
// server sends each page as several hundred files, about half of the suite's time. It is built
// as the dev server runs (NODE_ENV=development), so the sample data is in it, and it goes to
// .svelte-kit/e2e, never where the app is packaged from. Otherwise the dev server, which shows
// an edit at once.
const built = !!process.env.CI || !!process.env.KALAMU_E2E_BUILT;

export default defineConfig({
	testDir: 'e2e',
	globalSetup: built ? undefined : './e2e/warm-up.ts',
	// Each test opens a page of its own, so those of one file run side by side too: without it
	// the longest file (`text-size.spec.ts`, each screen checked by axe) holds one worker for
	// minutes while the others have nothing left to run.
	fullyParallel: true,
	forbidOnly: !!process.env.CI,
	retries: process.env.CI ? 1 : 0,
	reporter: process.env.CI ? [['github'], ['list']] : 'list',
	// English whatever the machine's language: the specs find elements by their English names.
	use: { baseURL: `http://localhost:${port}`, locale: 'en-US' },
	projects: [
		{ name: 'webkit', use: { ...devices['Desktop Safari'] } },
		{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }
	],
	webServer: {
		command: built
			? `npx vite build --mode development && npx vite preview --port ${port} --strictPort`
			: `npm run dev -- --port ${port} --strictPort`,
		env: built ? { NODE_ENV: 'development', KALAMU_E2E_BUILD: '1' } : {},
		timeout: 180_000,
		url: `http://localhost:${port}`,
		reuseExistingServer: !process.env.CI
	}
});
