// A pretend back end for looking at the interface in a plain browser during development
// (`npm run dev`, then open http://localhost:5173/?mock). It answers commands with sample data
// through Tauri's own IPC mock. Never loaded in the desktop app or in a production build.

import { mockIPC, mockWindows } from '@tauri-apps/api/mocks';
import type { Catalog } from '../bindings/Catalog.js';
import type { EstimateRequest } from '../bindings/EstimateRequest.js';
import type { Job } from '../bindings/Job.js';
import type { NewJob } from '../bindings/NewJob.js';
import type { Memo } from '../bindings/Memo.js';
import type { Pipeline } from '../bindings/Pipeline.js';
import type { Preset } from '../bindings/Preset.js';
import type { OwnServer } from '../bindings/OwnServer.js';
import type { SourceFile } from '../bindings/SourceFile.js';
import type { Settings } from '../bindings/Settings.js';
import type { TaskRules } from '../bindings/TaskRules.js';
import { layout } from '../review.svelte.js';
import catalogJson from '../../../crates/catalog/catalog.json';
import taskRulesJson from './taskRules.json';
import { keptHolding, PROJECT_ID, projectCommand, seedProjects } from './mockProjects.js';
import { newFilesCommand } from './mockNewFiles.js';
import { handoffCommand } from './mockHandoff.js';
import { literatureCommand } from './mockLiterature.js';
import {
	bibliographyJobCommand,
	pagesCommand,
	publicationRead,
	publicationsPicked
} from './mockBibliography.js';
import { matrixCommand } from './mockMatrix.js';
import { originalsCommand } from './mockOriginals.js';
import { projectFileCommand } from './mockProjectFile.js';
import { referencesCommand } from './mockReferences.js';
import { NO_RESULT } from './noResult.js';
import { enlarge, largeRows } from './mockLarge.js';
import { profileCommand } from './mockProfiles.js';
import { readingCommand } from './mockReading.js';
import { searchCommand } from './mockSearch.js';
import { meaningCommand, projectsPreparing } from './mockMeaning.js';
import { collectionsOf } from './mockProjects.js';
import { queueCommand } from './mockQueue.js';
import { analysisJob, audioJob, job, recording, source, summaries, video } from './mockJobs.js';
import { jobCommand, keptPiece } from './mockJobCommand.js';
import { labelledJobCommand } from './mockLabelled.js';
import { evidenceCommand } from './mockEvidence.js';
import { interviewCommand } from './mockInterview.js';
import { inspectedText, TEXTS } from './mockTexts.js';
import { themesCommand } from './mockThemes.js';
import { interviewLength, textLength } from './mockInterviewLong.js';
import { screeningLength } from './mockScreening.js';
import { passageCommand } from './mockPassages.js';
import { regionCommand } from './mockDrawn.js';
import { regionReadingCommand } from './mockRegionReadings.js';
import { reuseCommand } from './mockReuse.js';
import { presetCommand, samplePipelines } from './mockPresets.js';
import { seedWorkflows, workflowCommand } from './mockWorkflows.js';
import { translationCommand } from './mockTranslated.js';
import { registerChecksCommand } from './mockRegisterChecks.js';
import { importedCommand, isSubtitles } from './mockImported.js';
import { importedOcrCommand, isOcrXml } from './mockImportedOcr.js';
import { unitCommand } from './mockUnits.js';
import { mockImageDocument, PHOTO_FOLDER, PHOTOS } from './mockPages.js';
import {
	BOX,
	BOX_PHOTOS,
	keptFor,
	photoCommand,
	READING_ROOM,
	READING_ROOM_PHOTOS
} from './mockPhotos.js';
import { libraryCommand } from './mockLibrary.js';
import { sampleCommand } from './mockSample.js';
import { answersAwaited } from './mockAsking.js';
import { installClose, windowCommand } from './mockWindow.js';
import { diagnosticsCommand } from './mockDiagnostics.js';
import { questionsCommand } from './mockQuestions.js';
import { decisionCommand, decisionCost } from './mockDecisions.js';
import { chosenPages, jobPrice, pagesRead } from './mockEstimate.js';
import decisionModelsJson from './decisionModels.json';
import { databaseCommand, unreadableJobs } from './mockDatabase.js';
import { spendingCommand } from './mockSpending.js';
import { storageCommand } from './mockStorage.js';
import { commandLineCommand } from './mockCommandLine.js';
import { paceOf } from './mockLoads.js';
import { modelsCommand } from './mockModels.js';
import { ollamaCommand } from './mockOllama.js';
import { CHOICE_COMMANDS, choicesCommand, readinessOf } from './mockChoices.js';
import { startsCommand } from './mockStarts.js';
import {
	keyless,
	serverCommand,
	serverHere,
	serverPrice,
	withServerRules,
	withServers
} from './mockServers.js';

/** The bundled catalogue as the app hands it to the interface (`Catalog::for_interface`): its
 * decision models among the others, written by `cargo test`. */
const catalog = {
	...(catalogJson as unknown as Catalog),
	models: [
		...(catalogJson as unknown as Catalog).models,
		...(decisionModelsJson as unknown as Catalog['models'])
	],
	decision_models: []
} as Catalog;
/** The engine's rules for the bundled catalogue, written by `cargo test`. */
const taskRules = taskRulesJson as TaskRules[];

export { mockBroken, mockDragging, mockView } from './mockViews.js';

declare global {
	interface Window {
		/** The last job New job asked for, whichever part of the sample data answers it. */
		__kalamuJobAsked?: NewJob;
		/** Every prompt Prompts saved, as sent, for the end-to-end tests. */
		__kalamuPresetsSaved?: Preset[];
		/** The question sets Prompts › Question sets exported, and where, for the end-to-end tests. */
		__kalamuQuestionsExported?: { ids: string[]; path: string };
	}
}

