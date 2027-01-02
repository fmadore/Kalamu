// Die deutsche Benutzeroberfläche, typisiert als `Messages`, damit fehlende oder überzählige
// Schlüssel bereits bei der Typprüfung auffallen. Verfasst im sachlichen Register der
// Archivpraxis und der Digital Humanities (Einzelstück, Referenztext, Textschicht) mit höflicher
// Sie-Anrede. Produkt-, Anbieter- und Modellnamen bleiben unverändert. Deutsche Typografie:
// Anführungszeichen „…“, kein Leerzeichen vor : ; ? !, geschütztes Leerzeichen vor %. Eine Datei
// pro Anwendungsbereich, benannt wie unter `../en/`, jeder Bereich als `Messages['…']` typisiert
// und hier zusammengeführt.

import type { Messages } from '../en/index.js';
import {
	access,
	app,
	close,
	common,
	consent,
	format,
	keys,
	languageNames,
	locale,
	nav,
	os,
	shell,
	status,
	task,
	textSize,
	tray,
	useText
} from './shell.js';
import { presets } from './presets.js';
import { cited, interview, memos, qda, screening, themes, units } from './analysis.js';
import { agreement, pipeline, scores, workflows } from './workflows.js';
import { dictionary, pseudonyms } from './dictionary.js';
import { meaning, meaningAnswer, search } from './search.js';
import { concordance, coverage, quotations, timeline } from './reading.js';
import { reuse } from './reuse.js';
import { newFiles } from './newFiles.js';
import { handoff } from './handoff.js';
import { matrix } from './matrix.js';
import { models } from './models.js';
import { bibliography } from './bibliography.js';
import { transcripts } from './transcripts.js';
import { ocrXml } from './ocrXml.js';
import { registerChecks } from './registerChecks.js';
import { translation } from './translation.js';
import { originals, projectFile, projects, references } from './projects.js';
import { library, newJob, pageBefore, prepare, tips, warning } from './newJob.js';
import { allJobs, jobs, modelLoad, queue } from './jobs.js';
import { passage, regionReading, review } from './review.js';
import { fields, prompts } from './prompts.js';
import { questions } from './questions.js';
import { decisions } from './decisions.js';
import { offlineIndex } from './offlineIndex.js';
import { settingsSummary } from './settingsSummary.js';
import { commandLine, database, secondPlace, settings, spending, storage } from './settings.js';
import { ollamaHere, servers } from './servers.js';
import { diagnostics, glossary, report, support, unexpected } from './help.js';
import { error } from './errors.js';

export const de: Messages = {
	locale,
	languageNames,
	presets,
	app,
	shell,
	nav,
	task,
	useText,
	interview,
	screening,
	cited,
	units,
	workflows,
	dictionary,
	pseudonyms,
	themes,
	memos,
	search,
	meaningAnswer,
	meaning,
	coverage,
	concordance,
	quotations,
	reuse,
	timeline,
	queue,
	projects,
	newJob,
	library,
	prepare,
	references,
	warning,
	tips,
	pipeline,
	scores,
	agreement,
	jobs,
	allJobs,
	status,
	review,
	passage,
	regionReading,
	prompts,
	fields,
	questions,
	decisions,
	qda,
	spending,
	offlineIndex,
	settingsSummary,
	settings,
	database,
	secondPlace,
	storage,
	commandLine,
	report,
	diagnostics,
	unexpected,
	glossary,
	support,
	servers,
	consent,
	access,
	format,
	close,
	projectFile,
	originals,
	newFiles,
	handoff,
	matrix,
	models,
	bibliography,
	transcripts,
	ocrXml,
	registerChecks,
	translation,
	textSize,
	os,
	ollamaHere,
	keys,
	tray,
	modelLoad,
	pageBefore,
	common,
	error
};
