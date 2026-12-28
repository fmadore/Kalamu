// The work area scrolled back to where a screen was left, when Back returns to it (#388).

/** Scrolls `area` back to `top` once the screen gone back to is drawn again, and keeps it there for
 * about a second. What the screen shows comes over a few frames (results restored, an answer's
 * panel opened, a row above them), and a webview may move the scroll by what is added above the
 * view. It stops as soon as the researcher scrolls or presses a key, the screen itself brings
 * something into view, or what it gives back is called: another screen was opened. */
export function scrollBack(area: HTMLElement, top: number, frames = 60): () => void {
	let left = frames;
	let stopped = false;
	/** How tall what `area` holds was when it last stood at `top`; 0 while it does not. */
	let reached = 0;
	const stop = () => {
		stopped = true;
	};
	const events = ['wheel', 'touchstart', 'pointerdown', 'keydown'] as const;
	for (const e of events) area.addEventListener(e, stop, { passive: true });
	const away = () => Math.abs(area.scrollTop - top) > 1;
	const step = () => {
		// Moved although nothing was added or taken away: by the screen, not by the webview.
		if (reached > 0 && away() && area.scrollHeight === reached) stop();
		if (!stopped && away()) area.scrollTop = top;
		if (stopped || --left <= 0) {
			for (const e of events) area.removeEventListener(e, stop);
			return;
		}
		reached = away() ? 0 : area.scrollHeight;
		requestAnimationFrame(step);
	};
	requestAnimationFrame(step);
	return stop;
}
