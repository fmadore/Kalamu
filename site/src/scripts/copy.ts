// A button that copies what it stands beside, and says so for a moment. Read aloud, it says what it
// copies: a page has several.

export function copies(button: HTMLButtonElement, text: string, copied: string) {
	const copy = button.textContent.trim();
	const say = (shown: string, read: string) => {
		button.textContent = shown;
		button.setAttribute('aria-label', read);
	};
	const ready = () => say(copy, `${copy}: ${text.split('\n', 1)[0]}`);
	ready();
	button.addEventListener('click', async () => {
		await navigator.clipboard.writeText(text);
		say(copied, copied);
		setTimeout(ready, 1500);
	});
}
