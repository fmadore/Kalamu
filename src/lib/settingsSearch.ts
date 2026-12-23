// Settings search: builds a localized index of controls across all seven Settings tabs, ranks
// matches with accent-insensitive word matching and synonyms, and resolves the DOM control to
// focus once its tab opens. Never indexes user secrets, API key values, or personal server data.

import { currencyLabel, type Messages } from './i18n/index.js';
import { searchKey } from './languages.js';
import type { SettingsTab } from './state.svelte.js';

/** One searchable setting entry targeting a tab and control (or section heading fallback). */
export interface SettingsSearchEntry {
	id: string;
	tab: SettingsTab;
	title: string;
	section: string;
	description?: string;
	keywords: string;
	/** Element ID to target first (focused directly if interactive, else its primary control). */
	targetId: string;
	/** Section heading ID to focus when the specific control is absent (e.g. no GPU detected). */
	fallbackId?: string;
	/** Focus the heading itself rather than descending to the first button in the section. */
	focusHeading?: boolean;
	/** Retry briefly for an async control inside the section before falling back to the heading. */
	preferControl?: boolean;
}

export interface SettingsSearchOptions {
	/** Public cloud providers from the catalogue (id and display name only; never keys or secrets). */
	providers?: readonly { id: string; name: string }[];
	/** Whether to include the Support development section (omitted in Mac App Store builds). */
	includeSupport?: boolean;
}

