import { afterEach, describe, expect, it } from 'vitest';

import type { SecondPlaceCheck } from './bindings/SecondPlaceCheck.js';
import { messages, setLocale } from './i18n/index.js';
import { askText, bringInRefusal, refusalText, statusText } from './secondPlace.js';

const size = (bytes: number) => `${bytes} B`;

function check(over: Partial<SecondPlaceCheck> = {}): SecondPlaceCheck {
	return {
		folder: 'C:\\Users\\you\\OneDrive\\Kalamu safety copies',
		synced: { kind: 'service', name: 'OneDrive' },
		refusal: null,
		kept_here: [],
		...over
	};
}

afterEach(() => setLocale('en'));

describe('the question before a folder is used', () => {
	it('names the folder, the service that syncs it, and what a copy holds', () => {
		setLocale('en');
		const text = askText(check());
		expect(text).toContain('Kalamu safety copies');
		expect(text).toContain('OneDrive syncs this folder');
		expect(text).toContain('your projects and your dictionary');
	});

	it('says when it cannot tell, and when a service may sync it', () => {
		setLocale('en');
		expect(askText(check({ synced: { kind: 'unknown' } }))).toContain('lost with the computer');
		expect(askText(check({ synced: { kind: 'maybe', name: 'iCloud Drive' } }))).toContain(
			'iCloud Drive may sync this folder'
		);
		expect(askText(check({ synced: { kind: 'unnamed' } }))).toContain('A cloud service syncs');
	});

	it('is asked in French too', () => {
		setLocale('fr');
		expect(askText(check())).toContain('OneDrive synchronise ce dossier');
	});
});

describe('a folder refused', () => {
	it('says why, and names the projects kept on this computer', () => {
		setLocale('en');
		expect(refusalText(check())).toBeNull();
		expect(refusalText(check({ refusal: { kind: 'inside_data' } }))).toContain(
			'inside Kalamu’s data folder'
		);
		const kept = refusalText(check({ kept_here: ['Interviews', 'Letters'] }));
		expect(kept).toContain('The projects “Interviews” and “Letters” are kept');
		setLocale('fr');
		// French quotes hold narrow spaces that do not break.
		expect(refusalText(check({ kept_here: ['Entretiens'] }))).toMatch(
			/^Le projet «\s?Entretiens\s?» est gardé/u
		);
	});
});

describe('what became of the copy sent', () => {
	it('is said only when no copy went there', () => {
		setLocale('en');
		expect(statusText(null, size)).toBeNull();
		expect(statusText({ kind: 'sent' }, size)).toBeNull();
		expect(statusText({ kind: 'already_there' }, size)).toBeNull();
		expect(statusText({ kind: 'unreachable', detail: 'gone' }, size)).toBe(
			messages().secondPlace.unreachable
		);
		expect(statusText({ kind: 'skipped', needed: 10, free: 5 }, size)).toContain('5 B free');
		expect(statusText({ kind: 'kept_here', projects: ['Interviews'] }, size)).toContain(
			'the project “Interviews” is kept'
		);
	});
});

describe('a copy brought in', () => {
	it('is refused in plain words, or ready', () => {
		setLocale('en');
		expect(
			bringInRefusal(
				{
					kind: 'ready',
					copy: { name: 'n', kind: 'brought_in', made: 0, bytes: 1, path: 'p' }
				},
				size
			)
		).toBeNull();
		expect(bringInRefusal({ kind: 'newer' }, size)).toContain('newer version');
		expect(bringInRefusal({ kind: 'damaged', detail: 'malformed' }, size)).toContain(
			'finished syncing'
		);
		expect(bringInRefusal({ kind: 'too_little_room', needed: 3, free: 2 }, size)).toContain('3 B');
	});
});
