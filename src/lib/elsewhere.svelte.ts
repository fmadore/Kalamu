// Where words selected in a review can be looked for (#672): the documents of projects that its
// file is, asked once as the review opens. Most files are one document of one project, or none.

import type { ReadDocument } from './bindings/ReadDocument.js';
import { go } from './nav.svelte.js';
import { readingApi } from './tauriReading.js';

export class Elsewhere {
	documents = $state.raw<ReadDocument[]>([]);

	constructor(job: string, source: string) {
		readingApi
			.documentsRead(job, source)
			.then((read) => (this.documents = read))
			// The review goes on without it: only this way of leaving it is not offered.
			.catch(() => undefined);
	}

	/** Looks for `passage` in the other documents of the project `of` belongs to. */
	find(of: ReadDocument, passage: string): void {
		go({
			name: 'projects',
			projectId: of.project_id,
			pane: 'search',
			reuse: { documentId: of.document_id, passage, task: of.task }
		});
	}
}
