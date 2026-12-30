// The sample project's texts read as a whole, for the browser preview: a word in context over
// the sample bulletin and interview, counted as `kalamu_search` counts it but for its early
// spellings and what keeps a word company; a draft's quotations, always the same four, one of
// each verdict; and a timeline over dates of its own. Development builds only.

import type { CheckedQuotation } from '../bindings/CheckedQuotation.js';
import type { Concordance } from '../bindings/Concordance.js';
import type { ConcordanceRequest } from '../bindings/ConcordanceRequest.js';
import type { Dated } from '../bindings/Dated.js';
import type { QuotationReport } from '../bindings/QuotationReport.js';
import type { QuotedPassage } from '../bindings/QuotedPassage.js';
import type { Stretch } from '../bindings/Stretch.js';
import type { TermChart } from '../bindings/TermChart.js';
import type { TextCoverage } from '../bindings/TextCoverage.js';
import type { TextScope } from '../bindings/TextScope.js';
import type { Timeline } from '../bindings/Timeline.js';
import type { TimelineBar } from '../bindings/TimelineBar.js';
import type { TimelineDocument } from '../bindings/TimelineDocument.js';
import type { TimelineGroup } from '../bindings/TimelineGroup.js';
import type { TimeStep } from '../bindings/TimeStep.js';
import type { Verdict } from '../bindings/Verdict.js';
import { blankScope } from '../reading.svelte.js';
import { folded } from '../search.js';
import { DOCUMENT_ID, documentsIn } from './mockProjects.js';
import { candidates, type Candidate } from './mockSearch.js';

const LETTER = /[\p{L}\p{N}\p{M}]/u;
/** The sample documents' dates, by the order they are listed in. */
const DATES = ['May 1957', '1956', 'vers 1912', '1950-1964', '', 'avant 1960'];

function chosen(scope: TextScope): { of: Candidate | null; id: string; title: string }[] {
	return documentsIn(scope)
		.sort((a, b) => folded(a.title).localeCompare(folded(b.title)))
		.map((d) => {
			const all = candidates(d.id).filter((c) =>
				scope.task
					? c.of.task === scope.task
					: ['text_extraction', 'text_correction', 'audio_transcription'].includes(c.of.task)
			);
			const of = all.find((c) => c.preferred) ?? (all.length === 1 ? all[0] : null);
			return { of, id: d.id, title: d.title };
		});
}

function coverageOf(texts: ReturnType<typeof chosen>): TextCoverage {
	const read = texts.filter((t) => t.of).length;
	return {
		documents: texts.length,
		undated: 0,
		read,
		without_text: texts.length - read,
		undecided: [],
		pieces_unread: 0
	};
}

/** The words of a text, each with where it stands. */
function wordsOf(text: string): { at: number; text: string }[] {
	const out: { at: number; text: string }[] = [];
	let word = '';
	let i = 0;
	for (const c of text + ' ') {
		if (LETTER.test(c)) word += c;
		else {
			if (word) out.push({ at: i - word.length, text: word });
			word = '';
		}
		i += c.length;
	}
	return out;
}

