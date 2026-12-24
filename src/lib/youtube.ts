// YouTube videos transcribed from their link. Checking a link is the engine's job
// (`inspect_links`); this only splits what was pasted and points at a moment in a video.

/** How the catalogue marks a model that reads YouTube links (`YOUTUBE_LINK` in the core). */
export const YOUTUBE_LINK = 'video/x-youtube';

/** The links in pasted text: one per line, or separated by spaces or commas. */
export function splitLinks(text: string): string[] {
	return [...new Set(text.split(/[\s,]+/).filter(Boolean))];
}

/** The video an address names, null for any other address: a project made elsewhere brings its
 * documents' addresses, and only a video's is opened or embedded. */
function videoId(url: string): string | null {
	const video = /^https:\/\/(?:www\.youtube\.com\/watch\?v=|youtu\.be\/)([\w-]{11})$/;
	return video.exec(url)?.[1] ?? null;
}

/** A video's address opened at a moment, as YouTube's own "copy link at time" writes it; null
 * when `url` is not a video's. */
export function videoAt(url: string, ms: number): string | null {
	const id = videoId(url);
	const seconds = Math.max(0, Math.floor(ms / 1000));
	return id === null ? null : `https://www.youtube.com/watch?v=${id}&t=${seconds}s`;
}

/** Where the embedded player lives: YouTube's privacy-enhanced domain, the one the app allows. */
export const EMBED_ORIGIN = 'https://www.youtube-nocookie.com';

/**
 * Whether YouTube's player can play inside a page served from `origin`. YouTube requires an
 * embed to name itself in the `Referer` header ("Required Minimum Functionality", API Client
 * Identity), and a webview sends one only from an `http` or `https` page: Windows' WebView2
 * serves the app from `http://tauri.localhost`, macOS's WebKit (and Linux's WebKitGTK) from
 * `tauri://localhost`, a scheme it never sends a `Referer` from, so YouTube refuses the embed
 * (#377). The page's address comes from `platform.ts` (`origin`).
 */
export function embedsFrom(origin: string): boolean {
	return /^https?:\/\//i.test(origin);
}

/**
 * Why a player's error means the video cannot play here: `here` when YouTube's player refuses
 * this page (152 and 153, an embed it cannot identify), `elsewhere` for the rest (101 and 150,
 * an owner who keeps the video off other sites; 100, a video gone), null for none (5, an error
 * in the player that does not stop the video).
 */
export function refusal(error: number): 'here' | 'elsewhere' | null {
	if (error === 5) return null;
	return error === 152 || error === 153 ? 'here' : 'elsewhere';
}

/**
 * The embedded player for a video's canonical address (`watch?v=<id>`), driven by messages:
 * `enablejsapi` lets the review seek it and follow the time, `origin` names the app to it, and
 * `hl` speaks the interface's language. `start` and `autoplay` open it playing at a moment.
 */
export function embedUrl(
	watchUrl: string,
	origin: string,
	options: { language?: string; startMs?: number; autoplay?: boolean } = {}
): string | null {
	const id = videoId(watchUrl);
	if (id === null) return null;
	const query = new URLSearchParams({ enablejsapi: '1', rel: '0', playsinline: '1', origin });
	if (options.language) query.set('hl', options.language);
	if (options.startMs) query.set('start', String(Math.floor(options.startMs / 1000)));
	if (options.autoplay) query.set('autoplay', '1');
	return `${EMBED_ORIGIN}/embed/${id}?${query}`;
}

/** A command for the embedded player, in the form its message API reads. */
export function playerCommand(func: string, args: unknown[] = []): string {
	return JSON.stringify({ event: 'command', func, args, id: 1, channel: 'widget' });
}

/** What a message from the embedded player says: its time, whether it plays, or an error. */
export interface PlayerNews {
	/** Seconds into the video. */
	time?: number;
	playing?: boolean;
	/** YouTube's error code: 101 and 150 mean the owner does not allow embedding, 152 and 153
	 * that the player cannot tell which page embeds it (see `refusal`). */
	error?: number;
}

export function playerNews(data: unknown): PlayerNews | null {
	try {
		const message = typeof data === 'string' ? JSON.parse(data) : data;
		if (typeof message !== 'object' || message === null) return null;
		if (message.event === 'onError') return { error: Number(message.info) };
		const info = message.info ?? {};
		const news: PlayerNews = {};
		if (typeof info.currentTime === 'number') news.time = info.currentTime;
		// 1 is playing, 3 buffering; anything else is stopped.
		if (typeof info.playerState === 'number') news.playing = [1, 3].includes(info.playerState);
		return news;
	} catch {
		return null;
	}
}
