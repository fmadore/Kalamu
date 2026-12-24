// A button that copies what it stands beside, and says so for a moment.

export function copies(button: HTMLButtonElement, text: string, copied: string) {
	const copy = button.textContent;
	button.addEventListener('click', async () => {
		await navigator.clipboard.writeText(text);
		button.textContent = copied;
		setTimeout(() => (button.textContent = copy), 1500);
	});
}
