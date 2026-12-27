// A sample dictionary for the browser preview (`?mock&view=project`, then Dictionary): names the
// sample analyses might list, a few spelled several ways. The rules are the dictionary crate's,
// simplified. Development builds only.

import type { DictionaryRow } from '../bindings/DictionaryRow.js';
import type { DictionaryView } from '../bindings/DictionaryView.js';
import type { Evidence } from '../bindings/Evidence.js';
import type { Item } from '../bindings/Item.js';
import type { Proposal } from '../bindings/Proposal.js';
import type { ProposalMember } from '../bindings/ProposalMember.js';
import type { ProposalsView } from '../bindings/ProposalsView.js';
import { folded } from '../search.js';
import { BULLETIN_TITLE, say } from './mockNames.js';

interface MockEntry {
	id: string;
	namespace: string;
	label: string;
	forms: string[];
	reviewed: boolean;
	/** Its pseudonym (#214), when the researcher gave one. */
	replacement?: string;
	/** The translation wanted in each language (#167). */
	translations?: Record<string, string>;
}

/** Every form the sample analyses listed, with how many documents name it. */
const found: [string, string, number][] = [
	['people', 'Moussa Traoré', 3],
	['people', 'Traore Moussa', 1],
	['people', 'El Hadj Oumar Tall', 2],
	['people', 'Oumar Tall', 1],
	['people', 'Père Éric de Rosny', 1],
	['people', 'Imam Diallo', 2],
	['places', 'Bamako', 3],
	['places', 'Kankan', 2],
	['places', 'Côte d’Ivoire', 2],
	['places', 'Ivory Coast', 1],
	['organisations', 'Union culturelle musulmane', 2],
	['organisations', 'UCM', 1]
];
const labels: Record<string, string> = {
	people: 'People',
	places: 'Places',
	organisations: 'Organisations'
};

/** `?same-names`: a mosque's name written two ways, listed both as a place and as people. */
const sameNames =
	typeof location !== 'undefined' && new URLSearchParams(location.search).has('same-names');
if (sameNames)
	for (const field of ['people', 'places'])
		found.push([field, 'Mosquée de Touba', 1], [field, 'Touba Mosque', 1]);

let entries: MockEntry[] = [
	{
		id: '00000000-0000-0000-0000-0000000000n1',
		namespace: 'places',
		label: 'Bamako',
		forms: ['Bamako'],
		reviewed: true
	}
];
// `?pseudonyms`: Bamako and Moussa Traoré already have a replacement (#214).
if (typeof location !== 'undefined' && new URLSearchParams(location.search).has('pseudonyms')) {
	entries[0].replacement = 'Town 1';
	entries.push({
		id: '00000000-0000-0000-0000-0000000000n9',
		namespace: 'people',
		label: 'Moussa Traoré',
		forms: ['Moussa Traoré', 'Traore Moussa'],
		reviewed: true,
		replacement: 'Person 1'
	});
}
let apart: [string, string][] = [];
let next = 2;

/** What a model answered when asked for merges: groups of forms, with its label and reason. */
const answered: [string, string[], string, string, string][] = [
	[
		'people',
		['Moussa Traoré', 'Traore Moussa'],
		'Moussa Traoré',
		say(
			'One name in two orders, the accent dropped in one; both letters are from Bamako.',
			'Un même nom dans deux ordres, sans l’accent dans l’un ; les deux lettres viennent de Bamako.'
		),
		'certain'
	],
	[
		'people',
		['El Hadj Oumar Tall', 'Oumar Tall'],
		'El Hadj Oumar Tall',
		say(
			'The same name with and without the title, in documents of the same years.',
			'Le même nom avec et sans le titre, dans des documents des mêmes années.'
		),
		'likely'
	],
	[
		'places',
		['Côte d’Ivoire', 'Ivory Coast'],
		'Côte d’Ivoire',
		'The French and English names of one country.',
		'certain'
	],
	[
		'organisations',
		['Union culturelle musulmane', 'UCM'],
		'Union culturelle musulmane',
		'UCM is the usual abbreviation, and the documents that use it name its Bamako office.',
		'likely'
	]
];
if (sameNames)
	for (const field of ['people', 'places'])
		answered.push([
			field,
			['Mosquée de Touba', 'Touba Mosque'],
			'Mosquée de Touba',
			'The French and English names of one mosque.',
			'certain'
		]);
