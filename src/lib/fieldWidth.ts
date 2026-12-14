// What a field of New job's set-up card needs to show its value whole, so the card shares its
// row by what each field holds rather than by fixed weights (rc2's test pass: at 1280 pixels the
// provider's and the model's names were cut while the prompt had room to spare). A select is
// measured by the option chosen, not by its longest, and the model menu's button by the name it
// shows beside its mark and chevron. Read from the page, so it needs the webview: `e2e/` tests it.

let context: CanvasRenderingContext2D | null | undefined;

/** The width of `text` in the font `style` gives, in CSS pixels. */
function textWidth(text: string, style: CSSStyleDeclaration): number {
	context ??= document.createElement('canvas').getContext('2d');
	if (!context || text === '') return 0;
	context.font = `${style.fontStyle} ${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
	return context.measureText(text).width;
}

const px = (value: string) => parseFloat(value) || 0;

/** A pixel or two past the text, for what the canvas does not count (hinting, rounding). */
const SLACK = 2;

/** The width `control` needs to show its value whole, its padding, border, mark and chevron
 * included, in CSS pixels; null for a control that holds no value to measure. When `allOptions` is
 * set on a `<select>`, measures the longest option so switching values never resizes the field. */
export function wantedWidth(control: HTMLElement, allOptions = false): number | null {
	const style = getComputedStyle(control);
	const frame =
		px(style.paddingLeft) +
		px(style.paddingRight) +
		px(style.borderLeftWidth) +
		px(style.borderRightWidth);
	if (control instanceof HTMLSelectElement) {
		const widest = allOptions
			? Math.max(0, ...[...control.options].map((option) => textWidth(option.text, style)))
			: textWidth(control.selectedOptions[0]?.text ?? '', style);
		return Math.ceil(widest + frame + SLACK);
	}
	// A button laid out in a row: its texts (the model's name, and in a list across providers the
	// provider's), cut to the room left, at the width they need; its mark and chevron at theirs,
	// with the gaps between them.
	const parts = [...control.children] as HTMLElement[];
	const isText = (el: HTMLElement) => el.matches('.value, .provider');
	if (!parts.some(isText)) return null;
	const content = parts.reduce(
		(sum, el) =>
			sum +
			(isText(el)
				? textWidth(el.textContent ?? '', getComputedStyle(el))
				: el.getBoundingClientRect().width),
		0
	);
	const gaps = Math.max(0, parts.length - 1) * px(style.columnGap);
	return Math.ceil(frame + content + gaps + SLACK);
}

/** Sets `--want` on each field directly in `row` that holds a select or a menu's button: the
 * width its value needs, which the row's CSS takes as the field's basis. */
export function fitFields(row: HTMLElement): void {
	for (const field of row.querySelectorAll<HTMLElement>(':scope > .field')) {
		const control = field.querySelector<HTMLElement>(
			':scope > select, :scope > button[aria-haspopup]'
		);
		const want = control ? wantedWidth(control, field.classList.contains('thinking')) : null;
		if (want) field.style.setProperty('--want', `${want}px`);
		else field.style.removeProperty('--want');
	}
}
