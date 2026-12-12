// The work area scrolled back to where a screen was left, when Back returns to it (#388).

/** Scrolls `area` back to `top` once the screen gone back to is drawn again. What it shows may
 * come a frame or two later (results restored, an answer's panel opened), so it tries for about
 * a second, and stops as soon as the researcher scrolls or presses a key. */
export function scrollBack(area: HTMLElement, top: number, frames = 60): void {
	let left = frames;
	let stopped = false;
	const stop = () => (stopped = true);
	const events = ['wheel', 'touchstart', 'pointerdown', 'keydown'] as const;
	for (const e of events) area.addEventListener(e, stop, { passive: true });
	const done = () => {
		for (const e of events) area.removeEventListener(e, stop);
	};
	const step = () => {
		if (stopped) return done();
		area.scrollTop = top;
		if (Math.abs(area.scrollTop - top) <= 1 || --left <= 0) return done();
		requestAnimationFrame(step);
	};
	requestAnimationFrame(step);
}
