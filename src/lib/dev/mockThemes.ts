// Sample data and handlers for cross-interview theme matrices, analytic memos and
// pseudonymised snapshots in browser development preview (`?mock`). Never shipped in release
// builds.

import type { CrossInterviewEstimate } from '../bindings/CrossInterviewEstimate.js';
import type { Memo } from '../bindings/Memo.js';
import type { MemoTarget } from '../bindings/MemoTarget.js';
import type { NextInterviewBrief } from '../bindings/NextInterviewBrief.js';
import type { NextInterviewRequest } from '../bindings/NextInterviewRequest.js';
import type { SourceFile } from '../bindings/SourceFile.js';
import type { ThemeMatrix } from '../bindings/ThemeMatrix.js';
import type { ThemeSynthesisRequest } from '../bindings/ThemeSynthesisRequest.js';
import type { ThemeSynthesisResult } from '../bindings/ThemeSynthesisResult.js';
import { interviewText } from './mockInterview.js';

const memosByProject = new Map<string, Memo[]>();
let nextMemo = 1;

function sampleMatrix(projectId: string): ThemeMatrix {
	const docA = '00000000-0000-0000-0000-0000000000d1';
	const docB = '00000000-0000-0000-0000-0000000000d2';
	const jobA = '00000000-0000-0000-0000-0000000000i1';
	const setupA = '00000000-0000-0000-0000-00000000000a';
	const srcA = '00000000-0000-0000-0000-000000000001';
	return {
		project_id: projectId,
		documents: [
			{
				id: docA,
				title: 'Mariam — atelier de couture',
				interlocutor: 'Mariam',
				site: 'Bamako',
				date: '2024-03-14',
				tags: ['couture', 'tontine'],
				job_id: jobA,
				setup_id: setupA,
				absent_guide_themes: ['Financement bancaire']
			},
			{
				id: docB,
				title: 'Awa — marché du port',
				interlocutor: 'Awa',
				site: 'Dakar',
				date: '2024-04-02',
				tags: ['port', 'tontine'],
				job_id: jobA,
				setup_id: setupA,
				absent_guide_themes: []
			}
		],
		themes: [
			{
				name: 'Apprentissage et transmission',
				document_count: 2,
				quotation_count: 2,
				cells: {
					[docA]: {
						count: 1,
						origins: ['guide'],
						descriptions: ['Apprentissage chez la tante puis formation d’apprenties.'],
						quotations: [
							{
								document_id: docA,
								document_name: 'Mariam — atelier de couture',
								job_id: jobA,
								setup_id: setupA,
								source_id: srcA,
								field_key: 'themes',
								origin: 'guide',
								theme: 'Apprentissage et transmission',
								description: 'Apprentissage chez la tante.',
								words: 'J’ai appris la couture chez ma tante, à seize ans.',
								speaker: 'Mariam',
								turn: 2,
								start_ms: 15_000n,
								end_ms: 62_000n,
								anchor: { part: 1, start: 100, end: 151 }
							}
						]
					},
					[docB]: {
						count: 1,
						origins: ['interview'],
						descriptions: ['Transmission entre pairs sur le quai.'],
						quotations: [
							{
								document_id: docB,
								document_name: 'Awa — marché du port',
								job_id: jobA,
								setup_id: setupA,
								source_id: srcA,
								field_key: 'themes',
								origin: 'interview',
								theme: 'Apprentissage et transmission',
								description: 'Apprendre sur le quai.',
								words: 'Au début, on ne savait pas.',
								speaker: 'Awa',
								turn: 2,
								start_ms: 12_000n,
								end_ms: 70_000n,
								anchor: { part: 1, start: 80, end: 107 }
							}
						]
					}
				}
			},
			{
				name: 'Entraide financière (tontine)',
				document_count: 1,
				quotation_count: 1,
				cells: {
					[docA]: {
						count: 1,
						origins: ['interview'],
						descriptions: ['Rotation hebdomadaire pour acheter la deuxième machine.'],
						quotations: [
							{
								document_id: docA,
								document_name: 'Mariam — atelier de couture',
								job_id: jobA,
								setup_id: setupA,
								source_id: srcA,
								field_key: 'themes',
								origin: 'interview',
								theme: 'Entraide financière (tontine)',
								words: 'Grâce à la tontine du quartier. Nous sommes douze femmes',
								speaker: 'Mariam',
								turn: 6,
								start_ms: 158_000n,
								end_ms: 252_000n,
								anchor: { part: 1, start: 420, end: 477 }
							}
						]
					}
				}
			}
		],
		absent_guide_themes: {
			'Financement bancaire': [docA]
		}
	};
}

function sameTarget(a: MemoTarget, b: MemoTarget): boolean {
	if (a.kind !== b.kind) return false;
	if (a.kind === 'document' && b.kind === 'document') return a.document_id === b.document_id;
	if (a.kind === 'theme' && b.kind === 'theme') return a.theme === b.theme;
	if (a.kind === 'quotation' && b.kind === 'quotation') {
		return (
			a.job_id === b.job_id &&
			a.setup_id === b.setup_id &&
			a.source_id === b.source_id &&
			a.anchor.start === b.anchor.start &&
			a.anchor.end === b.anchor.end
		);
	}
	return false;
}

