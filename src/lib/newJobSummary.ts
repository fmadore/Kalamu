// Pure helpers for the New job form: compatible task suggestions from shared eligibility rules,
// accurate Start summary (input count, actual data destinations including merge models, own
// servers, following analyses and kept-here projects, output summary), and inline Start blockers.
// No I/O, no IPC, no network requests.

import type { Catalog } from './bindings/Catalog.js';
import type { ExportFormat } from './bindings/ExportFormat.js';
import type { InspectedFile } from './bindings/InspectedFile.js';
import type { KeptProject } from './bindings/KeptProject.js';
import type { SetupBlocker } from './bindings/SetupBlocker.js';
import type { OutputDestination } from './bindings/OutputDestination.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { Task } from './bindings/Task.js';

import { costsNothing, providerName, providerNameOf, staysHere } from './catalogText.js';
import { duration } from './fileNotes.js';
import { listNames, type Messages } from './i18n/index.js';
import { MODES, type Mode, readsKind, type Rules } from './newJob.js';
import { type Draft, findModel } from './newJobModels.js';
import { pagesToRead } from './pageRanges.js';
import { baseName } from './paths.js';
import { whereWords } from './servers.js';
import type { SettingsTab } from './state.svelte.js';

/** Match source kinds only. New job resolves model eligibility for the selected task. */
export function compatibleModes(rules: Rules, files: InspectedFile[]): Mode[] {
	const kinds = new Set(files.flatMap((f) => (f.source ? [f.source.kind] : [])));
	return kinds.size
		? MODES.filter((mode) => [...kinds].every((kind) => readsKind(rules, mode, kind)))
		: [];
}

/** Where the current job's data goes, derived strictly from the active catalogue and set-ups. */
export interface DestinationSummary {
	kind: 'none' | 'local' | 'external' | 'mixed';
	text: string;
	/** Kept-here project badge when applicable, separate from the job's model destination. */
	keptNote: string | null;
	/** True when every chosen model (primary, merge, following) runs free on this computer. */
	allFreeHere: boolean;
}

type ProviderRole = 'primary' | 'merge' | 'analysis';

export function describeDestinations(o: {
	catalog: Catalog;
	fullCatalog: Catalog | null;
	drafts: Draft[];
	task: Task;
	mode: Mode;
	followingDraft: Draft | null;
	kept: boolean;
	keptName: string | null;
	offCatalog: boolean;
	m: Messages;
}): DestinationSummary {
	const {
		catalog,
		fullCatalog,
		drafts,
		task,
		mode,
		followingDraft,
		kept,
		keptName,
		offCatalog,
		m
	} = o;
	const s = m.newJob.summary;
	const keptNote = kept ? (keptName ? s.keptLockedOf(keptName) : s.keptLocked) : null;

	const roles: { provider: string; model: string; role: ProviderRole }[] = [];
	for (const d of drafts) {
		if (d.provider) roles.push({ provider: d.provider, model: d.model, role: 'primary' });
	}
	if (task === 'contents') {
		for (const d of drafts) {
			if (d.mergeProvider) {
				roles.push({ provider: d.mergeProvider, model: d.mergeModel, role: 'merge' });
			}
		}
	}
	if (followingDraft?.provider) {
		roles.push({
			provider: followingDraft.provider,
			model: followingDraft.model,
			role: 'analysis'
		});
	}

	if (offCatalog) {
		return { kind: 'external', text: s.keptBlocked, keptNote, allFreeHere: false };
	}
	if (roles.length === 0) {
		return { kind: 'none', text: s.noModelChosen, keptNote, allFreeHere: false };
	}

	const allFreeHere = roles.every(
		(r) =>
			r.model !== '' && costsNothing(catalog, r.provider, findModel(catalog, r.provider, r.model))
	);

	// Deduplicate providers while keeping the earliest role (primary > merge > analysis).
	const byProvider = new Map<string, ProviderRole>();
	for (const r of roles) {
		if (!byProvider.has(r.provider)) byProvider.set(r.provider, r.role);
	}

	let hasBuiltinLocal = false;
	const localServers: string[] = [];
	const externalLabels: string[] = [];

	for (const [id, role] of byProvider) {
		const inCatalog = catalog.providers.find((p) => p.id === id);
		const info = inCatalog ?? fullCatalog?.providers.find((p) => p.id === id);
		if (inCatalog && staysHere(catalog, id)) {
			if (info?.own) {
				localServers.push(providerName(info));
			} else {
				hasBuiltinLocal = true;
			}
			continue;
		}
		const baseLabel = info?.own
			? s.serverAt(providerName(info), whereWords(m, info.own))
			: info
				? providerName(info)
				: id;
		const label =
			role === 'merge'
				? s.forMerge(baseLabel)
				: role === 'analysis'
					? s.forAnalysis(baseLabel)
					: baseLabel;
		externalLabels.push(label);
	}

	if (externalLabels.length === 0) {
		return {
			kind: 'local',
			text: localServers.length > 0 ? s.staysHereVia(listNames(localServers)) : s.staysHere,
			keptNote,
			allFreeHere
		};
	}

	const targets = listNames(externalLabels);
	if (!hasBuiltinLocal && localServers.length === 0) {
		return {
			kind: 'external',
			text: mode === 'youtube' ? s.linkSentTo(targets) : s.sentTo(targets),
			keptNote,
			allFreeHere
		};
	}

	return {
		kind: 'mixed',
		text:
			localServers.length > 0
				? s.hereViaAndSentTo(listNames(localServers), targets)
				: s.hereAndSentTo(targets),
		keptNote,
		allFreeHere
	};
}

