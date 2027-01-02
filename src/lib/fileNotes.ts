// A file's notes as New job and a job's files word them: its input checks, and how long a
// recording lasts.

import type { InputWarning } from './bindings/InputWarning.js';
import type { InspectedFile } from './bindings/InspectedFile.js';
import type { RecordingLook } from './bindings/RecordingLook.js';
import type { RecordingPieces } from './bindings/RecordingPieces.js';
import type { ScanDoubt } from './bindings/ScanDoubt.js';
import type { Messages } from './i18n/index.js';
import { clock } from './pieces.js';

/** A warning in words; `nameOf` gives the file name of a source a warning points at (the
 * photograph a retake is the same page as). */
export function warningText(
	w: InputWarning,
	m: Messages,
	nameOf: (sourceId: string) => string = () => '',
	/** The pages turned or cropped (#53): a warning only about them says what to do in *Turn or
	 * crop…*, not what it has already done. */
	prepared: Set<number> = new Set()
): string {
	const onPrepared = (list: number[]) => list.length > 0 && list.every((p) => prepared.has(p));
	const pages = (list: number[]) =>
		list.length > 6 ? `${list.slice(0, 6).join(', ')}…` : list.join(', ');
	switch (w.kind) {
		case 'double_page_spread':
			return onPrepared(w.pages)
				? m.warning.double_page_spread_prepared(pages(w.pages))
				: m.warning.double_page_spread(pages(w.pages));
		case 'low_resolution':
			return onPrepared(w.pages)
				? m.warning.low_resolution_prepared(w.dpi, pages(w.pages))
				: m.warning.low_resolution(w.dpi, pages(w.pages));
		case 'has_text_layer':
			return m.warning.has_text_layer(w.pages_with_text);
		case 'unreadable_text_layer':
			return m.warning.unreadable_text_layer(pages(w.pages));
		case 'not_utf8':
			return m.warning.not_utf8;
		case 'only_words':
			return m.warning.only_words(w.pictures, w.comments);
		case 'unsupported_image':
			return m.warning.unsupported_image(w.detail);
		case 'large_file':
			return m.warning.large_file;
		case 'tool_missing':
			return m.warning.tool_missing;
		case 'no_sound_track':
			return m.warning.no_sound_track;
		case 'long_recording':
			return m.warning.long_recording(duration(w.minutes * 60_000, m), w.pieces);
		case 'quiet_recording':
			return m.warning.quiet_recording(w.mean_db);
		case 'same_page':
			return m.warning.same_page(nameOf(w.other), nameOf(w.source_id));
		case 'blurred':
			return m.warning.blurred(nameOf(w.source_id));
		case 'sideways':
			return m.warning.sideways(pages(w.pages), w.looked_at ?? null);
	}
}

/** Why a recording may be another transcript's than the one it is paired with (#674), in words;
 * null when nothing says so. */
export function doubtText(recording: RecordingLook, m: Messages): string | null {
	const doubt = recording.doubt;
	if (!doubt) return null;
	const words = m.transcripts.doubts;
	if (doubt.kind === 'unmeasured') return words.unmeasured;
	return words[doubt.kind](clock(doubt.recording_ms), clock(doubt.subtitles_ms));
}

/** Why a scan or PDF may not line up with an imported PAGE/ALTO XML extraction (#699), in words. */
export function scanDoubtText(doubt: ScanDoubt, m: Messages): string {
	const words = m.ocrXml.doubts;
	switch (doubt.kind) {
		case 'page_count':
			return words.page_count(doubt.xml_pages, doubt.scan_pages);
		case 'dimensions':
			return words.dimensions(
				doubt.page,
				doubt.xml_width,
				doubt.xml_height,
				doubt.scan_width,
				doubt.scan_height
			);
		case 'unmeasured':
			return words.unmeasured;
	}
}

/** The estimate's counts by the recording each is of, for a list to find its own at once. */
export function countsBySource(counts: readonly RecordingPieces[]): Map<string, RecordingPieces> {
	return new Map(counts.map((c) => [c.source_id, c]));
}

/** A file as New job shows it once the estimate has counted its recording's pieces with the
 * models chosen ([`countsBySource`]): the count given when it was added assumed twenty minutes
 * a piece. */
export function recounted(
	file: InspectedFile,
	counts: ReadonlyMap<string, RecordingPieces>
): InspectedFile {
	const counted = file.source ? counts.get(file.source.id) : undefined;
	if (!counted) return file;
	return {
		...file,
		pieces: counted.pieces,
		warnings: file.warnings.map((w) =>
			w.kind === 'long_recording' ? { ...w, pieces: counted.pieces } : w
		)
	};
}

/** "1 h 05 min", "12 min", "45 s". */
export function duration(ms: number, m: Messages): string {
	const total = Math.round(ms / 1000);
	const h = Math.floor(total / 3600);
	const min = Math.floor((total % 3600) / 60);
	if (h > 0) return m.newJob.hoursMinutes(h, String(min).padStart(2, '0'));
	if (min > 0) return m.newJob.minutes(min);
	return m.newJob.seconds(total);
}