function concordance(request: ConcordanceRequest): Concordance {
	const spelt = (w: string) => {
		const accents = request.any_accent ? w.normalize('NFD').replace(/\p{M}/gu, '') : w;
		return request.case ? accents : accents.toLowerCase();
	};
	const patterns = request.query
		.split(/\s+(?:OR|OU)\s+/)
		.map((p) => p.replace(/["“”«»]/g, '').trim())
		.filter(Boolean)
		.map((p) =>
			p.split(/\s+/).map(
				(w) =>
					new RegExp(
						`^${spelt(w)
							.replace(/[^\p{L}\p{N}*]/gu, '')
							.replace(/\*/g, '.*')}$`,
						'u'
					)
			)
		);
	if (!/[\p{L}\p{N}]/u.test(request.query)) throw { id: 'search.no_word' };
	const texts = chosen(request.scope);
	const found: Concordance = {
		lines: [],
		total: 0,
		words: 0,
		documents: [],
		by_year: { bars: [], outside: { documents: 0, count: 0, words: 0, rate: 0 } },
		by_decade: { bars: [], outside: { documents: 0, count: 0, words: 0, rate: 0 } },
		company: [],
		coverage: coverageOf(texts)
	};
	for (const { of, id, title } of texts) {
		if (!of) continue;
		let count = 0;
		let total = 0;
		const date = id === DOCUMENT_ID ? 'May 1957' : null;
		for (const v of [...of.views].sort((a, b) => a.index - b.index)) {
			const text = v.corrected_text ?? v.ai_text ?? '';
			const words = wordsOf(text);
			total += words.length;
			const seen = new Map<string, number>();
			words.forEach((_, i) => {
				const hit = patterns.find((p) =>
					p.every((w, k) => w.test(spelt(words[i + k]?.text ?? '')))
				);
				if (!hit) return;
				const last = i + hit.length - 1;
				const from = words[Math.max(0, i - request.context)].at;
				const beyond = words[Math.min(words.length - 1, last + request.context)];
				const end = words[last].at + words[last].text.length;
				const said = text.slice(words[i].at, end);
				const line = (s: string) => s.replace(/\s+/g, ' ').trim();
				const nth = seen.get(folded(said)) ?? 0;
				seen.set(folded(said), nth + 1);
				count += 1;
				found.lines.push({
					document_id: id,
					title,
					date,
					job_id: of.of.id,
					setup_id: of.of.setups[of.setup].id,
					source_id: of.file.id,
					index: v.index,
					piece: v.piece,
					before: line(text.slice(from, words[i].at)),
					words: line(said),
					after: line(text.slice(end, beyond.at + beyond.text.length)),
					nth,
					at_ms: null,
					reviewed: v.reviewed
				});
			});
		}
		found.total += count;
		found.words += total;
		const rate = total ? (count / total) * 10_000 : 0;
		if (count > 0)
			found.documents.push({ document_id: id, title, date, count, words: total, rate });
		const put = (chart: TermChart, start: number) => {
			const said = { documents: 1, count, words: total, rate };
			if (date) chart.bars.push({ start, count: said });
			else chart.outside = said;
		};
		put(found.by_year, 1957);
		put(found.by_decade, 1950);
	}
	if (request.order !== 'document') {
		const key = (l: Concordance['lines'][number]) =>
			request.order === 'after'
				? folded(l.after)
				: request.order === 'before'
					? folded(l.before).split(' ').reverse().join(' ')
					: folded(l.words);
		found.lines.sort((a, b) => key(a).localeCompare(key(b)));
	}
	found.documents.sort((a, b) => b.rate - a.rate);
	return found;
}

/** The sample draft's quotations; the first alone for one typed. */
function quotations(text: string | null): QuotationReport {
	const texts = chosen(blankScope());
	const bulletin = texts.find((t) => t.id === DOCUMENT_ID);
	const of = bulletin?.of;
	const same = (words: string): Stretch => ({ same: true, draft: words, source: words });
	const differs = (draft: string, source: string): Stretch => ({ same: false, draft, source });
	const passage = (
		verdict: Verdict,
		words: string,
		stretches: Stretch[],
		page: QuotedPassage['page']
	): QuotedPassage | null =>
		of && bulletin
			? {
					document_id: bulletin.id,
					title: bulletin.title,
					date: 'May 1957',
					job_id: of.of.id,
					setup_id: of.of.setups[of.setup].id,
					source_id: of.file.id,
					index: 0,
					piece: { kind: 'page', number: 1 },
					at_ms: null,
					words,
					nth: 0,
					reviewed: false,
					verdict,
					differing: stretches.filter((s) => !s.same).length,
					stretches,
					quoted_there: false,
					page
				}
			: null;
	const checked = (
		verdict: Verdict,
		words: string,
		stretches: Stretch[],
		cited: string | null,
		page: QuotedPassage['page'],
		over: Partial<CheckedQuotation> = {}
	): Omit<CheckedQuotation, 'number'> => ({
		text: stretches
			.map((s) => s.draft)
			.filter(Boolean)
			.join(' '),
		paragraph: 3,
		note: null,
		cited,
		verdict,
		found: verdict === 'not_found' ? null : passage(verdict, words, stretches, page),
		others: [],
		...over
	});
	const typed = text === null ? null : folded(text);
	const close = checked(
		'close',
		'La réunion tenue à la mosquée de Bamako a rassemblé',
		[
			same('La réunion tenue à la mosquée de Bamako a'),
			differs('réuni', 'rassemblé'),
			same('plus de deux cents fidèles')
		],
		'Bulletin des missions 1957, 1',
		'agrees'
	);
	const list = [
		checked(
			'exact',
			'demandant l’ouverture de classes du soir',
			[same('demandant l’ouverture de classes du soir pour les adultes')],
			'Bulletin des missions 1957, 1',
			'agrees'
		),
		close,
		checked(
			'differs',
			'Le commandant de cercle assistait à la séance',
			[
				same('Le commandant'),
				differs('', 'de cercle'),
				same('assistait à la'),
				differs('réunion publique', 'séance')
			],
			'Bulletin des missions 1957, 4',
			'differs',
			{ paragraph: 1, note: { number: 2, endnote: false } }
		),
		checked('not_found', '', [same('nul ne sait ce que le vent emporta ce soir-là')], null, null, {
			paragraph: 12
		})
	];
	const kept =
		typed === null
			? list
			: [typed.includes('mosquee de bamako') ? close : { ...list[3], text: text ?? '' }];
	const count = (v: Verdict) => kept.filter((q) => q.verdict === v).length;
	return {
		quotations: kept.map((q, i) => ({ ...q, number: i + 1 })),
		exact: count('exact'),
		close: count('close'),
		differs: count('differs'),
		not_found: count('not_found'),
		coverage: coverageOf(texts)
	};
}

function timeline(groups: TimelineGroup[], step: TimeStep): Timeline {
	const all = documentsIn({});
	const width = step === 'decade' ? 10 : 1;
	const bar = (year: number) => Math.floor(year / width) * width;
	const date = (written: string): Dated | null => {
		const years = [...written.matchAll(/\d{4}/g)].map((y) => Number(y[0]));
		if (years.length === 0 || written.startsWith('avant')) return null;
		const last = years[years.length - 1];
		return {
			from: { year: years[0], month: 1, day: 1 },
			to: { year: last, month: 12, day: 31 },
			kind: years.length > 1 ? 'range' : 'year',
			uncertain: written.startsWith('vers')
		};
	};
	const series = (groups.length > 0 ? groups : [{ kind: 'whole' } as const]).map((group) => {
		const of =
			group.kind === 'whole'
				? all
				: documentsIn(
						group.kind === 'collection'
							? { collection: group.id }
							: group.kind === 'tag'
								? { tag: group.name }
								: { ids: group.ids }
					);
		const shown: TimelineDocument[] = of.map((d) => {
			const written = DATES[all.findIndex((x) => x.id === d.id) % DATES.length];
			return { document_id: d.id, title: d.title, written, date: date(written) };
		});
		const inBar = (d: TimelineDocument) =>
			d.date !== null && bar(d.date.from.year) === bar(d.date.to.year);
		const dated = shown.filter((d) => d.date !== null).length;
		const bars = new Map<number, TimelineDocument[]>();
		for (const d of shown.filter(inBar)) {
			const start = bar(d.date?.from.year ?? 0);
			bars.set(start, [...(bars.get(start) ?? []), d]);
		}
		return {
			group,
			name:
				group.kind === 'whole'
					? null
					: group.kind === 'collection'
						? group.id.endsWith('2')
							? 'Bulletins'
							: 'Letters'
						: group.name,
			documents: of.length,
			bars: [...bars]
				.sort(([a], [b]) => a - b)
				.map(([start, documents]): TimelineBar => {
					const uncertain = documents.filter((d) => d.date?.uncertain).length;
					return {
						start,
						certain: documents.length - uncertain,
						uncertain,
						share: documents.length / dated,
						documents
					};
				}),
			ranges: shown.filter((d) => d.date !== null && !inBar(d)),
			undated: shown.filter((d) => !d.written),
			unread: shown.filter((d) => d.written && d.date === null)
		};
	});
	const ends = series.flatMap((s) => [
		...s.bars.map((b) => b.start),
		...s.ranges.flatMap((d) => (d.date ? [bar(d.date.from.year), bar(d.date.to.year)] : []))
	]);
	return { step, span: ends.length > 0 ? [Math.min(...ends), Math.max(...ends)] : null, series };
}

export function readingCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'project_concordance':
			return concordance(a.request as ConcordanceRequest);
		case 'check_quotation':
			return quotations(String(a.text));
		case 'check_draft':
			return quotations(null);
		case 'project_timeline':
			return timeline(a.groups as TimelineGroup[], a.step as TimeStep);
		case 'export_concordance':
		case 'export_quotations':
		case 'export_timeline':
			return [];
	}
	return undefined;
}