/** Compact count of the files or videos added, with known pages, duration or sample. */
export function summarizeInput(o: {
	sources: SourceFile[];
	mode: Mode;
	sample: boolean;
	paged: boolean;
	samplePages: number;
	sampleSpread: boolean;
	lengthUnknown: boolean;
	m: Messages;
}): string {
	const { sources, mode, sample, paged, samplePages, sampleSpread, lengthUnknown, m } = o;
	const s = m.newJob.summary;
	if (sources.length === 0) return mode === 'youtube' ? s.noVideosYet : s.noFilesYet;
	if (mode === 'youtube') return s.videos(sources.length);

	const parts: string[] = [];
	if (sources.length === 1 && (sources[0].pages?.length ?? 0) > 0) {
		parts.push(s.documentPages(sources[0].pages!.length));
	} else {
		parts.push(s.files(sources.length));
		const allPagedKinds = sources.every((src) => src.kind === 'pdf' || src.kind === 'image');
		const allKnownPages =
			allPagedKinds && sources.every((src) => src.page_count !== null || src.kind === 'image');
		if (allKnownPages) {
			// An image is one page. Where pages were chosen, those read of all there are.
			const count = sources.reduce((sum, src) => sum + (src.page_count ?? 1), 0);
			const read = sources.reduce((sum, src) => sum + (pagesToRead(src) ?? 1), 0);
			parts.push(read < count ? m.newJob.pagesReadOf(read, count) : m.newJob.pages(count));
		}
		const allMedia = sources.every((src) => src.kind === 'audio' || src.kind === 'video');
		if (allMedia) {
			if (lengthUnknown) {
				parts.push(m.newJob.estimateLength);
			} else {
				const totalMs = sources.reduce((sum, src) => sum + Number(src.duration_ms ?? 0), 0);
				if (totalMs > 0) parts.push(duration(totalMs, m));
			}
		}
	}

	if (sample && paged) {
		parts.push(sampleSpread ? s.sampleSpread(samplePages) : s.sampleFirst(samplePages));
	}
	return parts.join(' · ');
}

