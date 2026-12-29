// A translation looked at beside its original in the text review (#679): where the page shown is
// worth reading again, as Rust tells it (`core::translated`); the passage chosen, marked in both
// texts; what the researcher found right; and the next page of the document that has some.

import { tick } from 'svelte';
import type { PieceView } from './bindings/PieceView.js';
import type { TextSpan } from './bindings/TextSpan.js';
import type { TranslationDoubt } from './bindings/TranslationDoubt.js';
import { linesShown, reveal } from './caret.js';
import { describeError } from './errors.js';
import { clearSpan, markSpan } from './found.js';
import { messages } from './i18n/index.js';
import type { TextSide } from './regions.svelte.js';
import type { Review } from './review.svelte.js';
import { translationApi } from './tauriTranslation.js';

/** What is still to be read again on a page. */
const leftOn = (view: PieceView) => (view.translation_doubts ?? []).filter((d) => !d.accepted);

/** Whether it is about a passage, to be shown where it stands, and not the page as a whole. */
export const hasPlace = ({ about, named }: TranslationDoubt): boolean =>
	about.kind !== 'length' && (about.kind !== 'term' || named !== undefined);

export class TranslationDoubts {
	readonly #review: Review;
	readonly #lead: () => PieceView | undefined;
	/** The passage to show in both texts, by its key: another object each time it is asked for. */
	#chosen = $state.raw<{ key: string } | null>(null);
	readonly #all = $derived.by(() => this.#lead()?.translation_doubts ?? []);
	/** What the page is still to be read again for, in its order, and what was found right. */
	readonly left = $derived(this.#all.filter((d) => !d.accepted));
	readonly right = $derived(this.#all.filter((d) => d.accepted));
	/** The one shown in both texts. */
	readonly shown = $derived(this.#all.find((d) => d.key === this.#chosen?.key) ?? null);
	/** The next page of the document with something left, the first one after the last. */
	readonly next = $derived.by<PieceView | null>(() => {
		const here = this.#lead();
		const others = this.#review.views
			.filter((v) => v.setup_id === here?.setup_id && v.index !== here.index)
			.filter((v) => leftOn(v).length > 0)
			.sort((a, b) => a.index - b.index);
		return others.find((v) => here && v.index > here.index) ?? others[0] ?? null;
	});
	/** Where to look in the original: the number or the term itself, else its passage. */
	readonly inOriginal = $derived.by<TextSpan | null>(() => {
		const [asked, doubt] = [this.#chosen, this.shown];
		return asked && doubt ? { ...(doubt.named ?? doubt.original) } : null;
	});

	/** `lead`: the page shown, as the set-up shown translated it. */
	constructor(review: Review, lead: () => PieceView | undefined) {
		this.#review = review;
		this.#lead = lead;
	}

	/** The page's original, which the passages are of. */
	get original(): string {
		return this.#lead()?.source_text ?? '';
	}

	/** The page they are told of, by its place among the document's. */
	get page(): number | undefined {
		return this.#lead()?.index;
	}

	/** Shows a passage in both texts. */
	show(doubt: TranslationDoubt): void {
		this.#chosen = { key: doubt.key };
	}

	/** Keeps that the translation is right there, or to be read again. */
	async accept({ key }: TranslationDoubt, accepted: boolean): Promise<void> {
		const page = this.#lead();
		if (!page) return;
		const review = this.#review;
		const { setup_id: setupId, source_id: sourceId, index } = page;
		try {
			await translationApi.acceptDoubt(review.jobId, setupId, sourceId, index, key, accepted);
		} catch (e) {
			review.error = describeError(e, messages());
			return;
		}
		review.views = review.views.map((v) =>
			v.setup_id === setupId && v.index === index
				? {
						...v,
						translation_doubts: v.translation_doubts?.map((d) =>
							d.key === key ? { ...d, accepted } : d
						)
					}
				: v
		);
		if (accepted && this.#chosen?.key === key) this.#chosen = null;
	}

	/** Marks the passage shown where it stands in the translation, and brings it into view each
	 * time it is asked for; for paragraphs that nothing translates, the line they would follow.
	 * Called once, as the review opens. */
	follow(side: TextSide): void {
		let revealed: object | null = null;
		$effect(() => {
			const [asked, doubt] = [this.#chosen, side.editing() ? null : this.shown];
			const [pane, text] = [side.pane(), side.text()];
			void side.redrawn();
			if (!pane || !doubt) return;
			let gone = false;
			let after: HTMLElement | null = null;
			void tick().then(() => {
				if (gone) return;
				const { about, translation: span } = doubt;
				const nothing = span.start === span.end;
				if (nothing && about.kind === 'paragraphs') after = markAfter(pane, text, span.start);
				const at = nothing ? after : markSpan('doubt', pane, '.t', span);
				if (at && asked !== revealed) reveal(pane, at);
				revealed = asked;
			});
			return () => {
				gone = true;
				clearSpan('doubt');
				delete after?.dataset.gap;
			};
		});
	}
}

/** Marks the line of the text shown that ends at `place`, where something would follow, or the
 * first when it would come before them all; null when the pane shows another text. */
function markAfter(pane: HTMLElement, text: string, place: number): HTMLElement | null {
	const shown = linesShown(pane, text);
	if (!shown) return null;
	const line = shown.starts.filter((start) => start < place).length - 1;
	const row = shown.rows[Math.max(line, 0)];
	row.dataset.gap = line < 0 ? 'before' : 'after';
	return row;
}
