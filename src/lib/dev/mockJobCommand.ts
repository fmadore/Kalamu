// The job and review commands for the browser preview: the sample jobs listed, opened, renamed
// and deleted, their pieces, recordings and scans, error rates and word diffs, and the
// corrections kept on the pieces as the store keeps them. Development builds only.

import type { Correction } from '../bindings/Correction.js';
import type { JobOutputs } from '../bindings/JobOutputs.js';
import type { PieceView } from '../bindings/PieceView.js';
import { tags } from '../tableTags.js';
import SAMPLE_SCAN from './sample-scan.jpg?inline';
import { progressOf } from './mockLarge.js';
import { scanAnalysisListed } from './mockDrawn.js';
import { mockRegions } from './mockRegions.js';
import { plainText } from './mockPlainText.js';
import {
	analysisAgreement,
	analysisJob,
	analysisPieces,
	archiveJobs,
	article,
	audioJob,
	audioPieces,
	audioSetup,
	job,
	nameSpeakers,
	pausedJob,
	pieces,
	recording,
	renameListed,
	addListed,
	setupA,
	setupB,
	source,
	summaries,
	texts,
	video,
	videoJob,
	videoPieces
} from './mockJobs.js';
import { contentsJob, contentsPieces, correctionJob, correctionPieces } from './mockContents.js';
import { cutAudio, cutJob, cutPieces, cutScores } from './mockCut.js';
import { otherLettersOf } from './mockLetters.js';
import { editRows, recordsJob, recordsPieces } from './mockRecords.js';
import { evidenceListed, evidencePieces } from './mockEvidence.js';
import { literatureListed } from './mockLiterature.js';
import { bibliographyListed } from './mockBibliography.js';
import { translationListed } from './mockTranslated.js';
import { importedListed } from './mockImported.js';
import { importedOcrListed } from './mockImportedOcr.js';
import { interviewPieces, interviewSummaries } from './mockInterview.js';
import { openedJobs } from './mockProjectFile.js';
import { labelledJobSummaries } from './mockLabelled.js';
import { serverJobSummaries } from './mockServerJobs.js';
import { decisionListed } from './mockDecisions.js';

/** Jobs deleted while looking at the mock, left out of the list from then on. */
const deletedJobs = new Set<string>();

/** The recording's address, made once the review first asks for it. */
let toneUrl: string | undefined;

/** Nine seconds of a quiet tone as a WAV file, standing in for a recording. */
function toneWav(): ArrayBuffer {
	const rate = 8_000;
	const samples = rate * 9;
	const buffer = new ArrayBuffer(44 + samples * 2);
	const view = new DataView(buffer);
	const text = (at: number, value: string) =>
		[...value].forEach((c, i) => view.setUint8(at + i, c.charCodeAt(0)));
	text(0, 'RIFF');
	view.setUint32(4, 36 + samples * 2, true);
	text(8, 'WAVEfmt ');
	view.setUint32(16, 16, true);
	view.setUint16(20, 1, true);
	view.setUint16(22, 1, true);
	view.setUint32(24, rate, true);
	view.setUint32(28, rate * 2, true);
	view.setUint16(32, 2, true);
	view.setUint16(34, 16, true);
	text(36, 'data');
	view.setUint32(40, samples * 2, true);
	for (let i = 0; i < samples; i++) {
		view.setInt16(44 + i * 2, Math.sin((2 * Math.PI * 220 * i) / rate) * 2_000, true);
	}
	return buffer;
}

/** A text's words and the spaces between them, each of a table's tags a word of its own. */
function cut(text: string): string[] {
	const words = (stretch: string) => stretch.split(/(\s+)/).filter(Boolean);
	let from = 0;
	const out = tags(text).flatMap((tag) => {
		const before = words(text.slice(from, tag.start));
		from = tag.end;
		return [...before, text.slice(tag.start, tag.end)];
	});
	return [...out, ...words(text.slice(from))];
}