/** Compact output formats and destination line for the Start summary. */
export function summarizeOutput(o: {
	formats: ExportFormat[];
	destination: OutputDestination;
	needsFolder: boolean;
	m: Messages;
}): { text: string; folderPath: string | null } {
	const { formats: active, destination, needsFolder, m } = o;
	const s = m.newJob.summary;
	const formatText =
		active.length > 0 ? active.map((f) => s.shortFormat[f]).join(', ') : s.noFormat;
	const folderPath = destination.kind === 'folder' ? destination.path : null;
	const placeText =
		folderPath !== null
			? baseName(folderPath) || folderPath
			: needsFolder
				? s.folderNotChosen
				: m.newJob.besideSources;
	return { text: `${formatText} · ${placeText}`, folderPath };
}

export interface StartBlocker {
	text: string;
	unblock: { label: string; tab: SettingsTab } | null;
}

/**
 * Explains why Start is unavailable, covering every requirement of `ready` while preserving the
 * exact messages checked by existing end-to-end tests. Files being read are said by Start itself.
 */
export function resolveStartBlocker(o: {
	tooLong: string | null;
	notDownloaded: string | null;
	offCatalog: boolean;
	kept: boolean;
	keptBy: KeptProject | null;
	fromProject: boolean;
	catalog: Catalog;
	cannotRunHere: string | null;
	mode: Mode;
	drafts: Draft[];
	blockers: SetupBlocker[];
	sourcesCount: number;
	needsFolder: boolean;
	destination: OutputDestination;
	languageBlocker: string | null;
	questionMissing: boolean;
	needsQuestions: boolean;
	formatsCount: number;
	m: Messages;
}): StartBlocker | null {
	const { m } = o;
	if (o.tooLong) return { text: o.tooLong, unblock: null };
	if (o.notDownloaded !== null) {
		return {
			text: m.newJob.notDownloadedStart(o.notDownloaded),
			unblock: { label: m.newJob.openSettings, tab: 'offline' }
		};
	}
	if (o.cannotRunHere !== null)
		return { text: m.newJob.cannotRunHereStart(o.cannotRunHere), unblock: null };
	if (o.offCatalog) {
		return {
			text: o.keptBy && !o.fromProject ? m.newJob.keptStartOf(o.keptBy.name) : m.newJob.keptStart,
			unblock: null
		};
	}
	if (o.kept && o.drafts.length === 0) {
		return {
			text: m.projects.keptNone,
			unblock: { label: m.newJob.summary.openServers, tab: 'servers' }
		};
	}
	const key = o.blockers.find((b) => b.reason === 'key_missing');
	const setup = key && o.drafts[key.setup];
	if (key && setup) {
		const missingKey = key.merge ? setup.mergeProvider : setup.provider;
		return {
			text: m.newJob.noKey(providerNameOf(o.catalog, missingKey)),
			unblock: { label: m.newJob.summary.openKeys, tab: 'keys' }
		};
	}
	if (
		o.drafts.length === 0 ||
		o.blockers.some((b) => b.reason === 'no_model' || b.reason === 'cannot_read')
	) {
		return { text: m.newJob.summary.needModel, unblock: null };
	}
	if (o.sourcesCount === 0) {
		// The estimate already prompts for files. A link needs a different explanation.
		return o.mode === 'youtube' ? { text: m.newJob.summary.needLinks, unblock: null } : null;
	}
	if (o.blockers.some((b) => b.reason === 'needs_text'))
		return { text: m.newJob.summary.needText, unblock: null };
	if (o.needsFolder && o.destination.kind !== 'folder') {
		return { text: m.newJob.needFolder, unblock: null };
	}
	if (o.languageBlocker) return { text: o.languageBlocker, unblock: null };
	if (o.questionMissing) return { text: m.newJob.promptStep.questionNeeded, unblock: null };
	if (o.needsQuestions) return { text: m.decisions.chooseSet, unblock: null };
	if (o.formatsCount === 0) return { text: m.newJob.summary.needFormat, unblock: null };
	return null;
}