let asked = new Set<string>();
/** The proposals turned down, by field and names: two fields may hold the same names. */
let dismissed = new Set<string>();
const request = '00000000-0000-0000-0000-0000000000r1';
const proposalJob = '00000000-0000-0000-0000-0000000000j9';

function member(namespace: string, form: string): ProposalMember {
	const entry = holder(namespace, form);
	return entry
		? {
				item: { kind: 'entry', id: entry.id },
				key: entry.id,
				label: entry.label,
				forms: entry.forms
			}
		: { item: { kind: 'form', form }, key: `form:${form}`, label: form, forms: [form] };
}

function proposals(): ProposalsView {
	const out: Proposal[] = [];
	for (const [namespace, forms, label, reason, certainty] of answered) {
		if (!asked.has(namespace)) continue;
		const members = [
			...new Map(forms.map((f) => [member(namespace, f).key, member(namespace, f)])).values()
		];
		if (members.length < 2) continue;
		const ids = members.flatMap((mb) => (mb.item.kind === 'entry' ? [mb.item.id] : []));
		if (apart.some(([a, b]) => ids.includes(a) && ids.includes(b))) continue;
		const key = members
			.flatMap((mb) => mb.forms)
			.sort()
			.join('\u001f');
		out.push({
			key,
			namespace,
			request_id: request,
			job_id: proposalJob,
			label,
			reason,
			certainty,
			members,
			dismissed: dismissed.has(`${namespace}\u001f${key}`)
		});
	}
	return {
		requests: [...asked].map((namespace) => ({
			id: `${request}-${namespace}`,
			namespace,
			job_id: proposalJob,
			job_name: `Dictionary: merges in ${labels[namespace]}`,
			status: 'completed',
			created_at: Date.now(),
			rows: view().rows.filter((r) => r.namespace === namespace).length,
			groups: 1,
			answered: 1,
			proposals: out.filter((x) => x.namespace === namespace && !x.dismissed).length,
			unknown: 0
		})),
		proposals: out
	};
}

function holder(namespace: string, form: string): MockEntry | undefined {
	return entries.find((e) => e.namespace === namespace && e.forms.includes(form));
}

function documentsOf(namespace: string, form: string): number {
	return found.find(([n, f]) => n === namespace && f === form)?.[2] ?? 0;
}

function keys(form: string): string[] {
	const plain = folded(form)
		.replace(/[^\p{L}\p{N}]+/gu, ' ')
		.trim();
	const words = plain.split(' ');
	return words.length > 1 ? [plain, [...words].sort().join(' ')] : [plain];
}

function view(): DictionaryView {
	const rows: DictionaryRow[] = [];
	const row = (
		key: string,
		entry: string | null,
		namespace: string,
		label: string,
		forms: string[],
		reviewed: boolean,
		replacement: string | null = null,
		translations: Record<string, string> = {}
	): DictionaryRow => {
		const views = forms.map((form) => ({ form, documents: documentsOf(namespace, form) }));
		const documents = views.reduce((n, f) => n + f.documents, 0);
		return {
			key,
			entry,
			namespace,
			label,
			forms: views,
			documents,
			listed: documents,
			read: documents + (label.startsWith('Oumar') ? 1 : 0),
			reviewed,
			unseen: documents === 0,
			apart: entry
				? apart.filter((p) => p.includes(entry)).map(([a, b]) => (a === entry ? b : a))
				: [],
			similar: [],
			replacement,
			translations
		};
	};
	for (const e of entries)
		rows.push(
			row(
				e.id,
				e.id,
				e.namespace,
				e.label,
				e.forms,
				e.reviewed,
				e.replacement ?? null,
				e.translations
			)
		);
	for (const [namespace, form] of found)
		if (!holder(namespace, form))
			rows.push(row(`form:${form}`, null, namespace, form, [form], false));
	for (const r of rows) {
		const mine = r.forms.flatMap((f) => keys(f.form));
		r.similar = rows
			.filter(
				(o) =>
					o !== r &&
					o.namespace === r.namespace &&
					!r.apart.includes(o.key) &&
					o.forms.some((f) => keys(f.form).some((k) => mine.includes(k)))
			)
			.map((o) => o.key);
	}
	rows.sort((a, b) => a.namespace.localeCompare(b.namespace) || a.label.localeCompare(b.label));
	return {
		namespaces: Object.entries(labels).map(([key, label]) => ({
			key,
			label,
			rows: rows.filter((r) => r.namespace === key).length,
			to_review: rows.filter((r) => r.namespace === key && !r.reviewed).length
		})),
		rows,
		documents_read: 3,
		documents: 4
	};
}