export function installMock(): void {
	const params = new URLSearchParams(location.search);
	// `compare`: open the review with the compared text beside it.
	if (params.has('compare') && !layout.compare) layout.toggleCompare();
	// `open=deux`: open the readings of the highlighted words with that text.
	const open = params.get('open');
	if (open) {
		setTimeout(() => {
			const lemma = [...document.querySelectorAll<HTMLElement>('.mark')].find(
				(l) => l.textContent === open
			);
			lemma?.click();
		}, 2500);
	}
	mockWindows('main');
	// `docs=12`: as many documents in the sample project, enough for a map.
	const more = Math.max(0, Number(params.get('docs') ?? 0) - 4);
	seedProjects({
		job,
		audioJob,
		analysisJob,
		extras: [
			{
				...source,
				id: '00000000-0000-0000-0000-0000000000f1',
				path: 'C:\\Archives\\Letters\\lettre-gouverneur-1956.jpg',
				file_name: 'lettre-gouverneur-1956.jpg',
				kind: 'image',
				page_count: 1
			},
			{
				...source,
				id: '00000000-0000-0000-0000-0000000000f2',
				path: 'C:\\Archives\\Letters\\lettre-1912-pere-eric.pdf',
				file_name: 'lettre-1912-pere-eric.pdf',
				page_count: 4
			},
			...Array.from({ length: more }, (_, i) => ({
				...source,
				id: `00000000-0000-0000-0000-0000000001${String(i).padStart(2, '0')}`,
				path: `C:\\Archives\\Journal\\journal-1958-${String(i + 1).padStart(2, '0')}.pdf`,
				file_name: `journal-1958-${String(i + 1).padStart(2, '0')}.pdf`,
				page_count: 2
			}))
		]
	});
	seedWorkflows(...samplePipelines(), summaries[0], source);
	// `idle`: no Whisper download running, so the other models' downloads can start.
	const whisperDownloading = !params.has('idle');
	// The first launch: `keys=none`, no key saved; `offline=none`, nothing installed offline, or
	// `offline=one`, a single Whisper model.
	const savedKeys = new Set(
		params.get('keys') === 'none'
			? []
			: catalog.providers.filter((p) => p.id !== 'openai').map((p) => p.id)
	);
	const offline = params.get('offline');
	const installedOffline = (installed: boolean, first = false): boolean =>
		offline === 'none' ? false : offline === 'one' ? first : installed;
	// The search by meaning's model: a download takes a second and a half here.
	const embedding = { installed: false, downloading: false, received: 0 };
	const downloadEmbedding = (): Promise<null> => {
		Object.assign(embedding, { downloading: true, received: 120_000_000 });
		return new Promise((resolve) =>
			setTimeout(() => {
				Object.assign(embedding, { installed: embedding.downloading, downloading: false });
				embedding.received = 0;
				resolve(null);
			}, 1500)
		);
	};
	// Offline speaker labelling: installed by default when offline models are installed, unless
	// `?diarisation=none` asks to test the not-yet-downloaded state.
	const diarisation = {
		installed: params.get('diarisation') === 'none' ? false : installedOffline(true),
		downloading: false,
		received: 0
	};
	const downloadDiarisation = (): Promise<null> => {
		Object.assign(diarisation, { downloading: true, received: 14_000_000 });
		return new Promise((resolve) =>
			setTimeout(() => {
				Object.assign(diarisation, { installed: diarisation.downloading, downloading: false });
				diarisation.received = 0;
				resolve(null);
			}, 400)
		);
	};
	// `?graphics=two`: two graphics cards, as on a computer whose Radeon drives the screens beside
	// an NVIDIA card with more memory, offered as a choice in Settings › Offline models. The one
	// in use follows the choice saved, else Kalamu's own (the first).
	const cards =
		params.get('graphics') === 'two' ? ['NVIDIA GeForce RTX 4070', 'AMD Radeon RX 6600'] : [];
	let cardChosen: string | null = null;
	const answer = (cmd: string, args?: unknown): unknown => {
		const a = (args ?? {}) as Record<string, unknown>;
		if (cmd === 'save_settings') {
			cardChosen = (a.settings as Settings).graphics_processor;
		}
		// Every job New job asks for, for the end-to-end tests to compare what is sent.
		if (cmd === 'create_job') window.__kalamuJobAsked = structuredClone(a.job) as NewJob;
		if (cmd === 'save_preset') {
			const saved = structuredClone(a.preset) as Preset;
			window.__kalamuPresetsSaved = [...(window.__kalamuPresetsSaved ?? []), saved];
		}
		const chosen = CHOICE_COMMANDS.includes(cmd)
			? choicesCommand(cmd, a, {
					catalog: () => withServers(catalog),
					rules: () => withServerRules(taskRules),
					...readinessOf(
						withServers(catalog),
						answer('key_status', {}) as import('../bindings/KeyStatus.js').KeyStatus[],
						answer('offline_status', {}) as import('../bindings/OfflineStatus.js').OfflineStatus
					),
					settings: () => presetCommand('get_settings', {}) as Settings,
					schema: (id) =>
						(presetCommand('list_presets', {}) as Preset[]).find((p) => p.id === id)?.schema
				})
			: undefined;
		if (chosen !== undefined) return chosen;
		const started = startsCommand(
			cmd,
			a,
			withServers(catalog),
			() => presetCommand('get_settings', {}) as Settings
		);
		if (started !== undefined) return started;
		const questioned = questionsCommand(cmd, a);
		if (questioned !== undefined) return questioned;
		const checked = registerChecksCommand(cmd, a);
		if (checked !== undefined) return checked;
		const decided = decisionCommand(cmd, a);
		if (decided !== undefined) return decided;
		const labelled = labelledJobCommand(cmd, a);
		if (labelled !== undefined) return labelled;
		const windowed = windowCommand(cmd, a);
		if (windowed !== undefined) return windowed;
		const diagnosed = diagnosticsCommand(cmd, a);
		if (diagnosed !== undefined) return diagnosed;
		const database = databaseCommand(cmd, a);
		if (database !== undefined) return database;
		const spent = spendingCommand(cmd, a);
		if (spent !== undefined) return spent;
		const stored = storageCommand(cmd, a);
		if (stored !== undefined) return stored;
		const commandLine = commandLineCommand(cmd);
		if (commandLine !== undefined) return commandLine;
		const ollama = ollamaCommand(cmd, a, () => serverCommand('list_servers', {}) as OwnServer[]);
		if (ollama !== undefined) return ollama;
		const server = serverCommand(cmd, a);
		if (server !== undefined) return server;
		const filed = projectFileCommand(cmd, a);
		if (filed !== undefined) return filed;
		const refound = originalsCommand(cmd, a);
		if (refound !== undefined) return refound;
		const cameIn = newFilesCommand(cmd, a, job);
		if (cameIn !== undefined) return cameIn;
		const handed = handoffCommand(
			cmd,
			a,
			() => presetCommand('list_pipelines', {}) as Pipeline[],
			analysisJob
		);
		if (handed !== undefined) return handed;
		const compared = matrixCommand(
			cmd,
			a,
			analysisJob,
			() => presetCommand('list_pipelines', {}) as Pipeline[],
			() => themesCommand('list_memos', { project: PROJECT_ID }) as Memo[]
		);
		if (compared !== undefined) return compared;
		const publication = literatureCommand(cmd, a);
		if (publication !== undefined) return publication;
		const cited = bibliographyJobCommand(cmd, a);
		if (cited !== undefined) return cited;
		const translated = translationCommand(cmd, a);
		if (translated !== undefined) return translated;
		const imported = importedCommand(cmd, a);
		if (imported !== undefined) return imported;
		const importedOcr = importedOcrCommand(cmd, a);
		if (importedOcr !== undefined) return importedOcr;
		const paged = pagesCommand(cmd, a);
		if (paged !== undefined) return paged;
		// `?long` and `?sample` only: a sample first, its rest and its comparison.
		const sampled = sampleCommand(cmd, a);
		if (sampled !== undefined) return sampled;
		const profile = profileCommand(cmd, a);
		if (profile !== undefined) return profile;
		const referenced = referencesCommand(cmd, a);
		if (referenced !== undefined) return referenced;
		const project = projectCommand(cmd, a);
		if (project !== undefined) return project;
		const workflow = workflowCommand(cmd, a);
		if (workflow !== undefined) return workflow;
		const queue = queueCommand(cmd, a);
		if (queue !== undefined) return queue;
		const unit = unitCommand(cmd, a);
		if (unit !== undefined) return unit;
		const found = searchCommand(cmd, a);
		if (found !== undefined) return found;
		const modelled = modelsCommand(cmd, a);
		if (modelled !== undefined) return modelled;
		const read = readingCommand(cmd, a);
		if (read !== undefined) return read;
		const reused = reuseCommand(cmd, a);
		if (reused !== undefined) return reused;
		const meant = meaningCommand(cmd, a, collectionsOf);
		if (meant !== undefined) return meant;
		const preset = presetCommand(cmd, a);
		if (preset !== undefined) return preset;
		const passage = passageCommand(
			cmd,
			a,
			keptPiece,
			(id) => catalog.providers.find((p) => p.id === id)?.local === true
		);
		if (passage !== undefined) return passage;
		const reread = regionReadingCommand(
			cmd,
			a,
			keptPiece,
			(id) => catalog.providers.find((p) => p.id === id)?.local === true
		);
		if (reread !== undefined) return reread;
		const region = regionCommand(cmd, a);
		if (region !== undefined) return region;
		const interview = interviewCommand(cmd, a);
		if (interview !== undefined) return interview;
		const evidence = evidenceCommand(cmd, a);
		if (evidence !== undefined) return evidence;
		const themed = themesCommand(cmd, a);
		if (themed !== undefined) return themed;
		const jobAnswer = jobCommand(cmd, a);
		if (jobAnswer !== undefined) return jobAnswer;
		const photoAnswer = photoCommand(cmd, a);
		if (photoAnswer !== undefined) return photoAnswer;
		const libraryAnswer = libraryCommand(cmd, a);
		if (libraryAnswer !== undefined) return libraryAnswer;
		switch (cmd) {
			// One job's row, as the list gives it.
			case 'job_summary': {
				const listed = answer('list_jobs', {}) as import('../bindings/JobSummary.js').JobSummary[];
				const row = listed.find((j) => j.id === a.id);
				if (!row) throw { id: 'job.not_found', detail: null };
				return row;
			}
			// The kept project a job's work would touch, by the job as the mock gives it.
			case 'job_kept_here': {
				const found = answer('get_job', { id: a.jobId }) as Job | undefined;
				const sources = (found?.sources ?? []).filter(
					(s) => a.sourceId == null || s.id === a.sourceId
				);
				return keptHolding(String(a.jobId), sources);
			}
			// A REFI-QDA project (#285): where it went, for the tests.
			case 'export_qda':
				(window as unknown as { __kalamuQda?: unknown }).__kalamuQda = a;
				return { written: true, left_out: [] };
			// Files chosen for new work, by their bytes alone: no job holds them yet.
			case 'sources_kept_here':
				return keptHolding('', (a.sources ?? []) as SourceFile[]);
			case 'app_info':
				return {
					version: '0.1.0',
					data_dir: 'C:\\Users\\you\\AppData\\Local\\Kalamu Data',
					logs_dir: '',
					interrupted: [],
					system_languages: [...navigator.languages],
					// `?app-store`: simulate the sandboxed Mac App Store build.
					app_store: new URLSearchParams(location.search).has('app-store'),
					// `?set-aside`: the settings file could not be read at this launch.
					settings_set_aside: new URLSearchParams(location.search).has('set-aside')
						? 'C:\\Users\\you\\AppData\\Local\\Kalamu Data\\settings.json.bad'
						: null,
					// `?servers-aside`: neither could the list of servers.
					servers_set_aside: new URLSearchParams(location.search).has('servers-aside')
						? 'C:\\Users\\you\\AppData\\Local\\Kalamu Data\\servers.json.bad'
						: null,
					unreadable_jobs: unreadableJobs()
				};
			case 'get_catalog':
				return withServers(catalog);
			// `?catalog-refused`: the last model list downloaded failed its checks.
			case 'catalog_refused':
				return new URLSearchParams(location.search).has('catalog-refused');
			case 'task_rules':
				return withServerRules(taskRules);
			// `?release`: the model list names a release newer than this copy.
			case 'newer_release':
				return new URLSearchParams(location.search).has('release')
					? { version: '1.6.0', url: 'https://github.com/fmadore/Kalamu/releases/tag/v1.6.0' }
					: null;
			case 'clear_unused_results':
				return { results: 1284, bytes: 48_620_000 };
			// `?unused=0`: nothing to clear, said without asking.
			case 'unused_results':
				return new URLSearchParams(location.search).get('unused') === '0'
					? { results: 0, bytes: 0 }
					: { results: 1284, bytes: 48_620_000 };
			case 'offline_status':
				return {
					engines: [
						{
							name: 'whisper',
							task: 'audio_transcription',
							available: true,
							models: catalog.models
								.filter((mod) => mod.provider === 'whisper')
								.map((mod, i) => ({
									id: mod.id,
									bytes: [574_041_195, 1_081_140_203, 190_085_487, 59_707_625][i] ?? 0,
									installed: installedOffline(i === 0, i === 0),
									downloading: i === 2 && whisperDownloading && offline === null,
									downloaded_bytes: i === 2 ? 71_000_000 : 0,
									in_use: false,
									languages: []
								}))
						},
						{
							name: 'cohere',
							task: 'audio_transcription',
							available: true,
							models: catalog.models
								.filter((mod) => mod.provider === 'cohere-transcribe')
								.map((mod, i) => ({
									id: mod.id,
									bytes: [527_797_280, 1_404_711_296][i] ?? 0,
									installed: installedOffline(i === 0),
									downloading: false,
									downloaded_bytes: 0,
									in_use: false,
									languages: []
								}))
						},
						{
							name: 'gigaam',
							task: 'audio_transcription',
							available: true,
							models: catalog.models
								.filter((mod) => mod.provider === 'gigaam')
								.map((mod) => ({
									id: mod.id,
									bytes: 827_548_800,
									installed: installedOffline(false),
									downloading: false,
									downloaded_bytes: 0,
									in_use: false,
									languages: []
								}))
						},
						{
							name: 'omnilingual',
							task: 'audio_transcription',
							available: true,
							models: catalog.models
								.filter((mod) => mod.provider === 'omnilingual')
								.map((mod) => ({
									id: mod.id,
									bytes: 1_032_330_069,
									installed: installedOffline(false),
									downloading: false,
									downloaded_bytes: 0,
									in_use: false,
									languages: []
								}))
						},
						{
							name: 'diarisation',
							task: null,
							available: true,
							models: [
								{
									id: 'speaker-diarisation',
									bytes: 32_523_222,
									installed: diarisation.installed,
									downloading: diarisation.downloading,
									downloaded_bytes: diarisation.received,
									in_use: false,
									languages: []
								}
							]
						},
						// French and English downloaded, the Latin script model not yet.
						{
							name: 'tesseract',
							task: 'text_extraction',
							available: true,
							models: [
								['tesseract-fra', ['fr'], 3_972_885, true],
								['tesseract-eng', ['en'], 15_400_601, true],
								['tesseract-ara', ['ar'], 12_603_724, false],
								['tesseract-heocr-r8b', ['he-x-oldprint'], 3_633_477, false],
								['tesseract-latin', ['ha', 'mos', 'wo', 'bm', 'dyu'], 101_402_885, false]
							].map(([id, languages, bytes, installed]) => ({
								id: id as string,
								bytes: bytes as number,
								installed: installedOffline(installed as boolean),
								downloading: false,
								downloaded_bytes: 0,
								in_use: false,
								languages: languages as string[]
							}))
						},
						// LightOnOCR downloaded and timed on this computer; GLM-OCR's download stopped
						// part-way, what it received kept.
						{
							name: 'ocr',
							task: 'text_extraction',
							available: true,
							models: [
								['lightonocr-3-1b', 1_088_895_872, true, 0],
								['lightonocr-3-4b', 4_849_297_920, false, 0],
								['glm-ocr', 1_434_837_056, false, 512_000_000],
								['soma-1x-lite', 2_680_238_368, false, 0],
								['german-handwriting-1b', 1_468_348_704, false, 0],
								['nuqta-ocr-0.8b', 1_077_594_432, false, 0],
								['urdu-nastaliq-2b', 2_653_822_528, false, 0]
							].map(([id, bytes, installed, kept]) => ({
								id: id as string,
								bytes: bytes as number,
								installed: installedOffline(installed as boolean),
								downloading: false,
								downloaded_bytes: kept as number,
								in_use: false,
								languages: []
							}))
						},
						// Gemma 4 E4B downloaded, E2B and larger curated tiers not.
						{
							name: 'language',
							task: 'analysis',
							available: true,
							models: [
								['gemma-4-e4b', 6_146_493_536, true],
								['gemma-4-e2b', 4_336_349_920, false],
								['gemma-4-12b', 7_150_994_912, false],
								['afrique-qwen-8b', 5_027_784_608, false],
								['sunflower-9b', 5_681_010_912, false],
								['gemma-4-26b', 15_634_191_744, false],
								['gemma-4-31b', 18_851_727_936, false],
								['qwen-4-35b-a3b', 38_207_465_984, false],
								['mistral-5-nano', 55_209_830_784, false]
							].map(([id, bytes, installed]) => ({
								id: id as string,
								bytes: bytes as number,
								installed: installedOffline(installed as boolean),
								downloading: false,
								downloaded_bytes: 0,
								in_use: false,
								languages: []
							}))
						},
						// The decision models for quick decisions, not downloaded.
						{
							name: 'decision',
							task: 'quick_decision',
							available: true,
							models: [
								{
									id: 'd1-2b',
									bytes: 2_049_273_920,
									installed: installedOffline(false),
									downloading: false,
									downloaded_bytes: 0,
									in_use: false,
									languages: []
								},
								{
									id: 'd1-omni-2b',
									bytes: 2_172_347_072,
									installed: installedOffline(false),
									downloading: false,
									downloaded_bytes: 0,
									in_use: false,
									languages: []
								},
								{
									id: 'nemotron-3.5-decision-8b',
									bytes: 5_765_711_136,
									installed: installedOffline(false),
									downloading: false,
									downloaded_bytes: 0,
									in_use: false,
									languages: []
								}
							]
						},
						// The search by meaning's model, not downloaded until asked.
						{
							name: 'embedding',
							task: null,
							available: true,
							models: [
								{
									id: 'embeddinggemma-2',
									bytes: 309_855_456,
									installed: embedding.installed,
									downloading: embedding.downloading,
									downloaded_bytes: embedding.received,
									in_use: false,
									languages: []
								},
								{
									id: 'embeddinggemma-2-media',
									bytes: 554_821_056,
									installed: installedOffline(false),
									downloading: false,
									downloaded_bytes: 0,
									in_use: false,
									languages: []
								}
							]
						}
					],
					tesseract_version: '5.5.2',
					ocr_seconds_per_page: { 'lightonocr-3-1b': 38.4 },
					ocr_devices: {
						'lightonocr-3-1b': 'cpu',
						'lightonocr-3-4b': 'cpu',
						'glm-ocr': 'cpu',
						'soma-1x-lite': 'cpu',
						'german-handwriting-1b': 'cpu',
						'nuqta-ocr-0.8b': 'cpu',
						'urdu-nastaliq-2b': 'cpu'
					},
					ocr_graphics_processor:
						cardChosen !== null && cards.includes(cardChosen) ? cardChosen : (cards[0] ?? null),
					graphics_processors: cards,
					llm_devices: {
						'gemma-4-e4b': 'cpu',
						'gemma-4-e2b': 'cpu',
						'gemma-4-12b': 'cpu',
						'afrique-qwen-8b': 'cpu',
						'sunflower-9b': 'cpu',
						'gemma-4-26b': 'cpu',
						'gemma-4-31b': 'cpu',
						'qwen-4-35b-a3b': 'cpu',
						'mistral-5-nano': 'cpu'
					},
					llm_licence: {
						name: 'Mistral 5 Ecosystem Open-Weight License',
						url: 'https://huggingface.co/ggml-org/NemoChonk-Nano-95B-A7B-Preview-GGUF/blob/f3fb9c7ea5b4f026692ac12c81666e7692a6ed2b/LICENSE.md'
					},
					decision_licence: {
						name: 'LFM Open License v1.0',
						url: 'https://huggingface.co/LiquidAI/d1-2B-GGUF/blob/929bede74eacc1f46df9785207e979717818c639/LICENSE'
					},
					// With `?offline=none` nothing here runs a job; otherwise Whisper's first model does.
					can_work: installedOffline(true, true),
					missing_cpu: [],
					hardware: {
						system_memory_bytes: 16 * 1024 * 1024 * 1024,
						graphics_name: cards[0] ?? null,
						graphics_memory_bytes: cards.length > 0 ? 8 * 1024 * 1024 * 1024 : null,
						unified_memory: false,
						graphics_active: cards.length > 0
					},
					model_usability: {
						'lightonocr-3-1b': {
							level: 'good',
							reason: 'fits_graphics_memory',
							recommended_memory_gb: 8
						},
						'lightonocr-3-4b': {
							level: 'good',
							reason: 'fits_graphics_memory',
							recommended_memory_gb: 16
						},
						'gemma-4-e2b': {
							level: 'good',
							reason: 'fits_graphics_memory',
							recommended_memory_gb: 8
						},
						'gemma-4-e4b': {
							level: 'good',
							reason: 'fits_graphics_memory',
							recommended_memory_gb: 8
						},
						'gemma-4-12b': {
							level: 'tight',
							reason: 'partial_graphics_offload',
							recommended_memory_gb: 16
						},
						'afrique-qwen-8b': {
							level: 'tight',
							reason: 'partial_graphics_offload',
							recommended_memory_gb: 16
						},
						'sunflower-9b': {
							level: 'tight',
							reason: 'partial_graphics_offload',
							recommended_memory_gb: 16
						},
						'gemma-4-26b': {
							level: 'unlikely',
							reason: 'not_enough_memory',
							recommended_memory_gb: 32
						},
						'gemma-4-31b': {
							level: 'unlikely',
							reason: 'not_enough_memory',
							recommended_memory_gb: 32
						},
						'qwen-4-35b-a3b': {
							level: 'unlikely',
							reason: 'not_enough_memory',
							recommended_memory_gb: 64
						},
						'mistral-5-nano': {
							level: 'unlikely',
							reason: 'not_enough_memory',
							recommended_memory_gb: 96
						},
						'nemotron-3.5-decision-8b': {
							level: 'tight',
							reason: 'partial_graphics_offload',
							recommended_memory_gb: 16
						}
					}
				};
			case 'download_model':
				// Any other model: a shell slow to start the download, which then fails, as the
				// row's pending state must cover (#388).
				return a.id === 'embeddinggemma-2'
					? downloadEmbedding()
					: a.id === 'speaker-diarisation'
						? downloadDiarisation()
						: new Promise((_, reject) =>
								setTimeout(() => reject({ id: 'offline.download', detail: 'HTTP 503' }), 1500)
							);
			case 'cancel_model_download':
				Object.assign(embedding, { downloading: false, received: 0 });
				Object.assign(diarisation, { downloading: false, received: 0 });
				return null;
			case 'remove_model':
				if (a.id === 'embeddinggemma-2') embedding.installed = false;
				if (a.id === 'speaker-diarisation') diarisation.installed = false;
				return null;
			case 'key_status':
				// As the app says it (`commands/keys.rs`): an engine on this computer needs no key.
				return withServers(catalog).providers.map((p) => ({
					provider: p.id,
					saved: savedKeys.has(p.id) || keyless(p.id) || p.local === true,
					local: p.local === true
				}));
			case 'set_api_key':
				savedKeys.add(a.provider as string);
				return null;
			case 'clear_api_key':
				savedKeys.delete(a.provider as string);
				return null;
			case 'estimate_cost': {
				const request = a.request as EstimateRequest;
				window.__kalamuEstimates = [...(window.__kalamuEstimates ?? []), request];
				const isLocal = (provider: string) =>
					catalog.providers.some((p) => p.id === provider && p.local);
				/** Mistral stands for a model with no published price. */
				const priced = (provider: string, id: string) => {
					const model = catalog.models.find((m) => m.provider === provider && m.id === id);
					const usd = model && provider !== 'mistral' ? jobPrice(model, request) : null;
					return { usd, economy_usd: usd === null ? null : usd / 2 };
				};
				const rows = request.setups.map((s) => ({
					provider: s.provider,
					model: s.model,
					pages: pagesRead(request),
					merge: false,
					estimate: isLocal(s.provider)
						? { usd: 0, economy_usd: null }
						: serverPrice(s.provider, s.model) !== undefined
							? { usd: serverPrice(s.provider, s.model) ?? null, economy_usd: null }
							: priced(s.provider, s.model),
					// Nothing to pay on this computer, as the engine says it (#412).
					nothing_to_pay:
						isLocal(s.provider) ||
						(serverHere(s.provider) && serverPrice(s.provider, s.model) === 0),
					// How long a page took, for a model that has read pages on its server (#375).
					pace: paceOf(s.provider, s.model),
					...interviewLength(request, s, catalog),
					...screeningLength(request, s),
					...textLength(request, s),
					...decisionCost(request, s)
				}));
				const total = (economy: boolean) =>
					rows.reduce<number | null>((sum, r) => {
						const usd = economy ? (r.estimate.economy_usd ?? r.estimate.usd) : r.estimate.usd;
						return sum === null || usd === null ? null : sum + usd;
					}, 0);
				return {
					rows,
					total_usd: total(false),
					total_economy_usd: total(true),
					...samplePageNumbers(request),
					...recordingPieces(request)
				};
			}
			case 'expand_paths': {
				// Files the task does not read are set aside with their kind, as the app does; a
				// path without an extension stands for a folder already walked.
				const kinds: Record<string, string> = {
					pdf: 'pdf',
					png: 'image',
					jpg: 'image',
					jpeg: 'image',
					tif: 'image',
					tiff: 'image',
					mp3: 'audio',
					wav: 'audio',
					m4a: 'audio',
					mp4: 'video',
					mov: 'video',
					txt: 'text',
					md: 'text',
					docx: 'text',
					odt: 'text',
					rtf: 'text',
					epub: 'text',
					html: 'text',
					htm: 'text',
					csv: 'text'
				};
				const reads = (taskRulesJson as TaskRules[]).find((r) => r.task === a.task)?.sources ?? [];
				const ext = (p: string) => /\.([a-z0-9]+)$/i.exec(p)?.[1]?.toLowerCase();
				const kind = (p: string) => kinds[ext(p) ?? ''] ?? null;
				// For a project's documents, no task is named: every kind Kalamu reads.
				const kept = (p: string) =>
					!ext(p) || (a.task === null ? kind(p) !== null : reads.some((k) => k === kind(p)));
				// The sample folders of photographs are walked into their images.
				const folders: Record<string, string[]> = {
					[PHOTO_FOLDER]: PHOTOS,
					[READING_ROOM]: READING_ROOM_PHOTOS,
					[BOX]: BOX_PHOTOS
				};
				const all = (a.paths as string[]).flatMap((p) => folders[p] ?? [p]);
				const paths = all.filter((p) => !isSubtitles(p) && !isOcrXml(p));
				return {
					captions: all.filter(isSubtitles),
					ocr_xml: all.filter(isOcrXml),
					paths: paths.filter(kept),
					refused: paths
						.filter((p) => !kept(p))
						.map((p) => ({
							path: p,
							file_name: p.split(/[\\/]/).pop() ?? p,
							kind: kind(p),
							folder: false
						}))
				};
			}
			// Servers' consent is kept with their jobs (`mockServerJobs.ts`); a company's provider
			// counts as agreed to, so the screens and their tests run unasked.
			case 'providers_ahead':
			case 'run_providers_ahead':
				return [];
			case 'folders_to_ask':
				return [];
			case 'keep_access':
				return null;
			case 'inspect_files':
				return (a.paths as string[]).map((path, i) => {
					const id = `00000000-0000-0000-0000-0000000001${i}0`;
					const file_name = path.split('\\').pop();
					// Recordings of 42 minutes and two hours and a half, cut in 20-minute pieces as the
					// engine plans before any model is chosen; the longer noted as long.
					if (/\.(m4a|mp3|wav)$/.test(path)) {
						const minutes = i === 0 ? 42 : 150;
						const pieces = piecesAt(minutes, 20);
						return {
							path,
							source: { ...recording, id, path, file_name, duration_ms: minutes * 60_000 },
							warnings:
								minutes > 120 ? [{ source_id: id, kind: 'long_recording', minutes, pieces }] : [],
							error: null,
							pieces
						};
					}
					if (/\.(odt|docx|rtf|epub|html|htm)$/.test(path)) return inspectedText(path, id);
					const publication = publicationRead(path, id);
					if (publication) return publication;
					// A photograph: one page, its own content.
					if (/\.(jpg|png)$/.test(path)) {
						const sha256 = Array.from(path, (c) => c.charCodeAt(0).toString(16))
							.join('')
							.slice(-64)
							.padStart(64, '0');
						const photo: SourceFile = {
							...source,
							id,
							path,
							file_name: file_name ?? path,
							sha256,
							kind: 'image',
							page_count: 1
						};
						// Prepared before (#53): the engine attaches what was kept.
						photo.prepared = keptFor(photo);
						return {
							path,
							source: photo,
							warnings: [],
							error: null,
							pieces: null
						};
					}
					return {
						path,
						source: { ...source, id, path, file_name, page_count: i === 0 ? 3 : 1 },
						warnings:
							i === 0
								? [
										{ source_id: source.id, kind: 'double_page_spread', pages: [2, 3] },
										{ source_id: source.id, kind: 'low_resolution', pages: [1], dpi: 150 }
									]
								: [],
						error: null,
						pieces: null
					};
				});
			case 'image_document':
				return mockImageDocument(String(a.name ?? ''), a.sources as SourceFile[]);
			case 'open_original':
				return null;
			case 'inspect_links':
				// The engine's check, roughly: an eleven-character id after a YouTube address.
				return (a.links as string[]).map((link, i) => {
					const id = /(?:youtu\.be\/|[?&]v=|shorts\/|live\/)([\w-]{11})/.exec(link)?.[1];
					return {
						path: link,
						source: id
							? {
									...video,
									id: `00000000-0000-0000-0000-0000000002${i}0`,
									path: `https://www.youtube.com/watch?v=${id}`,
									title: `Prêche du vendredi ${i + 1}`,
									file_name: `Prêche du vendredi ${i + 1} [${id}]`
								}
							: null,
						warnings: [],
						error: id ? null : { id: 'source.not_youtube', detail: link },
						pieces: null
					};
				});
			// A question before deleting (the dialog plugin's `ask`, a message with Yes and No):
			// the browser's own, so the answer is the one clicked.
			// Where a REFI-QDA project, a pseudonymised copy and a replacement table go (#214); any
			// other save keeps the browser's answer, none.
			case 'plugin:dialog|save': {
				const asked = JSON.stringify(a);
				if (asked.includes('.qdpx')) return 'C:\\Users\\me\\Documents\\entretien.qdpx';
				if (asked.includes('(pseudonymised).txt'))
					return 'C:\\Users\\me\\Documents\\copy (pseudonymised).txt';
				if (asked.includes('replacement table.xlsx'))
					return 'C:\\Users\\me\\Documents\\replacement table.xlsx';
				if (asked.includes('.csv')) return 'C:\\Users\\me\\Documents\\sample-decisions.csv';
				return undefined;
			}
			case 'plugin:dialog|message': {
				if (!a.buttons) return null;
				// With its buttons named, the answer is the name of the one clicked.
				const named = (a.buttons as { OkCancelCustom?: [string, string] }).OkCancelCustom;
				const yes = window.confirm(String(a.message ?? ''));
				if (named) return yes ? named[0] : named[1];
				return yes ? 'Yes' : 'No';
			}
			case 'plugin:dialog|open':
				// A bibliography exported from Zotero when the picker asks for one (#217).
				if (JSON.stringify(a).includes('"bib"')) return 'C:\\Users\\you\\Documents\\Missions.bib';
				// A draft whose quotations are checked (#478).
				if (JSON.stringify(a).includes('"docx"') && !JSON.stringify(a).includes('"pdf"'))
					return 'C:\\Users\\you\\Documents\\chapitre-2.docx';
				// A colleague's calibration sample CSV/TSV (#494).
				if (JSON.stringify(a).includes('"csv"') && !JSON.stringify(a).includes('"pdf"'))
					return 'C:\\Users\\you\\Documents\\colleague-sample.csv';
				// A copy of the job database kept in a synced folder (#304).
				if (JSON.stringify(a).includes('sqlite'))
					return 'C:\\Users\\you\\OneDrive\\Kalamu safety copies\\jobs-daily-2026-11-16-174502.sqlite';
				// A folder of photographs when the picker asks for a folder.
				if (JSON.stringify(a).includes('"directory":true'))
					return params.has('photos') ? READING_ROOM : params.has('sideways') ? BOX : PHOTO_FOLDER;
				if (params.has('texts')) return TEXTS;
				if (params.has('publications')) return publicationsPicked();
				// Recordings for transcription and project pickers; documents for quick_decision
				// (whose filter starts with images) and document tasks.
				if (
					JSON.stringify(a).includes('"m4a"') &&
					!JSON.stringify(a).includes('"extensions":["png"')
				)
					return [
						'C:\\Archives\\Entretiens\\imam-2024-03.m4a',
						'C:\\Archives\\Entretiens\\marche-2024-04.m4a'
					];
				return [
					'C:\\Archives\\Bulletin\\bulletin-1957-06.pdf',
					'C:\\Archives\\Letters\\lettre-gouverneur.jpg'
				];
			default:
				// Tauri's own plugins (events, windows) answer nothing a page relies on.
				if (NO_RESULT.has(cmd) || cmd.startsWith('plugin:')) return null;
				throw { id: 'app.notDesktop', detail: cmd };
		}
	};
	// `rows=3000`: thousands of rows in the long tables and the sample job.
	const rows = largeRows();
	// Events are passed on in the page, so the shell's (closing the window) can be sent.
	mockIPC(
		(cmd, args) => {
			const a = (args ?? {}) as Record<string, unknown>;
			if (cmd === 'plugin:dialog|open') {
				// Simulate choosing a PDF and recording from the second, broader filter.
				const filters = (a.options as { filters?: { extensions: string[] }[] })?.filters;
				if (params.has('mixed-input') && filters?.[1]?.extensions.includes('m4a'))
					return [
						'C:\\Archives\\Bulletin\\bulletin-1957-06.pdf',
						'C:\\Archives\\Entretiens\\imam-2024-03.m4a'
					];

				// By default the simulated picker uses the first filter, as before.
				if (filters && filters.length > 1)
					args = { ...a, options: { ...(a.options as object), filters: filters.slice(0, 1) } };
			}
			const result = answer(cmd, args);
			return result instanceof Promise
				? result.then((r) => copied(enlarge(cmd, a, r, rows, job)))
				: copied(enlarge(cmd, a, result, rows, job));
		},
		{ shouldMockEvents: true }
	);
	installClose(projectsPreparing, answersAwaited);
	// `piece_audio` names a blob URL here, not a file, so it is its own address.
	(
		window as unknown as { __TAURI_INTERNALS__: { convertFileSrc: (path: string) => string } }
	).__TAURI_INTERNALS__.convertFileSrc = (path) => path;
}

