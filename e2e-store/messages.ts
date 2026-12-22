// The interface's words the scenes look for, from the catalogs themselves, so a label reworded
// or a second language needs no change here. The parts are taken one by one: a whole catalog
// (`src/lib/i18n/fr/index.ts`) also holds the prompts, read by Vite alone (`?raw`).

import * as enAnalysis from '../src/lib/i18n/en/analysis.js';
import * as enHelp from '../src/lib/i18n/en/help.js';
import * as enJobs from '../src/lib/i18n/en/jobs.js';
import * as enNewJob from '../src/lib/i18n/en/newJob.js';
import * as enProjects from '../src/lib/i18n/en/projects.js';
import * as enReview from '../src/lib/i18n/en/review.js';
import * as enSearch from '../src/lib/i18n/en/search.js';
import * as enSettings from '../src/lib/i18n/en/settings.js';
import * as enShell from '../src/lib/i18n/en/shell.js';
import * as enWorkflows from '../src/lib/i18n/en/workflows.js';
import * as frAnalysis from '../src/lib/i18n/fr/analysis.js';
import * as frHelp from '../src/lib/i18n/fr/help.js';
import * as frJobs from '../src/lib/i18n/fr/jobs.js';
import * as frNewJob from '../src/lib/i18n/fr/newJob.js';
import * as frProjects from '../src/lib/i18n/fr/projects.js';
import * as frReview from '../src/lib/i18n/fr/review.js';
import * as frSearch from '../src/lib/i18n/fr/search.js';
import * as frSettings from '../src/lib/i18n/fr/settings.js';
import * as frShell from '../src/lib/i18n/fr/shell.js';
import * as frWorkflows from '../src/lib/i18n/fr/workflows.js';

export const LANGUAGES = ['en', 'fr'] as const;
export type Language = (typeof LANGUAGES)[number];

const en = {
	...enShell,
	...enJobs,
	...enReview,
	...enProjects,
	...enSearch,
	...enAnalysis,
	...enNewJob,
	...enWorkflows,
	...enSettings,
	...enHelp
};
export type Words = typeof en;

const fr: Words = {
	...frShell,
	...frJobs,
	...frReview,
	...frProjects,
	...frSearch,
	...frAnalysis,
	...frNewJob,
	...frWorkflows,
	...frSettings,
	...frHelp
};

export const WORDS: Record<Language, Words> = { en, fr };
