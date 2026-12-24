import { describe, expect, it } from 'vitest';
import { en } from './i18n/en/index.js';
import { fr } from './i18n/fr/index.js';
import {
	embedsFrom,
	embedUrl,
	playerCommand,
	playerNews,
	refusal,
	splitLinks,
	videoAt
} from './youtube.js';

describe('YouTube links', () => {
	it('splits pasted text into links, once each', () => {
		expect(
			splitLinks(
				' https://youtu.be/a\nhttps://youtu.be/b, https://youtu.be/a\t https://youtu.be/c '
			)
		).toEqual(['https://youtu.be/a', 'https://youtu.be/b', 'https://youtu.be/c']);
		expect(splitLinks('  ')).toEqual([]);
	});

	it('opens a video at the start of a line', () => {
		const url = 'https://www.youtube.com/watch?v=dQw4w9WgXcQ';
		expect(videoAt(url, 70_900)).toBe(`${url}&t=70s`);
		expect(videoAt('https://youtu.be/dQw4w9WgXcQ', 0)).toBe(`${url}&t=0s`);
	});

	it('opens and embeds nothing but a video', () => {
		for (const url of [
			'https://example.org/watch?v=dQw4w9WgXcQ',
			'https://www.youtube.com.example.org/watch?v=dQw4w9WgXcQ',
			'https://www.youtube.com@example.org/watch?v=dQw4w9WgXcQ',
			'http://www.youtube.com/watch?v=dQw4w9WgXcQ',
			'https://www.youtube.com/redirect?q=https://example.org',
			'https://www.youtube.com/watch?v=../../redirect',
			'https://www.youtube.com/watch?v=dQw4w9WgXcQ&q=1',
			'file:///C:/a.exe',
			''
		]) {
			expect(videoAt(url, 0), url).toBeNull();
			expect(embedUrl(url, 'x'), url).toBeNull();
		}
	});

	it('embeds a video from the privacy-enhanced domain and reads the player', () => {
		const url = embedUrl('https://www.youtube.com/watch?v=dQw4w9WgXcQ', 'http://tauri.localhost');
		expect(url).toBe(
			'https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ?enablejsapi=1&rel=0&playsinline=1&origin=http%3A%2F%2Ftauri.localhost'
		);
		expect(
			embedUrl('https://www.youtube.com/watch?v=dQw4w9WgXcQ', 'x', {
				language: 'en',
				startMs: 99_500,
				autoplay: true
			})
		).toContain('&hl=en&start=99&autoplay=1');
		expect(embedUrl('https://www.youtube.com/', 'x')).toBeNull();
		expect(JSON.parse(playerCommand('seekTo', [70, true]))).toMatchObject({
			event: 'command',
			func: 'seekTo',
			args: [70, true]
		});
		expect(
			playerNews('{"event":"infoDelivery","info":{"currentTime":12.5,"playerState":1}}')
		).toEqual({ time: 12.5, playing: true });
		expect(playerNews('{"event":"onError","info":150}')).toEqual({ error: 150 });
		expect(playerNews('{"event":"onReady"}')).toEqual({});
		expect(playerNews('not json')).toBeNull();
	});

	// Windows' WebView2 serves the app over http, which sends YouTube the Referer it requires;
	// macOS's WebKit serves it from tauri://, which sends none, so the player is not offered (#377).
	it('plays inside the app only where the page is served over http or https', () => {
		expect(embedsFrom('http://tauri.localhost')).toBe(true);
		expect(embedsFrom('http://localhost:5173')).toBe(true);
		expect(embedsFrom('https://tauri.localhost')).toBe(true);
		expect(embedsFrom('tauri://localhost')).toBe(false);
		expect(embedsFrom('null')).toBe(false);
		// The address the embed is given is the same either way.
		expect(embedUrl('https://www.youtube.com/watch?v=dQw4w9WgXcQ', 'tauri://localhost')).toBe(
			'https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ?enablejsapi=1&rel=0&playsinline=1&origin=tauri%3A%2F%2Flocalhost'
		);
	});

	it('tells a player refusing this page from a video kept off other sites', () => {
		expect(refusal(152)).toBe('here');
		expect(refusal(153)).toBe('here');
		expect(refusal(101)).toBe('elsewhere');
		expect(refusal(150)).toBe('elsewhere');
		expect(refusal(100)).toBe('elsewhere');
		expect(refusal(5)).toBeNull();
		expect(playerNews('{"event":"onError","info":153}')).toEqual({ error: 153 });
	});

	// What the review's card says for each refusal: on macOS and Linux (tauri://localhost) at
	// once, and for 152 or 153 anywhere, the words blame neither the video's owner nor the
	// network; 101, 150 and 100 keep the owner-or-offline words (#377).
	it('says why a video does not play in words true of each refusal', () => {
		for (const m of [en, fr]) {
			const words = (why: 'here' | 'elsewhere') =>
				why === 'here' ? m.review.videoNotHere : m.review.videoBlocked;
			const notHere = words(embedsFrom('tauri://localhost') ? 'elsewhere' : 'here');
			expect(notHere).toBe(m.review.videoNotHere);
			expect(words(refusal(152)!)).toBe(notHere);
			expect(words(refusal(153)!)).toBe(notHere);
			expect(notHere).not.toMatch(/owner|offline|propriétaire|hors ligne/i);
			expect(notHere).toContain('YouTube');
			for (const error of [101, 150, 100]) {
				expect(words(refusal(error)!)).toBe(m.review.videoBlocked);
			}
			expect(m.review.videoBlocked).toMatch(/owner|propriétaire/);
		}
	});
});