/** An answer as the shell's would arrive: a fresh copy, never the mock's own objects, which it
 * goes on changing in place. The interface keeps some answers as they came (`$state.raw`) and
 * sees a change only when a new one replaces them. What cannot be copied is passed as it is. */
function copied<T>(value: T): T {
	try {
		return structuredClone(value);
	} catch {
		return value;
	}
}

/** A recording's pieces cut every `length` minutes, the last running a quarter over, as the
 * engine's `plan` counts them before the pauses are known. */
function piecesAt(minutes: number, length: number): number {
	return minutes > length * 1.25 ? Math.ceil((minutes - length * 1.25) / length) + 1 : 1;
}

/** Each recording's pieces with the set-ups chosen, as the engine's `piece_length` cuts them:
 * the shortest set-up's length; without speakers, four fifths of a model's longer reach then
 * (this FFmpeg writes Opus); else four fifths of its limit, twenty minutes at most. */
function recordingPieces(request: EstimateRequest): {
	recording_pieces?: { source_id: string; pieces: number; piece_minutes: number }[];
} {
	const lengths = request.setups.map((s) => {
		const limits = catalog.models.find(
			(m) => m.provider === s.provider && m.id === s.model
		)?.limits;
		const without = limits?.max_audio_minutes_without_speakers;
		if (without && !s.options.diarize) return (without * 4) / 5;
		return limits?.max_audio_minutes ? Math.min((limits.max_audio_minutes * 4) / 5, 20) : 20;
	});
	const length = lengths.length > 0 ? Math.min(...lengths) : 20;
	const counted = request.sources.flatMap((source) =>
		(source.kind === 'audio' || source.kind === 'video') && source.duration_ms
			? [
					{
						source_id: source.id,
						pieces: piecesAt(Number(source.duration_ms) / 60_000, length),
						piece_minutes: length
					}
				]
			: []
	);
	return counted.length > 0 ? { recording_pieces: counted } : {};
}

/** The pages a sample reads of the request's first document, as the engine's `PageSample`
 * chooses them: the first few, or the middle of each equal stretch after the first page. */
function samplePageNumbers(request: EstimateRequest): { sample_page_numbers?: number[] } {
	const n = request.sample_pages;
	const chosen = chosenPages(request.sources[0]);
	const count = chosen?.length ?? request.sources[0]?.page_count;
	if (!n || !count || n >= count) return chosen ? { sample_page_numbers: chosen } : {};
	const pages = request.sample_spread
		? Array.from({ length: n }, (_, i) => 2 + Math.floor(((2 * i + 1) * (count - 1)) / (2 * n)))
		: Array.from({ length: n }, (_, i) => i + 1);
	return { sample_page_numbers: chosen ? pages.map((p) => chosen[p - 1]) : pages };
}