/** A word diff like the engine's, so the review's apparatus shows real variants. */
function wordDiff(left: string, right: string): { kind: string; text: string }[] {
	const [a, b] = [cut(left), cut(right)];
	// A text as long as `?long-piece`'s is compared line by line when its lines match up, as the
	// table of every pair of words would not fit in memory; the engine's diff needs no such help.
	if (a.length * b.length > 4_000_000) return longDiff(left, right);
	const lcs = Array.from({ length: a.length + 1 }, () => new Array<number>(b.length + 1).fill(0));
	for (let i = a.length - 1; i >= 0; i--)
		for (let j = b.length - 1; j >= 0; j--)
			lcs[i][j] = a[i] === b[j] ? lcs[i + 1][j + 1] + 1 : Math.max(lcs[i + 1][j], lcs[i][j + 1]);
	const out: { kind: string; text: string }[] = [];
	const push = (kind: string, text: string) => {
		const last = out[out.length - 1];
		if (last?.kind === kind) last.text += text;
		else out.push({ kind, text });
	};
	let i = 0;
	let j = 0;
	while (i < a.length || j < b.length) {
		if (i < a.length && j < b.length && a[i] === b[j]) push('same', (i++, j++, a[i - 1]));
		else if (j < b.length && (i >= a.length || lcs[i][j + 1] >= lcs[i + 1][j]))
			push('added', b[j++]);
		else push('removed', a[i++]);
	}
	return out;
}

/** Two long texts compared line by line, or as one changed block between what they share at
 * either end when their lines do not match up. */
function longDiff(left: string, right: string): { kind: string; text: string }[] {
	const a = left.split('\n');
	const b = right.split('\n');
	if (a.length === b.length) {
		return a.flatMap((line, i) => {
			const spans = line === b[i] ? [{ kind: 'same', text: line }] : wordDiff(line, b[i]);
			return i < a.length - 1 ? [...spans, { kind: 'same', text: '\n' }] : spans;
		});
	}
	let start = 0;
	while (start < left.length && left[start] === right[start]) start++;
	let end = 0;
	while (
		end < left.length - start &&
		end < right.length - start &&
		left[left.length - 1 - end] === right[right.length - 1 - end]
	)
		end++;
	return [
		{ kind: 'same', text: left.slice(0, start) },
		{ kind: 'removed', text: left.slice(start, left.length - end) },
		{ kind: 'added', text: right.slice(start, right.length - end) },
		{ kind: 'same', text: left.slice(left.length - end) }
	].filter((span) => span.text !== '');
}

/** A piece whose corrections the preview keeps. */
export function keptPiece(setupId: string, sourceId: string, index: number) {
	return [
		...pieces,
		...analysisPieces,
		...contentsPieces,
		...correctionPieces,
		...recordsPieces,
		...interviewPieces,
		...evidencePieces,
		...cutPieces
	].find((p) => p.setup_id === setupId && p.source_id === sourceId && p.index === index);
}

/** The pieces marked as reviewed in this session, which the list of what to check resolves. */
const markedReviewed = new Set<string>();

/** Whether a piece was marked as reviewed in this session, and still is. */
export function markedReviewedHere(setupId: string, sourceId: string, index: number): boolean {
	return markedReviewed.has(`${setupId}/${sourceId}/${index}`);
}

/** Keeps a correction on its sample piece, as the store keeps it, so the review shows it again
 * when it reads the pieces anew. */
function keepCorrection(c: Correction): void {
	const piece = keptPiece(c.setup_id, c.source_id, c.index);
	if (!piece) return;
	const key = `${c.setup_id}/${c.source_id}/${c.index}`;
	if (c.reviewed && !piece.reviewed) markedReviewed.add(key);
	if (!c.reviewed) markedReviewed.delete(key);
	piece.corrected_text = c.text;
	piece.corrected_fields = c.fields ?? null;
	piece.reviewed = c.reviewed;
	piece.other_letters = otherLettersOf(c.text ?? piece.ai_text, c.reviewed);
}

/** A correction kept as the engine keeps it, with what it says changed of the piece. Kept
 * `?save-slow=<ms>` later, as on a slow disk; with `?save-refused`, the disk is full at the
 * first. */
function savedCorrection(c: Correction): unknown {
	const params = new URLSearchParams(location.search);
	const refused = params.has('save-refused') && savesAsked++ === 0;
	const kept = () => {
		if (refused) throw { id: 'disk.full' };
		keepCorrection(c);
		return {
			setup_id: c.setup_id,
			source_id: c.source_id,
			index: c.index,
			corrected_text: c.text,
			corrected_fields: c.fields ?? null,
			reviewed: c.reviewed,
			other_letters: keptPiece(c.setup_id, c.source_id, c.index)?.other_letters
		};
	};
	const slow = Number(params.get('save-slow') ?? 0);
	return slow > 0 ? new Promise((done) => setTimeout(done, slow)).then(kept) : kept();
}

/** How many corrections were asked to be kept. */
let savesAsked = 0;