function materialise(namespace: string, item: Item): MockEntry {
	if (item.kind === 'entry') {
		const entry = entries.find((e) => e.id === item.id);
		if (!entry) throw { id: 'dictionary.no_entry' };
		return entry;
	}
	const held = holder(namespace, item.form);
	if (held) return held;
	const entry = {
		id: `00000000-0000-0000-0000-0000000000n${next++}`,
		namespace,
		label: item.form,
		forms: [item.form],
		reviewed: false
	};
	entries.push(entry);
	return entry;
}

export function dictionaryCommand(cmd: string, a: Record<string, unknown>): unknown {
	const namespace = String(a.namespace ?? '');
	switch (cmd) {
		case 'dictionary_view':
			return view();
		case 'dictionary_evidence':
			return (a.forms as string[]).map((form, i): Evidence => ({
				document_id: '00000000-0000-0000-0000-0000000000d1',
				document: BULLETIN_TITLE,
				job_id: '00000000-0000-0000-0000-0000000000j3',
				job_name: 'Bulletin, people and places',
				source_id: '00000000-0000-0000-0000-0000000000s1',
				setup_label: i === 0 ? 'gemini-3.8-flash' : 'claude-sonnet-5-5',
				created_at: Date.now(),
				forms: [form],
				by_hand: []
			}));
		case 'dictionary_merge': {
			const chosen = (a.items as Item[]).map((item) => materialise(namespace, item));
			if (chosen.some((x) => chosen.some((y) => apart.some(([p, q]) => p === x.id && q === y.id))))
				throw { id: 'dictionary.kept_apart' };
			const [kept, ...rest] = chosen;
			kept.forms = [...new Set(chosen.flatMap((e) => e.forms))];
			kept.label = String(a.label).trim();
			kept.reviewed = true;
			entries = entries.filter((e) => !rest.includes(e));
			return kept;
		}
		case 'dictionary_split': {
			const entry = entries.find((e) => e.id === a.entry);
			if (entry) entry.forms = entry.forms.filter((f) => !(a.forms as string[]).includes(f));
			entries = entries.filter((e) => e.forms.length > 0);
			return null;
		}
		case 'dictionary_relabel': {
			const entry = entries.find((e) => e.id === a.entry);
			if (entry) entry.label = String(a.label).trim();
			return entry;
		}
		case 'dictionary_set_reviewed':
			for (const item of a.items as Item[]) {
				if (!a.reviewed && item.kind === 'form') continue;
				materialise(namespace, item).reviewed = Boolean(a.reviewed);
			}
			return null;
		case 'dictionary_keep_apart': {
			const x = materialise(namespace, a.a as Item);
			const y = materialise(namespace, a.b as Item);
			if (x === y) throw { id: 'dictionary.same_entry' };
			// Once, whichever way given, as the store keeps it.
			if (!apart.some(([p, q]) => [p, q].includes(x.id) && [p, q].includes(y.id)))
				apart.push([x.id, y.id]);
			return null;
		}
		case 'dictionary_undo_apart':
			apart = apart.filter(([p, q]) => !([a.a, a.b].includes(p) && [a.a, a.b].includes(q)));
			return null;
		case 'export_dictionary':
			return [];
		case 'dictionary_plan': {
			const rows = view().rows.filter((r) => r.namespace === namespace).length;
			if (rows < 2) throw { id: 'dictionary.nothing_to_compare' };
			return {
				sources: [
					{
						id: '00000000-0000-0000-0000-0000000000s9',
						path: `C:/Kalamu/snapshots/${namespace}.txt`,
						file_name: `${namespace}.txt`,
						sha256: namespace,
						size_bytes: rows * 120,
						modified_ms: null,
						kind: 'text',
						page_count: null,
						duration_ms: null,
						split_spreads: false,
						even_out_volume: false
					}
				],
				rows
			};
		}
		case 'dictionary_propose':
			asked.add(namespace);
			return { id: proposalJob, name: String(a.name) };
		case 'dictionary_proposals':
			return proposals();
		case 'dictionary_dismiss': {
			const own = `${namespace}\u001f${String(a.key)}`;
			if (a.dismissed) dismissed.add(own);
			else dismissed.delete(own);
			return null;
		}
		case 'dictionary_set_translation': {
			const entry = materialise(namespace, a.item as Item);
			const { [String(a.language)]: _, ...rest } = entry.translations ?? {};
			const text = String(a.translation ?? '').trim();
			entry.translations = text ? { ...rest, [String(a.language)]: text } : rest;
			return null;
		}
		case 'dictionary_glossary':
			return entries
				.filter((e) => e.translations?.[String(a.language)])
				.map((e) => {
					const written = [...new Set([e.label, ...e.forms])].join(' | ');
					return `${written} = ${e.translations?.[String(a.language)]}`;
				})
				.join('\n');
		case 'dictionary_set_replacement':
		case 'dictionary_suggest_replacement':
		case 'dictionary_replacement_count':
		case 'export_replacement_table':
		case 'pseudonymised_document':
		case 'pseudonym_leave_as_written':
		case 'pseudonym_replace_too':
		case 'export_pseudonymised':
			return pseudonymCommand(cmd, a, namespace);
		case 'dictionary_forget_request':
			asked = new Set([...asked].filter((n) => `${request}-${n}` !== a.request));
			return null;
		default:
			return undefined;
	}
}

