// `plain_text` for the browser preview: what the review's *Copy text* copies, set out from the
// sample pieces roughly as the `.txt` export writes it (the corrected text, else the model's;
// `--- Page N ---` between the pages of a document of several). Each answer is kept on
// `window.__kalamuPlainText` for the tests, which cannot read WebKit's clipboard. Development
// builds only.

import type { PieceView } from '../bindings/PieceView.js';

declare global {
	interface Window {
		__kalamuPlainText?: { index: number | null; text: string }[];
	}
}

function textOf(v: PieceView): string {
	if (v.status === 'failed') return v.error ? `[Not read: ${v.error}]` : '[Not read]';
	return (v.corrected_text ?? v.ai_text ?? '').trim();
}

/** The text of piece `index` under `setupId`, or of the whole document when `index` is null. */
export function plainText(views: PieceView[], setupId: string, index: number | null): string {
	const own = views.filter((v) => v.setup_id === setupId).sort((a, b) => a.index - b.index);
	const chosen = index === null ? own : own.filter((v) => v.index === index);
	const marked = chosen.length > 1;
	const text = chosen
		.map((v) =>
			marked && v.piece.kind === 'page'
				? `--- Page ${v.piece.number} ---\n\n${textOf(v)}`
				: textOf(v)
		)
		.join('\n\n');
	window.__kalamuPlainText = [...(window.__kalamuPlainText ?? []), { index, text }];
	return text;
}