/** Error rates against reviewed pages: the comparison and the interviews have some. */
function mockScores(jobId: string) {
	if (jobId === cutJob.id) return cutScores();
	if (jobId === job.id) {
		return [
			{
				setup_id: setupA.id,
				label: setupA.label,
				cer: 0.012,
				wer: 0.04,
				scored_pages: 1,
				cost_usd: 0.0036
			},
			{
				setup_id: setupB.id,
				label: setupB.label,
				cer: 0.031,
				wer: 0.09,
				scored_pages: 1,
				cost_usd: 0.012
			}
		];
	}
	if (jobId === audioJob.id) {
		return [
			{
				setup_id: audioSetup.id,
				label: audioSetup.label,
				cer: 0.023,
				wer: 0.081,
				scored_pages: 2,
				cost_usd: 0.02
			}
		];
	}
	return [];
}

export function jobCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'list_jobs':
			return [
				...serverJobSummaries(),
				...labelledJobSummaries(),
				...summaries,
				{
					...summaries[0],
					id: analysisJob.id,
					name: analysisJob.name,
					task: 'analysis',
					pieces_total: 2,
					pieces_finished: 2
				},
				...[contentsJob, correctionJob].map((j, i) => ({
					...summaries[0],
					id: j.id,
					name: j.name,
					task: j.task,
					pieces_total: i === 0 ? 4 : 2,
					pieces_finished: i === 0 ? 4 : 2,
					setup_count: 1
				})),
				{
					...summaries[0],
					id: recordsJob.id,
					name: recordsJob.name,
					task: recordsJob.task,
					status: 'completed_with_errors',
					pieces_total: 3,
					pieces_finished: 2,
					setup_count: 1
				},
				...interviewSummaries(summaries[0]),
				...archiveJobs.map(({ files: _, ...summary }) => summary),
				...scanAnalysisListed(summaries[0]),
				...evidenceListed(summaries[0]),
				...literatureListed(summaries[0]),
				...bibliographyListed(summaries[0]),
				...translationListed(summaries[0]),
				...importedListed(summaries[0]),
				...importedOcrListed(summaries[0]),
				...decisionListed(summaries[0]),
				...openedJobs
			].filter((j) => !deletedJobs.has(j.id));
		case 'job_sources':
			return [
				{ job_id: job.id, names: [source.file_name] },
				{ job_id: audioJob.id, names: [recording.file_name] },
				{ job_id: videoJob.id, names: [video.file_name, video.title ?? ''] },
				...archiveJobs.map((j) => ({ job_id: j.id, names: j.files }))
			];
		case 'delete_job':
			deletedJobs.add(String(a.id));
			return null;
		case 'delete_jobs':
			for (const id of a.ids as string[]) deletedJobs.add(id);
			return null;
		case 'get_job':
			if (a.id === pausedJob.id) return pausedJob;
			if (a.id === videoJob.id) return videoJob;
			if (a.id === contentsJob.id) return contentsJob;
			if (a.id === correctionJob.id) return correctionJob;
			if (a.id === recordsJob.id) return recordsJob;
			if (a.id === cutJob.id) return cutJob;
			return a.id === audioJob.id ? audioJob : a.id === analysisJob.id ? analysisJob : job;
		// A paused or interrupted job runs again, as the engine has it, until the next reading of
		// the list; `?resume-fails` refuses, as the engine does for a provider without its key.
		case 'start_job': {
			if (new URLSearchParams(location.search).has('resume-fails')) {
				throw { id: 'provider.missing_key', detail: 'mistral' };
			}
			for (const s of summaries) if (s.id === a.id) s.status = 'running';
			return null;
		}
		case 'rename_job': {
			const name = String(a.name).trim();
			if (!name) return null;
			for (const j of [
				job,
				audioJob,
				videoJob,
				analysisJob,
				contentsJob,
				correctionJob,
				recordsJob
			])
				if (j.id === a.id) j.name = name;
			for (const s of [...summaries, ...archiveJobs]) if (s.id === a.id) s.name = name;
			return null;
		}
		case 'job_outputs': {
			const stem = source.path.replace(/\.[^.\\]+$/, '');
			// `?unplaced`: the sample comparison also asked for ALTO and PAGE XML, which its second
			// model cannot give.
			const without = new URLSearchParams(location.search).has('unplaced') && a.id === job.id;
			const outputs: JobOutputs = {
				files: [`${stem}.txt`, `${stem}.docx`, `${stem}.provenance.json`],
				unplaced: without ? { formats: ['alto', 'page_xml'], setups: [setupB.id], files: [] } : null
			};
			return outputs;
		}
		case 'open_output':
			return null;
		// The corrected text of the sample extraction, frozen for an analysis.
		case 'snapshot_job':
			return [
				{
					...article,
					id: '00000000-0000-0000-0000-0000000000f9',
					path: 'C:\\Users\\you\\AppData\\Local\\Kalamu Data\\snapshots\\ab.txt',
					file_name: 'bulletin-1957-05.txt',
					derived_from: {
						snapshot_id: 'snapshot-1',
						job_id: a.id,
						setup_id: a.setup,
						source_id: source.id,
						original_path: source.path
					}
				}
			];
		case 'derived_state':
			return [];
		case 'job_progress':
			return progressOf(pieces, a.sources as string[]);
		case 'source_pieces':
			if (a.jobId === analysisJob.id) return analysisPieces;
			if (a.jobId === contentsJob.id) return contentsPieces;
			if (a.jobId === correctionJob.id) return correctionPieces;
			if (a.jobId === recordsJob.id) return recordsPieces;
			if (a.jobId === videoJob.id) return videoPieces();
			if (a.jobId === cutJob.id) return cutPieces;
			if (a.jobId === job.id) return pieces.filter((p) => p.source_id === a.sourceId);
			return a.jobId === audioJob.id ? audioPieces() : pieces;
		case 'plain_text':
			return plainText(
				jobCommand('source_pieces', a) as PieceView[],
				String(a.setupId),
				a.index === null || a.index === undefined ? null : Number(a.index)
			);
		case 'source_text':
			return texts[0];
		case 'save_speaker_names':
			nameSpeakers((a.names as { names: Record<string, string> }).names);
			return null;
		case 'piece_audio':
			// The tone stands in for a whole recording, the piece for a span of it.
			toneUrl ??= URL.createObjectURL(new Blob([toneWav()], { type: 'audio/wav' }));
			// A decoder that rejects the tone gets one converted copy, as in the app.
			// Reporting the fallback as original would retry forever.
			return a.convert
				? { path: toneUrl, start_ms: 0, end_ms: 6_000, original: false }
				: { path: toneUrl, ...cutAudio(String(a.setupId)), original: true };
		case 'page_regions':
			return mockRegions(String(a.jobId), String(a.setupId), Number(a.index));
		case 'piece_preview': {
			// As the app sends a page: its media type counted and named, then its bytes.
			const mime = 'image/jpeg';
			const raw = atob(SAMPLE_SCAN.split(',')[1] ?? '');
			const answer = new Uint8Array(1 + mime.length + raw.length);
			answer[0] = mime.length;
			for (let i = 0; i < mime.length; i++) answer[1 + i] = mime.charCodeAt(i);
			for (let i = 0; i < raw.length; i++) answer[1 + mime.length + i] = raw.charCodeAt(i);
			return answer.buffer;
		}
		case 'piece_thumbnail':
			// A synthetic scan as an image: shown everywhere, headless browsers included.
			return { mime: 'image/jpeg', data: SAMPLE_SCAN.split(',')[1] ?? '' };
		case 'compare_source':
			return { scores: mockScores(String(a.jobId)), pages: [], whole: [] };
		case 'job_scores': {
			const scores = mockScores(String(a.jobId));
			const scored = a.jobId === job.id ? source : a.jobId === audioJob.id ? recording : null;
			return {
				total: scores,
				sources: scored ? [{ source_id: scored.id, scores }] : []
			};
		}
		case 'job_agreement':
			return a.jobId === analysisJob.id ? analysisAgreement() : { fields: [] };
		case 'diff_texts':
			return wordDiff(String(a.left ?? ''), String(a.right ?? ''));
		case 'piece_as_left': {
			// The engine's reading, simplified: the correction kept, else the model's text.
			const piece = keptPiece(String(a.setupId), String(a.sourceId), Number(a.index));
			const text = piece?.corrected_text ?? piece?.ai_text;
			return text ? { text: text.slice(0, 400), corrected: !!piece?.corrected_text } : null;
		}
		case 'save_correction':
			return savedCorrection(a.correction as Correction);
		case 'save_corrections':
			// One transaction in the store; here, each kept in turn.
			for (const c of a.corrections as Correction[]) keepCorrection(c);
			return null;
		case 'rename_listed':
			return renameListed(a);
		case 'add_listed':
			return addListed(a);
		case 'edit_rows':
			return editRows(a);
		case 'job_text_outputs':
			return [];
		default:
			return undefined;
	}
}