/** The text of any sample document, for its pseudonymised copy (#214). */
const LETTER =
	'Bamako, 12 May 1957\n\nDear Father,\n\nMoussa Traoré came to see me after the meeting. ' +
	'Traore Moussa, as the register spells him, asked that the school stay open; Imam Diallo ' +
	'agreed, and the matter was settled in Bamako. Traoré left that night.\n';

type MockPiece =
	| { kind: 'text'; text: string }
	| { kind: 'part'; written: string }
	| {
			kind: 'name';
			occurrence: number;
			at: number;
			written: string;
			replacement: string;
			entry: string;
			kept: boolean;
	  };

interface MockFound {
	entry: string;
	namespace: string;
	replacement: string;
	written: string[];
	replaced: number;
	kept: number;
}

/** A spelling as the mock compares it: accents and capitals aside. */
const plain = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

/** The copy as the core makes it, simplified: each spelling of an entry with a replacement, whole
 *  words, capitals and accents aside, the longest first. */
function copyOf(text: string, kept: number[]): { pieces: MockPiece[]; found: MockFound[] } {
	// `kept` are where the names left as written start.
	const rules = entries
		.filter((e) => e.replacement)
		.flatMap((e) => [...new Set([...e.forms, e.label])].map((spelling) => ({ entry: e, spelling })))
		.sort((a, b) => b.spelling.length - a.spelling.length);
	const lower = plain(text);
	const pieces: MockPiece[] = [];
	const found = new Map<string, MockFound>();
	const word = /[\p{L}\p{N}]/u;
	let [at, from, occurrence] = [0, 0, 0];
	while (at < text.length) {
		const start = at === 0 || !word.test(text[at - 1]);
		const hit = start
			? rules.find((r) => {
					const end = at + r.spelling.length;
					return (
						lower.startsWith(plain(r.spelling), at) && (end >= text.length || !word.test(text[end]))
					);
				})
			: undefined;
		if (!hit) {
			at++;
			continue;
		}
		if (at > from) pieces.push({ kind: 'text', text: text.slice(from, at) });
		const written = text.slice(at, at + hit.spelling.length);
		const left = kept.includes(at);
		const replacement = hit.entry.replacement ?? '';
		pieces.push({
			kind: 'name',
			occurrence,
			at,
			written,
			replacement,
			entry: hit.entry.id,
			kept: left
		});
		const f = found.get(hit.entry.id) ?? {
			entry: hit.entry.id,
			namespace: hit.entry.namespace,
			replacement,
			written: [],
			replaced: 0,
			kept: 0
		};
		if (!f.written.includes(written)) f.written.push(written);
		if (left) f.kept++;
		else f.replaced++;
		found.set(hit.entry.id, f);
		occurrence++;
		at += hit.spelling.length;
		from = at;
	}
	if (from < text.length) pieces.push({ kind: 'text', text: text.slice(from) });
	return { pieces, found: [...found.values()] };
}

/** What the core marks and lists in a copy, simplified: the words of a replaced name, written
 *  with a capital, that stand on their own. */
