import { afterEach, describe, expect, it } from 'vitest';

import type { SecondPlaceCheck } from './bindings/SecondPlaceCheck.js';
import { messages, setLocale } from './i18n/index.js';
import { askText, bringInRefusal, chosenText, refusalText, statusText } from './secondPlace.js';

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
		const skipped = statusText({ kind: 'skipped', needed: 10, free: 5 }, size);
		expect(skipped).toContain('5 B free');
		expect(skipped).toContain('1 GB free beyond the copy (10 B)');
		expect(statusText({ kind: 'kept_here', projects: ['Interviews'] }, size)).toContain(
			'the project “Interviews” is kept'
		);
	});
});

describe('the toast once a folder is chosen', () => {
	it('says a copy is kept there only when one went there (#381)', () => {
		setLocale('en');
		const s = messages().secondPlace;
		expect(chosenText({ kind: 'sent' }, size)).toEqual({ text: s.done, error: false });
		expect(chosenText({ kind: 'already_there' }, size)).toEqual({ text: s.done, error: false });

		const skipped = chosenText({ kind: 'skipped', needed: 360_000, free: 52_000_000 }, size);
		expect(skipped.error).toBe(true);
		expect(skipped.text).not.toContain(s.done);
		expect(skipped.text).toContain('from now on');
		expect(skipped.text).toContain('1 GB free');
		expect(skipped.text).toContain('52000000 B free');

		expect(chosenText({ kind: 'unreachable', detail: 'gone' }, size).text).toContain(s.unreachable);
		expect(chosenText({ kind: 'failed', detail: 'denied' }, size).error).toBe(true);
		// The copy went there, an earlier one is still to remove: never said as no copy.
		const left = chosenText({ kind: 'earlier_left', detail: 'held' }, size);
		expect(left).toEqual({ text: `${s.done} ${s.earlierLeft}`, error: false });
		expect(left.text).not.toContain(s.failed);
		expect(statusText({ kind: 'earlier_left', detail: 'held' }, size)).toBe(s.earlierLeft);
		const none = chosenText({ kind: 'no_copy' }, size);
		expect(none).toEqual({ text: s.chosenNoCopy(s.noneYet), error: false });
		expect(chosenText(null, size).text).not.toBe(s.done);
	});

	it('is said in French too', () => {
		setLocale('fr');
		const text = chosenText({ kind: 'skipped', needed: 10, free: 5 }, size).text;
		expect(text).toContain('ses copies dans ce dossier');
		expect(text).toContain('1 Go libre');
		expect(text).not.toContain(messages().secondPlace.done);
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
