// What a hundred pages or an hour should cost, worked out as Kalamu works out the estimate it
// shows before a job (crates/catalog/src/cost.rs). The figures it counts a page at are read from
// that file, so the site cannot fall behind the app: a constant renamed there stops the build.

import catalog from '../../../crates/catalog/catalog.json' with { type: 'json' };
import cost from '../../../crates/catalog/src/cost.rs?raw';
import prompts from '../../../src/lib/i18n/defaultPrompts.json' with { type: 'json' };

type Model = (typeof catalog.models)[number];

function constant(name: string): number {
	const found = new RegExp(`const ${name}: f64 = ([\\d_.]+);`).exec(cost)?.[1];
	if (!found) throw new Error(`crates/catalog/src/cost.rs no longer has ${name}`);
	return Number(found.replaceAll('_', ''));
}

const CHARS_PER_TOKEN = 4;
const PAGE = {
	read: constant('INPUT_TOKENS_PER_PAGE'),
	written: constant('TEXT_TOKENS_PER_PAGE'),
	thought: constant('THINKING_TOKENS_PER_PAGE')
};
const COLUMNS = {
	read: constant('DENSE_INPUT_TOKENS_PER_PAGE'),
	written: constant('DENSE_TEXT_TOKENS_PER_PAGE'),
	thought: constant('DENSE_THINKING_TOKENS_PER_PAGE')
};
const ANALYSIS = {
	written: constant('ANALYSIS_ANSWER_TOKENS'),
	thought: constant('ANALYSIS_THINKING_TOKENS')
};

const MINUTE = {
	read: constant('INPUT_TOKENS_PER_AUDIO_MINUTE'),
	written: constant('OUTPUT_TOKENS_PER_AUDIO_MINUTE')
};

/** How much a level of thinking adds, against `low` (`thinking` in cost.rs). */
const THINKING: Record<string, number> = { none: 0, minimal: 0.5, low: 1, medium: 2, high: 3 };

function thinks(model: Model, analysis: boolean): number {
	if (!('reasoning' in model) || !model.reasoning) return 0;
	const levels = model.reasoning.levels as string[];
	const lowestFirst = 'lowest_first' in model.reasoning && model.reasoning.lowest_first;
	const level = analysis && !lowestFirst && levels.includes('low') ? 'low' : levels[0]!;
	return THINKING[level] ?? 2;
}

const instructions = (id: keyof typeof prompts): number =>
	(prompts[id].instructions.length + prompts[id].user_prompt.length) / CHARS_PER_TOKEN;

function charged(model: Model, read: number, written: number): number | undefined {
	const { input_per_mtok, output_per_mtok } = model.pricing as Record<string, number | undefined>;
	if (input_per_mtok === undefined || output_per_mtok === undefined) return undefined;
	return (read * input_per_mtok + written * output_per_mtok) / 1_000_000;
}

/** A hundred ordinary pages (a letter, a page of a book) read into text, in US dollars. */
export function hundredPages(model: Model): number | undefined {
	if (model.pricing.per_page !== undefined) return 100 * model.pricing.per_page;
	const own = 'page_thinking' in model ? (model.page_thinking as number) : PAGE.thought;
	const page = charged(
		model,
		PAGE.read + instructions('text_extraction.printed'),
		PAGE.written + own * thinks(model, false)
	);
	return page && 100 * page;
}

/** A hundred newspaper pages in close columns. */
export function hundredNewspaperPages(model: Model): number | undefined {
	if (model.pricing.per_page !== undefined) return 100 * model.pricing.per_page;
	const own = 'page_thinking' in model ? (model.page_thinking as number) : PAGE.thought;
	const page = charged(
		model,
		COLUMNS.read + instructions('text_extraction.newspaper'),
		COLUMNS.written + Math.max(COLUMNS.thought, own) * thinks(model, false)
	);
	return page && 100 * page;
}

/** An hour of recording transcribed. */
export function hour(model: Model): number | undefined {
	const { per_minute } = model.pricing;
	return per_minute === undefined
		? charged(model, 60 * MINUTE.read, 60 * MINUTE.written)
		: 60 * per_minute;
}

/** A hundred texts of about a page (2,500 characters) summarised with keywords. */
export function hundredTexts(model: Model): number | undefined {
	const text = charged(
		model,
		2_500 / CHARS_PER_TOKEN + instructions('analysis.summary_research'),
		ANALYSIS.written + ANALYSIS.thought * thinks(model, true)
	);
	return text && 100 * text;
}

/** A hundred articles of 25 pages, read as PDFs, the questions of a literature review answered. */
export function hundredArticles(model: Model): number | undefined {
	const article = charged(
		model,
		25 * PAGE.read + instructions('analysis.summary_publication'),
		ANALYSIS.written + ANALYSIS.thought * thinks(model, true)
	);
	return article && 100 * article;
}
