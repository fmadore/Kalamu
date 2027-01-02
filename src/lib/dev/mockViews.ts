// Where the browser preview opens (`?mock&view=…`), for screenshots of each screen, and what
// only the desktop app can tell about the window. Development builds only.

import type { View } from '../state.svelte.js';
import { contentsJob, contentsSource, correctionJob, gallica } from './mockContents.js';
import { cutJob } from './mockCut.js';
import {
	analysisJob,
	article,
	audioJob,
	job,
	recording,
	source,
	video,
	videoJob
} from './mockJobs.js';
import { DOCUMENT_ID, PROJECT_ID } from './mockProjects.js';
import { scanAnalysisJob } from './mockDrawn.js';
import { recordsJob, recordsSource } from './mockRecords.js';
import { articleSource, BIBLIOGRAPHY_JOB, chapterSource } from './mockBibliography.js';
import {
	DECISION_AUDIO_SOURCE,
	DECISION_TEXT_SOURCE,
	DECISION_VIDEO_SOURCE,
	DECISION_YOUTUBE_SOURCE,
	decisionJob
} from './mockDecisions.js';
import { EVIDENCE_JOB, evidenceJob } from './mockEvidence.js';
import { INTERVIEW_JOB, interviewJob } from './mockInterview.js';
import { report, TRANSLATION_JOB } from './mockTranslated.js';
import { IMPORTED_JOB, IMPORTED_SOURCE } from './mockImported.js';
import { IMPORTED_OCR_JOB, IMPORTED_OCR_SOURCE } from './mockImportedOcr.js';
import { RUN_ID, WORKFLOW_ID } from './mockWorkflows.js';

/** Whether the window shows files being dragged over it (`?dragging`), which only the desktop
 * app can tell. */
export function mockDragging(): boolean {
	return new URLSearchParams(location.search).has('dragging');
}

/** The screen made to fail as it is drawn (`?broken=prompts`, a view's name), for the test of
 * what the interface does with a failure nobody expected (`e2e/unexpected.spec.ts`). */
export function mockBroken(): string | null {
	return new URLSearchParams(location.search).get('broken');
}

/** The screen to open on, from `?mock&view=…`, for screenshots of each screen. */
export function mockView(): View | null {
	switch (new URLSearchParams(location.search).get('view') ?? '') {
		case 'all-jobs':
			return { name: 'allJobs' };
		case 'jobs':
			return { name: 'jobs', jobId: job.id };
		case 'jobs-analysis':
			return { name: 'jobs', jobId: analysisJob.id };
		case 'jobs-decision':
			return { name: 'jobs', jobId: decisionJob.id };
		case 'review-decision':
			return { name: 'review', jobId: decisionJob.id, sourceId: decisionJob.sources[0].id };
		case 'review-decision-text':
			return { name: 'review', jobId: decisionJob.id, sourceId: DECISION_TEXT_SOURCE };
		case 'review-decision-audio':
			return { name: 'review', jobId: decisionJob.id, sourceId: DECISION_AUDIO_SOURCE };
		case 'review-decision-video':
			return { name: 'review', jobId: decisionJob.id, sourceId: DECISION_VIDEO_SOURCE };
		case 'review-decision-youtube':
			return { name: 'review', jobId: decisionJob.id, sourceId: DECISION_YOUTUBE_SOURCE };
		case 'review':
			return { name: 'review', jobId: job.id, sourceId: source.id };
		case 'review-audio':
			return { name: 'review', jobId: audioJob.id, sourceId: recording.id };
		case 'review-cut-otherwise':
			return { name: 'review', jobId: cutJob.id, sourceId: recording.id };
		case 'review-analysis':
			return { name: 'review', jobId: analysisJob.id, sourceId: article.id };
		case 'review-analysis-scan':
			return { name: 'review', jobId: scanAnalysisJob.id, sourceId: source.id };
		case 'review-youtube':
			return { name: 'review', jobId: videoJob.id, sourceId: video.id };
		case 'review-contents':
			return { name: 'review', jobId: contentsJob.id, sourceId: contentsSource.id };
		case 'review-evidence':
			return { name: 'review', jobId: EVIDENCE_JOB, sourceId: evidenceJob.sources[0].id };
		case 'review-interview':
			return { name: 'review', jobId: INTERVIEW_JOB, sourceId: interviewJob.sources[0].id };
		case 'jobs-interview':
			return { name: 'jobs', jobId: INTERVIEW_JOB };
		case 'jobs-audio':
			return { name: 'jobs', jobId: audioJob.id };
		case 'jobs-records':
			return { name: 'jobs', jobId: recordsJob.id };
		case 'review-records':
			return { name: 'review', jobId: recordsJob.id, sourceId: recordsSource.id };
		case 'review-references':
			return { name: 'review', jobId: BIBLIOGRAPHY_JOB, sourceId: articleSource.id };
		case 'review-references-text':
			return { name: 'review', jobId: BIBLIOGRAPHY_JOB, sourceId: chapterSource.id };
		case 'review-translation':
			return { name: 'review', jobId: TRANSLATION_JOB, sourceId: report.id };
		case 'review-imported':
			return { name: 'review', jobId: IMPORTED_JOB, sourceId: IMPORTED_SOURCE };
		case 'jobs-imported':
			return { name: 'jobs', jobId: IMPORTED_JOB };
		case 'review-ocr':
			return { name: 'review', jobId: IMPORTED_OCR_JOB, sourceId: IMPORTED_OCR_SOURCE };
		case 'jobs-ocr':
			return { name: 'jobs', jobId: IMPORTED_OCR_JOB };
		case 'jobs-translation':
			return { name: 'jobs', jobId: TRANSLATION_JOB };
		case 'jobs-references':
			return { name: 'jobs', jobId: BIBLIOGRAPHY_JOB };
		case 'review-correction':
			return { name: 'review', jobId: correctionJob.id, sourceId: gallica.id };
		case 'prompts':
		case 'prompts-analysis':
			return { name: 'prompts' };
		case 'settings':
			return { name: 'settings' };
		case 'settings-general':
			return { name: 'settings', tab: 'general' };
		case 'settings-storage':
			return { name: 'settings', tab: 'storage' };
		case 'settings-servers':
			return { name: 'settings', tab: 'servers' };
		case 'settings-spending':
			return { name: 'settings', tab: 'spending' };
		case 'settings-about':
			return { name: 'settings', tab: 'about' };
		case 'glossary':
			return { name: 'glossary' };
		case 'new':
			return { name: 'new' };
		case 'projects':
			return { name: 'projects' };
		case 'project':
			return { name: 'projects', projectId: PROJECT_ID };
		case 'document':
			return { name: 'projects', projectId: PROJECT_ID, documentId: DOCUMENT_ID };
		case 'queue':
			return { name: 'projects', projectId: PROJECT_ID, pane: 'queue' };
		case 'search':
			return { name: 'projects', projectId: PROJECT_ID, pane: 'search' };
		case 'map':
			return { name: 'projects', projectId: PROJECT_ID, pane: 'map' };
		case 'matrix':
			return { name: 'projects', projectId: PROJECT_ID, pane: 'matrix' };
		case 'models':
			return { name: 'projects', projectId: PROJECT_ID, pane: 'models' };
		case 'timeline':
			return { name: 'projects', projectId: PROJECT_ID, pane: 'timeline' };
		case 'workflows':
			return { name: 'workflows' };
		case 'workflow':
			return { name: 'workflows', workflowId: WORKFLOW_ID };
		case 'run':
			return { name: 'workflows', runId: RUN_ID };
		default:
			return null;
	}
}