export function themesCommand(cmd: string, a: Record<string, unknown>): unknown | undefined {
	switch (cmd) {
		case 'project_theme_matrix':
			return sampleMatrix(String(a.project ?? ''));
		case 'export_theme_matrix_csv':
			return [
				String(a.path ?? 'matrix.xlsx'),
				String(a.path ?? 'matrix.csv').replace(/\.xlsx$/i, '.csv')
			];
		case 'export_theme_quotations_csv':
			return [
				String(a.path ?? 'quotations.xlsx'),
				String(a.path ?? 'quotations.csv').replace(/\.xlsx$/i, '.csv')
			];
		case 'export_project_qda':
			return null;
		case 'estimate_theme_synthesis': {
			const req = a.request as ThemeSynthesisRequest;
			const estimate: CrossInterviewEstimate = {
				items: req.passages.length,
				chars: req.passages.reduce((n, p) => n + p.quote.length + (p.description?.length ?? 0), 0),
				usd: req.provider === 'ollama' ? undefined : 0.004,
				offline: req.provider === 'ollama' || req.provider === 'llamacpp',
				cached: false
			};
			return estimate;
		}
		case 'synthesise_theme': {
			const req = a.request as ThemeSynthesisRequest;
			const first = req.passages[0];
			const result: ThemeSynthesisResult = {
				theme: req.theme,
				passages: req.passages,
				outcome: 'answered',
				answered: true,
				sentences: first
					? [
							{
								text: `Across interviews, ${req.theme} centres on concrete practice [P1].`,
								quotes: [
									{
										passage: 1,
										quote: first.quote,
										start: 0,
										end: first.quote.length
									}
								]
							}
						]
					: [],
				unchecked: [],
				left_out: 0,
				cost_usd: req.provider === 'ollama' ? undefined : 0.004,
				cached: false
			};
			return result;
		}
		case 'estimate_next_interview': {
			const req = a.request as NextInterviewRequest;
			const estimate: CrossInterviewEstimate = {
				items:
					req.covered_themes.length + req.absent_guide_themes.length + req.unexplored_leads.length,
				chars: 1200,
				usd: req.provider === 'ollama' ? undefined : 0.002,
				offline: req.provider === 'ollama' || req.provider === 'llamacpp',
				cached: false
			};
			return estimate;
		}
		case 'next_interview_brief': {
			const req = a.request as NextInterviewRequest;
			const brief: NextInterviewBrief = {
				summary:
					req.covered_themes.length > 0
						? `Corpus covers ${req.covered_themes.map(([t]) => t).join(', ')}. Probe absent guide items next.`
						: 'Early fieldwork stage: follow interlocutor terms closely.',
				well_covered: req.covered_themes.map(([t, c]) => `${t} (${c})`),
				under_explored: req.absent_guide_themes,
				follow_up_probes: req.absent_guide_themes.map(
					(t) => `Ask what role ${t.toLowerCase()} plays in day-to-day choices.`
				),
				emergent_leads: req.unexplored_leads,
				cost_usd: req.provider === 'ollama' ? undefined : 0.002,
				cached: false
			};
			return brief;
		}
		case 'list_memos': {
			const projectId = String(a.project ?? '');
			const list = memosByProject.get(projectId) ?? [];
			const target = (a.target as MemoTarget | null | undefined) ?? null;
			return target ? list.filter((m) => sameTarget(m.target, target)) : list;
		}
		case 'save_memo': {
			const projectId = String(a.project ?? '');
			const list = memosByProject.get(projectId) ?? [];
			const target = a.target as MemoTarget;
			const title = String(a.title ?? '');
			const body = String(a.body ?? '');
			const id = (a.id as string | null | undefined) ?? null;
			const now = Date.now();
			const existing = id ? list.find((m) => m.id === id) : undefined;
			if (existing) {
				const updated: Memo = { ...existing, title, body, updated_at: now };
				memosByProject.set(
					projectId,
					list.map((m) => (m.id === existing.id ? updated : m))
				);
				return updated;
			}
			const created: Memo = {
				id: `00000000-0000-0000-0000-000000000m${String(nextMemo++).padStart(2, '0')}`,
				project_id: projectId,
				target,
				title,
				body,
				created_at: now,
				updated_at: now
			};
			memosByProject.set(projectId, [created, ...list]);
			return created;
		}
		case 'delete_memo': {
			const projectId = String(a.project ?? '');
			const id = String(a.id ?? '');
			memosByProject.set(
				projectId,
				(memosByProject.get(projectId) ?? []).filter((m) => m.id !== id)
			);
			return null;
		}
		case 'export_memos_markdown':
			return null;
		case 'create_pseudonymised_snapshot': {
			const snap: SourceFile = {
				id: '00000000-0000-0000-0000-0000000000p1',
				path: 'C:\\Users\\you\\AppData\\Local\\Kalamu Data\\snapshots\\pseudonymised.txt',
				file_name: 'entretien-pseudonymised.txt',
				sha256: 'cd'.repeat(32),
				size_bytes: interviewText.length,
				kind: 'text',
				page_count: null,
				duration_ms: null,
				split_spreads: false,
				even_out_volume: false,
				derived_from: {
					snapshot_id: '00000000-0000-0000-0000-0000000000s9',
					job_id: '00000000-0000-0000-0000-0000000000i1',
					setup_id: '00000000-0000-0000-0000-00000000000a',
					source_id: '00000000-0000-0000-0000-000000000001',
					original_path: 'C:\\Archives\\Entretiens\\mariam.m4a',
					timed: false,
					pseudonymised: true,
					made_with: String(a.madeWith ?? '')
				}
			};
			return snap;
		}
		default:
			return undefined;
	}
}