/** Lowercase, accent-free text with punctuation collapsed to single spaces for token matching. */
export function normalizeSettingsQuery(text: string): string {
	return searchKey(text)
		.replace(/['’\-_/.,:;()]+/g, ' ')
		.replace(/\s+/g, ' ')
		.trim();
}

/** Builds the localized search index across all seven Settings tabs. */
export function buildSettingsIndex(
	m: Messages,
	options: SettingsSearchOptions = {}
): SettingsSearchEntry[] {
	const tabs = m.settings.tabs;
	const kw = m.settings.searchKeywords;
	const providers = options.providers ?? [];

	const entries: SettingsSearchEntry[] = [
		// API keys
		{
			id: 'keys-section',
			tab: 'keys',
			title: m.settings.keysTitle,
			section: tabs.keys,
			keywords: kw.keys,
			targetId: 'keys-title'
		},
		...providers.map((p) => ({
			id: `key-${p.id}`,
			tab: 'keys' as const,
			title: p.name,
			section: tabs.keys,
			description: m.settings.keysTitle,
			keywords: `${p.id} ${kw.keys}`,
			targetId: `settings-key-${p.id}`,
			fallbackId: 'keys-title'
		})),
		{
			id: 'keys-rate-limit',
			tab: 'keys',
			title: m.settings.perMinute,
			section: tabs.keys,
			keywords: kw.rateLimit,
			targetId: 'settings-rate-limit',
			fallbackId: 'keys-title'
		},

		// Offline models
		{
			id: 'offline-overview',
			tab: 'offline',
			title: m.settings.offlineTitle,
			section: tabs.offline,
			keywords: kw.offline,
			targetId: 'offline-title',
			focusHeading: true
		},
		{
			id: 'offline-graphics',
			tab: 'offline',
			title: m.settings.graphicsTitle,
			section: tabs.offline,
			keywords: kw.graphics,
			targetId: 'offline-hardware',
			fallbackId: 'offline-title'
		},
		{
			id: 'offline-whisper',
			tab: 'offline',
			title: m.settings.whisperTitle,
			section: tabs.offline,
			keywords: kw.whisper,
			targetId: 'offline-whisper',
			focusHeading: true,
			fallbackId: 'offline-title'
		},
		{
			id: 'offline-cohere',
			tab: 'offline',
			title: m.settings.cohereTitle,
			section: tabs.offline,
			keywords: kw.cohere,
			targetId: 'offline-cohere',
			focusHeading: true,
			fallbackId: 'offline-title'
		},
		{
			id: 'offline-gigaam',
			tab: 'offline',
			title: m.settings.gigaamTitle,
			section: tabs.offline,
			keywords: kw.gigaam,
			targetId: 'offline-gigaam',
			focusHeading: true,
			fallbackId: 'offline-title'
		},
		{
			id: 'offline-diarisation',
			tab: 'offline',
			title: m.settings.diarisationTitle,
			section: tabs.offline,
			keywords: kw.diarisation,
			targetId: 'offline-diarisation',
			focusHeading: true,
			fallbackId: 'offline-title'
		},
		{
			id: 'offline-tesseract',
			tab: 'offline',
			title: m.settings.tesseractTitle,
			section: tabs.offline,
			keywords: kw.tesseract,
			targetId: 'offline-tesseract',
			focusHeading: true,
			fallbackId: 'offline-title'
		},
		{
			id: 'offline-ocr',
			tab: 'offline',
			title: m.settings.ocrTitle,
			section: tabs.offline,
			keywords: kw.ocr,
			targetId: 'offline-ocr',
			focusHeading: true,
			fallbackId: 'offline-title'
		},
		{
			id: 'offline-llm',
			tab: 'offline',
			title: m.settings.llmTitle,
			section: tabs.offline,
			keywords: kw.llm,
			targetId: 'offline-task-analysis',
			focusHeading: true,
			fallbackId: 'offline-title'
		},
		{
			id: 'offline-decision',
			tab: 'offline',
			title: m.settings.decisionTitle,
			section: tabs.offline,
			keywords: kw.decision,
			targetId: 'offline-decision',
			focusHeading: true,
			fallbackId: 'offline-title'
		},
		{
			id: 'offline-embedding',
			tab: 'offline',
			title: m.settings.embeddingTitle,
			section: tabs.offline,
			keywords: kw.embedding,
			targetId: 'offline-embedding',
			focusHeading: true,
			fallbackId: 'offline-title'
		},
		{
			id: 'offline-ollama',
			tab: 'offline',
			title: m.settings.ollamaTitle,
			section: tabs.offline,
			keywords: kw.ollama,
			targetId: 'offline-ollama',
			fallbackId: 'offline-title'
		},

		// Ollama and other servers
		{
			id: 'servers-section',
			tab: 'servers',
			title: m.servers.title,
			section: tabs.servers,
			keywords: kw.ollama,
			targetId: 'servers-title',
			preferControl: true
		},
		{
			id: 'servers-add',
			tab: 'servers',
			title: m.servers.add,
			section: tabs.servers,
			keywords: kw.addServer,
			targetId: 'servers-add',
			fallbackId: 'servers-title',
			preferControl: true
		},

		// General (Appearance, language and text sizes first)
		{
			id: 'general-theme',
			tab: 'general',
			title: m.settings.theme,
			section: tabs.general,
			description: m.settings.appearanceTitle,
			keywords: kw.theme,
			targetId: 'settings-theme',
			fallbackId: 'look-settings'
		},
		{
			id: 'general-language',
			tab: 'general',
			title: m.settings.language,
			section: tabs.general,
			description: m.settings.appearanceTitle,
			keywords: kw.language,
			targetId: 'settings-language',
			fallbackId: 'look-settings'
		},
		{
			id: 'general-interface-size',
			tab: 'general',
			title: m.textSize.interface,
			section: tabs.general,
			description: m.settings.appearanceTitle,
			keywords: kw.interfaceSize,
			targetId: 'settings-interface-size',
			fallbackId: 'look-settings'
		},
		{
			id: 'general-reading-size',
			tab: 'general',
			title: m.textSize.reading,
			section: tabs.general,
			description: m.settings.appearanceTitle,
			keywords: kw.readingSize,
			targetId: 'settings-reading-size',
			fallbackId: 'look-settings'
		},
		{
			id: 'general-concurrency',
			tab: 'general',
			title: m.settings.concurrency,
			section: tabs.general,
			description: m.settings.jobsTitle,
			keywords: kw.concurrency,
			targetId: 'settings-concurrency',
			fallbackId: 'jobs-settings'
		},
		{
			id: 'general-catalog',
			tab: 'general',
			title: m.settings.catalogTitle,
			section: tabs.general,
			description: m.settings.catalogRefresh,
			keywords: kw.catalog,
			targetId: 'settings-catalog-refresh',
			fallbackId: 'catalog-settings'
		},
		{
			id: 'general-cli',
			tab: 'general',
			title: m.commandLine.title,
			section: tabs.general,
			keywords: kw.commandLine,
			targetId: 'command-line',
			preferControl: true
		},

		// Storage
		{
			id: 'storage-folder',
			tab: 'storage',
			title: m.storage.title,
			section: tabs.storage,
			keywords: kw.storage,
			targetId: 'storage-place',
			preferControl: true
		},
		{
			id: 'storage-move',
			tab: 'storage',
			title: m.storage.moveTitle,
			section: tabs.storage,
			keywords: kw.moveData,
			targetId: 'storage-move',
			fallbackId: 'storage-place',
			preferControl: true
		},
		{
			id: 'storage-stored-answers',
			tab: 'storage',
			title: m.settings.storageTitle,
			section: tabs.storage,
			description: m.settings.clearUnused,
			keywords: kw.storedAnswers,
			targetId: 'storage-settings',
			preferControl: true
		},
		{
			id: 'storage-safety-copies',
			tab: 'storage',
			title: m.database.title,
			section: tabs.storage,
			keywords: kw.safetyCopies,
			targetId: 'database-copies',
			preferControl: true
		},
		{
			id: 'storage-second-place',
			tab: 'storage',
			title: m.secondPlace.title,
			section: tabs.storage,
			keywords: kw.secondPlace,
			targetId: 'storage-second-place',
			fallbackId: 'database-copies',
			preferControl: true
		},

		// Spending
		{
			id: 'spending-currency',
			tab: 'spending',
			title: m.spending.currency,
			section: tabs.spending,
			description: m.spending.currencyTitle,
			keywords: kw.currency,
			targetId: 'spending-currency',
			fallbackId: 'spending-currency-title'
		},
		{
			id: 'spending-default-ceiling',
			tab: 'spending',
			title: m.spending.defaultCeiling(currencyLabel()),
			section: tabs.spending,
			description: m.spending.limitsTitle,
			keywords: kw.defaultCeiling,
			targetId: 'spending-default-ceiling',
			fallbackId: 'spending-limits'
		},
		{
			id: 'spending-month-ceiling',
			tab: 'spending',
			title: m.spending.monthCeiling(currencyLabel()),
			section: tabs.spending,
			description: m.spending.limitsTitle,
			keywords: kw.monthCeiling,
			targetId: 'spending-month-ceiling',
			fallbackId: 'spending-limits'
		},
		{
			id: 'spending-past-estimate',
			tab: 'spending',
			title: m.spending.pastEstimate,
			section: tabs.spending,
			description: m.spending.limitsTitle,
			keywords: kw.pastEstimate,
			targetId: 'spending-past-estimate',
			fallbackId: 'spending-limits'
		},
		{
			id: 'spending-report',
			tab: 'spending',
			title: m.spending.reportTitle,
			section: tabs.spending,
			description: m.spending.export,
			keywords: kw.spendingReport,
			targetId: 'spending-report',
			preferControl: true
		},

		// About
		{
			id: 'about-version',
			tab: 'about',
			title: m.settings.aboutTitle,
			section: tabs.about,
			keywords: kw.about,
			targetId: 'about',
			focusHeading: true
		},
		{
			id: 'about-diagnostics',
			tab: 'about',
			title: m.diagnostics.button,
			section: tabs.about,
			keywords: kw.diagnostics,
			targetId: 'settings-diagnostics',
			fallbackId: 'about'
		}
	];

	if (options.includeSupport !== false) {
		entries.push({
			id: 'about-support',
			tab: 'about',
			title: m.support.title,
			section: tabs.about,
			keywords: kw.support,
			targetId: 'support',
			focusHeading: true
		});
	}

	return entries;
}

/** Matches and ranks settings entries against a query, requiring every word to match somewhere. */
export function searchSettings(
	entries: readonly SettingsSearchEntry[],
	query: string,
	limit = 10
): SettingsSearchEntry[] {
	const q = normalizeSettingsQuery(query);
	if (!q) return [];
	const tokens = q.split(' ');
	const scored: { entry: SettingsSearchEntry; score: number; order: number }[] = [];

	entries.forEach((entry, order) => {
		const title = normalizeSettingsQuery(entry.title);
		const section = normalizeSettingsQuery(entry.section);
		const desc = entry.description ? normalizeSettingsQuery(entry.description) : '';
		const keywords = normalizeSettingsQuery(entry.keywords);
		const haystack = `${title} ${desc} ${keywords} ${section}`;

		if (!tokens.every((token) => haystack.includes(token))) return;

		let score = 0;
		if (title === q) score += 120;
		else if (title.startsWith(q)) score += 75;
		else if (title.includes(q)) score += 50;

		if (keywords.includes(q)) score += 30;
		if (desc.includes(q)) score += 20;

		const titleWords = title.split(' ');
		const keywordWords = keywords.split(' ');
		for (const token of tokens) {
			if (titleWords.some((w) => w === token)) score += 30;
			else if (titleWords.some((w) => w.startsWith(token))) score += 20;
			else if (title.includes(token)) score += 12;

			if (keywordWords.some((w) => w === token)) score += 18;
			else if (keywordWords.some((w) => w.startsWith(token))) score += 10;
			else if (keywords.includes(token)) score += 5;

			if (desc.includes(token)) score += 6;
			if (section.includes(token)) score += 4;
		}

		scored.push({ entry, score, order });
	});

	scored.sort((a, b) => b.score - a.score || a.order - b.order);
	return scored.slice(0, limit).map((item) => item.entry);
}

const CONTROL_SELECTOR =
	'input:not([type="hidden"]):not(:disabled), select:not(:disabled), textarea:not(:disabled), button:not(:disabled):not(.term), summary';

function isUsableControl(el: Element): el is HTMLElement {
	if (!(el instanceof HTMLElement)) return false;
	if (el.closest('[hidden], h2, h3, h4')) return false;
	const popover = el.closest('[popover]');
	if (popover) {
		try {
			if (!popover.matches(':popover-open')) return false;
		} catch {
			return false;
		}
	}
	return true;
}

function firstControlIn(root: ParentNode): HTMLElement | null {
	for (const el of root.querySelectorAll(CONTROL_SELECTOR)) {
		if (isUsableControl(el)) return el;
	}
	return null;
}

function firstControlAfterHeading(heading: HTMLElement): HTMLElement | null {
	if (heading.tagName === 'H2') {
		const section = heading.closest('section');
		if (section) return firstControlIn(section);
	}
	const level = Number(heading.tagName[1] ?? 3);
	let sib = heading.nextElementSibling;
	while (sib) {
		if (/^H[1-6]$/.test(sib.tagName) && Number(sib.tagName[1]) <= level) break;
		if (sib.matches(CONTROL_SELECTOR) && isUsableControl(sib)) return sib;
		const nested = firstControlIn(sib);
		if (nested) return nested;
		sib = sib.nextElementSibling;
	}
	return null;
}

/**
 * Resolves the element to focus for a search result inside `#settings-panel`.
 * Looks up stable IDs independently of labels or translations. When
 * `allowFallback` is false, returns `null` for headings that expect an async control to appear.
 */
export function resolveSettingsTarget(
	panel: HTMLElement,
	entry: SettingsSearchEntry,
	allowFallback: boolean
): HTMLElement | null {
	const byId = document.getElementById(entry.targetId);
	if (byId && panel.contains(byId)) {
		if (byId.matches(CONTROL_SELECTOR) && isUsableControl(byId)) return byId;
		if (/^H[2-4]$/.test(byId.tagName)) {
			if (entry.focusHeading) return byId;
			const control = firstControlAfterHeading(byId);
			if (control) return control;
			return allowFallback || !entry.preferControl ? byId : null;
		}
		const nested = firstControlIn(byId);
		if (nested) return nested;
		if (allowFallback) return byId;
	}

	if (allowFallback && entry.fallbackId) {
		const fallback = document.getElementById(entry.fallbackId);
		if (fallback && panel.contains(fallback)) return fallback;
	}

	return null;
}