function remainsOf(pieces: MockPiece[]) {
	type PartOf = { entry: string; name: string; replacement: string };
	const words = new Map<string, PartOf[]>();
	for (const e of entries.filter((e) => e.replacement)) {
		for (const name of new Set([...e.forms, e.label])) {
			for (const word of name.match(/\p{Lu}\p{L}{2,}/gu) ?? []) {
				const of = words.get(plain(word)) ?? [];
				if (!of.some((o) => o.entry === e.id))
					of.push({ entry: e.id, name, replacement: e.replacement ?? '' });
				words.set(plain(word), of);
			}
		}
	}
	const remains = new Map<string, { written: string; times: number; of: PartOf[] }>();
	const marked = pieces.flatMap((piece): MockPiece[] => {
		if (piece.kind !== 'text') return [piece];
		return piece.text
			.split(/(\p{Lu}\p{L}{2,})/u)
			.filter(Boolean)
			.map((text): MockPiece => {
				const of = words.get(plain(text));
				if (!of) return { kind: 'text', text };
				const listed = remains.get(plain(text)) ?? { written: text, times: 0, of };
				listed.times++;
				remains.set(plain(text), listed);
				return { kind: 'part', written: text };
			});
	});
	return { pieces: marked, remains: [...remains.values()] };
}

/** Where the names left as written in the sample copy start, kept as the core keeps them. */
let leftAt: number[] = [];

/** What made the sample copy: the replacements and the names left as written, as the core's
 *  fingerprint follows them. */
const madeWith = () =>
	JSON.stringify([
		entries.filter((e) => e.replacement).map((e) => [e.id, e.forms, e.label, e.replacement]),
		[...leftAt].sort((x, y) => x - y)
	]);

/** Pseudonyms in the sample dictionary (#214); what was exported is kept for the tests. */
function pseudonymCommand(cmd: string, a: Record<string, unknown>, namespace: string): unknown {
	const record = (key: string) => {
		const w = window as unknown as { __kalamuPseudonyms?: Record<string, unknown> };
		w.__kalamuPseudonyms = { ...w.__kalamuPseudonyms, [key]: a };
	};
	const count = () => entries.filter((e) => e.replacement).length;
	switch (cmd) {
		case 'dictionary_set_replacement': {
			const item = a.item as Item;
			if (a.replacement === null) {
				const held =
					item.kind === 'entry'
						? entries.find((e) => e.id === item.id)
						: holder(namespace, item.form);
				if (held) delete held.replacement;
				return null;
			}
			const text = String(a.replacement).split(/\s+/).filter(Boolean).join(' ');
			if (!text) throw { id: 'dictionary.no_replacement' };
			const named = (s: string) => plain(s).trim() === plain(text);
			if (item.kind === 'form' && named(item.form))
				throw { id: 'dictionary.replacement_is_a_name' };
			const entry = materialise(namespace, item);
			if ([...entry.forms, entry.label].some(named))
				throw { id: 'dictionary.replacement_is_a_name' };
			entry.replacement = text;
			return null;
		}
		case 'dictionary_suggest_replacement': {
			const kind = String(a.kind).trim();
			const used = entries
				.map((e) => e.replacement ?? '')
				.filter((r) => r.toLowerCase().startsWith(`${kind.toLowerCase()} `))
				.map((r) => Number(r.slice(kind.length + 1)))
				.filter((n) => Number.isInteger(n));
			return `${kind} ${Math.max(0, ...used) + 1}`;
		}
		case 'dictionary_replacement_count':
			return count();
		case 'export_replacement_table':
			record('table');
			return [];
		case 'pseudonymised_document': {
			const { pieces: made, found } = copyOf(LETTER, leftAt);
			const { pieces, remains } = remainsOf(made);
			const title = copyOf('Letter from Bamako', [])
				.pieces.map((p) =>
					p.kind === 'text' ? p.text : p.kind === 'part' ? p.written : p.replacement
				)
				.join('');
			return {
				state: 'ready',
				copy: {
					title,
					pieces,
					found,
					remains,
					sha256: 'letter',
					made_with: madeWith(),
					replacements: count(),
					set_aside: 0
				}
			};
		}
		case 'pseudonym_leave_as_written': {
			const at = Number(a.at);
			leftAt = a.leave ? [...leftAt.filter((x) => x !== at), at] : leftAt.filter((x) => x !== at);
			return null;
		}
		case 'pseudonym_replace_too':
			entries.find((e) => e.id === a.entry)?.forms.push(String(a.word));
			return null;
		case 'export_pseudonymised':
			if (a.sha256 !== 'letter') throw { id: 'dictionary.copy_changed' };
			if (a.madeWith !== madeWith()) throw { id: 'dictionary.copy_dictionary_changed' };
			record('copy');
			return null;
		default:
			return undefined;
	}
}
