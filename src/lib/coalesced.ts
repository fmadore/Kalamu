// A reading asked for at every answered page or written file, done at most every so often: at
// once when none was done lately, else once more when the wait is over, so what is shown last is
// always read after the last asking. One reading at a time.

/** Runs `read` when asked, never twice at once nor twice within `gap` milliseconds. */
export function coalesced(read: () => Promise<unknown>, gap = 1000) {
	let timer: ReturnType<typeof setTimeout> | null = null;
	let busy = false;
	let again = false;
	let ended = false;

	function settled() {
		timer = null;
		if (busy || !again || ended) return;
		again = false;
		void run();
	}

	async function run() {
		busy = true;
		timer = setTimeout(settled, gap);
		try {
			await read();
		} catch {
			// `read` says its own failures; one must not end the readings.
		} finally {
			busy = false;
			if (!timer) settled();
		}
	}

	return {
		/** Asks for a reading. */
		ask() {
			if (ended) return;
			if (busy || timer) again = true;
			else void run();
		},
		/** Ends the readings: what asked is gone. */
		end() {
			ended = true;
			if (timer) clearTimeout(timer);
			timer = null;
		}
	};
}
