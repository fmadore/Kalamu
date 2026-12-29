// What the specs share: opening the dev server's sample data (`?mock`) on a screen, a command
// that fails or waits, files dropped on the window, the keys that differ where the page runs as on
// a Mac, and a phrase selected in the text shown. A spec
// that waits for more once its screen is open keeps a function of its own around these.

import { expect, type Locator, type Page } from '@playwright/test';

/** Opens the sample data with `query`, what follows `?mock&` in the address (`view=review`,
 * `research&view=prompts`), and waits for it to be read; gives the work area. */
export async function openMock(page: Page, query = ''): Promise<Locator> {
	await page.goto(query ? `/?mock&${query}` : '/?mock');
	await page.waitForLoadState('networkidle');
	return page.getByRole('main');
}

/** Opens the sample data on `view` (`src/lib/dev/mock.ts` lists them), with what `extra` adds
 * to the address (`&kept`); gives the work area. */
export function openView(page: Page, view: string, extra = ''): Promise<Locator> {
	return openMock(page, `view=${view}${extra}`);
}

/** Makes a command fail, or wait, until the function given back is called. */
export async function heldBack(page: Page, cmd: string, how: 'fails' | 'waits') {
	await page.evaluate(
		({ cmd, how }) => {
			const w = window as unknown as {
				__TAURI_INTERNALS__: { invoke: (cmd: string, args?: unknown) => Promise<unknown> };
				__letGo: () => void;
				__held: number;
			};
			w.__held = 0;
			const { invoke } = w.__TAURI_INTERNALS__;
			let held = true;
			let release: () => void;
			const released = new Promise<void>((resolve) => (release = resolve));
			w.__letGo = () => {
				held = false;
				release();
			};
			w.__TAURI_INTERNALS__.invoke = async (name, args) => {
				if (name === cmd && held && how === 'fails') throw { id: 'job.database', detail: 'disk' };
				const answer = await invoke(name, args);
				if (name === cmd && held) {
					w.__held++;
					await released;
				}
				return answer;
			};
		},
		{ cmd, how }
	);
	return () => page.evaluate(() => (window as unknown as { __letGo: () => void }).__letGo());
}

/** Drops files on the window, as the app's own webview would say it was. */
export function dropFiles(page: Page, paths: string[]): Promise<void> {
	return page.evaluate(async (paths) => {
		const { __TAURI_INTERNALS__: tauri } = window as unknown as {
			__TAURI_INTERNALS__: { invoke: (cmd: string, args?: unknown) => Promise<unknown> };
		};
		await tauri.invoke('plugin:event|emit', {
			event: 'tauri://drag-drop',
			payload: { paths, position: { x: 0, y: 0 } }
		});
	}, paths);
}

/** Whether the page runs as on a Mac (src/lib/platform.ts reads the user agent, which
 * Playwright's Safari gives as a Mac's on every system). There WebKit's Tab stops at fields
 * only unless the system's keyboard navigation is on, and Option+Tab at every control. */
export function onMac(page: Page): Promise<boolean> {
	return page.evaluate(() => /Macintosh|Mac OS X/.test(navigator.userAgent));
}

/** The key the window's shortcuts go with where the page runs: ⌘ as on a Mac, Ctrl elsewhere. */
export async function primary(page: Page): Promise<'Meta' | 'Control'> {
	return (await onMac(page)) ? 'Meta' : 'Control';
}

/** Presses `key` until `target` has the focus, failing after `most`. */
export async function pressTo(page: Page, target: Locator, key: string, most = 60): Promise<void> {
	for (let i = 0; i < most; i++) {
		if (await target.evaluate((el) => el === document.activeElement)) return;
		await page.keyboard.press(key);
	}
	await expect(target).toBeFocused();
}

/** Presses Tab until `target` has the focus, failing after `most`. */
export function tabTo(page: Page, target: Locator, most = 60): Promise<void> {
	return pressTo(page, target, 'Tab', most);
}

/** Selects `phrase` in the text shown, across the marks that may cut it, as a pointer would. */
export async function selectPhrase(page: Page, phrase: string): Promise<void> {
	await page.evaluate((phrase) => {
		const root = document.querySelector('.text.numbered');
		if (!root) throw new Error('no text');
		for (const line of root.querySelectorAll('.line .t')) {
			const walker = document.createTreeWalker(line, NodeFilter.SHOW_TEXT);
			const nodes: Text[] = [];
			let all = '';
			for (let n = walker.nextNode(); n; n = walker.nextNode()) {
				nodes.push(n as Text);
				all += n.textContent ?? '';
			}
			const at = all.indexOf(phrase);
			if (at < 0) continue;
			const place = (offset: number): [Text, number] => {
				let seen = 0;
				for (const node of nodes) {
					const length = node.textContent?.length ?? 0;
					if (offset <= seen + length) return [node, offset - seen];
					seen += length;
				}
				const last = nodes[nodes.length - 1];
				return [last, last.textContent?.length ?? 0];
			};
			line.scrollIntoView({ block: 'center' });
			const range = document.createRange();
			range.setStart(...place(at));
			range.setEnd(...place(at + phrase.length));
			const chosen = getSelection();
			chosen?.removeAllRanges();
			chosen?.addRange(range);
			return;
		}
		throw new Error(`not found: ${phrase}`);
	}, phrase);
}
