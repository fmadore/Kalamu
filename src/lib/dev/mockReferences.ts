// The sample project's references from Zotero (#217): any file chosen reads as a BibTeX export
// of five references. The bulletin's PDF and the governor's letter match by file name, the
// 1912 letter fits two references, the interview none; one entry is set aside. What a fill
// would change is planned against the sample documents as Rust plans it, and filling and
// undoing change them. Nothing leaves the browser.

import type { Document } from '../bindings/Document.js';
import type { Fill } from '../bindings/Fill.js';
import type { Filled } from '../bindings/Filled.js';
import type { Planned } from '../bindings/Planned.js';
import type { ReferenceBrief } from '../bindings/ReferenceBrief.js';
import type { ReferencesRead } from '../bindings/ReferencesRead.js';
import { FIELDS, type Draft } from '../described.js';
import { documentsIn, projectCommand, PROJECT_ID, setReference } from './mockProjects.js';

const BULLETIN: ReferenceBrief = {
	place: 1,
	key: 'societe_bulletin_1957',
	title: 'Bulletin des missions, mai 1957',
	creator: 'Société des missions',
	year: '1957'
};
const LETTER: ReferenceBrief = {
	place: 2,
	key: 'gouverneur_lettre_1956',
	title: 'Lettre du gouverneur au commandant de cercle',
	creator: 'Gouverneur de la colonie',
	year: '1956'
};
const ERIC_A: ReferenceBrief = {
	place: 3,
	key: 'eric_lettre_1912a',
	title: 'lettre-1912-pere-eric',
	creator: 'Éric, père',
	year: '1912'
};
const ERIC_B: ReferenceBrief = { ...ERIC_A, place: 4, key: 'eric_lettre_1912b' };
const ALONE: ReferenceBrief = {
	place: 6,
	key: 'traore_islam_2019',
	title: 'Islam and the State in colonial Mali',
	creator: 'Traoré, Aminata',
	year: '2019'
};

const OFFERED: Record<string, Draft> = {
	[BULLETIN.key ?? '']: {
		creator: 'Société des missions',
		date: '1957-05',
		repository: 'Archives des missions',
		citation: 'Société des missions. 1957. Bulletin des missions, mai 1957.'
	},
	[LETTER.key ?? '']: {
		creator: 'Gouverneur de la colonie',
		date: '1956',
		citation: 'Gouverneur de la colonie. 1956. Lettre du gouverneur au commandant de cercle.'
	}
};

/** What `fill` would change in `document`, by the rule of `kalamu-projects`. */
function plan(document: Document, fill: Fill): Planned {
	const defaults: Draft = { repository: 'Archives nationales du Sénégal', fonds: 'Fonds AOF' };
	const parts = FIELDS.flatMap((field) => {
		const value = fill.description[field];
		if (!value) return [];
		const held = document.source_description[field] ?? null;
		return [{ field, value, held, shared: held == null ? (defaults[field] ?? null) : null }];
	});
	const stem = document.source.file_name.replace(/\.[^.]+$/, '');
	const title =
		fill.title && fill.title !== document.title && document.title === stem
			? { before: document.title, after: fill.title }
			: null;
	const reference = !!fill.reference && fill.reference.key !== document.reference?.key;
	const changes =
		parts.filter((p) => p.held == null).length + (title ? 1 : 0) + (reference ? 1 : 0);
	return { document: document.id, parts, title, reference, changes };
}

function read(): ReferencesRead {
	const documents = documentsIn({});
	const byFile = (name: string) => documents.find((d) => d.source.file_name === name);
	const brief = (d: Document) => ({ id: d.id, title: d.title, file_name: d.source.file_name });
	const matches = [
		[byFile('bulletin-1957-05.pdf'), BULLETIN],
		[byFile('lettre-gouverneur-1956.jpg'), LETTER]
	].flatMap(([document, reference]) => {
		if (!document) return [];
		const d = document as Document;
		const r = reference as ReferenceBrief;
		const fill: Fill = {
			document: d.id,
			description: OFFERED[r.key ?? ''],
			title: r.title ?? undefined,
			reference: { key: r.key ?? undefined, csl: { id: r.key, title: r.title } }
		};
		return [
			{ document: brief(d), reference: r, by: 'file_name' as const, plan: plan(d, fill), fill }
		];
	});
	const eric = byFile('lettre-1912-pere-eric.pdf');
	const interview = documents.find((d) => d.source.file_name.endsWith('.m4a'));
	return {
		format: 'bibtex',
		references: 5,
		matches,
		several: eric ? [{ document: brief(eric), references: [ERIC_A, ERIC_B], by: 'title' }] : [],
		documents_alone: interview ? [brief(interview)] : [],
		references_alone: [ALONE],
		set_aside: [{ place: 5, line: 41, key: 'kone_chapitre_2015', reason: { kind: 'unclosed' } }]
	};
}

export function referencesCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'read_references':
			return read();
		case 'fill_references': {
			const out: Filled[] = [];
			for (const fill of a.fills as Fill[]) {
				const document = documentsIn({ ids: [fill.document] })[0];
				if (!document) continue;
				const planned = plan(document, fill);
				if (planned.changes === 0) continue;
				const parts: Draft = {};
				for (const p of planned.parts.filter((p) => p.held == null)) parts[p.field] = p.value;
				projectCommand('describe_document', {
					project: PROJECT_ID,
					id: document.id,
					description: { ...document.source_description, ...parts }
				});
				if (planned.title) {
					projectCommand('rename_document', { id: document.id, title: planned.title.after });
				}
				const reference = planned.reference
					? { before: document.reference ?? null, after: fill.reference! }
					: undefined;
				if (reference) setReference(document.id, reference.after);
				out.push({ document: document.id, parts, title: planned.title, reference });
			}
			return out;
		}
		case 'unfill_references': {
			let changed = 0;
			for (const filled of a.filled as Filled[]) {
				const document = documentsIn({ ids: [filled.document] })[0];
				if (!document) continue;
				const description: Draft = { ...document.source_description };
				let touched = false;
				for (const [field, value] of Object.entries(filled.parts) as [keyof Draft, string][]) {
					if (description[field] === value) {
						delete description[field];
						touched = true;
					}
				}
				projectCommand('describe_document', { id: document.id, description });
				if (filled.title && document.title === filled.title.after) {
					projectCommand('rename_document', { id: document.id, title: filled.title.before });
					touched = true;
				}
				if (filled.reference) {
					setReference(document.id, filled.reference.before ?? undefined);
					touched = true;
				}
				if (touched) changed += 1;
			}
			return changed;
		}
		default:
			return undefined;
	}
}
