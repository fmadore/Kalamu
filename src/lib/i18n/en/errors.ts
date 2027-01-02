// The English interface: errors, by the id the app sends. Assembled with the other parts in
// `index.ts`.

/** A size in bytes, sent as text by an error's values, as Settings words sizes. */
function diskSize(bytes: string): string {
	const n = Number(bytes);
	return n >= 1e9 ? `${(n / 1e9).toFixed(1)} GB` : `${Math.round(n / 1e6)} MB`;
}

export const error = {
	'library.address_empty': 'Paste the address of a IIIF manifest.',
	'library.address_unreadable':
		'This is not an address Kalamu can read. Paste the manifest’s address whole, starting with https://.',
	'library.address_scheme': 'A library’s address starts with https://.',
	'library.address_credentials': 'Leave the user name and password out of the address.',
	'library.address_local':
		'Kalamu asks only addresses on the internet, never this computer or the local network.',
	'library.refused':
		'The library refused the request. The volume may be restricted, or need a sign-in Kalamu does not do.',
	'library.not_found': 'The library has nothing at this address any more.',
	'library.failed': 'The library’s server failed to answer. Try again later.',
	'library.busy':
		'The library asked Kalamu to wait longer than it waits. Try again later: what was fetched is kept.',
	'library.unreachable':
		'The library could not be reached. Check the connection, or that the library’s server answers in https.',
	'library.too_large': 'The library’s answer is larger than Kalamu takes.',
	'library.not_a_manifest':
		'This address gives no IIIF manifest. Look on the library’s page for the IIIF link, often marked with the IIIF logo.',
	'library.no_pages': 'This manifest lists no page.',
	'library.too_many_pages': 'This manifest lists more pages than Kalamu reads as one volume.',
	'library.not_an_image':
		'The library answered with something that is not an image Kalamu reads (JPEG, PNG, TIFF or WebP).',
	'library.no_image': 'None of the pages chosen has an image Kalamu can fetch.',
	'library.stopped': 'Stopped.',
	'library.write_failed': 'The page could not be kept in Kalamu’s data folder.',
	'library.confirm_many': (p: Record<string, string>) =>
		`Confirm that Kalamu should fetch all ${p.count} pages.`,
	'references.empty': 'The file is empty.',
	'references.too_large': 'The file is larger than Kalamu reads (50 MB).',
	'references.too_many':
		'The file holds more than 20,000 references. Export a smaller collection from Zotero.',
	'references.unknown_format':
		'Kalamu reads BibTeX, RIS and CSL JSON. In Zotero, export the collection again in one of these three formats.',
	'references.not_json':
		'The file looks like CSL JSON but is not whole. Export it from Zotero again.',
	'references.not_csl':
		'This JSON file is not a list of references. In Zotero, export the collection as CSL JSON.',
	'references.none': 'Not one reference in the file could be read.',
	'meaning.unavailable': 'The search by meaning is not available in this copy of Kalamu.',
	'meaning.no_model': 'Choose a model for the search by meaning first.',
	'meaning.unknown_model': 'This model is not offered any more. Choose another.',
	'meaning.no_consent':
		'Agree first to send this project’s text to the model’s provider: nothing has been sent.',
	'meaning.running': 'The project’s text is already being prepared.',
	'meaning.model_changed':
		'The model changed on its server since this project’s text was prepared: another model now answers under its name, and its numbers cannot be compared with the old ones. Prepare the text again. What the old model prepared is kept until you remove it.',
	'meaning.empty_query': 'Type a question or a description.',
	'meaning.search_first': 'Search for this question again, then ask for an answer.',
	'meaning.cannot_answer': 'This model cannot write an answer from text. Choose another model.',
	'meaning.month_ceiling':
		'This month’s spending reached the ceiling set in Settings › Spending, so the preparation stopped. What it prepared is kept: raise the ceiling, then choose Update to go on from there.',
	'spending.month_ceiling':
		'This month’s spending has reached the ceiling set in Settings › Spending. Nothing has been sent.',
	'search.too_short': 'Type a word of two letters at least.',
	'search.no_word': 'Type a word: a star or punctuation alone finds nothing.',
	'search.stopped': 'The search was replaced by a newer one.',
	'search.date': (p: Record<string, string>) =>
		`“${p.date}” could not be read as a date. Write a year, a month and a year, or a day: 1985, March 1985, 12 March 1985.`,
	'reuse.undecided':
		'This document has several readings and none preferred. Choose one on the document’s page, then come back.',
	'reuse.no_text': 'This document has no text read yet. Read it first.',
	'reuse.passage_gone':
		'These words do not stand in the reading that stands for this document: the one you prefer, or the only one. Look for the whole document instead.',
	'reuse.passage_short': (p: Record<string, string>) =>
		`Kalamu looks for ${p.least} words in common or more, and there are only ${p.words} here. Choose a longer passage, or a lower number under Options if you chose one there.`,
	'search.index':
		'The search could not read its copy of your results’ text. Prepare the text again from the search; your results are not affected.',
	'project.not_found': 'This project, or what it refers to, no longer exists.',
	'project.elsewhere': 'This belongs to another project, or no longer exists.',
	'project.no_name': 'Give it a name.',
	'project.kept_here': (p: Record<string, string>) => {
		if (!p.project)
			return 'This project, or one that has a document of it too, is kept on this computer: its text cannot be sent elsewhere. Choose a model on this computer, or lift the lock.';
		if (!p.document)
			return `“${p.project}” is kept on this computer: ${p.provider} would send its files elsewhere. Choose an engine on this computer, or lift the lock in the project. Nothing has been sent.`;
		const more = Number(p.others ?? 0);
		const [also, them] =
			more === 0
				? ['is', 'it']
				: [more === 1 ? 'and one more document are' : `and ${more} more documents are`, 'them'];
		return `“${p.document}” ${also} also in “${p.project}”, which is kept on this computer: ${p.provider} would be sent text read from ${them}. Choose an engine on this computer, take ${them} out of one of the two projects, or lift the lock in “${p.project}”. Nothing has been sent.`;
	},
	'project.no_tag': 'Type the tag to add.',
	'project.seed': 'A seed is a number of six digits at most.',
	'project.export': 'The export could not be written.',
	'dictionary.no_entry':
		'This entry is no longer in the dictionary. It may have been merged or split.',
	'dictionary.no_label': 'Give the entry a label.',
	'dictionary.namespaces':
		'These come from different fields, people and places for example, and stay apart.',
	'dictionary.kept_apart':
		'You decided to keep some of these apart. Withdraw that decision first to merge them.',
	'dictionary.too_few': 'Choose at least two rows.',
	'dictionary.same_entry': 'These are already in one entry. Take one out of it first.',
	'dictionary.nothing_to_compare': 'This field has fewer than two rows to compare.',
	'dictionary.no_replacement': 'Type a replacement.',
	'dictionary.replacement_is_a_name': 'A replacement must differ from the names it replaces.',
	'dictionary.copy_changed':
		'The text changed since its copy was shown. Look at the copy again before exporting it.',
	'dictionary.copy_dictionary_changed':
		'The dictionary changed since this copy was shown, so the file would not be the copy you read. The copy is shown again: read it before exporting it.',
	'unit.pages_empty': 'Name at least one page.',
	'unit.pages_unreadable': 'Use page numbers and ranges, such as 1, 3-5, 8 (left).',
	'unit.no_such_page': 'This document has no such page.',
	'unit.not_contents': 'Only a table of contents has items.',
	'unit.already_made': 'The items were already made from these entries.',
	'unit.no_pages': 'Give this item its pages first.',
	'unit.not_pdf': 'Only a PDF’s items can be read on their own for now.',
	'unit.not_joinable': 'Only two different items of the same table of contents can be joined.',
	'unit.other_result': 'This item belongs to another table of contents. Open it from there.',
	'unit.bad_split': 'Split an item between two of its pages.',
	'unit.none_chosen': 'Choose at least one item.',
	'job.not_found': 'This job no longer exists.',
	'job.not_text':
		'Only extracted text, transcripts, corrected text and translations can be analysed this way.',
	'job.nothing_read':
		'Nothing has been read yet, so there is nothing to analyse. Run the job, or wait for its first pages.',
	'passage.too_short': 'Select at least 3 letters or figures to correct.',
	'passage.too_long':
		'The passage is too long to correct at once; correct a longer stretch with a correction job.',
	'passage.context': 'The context around the passage is too long.',
	'passage.changed':
		'The text under the selection changed, so nothing was sent or applied. Select the passage again.',
	'passage.empty': 'The model’s answer was empty.',
	'passage.too_different':
		'The model’s answer is too different from the passage to be a correction of it.',
	'passage.not_waiting': 'This proposal is no longer waiting for a decision.',
	'region.not_finite': 'The region could not be measured. Draw it again.',
	'region.outside': 'The region reaches outside the page. Draw it within the page.',
	'region.too_small': 'The region is too small. Draw a larger box.',
	'region.no_page': 'This page is not in the file, so no region can be drawn on it.',
	'region.adjusts':
		'The region you changed is no longer on this page as it was read. Draw the box again.',
	'region.not_found': 'This region no longer exists.',
	'region_reading.changed':
		'The words where this reading would go have changed, so nothing was sent or replaced. Look at the page again.',
	'region_reading.nowhere':
		'This reading has no certain place in the page’s text. Copy it instead.',
	'region_reading.empty': 'The model found no text in this region.',
	'region_reading.cannot_read': 'This model cannot read the text of a page. Choose another.',
	'region_reading.not_waiting': 'This reading is no longer waiting for a decision.',
	'media.region_not_finite': 'The region could not be measured. Draw it again.',
	'media.region_outside_page':
		'The region lies outside the page. Draw it again over the part to read.',
	'media.region_too_small': 'The region is too small to read. Draw a larger box.',
	'media.region_no_page': 'Only a page of a PDF or an image can be read again by region.',
	'media.preparation_invalid':
		'This page cannot be turned or cropped that way. Keep at least a tenth of the page each way, and the fold away from the edges.',
	'media.region_no_images':
		'This model does not read pictures, and a region is sent as one. Choose a model that reads pages.',
	'job.database': 'The job database could not be read or written.',
	'job.running': 'This job is already running.',
	'job.imported': (p: Record<string, string>) =>
		`“${p.name}” was imported from a file: no model read it, so there is nothing to run again or to compare.`,
	'job.not_imported': (p: Record<string, string>) =>
		`${p.name} is not an imported transcript: no recording can be paired with it.`,
	'job.not_imported_ocr': (p: Record<string, string>) =>
		`${p.name} is not an imported PAGE or ALTO XML extraction: no scan or PDF can be paired with it.`,
	'job.no_recording': (p: Record<string, string>) =>
		`No recording is paired with ${p.name}. Pair one to hear it.`,
	'job.empty': 'Add at least one file and choose a model.',
	'job.no_language': 'Choose the language to translate into.',
	'job.same_setup':
		'This model is already in the job with the same prompt and settings, so it would be compared with itself. Choose another model, or change its prompt or settings.',
	'job.mixed_reading':
		'An analysis giving one row per entry reads page by page, so it cannot be compared with one answering once per document. Choose the same kind of analysis for every model.',
	'job.link_needs_folder':
		'Choose a folder for the results: a YouTube video, or pages fetched from a library, have no folder of their own to write them next to.',
	'source.private':
		'This video is private, so it cannot be read. Only public videos can be transcribed.',
	'source.not_found': 'YouTube has no video at this link: it may have been removed.',
	'source.not_youtube':
		'This is not a link to a YouTube video. Use a watch, youtu.be, Shorts or live link; playlists and channels cannot be read.',
	'source.not_a_recording': (p: Record<string, string>) =>
		`${p.name} is neither a sound file nor a video that Kalamu reads.`,
	'source.not_a_scan': (p: Record<string, string>) =>
		`${p.name} is neither a PDF nor an image that Kalamu reads.`,
	'media.encrypted':
		'This PDF is password-protected. Remove the password, then add the file again.',
	'media.unsupported': 'This file type is not supported yet.',
	'media.read': (p: Record<string, string>) =>
		p.file ? `${p.file} could not be read.` : 'The file could not be read.',
	'media.pdf': 'The PDF could not be opened.',
	'media.image': 'The image could not be read.',
	'media.no_such_page': (p: Record<string, string>) => `Page ${p.page} is not in this file.`,
	'media.ffmpeg': 'FFmpeg could not convert or cut this file.',
	'media.changed':
		'This file has changed since it was added to the job. Start a new job with it to read it as it is now.',
	'media.page_changed': (p: Record<string, string>) =>
		`The page’s file ${p.file} has changed since it was added to the job. Start a new job with it to read it as it is now.`,
	'media.no_text_to_correct':
		'This file holds no text to correct. Extract its text first, then correct the result.',
	'media.no_text_for_model':
		'This model reads text only, and this file has none. Choose a model that reads PDFs and images.',
	'media.page_without_text': (p: Record<string, string>) =>
		`Page ${p.page} has no text to read: it is a scan without a text layer. Extract its text first, or choose a model that reads page images.`,
	'media.no_pdf_of_pages': 'This model does not read PDFs of several pages.',
	'media.no_text_files': 'This model cannot read text files.',
	'media.analysis_of_text_only':
		'This model reads text only. Extract the text first, then analyse the result, or choose a model that reads PDFs and images.',
	'media.no_whole_pdf':
		'This model does not read PDFs whole. Extract the text first, then analyse the result, or choose a model that reads PDFs.',
	'media.no_images': 'This model does not accept images.',
	'media.image_format': (p: Record<string, string>) =>
		`This model does not accept ${p.format} images and they cannot be converted yet. Convert them to JPEG or PNG, or choose Gemini, which reads them directly.`,
	'media.no_pages_nor_images': 'This model reads neither PDF pages nor page images.',
	'media.photograph_format': 'This photograph cannot be shown: convert it to JPEG or PNG first.',
	'media.analysis_of_pages':
		'An analysis reads a document as one file. Extract the text of these pages first, then analyse the result.',
	'media.analysis_of_image_pages': (p: Record<string, string>) =>
		`This image holds ${p.pages} pages, and an analysis reads a document as one. Save the pages as a single PDF to analyse them together.`,
	'media.document_kind': 'This model cannot read this kind of document.',
	'media.no_youtube':
		'This model cannot read YouTube videos. Choose a Gemini model that reads them.',
	'media.captions': (p: Record<string, string>) =>
		`${p.file ? `${p.file} cannot be imported: ` : ''}the times of subtitle ${p.subtitle}, on line ${p.line} of the file, cannot be read. Correct it in a text editor, then import it again.`,
	'media.no_captions': (p: Record<string, string>) =>
		`${p.file ?? 'This file'} cannot be imported: no line of it holds a subtitle’s times.`,
	'media.ocr_xml': (p: Record<string, string>) =>
		`${p.file ? `${p.file} cannot be imported: ` : ''}line ${p.line ?? '?'}${p.element ? ` (<${p.element}>)` : ''} is not valid PAGE or ALTO XML.`,
	'media.no_audio': 'This model cannot read recordings. Choose a model that reads audio.',
	'media.no_video': 'This model cannot read video files. Choose Gemini Decision 2.',
	'media.video_format': (p: Record<string, string>) =>
		`This model does not accept ${p.format} video files directly. Convert the video to MP4 or WebM first.`,
	'media.video_too_large': (p: Record<string, string>) =>
		`This video is ${p.mb} MB, above the ${p.max_mb} MB this model accepts in one request. Trim or compress it first.`,
	'media.reading_needs_ffmpeg':
		'Reading this file needs FFmpeg, which was not found next to the app.',
	'media.converting_needs_ffmpeg':
		'This model needs the recording converted or split, which needs FFmpeg; it was not found next to the app.',
	'media.no_audio_format': 'No audio format this model takes can be written.',
	'media.playing_needs_ffmpeg':
		'Playing this recording needs FFmpeg, which was not found next to the app.',
	'media.no_playing_format': 'No audio format the player reads can be written.',
	'source.no_such_page': (p: Record<string, string>) =>
		`${p.file} has no page ${p.pages}. Correct the pages chosen for it.`,
	'source.pages_unreadable': (p: Record<string, string>) =>
		`“${p.pages}” is not a list of pages. Write page numbers and ranges, such as 24-31, 60.`,
	'source.read_whole': (p: Record<string, string>) =>
		`${p.file} is read whole for this task, so its pages cannot be chosen.`,
	'source.lines_unreadable':
		'The timed lines of the transcript this text was taken from cannot be read. Send the transcript on again with Use this text in a new job.',
	'source.frozen_unreadable':
		'The transcript this text was frozen from can no longer be read. Send it on again with Use this text in a new job.',
	'job.pages_unread': 'Some pages could not be read. Retry them, and their pages will be combined.',
	'job.no_page_read': 'No page could be read.',
	'job.no_part_read':
		'No part of the text could be read. Retry them, and they will be brought together.',
	'job.batch_ended':
		'The provider ended the batch without answering these pages. Click Retry failed pages to send them again.',
	'job.batch_unreadable':
		'The batch could not be read from the provider. Click Retry failed pages to send them again.',
	'job.batch_overdue':
		'The provider could not be reached about this batch long after it was due, so its answers are given up on. Click Retry failed pages to send them again.',
	'prompt.invalid': 'The prompt could not be saved: it needs a name and instructions.',
	'prompt.no_fields': 'An analysis needs at least one field.',
	'prompt.unnamed_field': 'Every field needs a name.',
	'prompt.no_answer_field':
		'An answer with supporting passages needs a field for what is answered.',
	'prompt.duplicate_field': 'Two fields have the same name.',
	'prompt.reserved_field':
		'This is the name Kalamu gives the quotations: give the field another name.',
	'job.cited_needs_text':
		'Quotations can only be found in a transcript or a text. Transcribe or read this file first, then choose Use this text.',
	'job.text_too_long':
		'This text is too long for the model chosen to read at once. Choose a model that reads more.',
	'cited.not_cited': 'This answer holds no quotations to change.',
	'cited.no_entry': 'This entry is no longer in the answers. Look at them again.',
	'cited.no_quotation': 'This quotation is no longer in the answers. Look at them again.',
	'cited.no_field': 'This field is not one of the entry’s.',
	'cited.not_a_choice': 'Choose one of the field’s values, or leave it empty.',
	'cited.nothing_to_confirm':
		'There is no passage left to confirm this with. Add one from the text first.',
	'cited.not_in_turn':
		'This passage is too long for a quotation, or runs over two pages. Select a shorter one.',
	'cited.invented':
		'Only quotations Kalamu found word for word in the text can be kept: this one is not among them.',
	'prompt.few_values': 'A choice needs at least two values to choose from.',
	'prompt.empty_group': 'One row per entry needs at least one column.',
	'prompt.nested_group': 'A column cannot itself hold rows.',
	'prompt.two_groups': 'An analysis gives one row per entry once, not twice.',
	'prompt.two_parts': 'Two columns hold the same part of a reference. Keep one of them.',
	'prompt.group_alone':
		'With one row per entry, every field is a column of the row: move the other fields into it.',
	'records.not_records': 'This analysis has no rows to correct.',
	'records.no_row': 'This row is no longer on the page. The rows were read again.',
	'records.no_column': 'This column is not in the analysis.',
	'records.not_a_choice': 'Choose one of the column’s values, or leave the cell empty.',
	'records.no_page_before': 'This page was not read with the page before.',
	'reference.not_a_bibliography': 'These answers are not a list of references.',
	'reference.not_read': 'This page was not read, so it has no reference to correct.',
	'reference.none': 'This reference is no longer on the page. The references were read again.',
	'reference.nothing_before': 'No reference comes before this one, so it has none to be joined to.',
	'reference.not_joined': 'This reference is not joined to the one before.',
	'reference.words_not_found':
		'These words are not among the printed ones. Give the first words of the second reference as they are printed.',
	'reference.no_words': 'Type the reference as it is printed.',
	'reference.not_added': 'Only a reference you added can be removed. Leave this one out instead.',
	'prompt.unnamed_pipeline': 'A pipeline needs a name and at least one model.',
	'prompt.pipeline_taken': (p: Record<string, string>) =>
		`A pipeline is already called “${p.name}”. Choose another name.`,
	'workflow.incomplete': 'A workflow needs a name and at least one step, each with a model.',
	'workflow.no_steps': 'A workflow needs at least one step.',
	'workflow.not_earlier': 'A step can only read a step that comes before it.',
	'workflow.not_text':
		'A step can only read the text of an extraction, a transcription, a correction or a translation.',
	'workflow.cannot_read_text':
		'This step’s task does not read text: let it read the files instead.',
	'workflow.not_finished': 'This step has not finished yet.',
	'profile.no_name': 'An export profile needs a name.',
	'profile.no_columns': 'An export profile needs at least one column.',
	'profile.unnamed_column': 'Every column of an export profile needs a heading.',
	'profile.bad_heading': 'A column’s heading must fit on one line.',
	'profile.duplicate_heading': 'Two columns have the same heading.',
	'profile.bad_separator': 'The list separator cannot be empty or hold a line break.',
	'profile.bad_value': 'A column asks for a value Kalamu cannot give.',
	'prompt.invalid_file':
		'This is not a file of Kalamu prompts, a pipeline or a workflow, or it comes from a newer version of Kalamu.',
	'questions.invalid': 'These questions cannot be asked as they are.',
	'decisions.sort':
		'The files cannot be sorted this way: check the question, the option and the two thresholds.',
	'decisions.no_project':
		'Keeping and setting aside need the files in a project: add this job to one from the project’s page (Add an existing job).',
	'decisions.sample_sheet':
		'This file could not be read as sample decisions: check that it has a file column and a decision column with keep or set aside.',
	'handoff.blocked':
		'This selection cannot go on as it stands: what keeps it is shown below. Nothing was made and nothing was sent.',
	'handoff.left_behind':
		'Some of the documents you kept cannot go on: choose a reading for them, or tick that they stay behind. Nothing was made and nothing was sent.',
	'questions.unnamed': 'A question set needs a name.',
	'questions.invalid_file':
		'This is not a file of Kalamu question sets, or it comes from a newer version of Kalamu.',
	'provider.unknown': 'Unknown provider.',
	'provider.missing_key': 'No API key is saved for this provider. Add one in Settings.',
	'provider.consent':
		'Kalamu has not been allowed to send your files to this provider. Start again and choose Send when asked.',
	'provider.unsupported': 'This model cannot do this task.',
	'provider.retired':
		'Its provider no longer serves this model. Choose the model that replaces it in New job.',
	'provider.retired_unkept': (p: Record<string, string>) =>
		`${p.model} is no longer served by its provider, and its earlier answer for this part is no longer kept, so it cannot be read again.`,
	'provider.cannot_read':
		'This model cannot read some of the files: images need a model that reads images, and an analysis of a PDF a model that reads PDFs. Choose another model, or extract the text first and analyse the result.',
	'source.unsupported':
		'One of the files cannot be read for this task. Remove it, or choose another task.',
	'provider.auth': 'The provider rejected the API key. Check it in Settings.',
	'provider.quota': 'Your account with this provider has no credit or quota left.',
	'provider.rate_limited':
		'The provider’s rate limit was reached, even after waiting. Wait a few minutes, then try again.',
	'provider.transient': 'The provider could not be reached.',
	'provider.unreachable':
		'Kalamu could not connect to the provider. Check the internet connection; a job pauses and resumes on its own once the connection is back.',
	'provider.proxy':
		'A proxy or a firewall on this network answered in the provider’s place, so the provider was not reached and the API key was not checked. Ask the network’s administrators, or connect through another network.',
	'provider.blocked': 'The provider refused to return text for this page.',
	'provider.invalid_request': 'The provider rejected the request.',
	'provider.other': 'The provider sent an unexpected response.',
	'provider.unusable': 'The provider’s answer could not be used.',
	'provider.invalid_answer':
		'The model’s answer did not give the fields of the analysis, even when asked again. Choose a higher level under Thinking, or another model.',
	'provider.cut_off':
		'The answer stopped at the model’s output limit before it was complete. Send fewer pages in each call, ask for fewer or shorter fields, or choose a model that can write a longer answer.',
	'provider.cut_off_filter':
		'The provider’s filter stopped the answer before it was complete, so it cannot be read: the provider will not write about something in this text. Try another model or provider.',
	'provider.cut_off_other':
		'The provider stopped the answer before it was complete, for a reason other than the output limit, so it cannot be read. Try again later, or choose another model.',
	'provider.cut_off_repetition':
		'The model wrote the same words over and over, so Kalamu stopped its answer before the longest answer and kept nothing of it. Try another model, or turn or crop the page so that it is easier to read, then click Retry failed pages.',
	'provider.not_installed':
		'This offline model, or the language data it needs, has not been downloaded. Download it in Settings.',
	'provider.interrupted': 'Stopped before the end; it will continue when the job resumes.',
	'provider.out_of_memory':
		'The computer ran short of memory, or of graphics memory, for the offline model. Close other apps, then click Retry failed pages.',
	'offline.unknown_model': 'This offline model is not known to this version of Kalamu.',
	'offline.busy': 'Another model is downloading; wait for it to finish.',
	'offline.in_use': 'A running job uses this model; pause it first.',
	'offline.cancelled': 'Download cancelled.',
	'offline.download':
		'The model could not be downloaded. Check your internet connection and try again: the download continues where it stopped.',
	'offline.integrity': 'The downloaded model was damaged and has been discarded. Try again.',
	'offline.io': 'The model file could not be read or written.',
	'offline.no_space':
		'There is not enough free space on the drive that holds the models. Free some space and try again.',
	'output.write': 'The result files could not be written.',
	'disk.full':
		'The disk is full. Free some space, then try again: Settings › Storage shows what Kalamu keeps.',
	'disk.short': (p: Record<string, string>) =>
		`Not enough room on the disk: ${diskSize(p.free)} free, where this needs about ${diskSize(p.needed)}. Nothing was written. Free some space or choose another disk, then try again.`,
	'ollama.pull_not_here': (p: Record<string, string>) =>
		`Kalamu downloads a model only to Ollama on this computer, never to a server at ${p.host}.`,
	'ollama.pull_nothing_answers': (p: Record<string, string>) =>
		`Nothing answers at ${p.host}: check that Ollama is running, then try again.`,
	'ollama.pull_refused': (p: Record<string, string>) => `Ollama could not download ${p.model}.`,
	'ollama.pull_silent': (p: Record<string, string>) =>
		`Ollama sent nothing for ten minutes while downloading ${p.model}. Download again: it goes on from where it stopped.`,
	'ollama.pull_unfinished': (p: Record<string, string>) =>
		`The download of ${p.model} ended before the model was whole. Download again: it goes on from where it stopped.`,
	'ollama.pull_not_suggested': (p: Record<string, string>) =>
		`${p.model} is not among the models Kalamu suggests: download it with Ollama itself.`,
	'ollama.pull_busy': 'A model is already being downloaded: wait for it, or stop it.',
	'ollama.pull_registry_lookup': (p: Record<string, string>) =>
		`This computer could not reach ollama.com to download ${p.model}: its name lookup failed. Check this computer’s connection to the internet, then try again.`,
	'ollama.pull_registry_unreachable': (p: Record<string, string>) =>
		`This computer could not reach ollama.com to download ${p.model}. Check this computer’s connection to the internet, then try again.`,
	'ollama.pull_server_registry_lookup':
		'The server could not reach ollama.com: its name lookup failed. This is on the server’s side.',
	'ollama.pull_server_registry_unreachable':
		'The server could not reach ollama.com. This is on the server’s side.',
	'storage.refused': 'This folder cannot take Kalamu’s data: choose another.',
	'storage.busy': 'A move of the data folder is already under way.',
	'storage.store_build': 'The Mac App Store’s Kalamu cannot move its data folder.',
	'command_line.unavailable':
		'Kalamu cannot change how a terminal finds the command line in this copy.',
	'command_line.refused': 'The system refused the change, so nothing was changed.',
	'keys.keychain': 'The system’s keychain refused the request.',
	'keys.no_keychain':
		'No keyring is open on this desktop, so the key was not saved. Create or unlock one in your desktop’s password manager (Passwords and Keys on GNOME, KWallet on KDE), then save the key again. Kalamu never keeps keys in a plain file.',
	'keys.format': 'This key contains a character no API key has, so it was not saved.',
	'settings.write': 'The settings could not be saved.',
	'catalog.download': 'The model list could not be downloaded.',
	'catalog.invalid': 'The downloaded model list could not be read.',
	'catalog.refused':
		'The downloaded model list failed Kalamu’s checks, so it is not used. Kalamu keeps the list it has.',
	'file.read': 'The file could not be read or written.',
	'file.open': 'This file could not be opened. It may have been moved or deleted.',
	'file.missing':
		'The file is no longer where it was added, so its pages cannot be shown. Its results are kept; put it back to see it here.',
	'file.other_kind':
		'Kalamu opens only the kinds of file it reads, and this file is of another kind, so it was not opened.',
	'app.internal': 'Something went wrong inside the app.',
	'app.jobs_running':
		'Not while a job runs, a project is prepared for the search by meaning or an answer you asked for is awaited: wait for it to finish, or pause it.',
	'app.notDesktop': 'This works only in the desktop app.',
	'project.file_not_kalamu': 'This file is not a Kalamu project file.',
	'project.file_damaged':
		'This project file is damaged, perhaps cut short while it was copied. Ask for it again, or copy it again.',
	'project.file_newer':
		'This project file was saved by a newer version of Kalamu. Update Kalamu, then open it again.',
	'project.file_write':
		'The project file could not be written. Check that there is enough free space, or choose another place.',
	'project.file_read': 'The project file could not be read.',
	'project.frozen_text_missing':
		'The project was not saved: the corrected text a job read, which Kalamu kept as it was then, is no longer in Kalamu’s data folder. A file saved earlier under this name is unchanged.',
	'project.frozen_text_changed':
		'The project was not saved: the corrected text a job read, which Kalamu kept as it was then, has changed since. A file saved earlier under this name is unchanged.',
	/* Settings › Ollama and other servers. An address refused names `server` when it comes from the list
	   saved, nothing when it was just typed. */
	'server.address_empty': (p: Record<string, string>) =>
		p.server
			? `The server “${p.server}” has no address. Change it in Settings › Ollama and other servers.`
			: 'Type the server’s address, such as http://localhost:11434.',
	'server.address_unreadable': (p: Record<string, string>) =>
		p.server
			? `The address of the server “${p.server}” cannot be read. Change it in Settings › Ollama and other servers.`
			: 'This is not an address Kalamu can read. Write it as http://localhost:11434.',
	'server.address_scheme': (p: Record<string, string>) =>
		p.server
			? `The address of the server “${p.server}” must start with http:// or https://.`
			: 'The address must start with http:// or https://.',
	'server.address_credentials': (p: Record<string, string>) =>
		p.server
			? `The address of the server “${p.server}” holds a user name or password. Leave them out, and give a key under “This server asks for a key”.`
			: 'Leave the user name and password out of the address. If the server asks for a key, tick “This server asks for a key” and give it there.',
	'server.address_query': (p: Record<string, string>) =>
		p.server
			? `The address of the server “${p.server}” holds a ? or a #. Leave out what follows them.`
			: 'Leave out what follows ? or # in the address.',
	'server.nothing_answers': (p: Record<string, string>) =>
		`Nothing answers at ${p.host}. Check the address, and that the server’s program (Ollama, for instance) is running on that computer. For another computer, check that it was set to accept connections from the network: Ollama accepts only its own computer’s until told otherwise.`,
	'server.not_ready': (p: Record<string, string>) =>
		`The server at ${p.host} is there, but not ready: it is starting, or busy. A server that starts only when it is asked can take several minutes. Try again in a few minutes.`,
	'server.not_a_server': (p: Record<string, string>) =>
		`Something answers at ${p.host}, but it is not a server Kalamu knows: Ollama, or a server that speaks like OpenAI’s. Check the address with whoever runs it.`,
	'server.key_needed': (p: Record<string, string>) =>
		`The server at ${p.host} asks for a key. Tick “This server asks for a key” and give it.`,
	'server.key_refused': (p: Record<string, string>) =>
		`The server at ${p.host} refused the key. Check it with whoever runs the server.`,
	'server.unreadable': (p: Record<string, string>) =>
		`The server at ${p.host} answered, but Kalamu could not read its answer.`,
	'server.not_found': 'This server is no longer in the list. Close the form and look again.',
	'server.not_tried': (p: Record<string, string>) =>
		`${p.model} has not been tried at this address. Try it first.`,
	'server.did_nothing': (p: Record<string, string>) =>
		`${p.model} neither read the trial’s picture, filled its form, transcribed its recording, turned its text into numbers nor answered its quick decision, so it is left out.`,
	'server.key_empty': 'Type the key this server asks for, or untick “This server asks for a key”.',
	'server.key_missing': (p: Record<string, string>) =>
		`“${p.server}” asks for a key: type it, or untick “This server asks for a key”.`,
	'server.bad_id': (p: Record<string, string>) =>
		`The server “${p.server}” is saved under an id Kalamu does not accept. Remove it and add it again.`,
	'server.same_id': (p: Record<string, string>) =>
		`The server “${p.server}” is saved twice under the same id. Remove it and add it again.`,
	'server.no_name': 'Give the server a name.',
	'server.same_name': (p: Record<string, string>) =>
		`A server is already called “${p.name}”. Choose another name.`,
	'server.at_once': (p: Record<string, string>) =>
		`Requests at the same time for “${p.server}” must be from 1 to ${p.most}.`,
	'server.model_no_name': (p: Record<string, string>) =>
		`A model of the server “${p.server}” has no name.`,
	'server.model_twice': (p: Record<string, string>) =>
		`${p.model} is listed twice for the server “${p.server}”.`,
	'server.no_answer_room': (p: Record<string, string>) =>
		`The longest answer of ${p.model} on “${p.server}” must be more than 0 tokens.`,
	'server.context_too_small': (p: Record<string, string>) =>
		`${p.model} on “${p.server}” must read more tokens than its longest answer: raise “Reads up to”, or lower “Longest answer”.`,
	'server.price': (p: Record<string, string>) =>
		`A price of ${p.model} on “${p.server}” is not a number of 0 or more.`,
	'server.trial_day': (p: Record<string, string>) =>
		`The day ${p.model} on “${p.server}” was tried cannot be read. Try it again.`,
	'server.memory': (p: Record<string, string>) =>
		`The memory of “${p.server}” must be from ${p.least} to ${p.most} GB.`,
	'server.picture_side': (p: Record<string, string>) =>
		`The largest side of a picture sent to ${p.model} on “${p.server}” must be from ${p.least} to ${p.most} pixels.`,
	'server.write': 'The list of your servers could not be saved.',
	'server.key_elsewhere':
		'A server’s key is set with the server, in Settings › Ollama and other servers.',
	'server.trial_stopped': (p: Record<string, string>) => `The trial of ${p.model} was stopped.`,
	'server.search_stopped': 'The search for the server was stopped.',
	'server.in_use': (p: Record<string, string>) =>
		`“${p.server}” is in use by a running job, or a preparation for the search by meaning. Pause it, or let it finish, then change or remove the server.`,
	'server.removed':
		'This uses a server that was removed in Settings › Ollama and other servers. Add the server again, then start a new job with it: a server added again is a new server, which earlier jobs do not name.',
	'register_checks.unnamed': 'Give the check set a name.',
	'register_checks.empty': 'Add at least one rule to the check set.',
	'register_checks.unnamed_rule': 'Give every rule a label.',
	'register_checks.duplicate_rule': 'Two rules share the same identifier.',
	'register_checks.missing_column': 'Choose a column for every rule.',
	'register_checks.empty_allowed': 'Enter at least one allowed value.',
	'register_checks.invalid_step': 'Sequence step must be 1 or more.',
	'register_checks.sequence_empty': 'A sequence rule must check gaps, repeats, or both.',
	'register_checks.subtotal_marker':
		'A subtotal rule needs both a row-kind column and a total marker, or neither.',
	'register_checks.missing_unit': 'Give every subtotal rule an explicit unit.',
	'register_checks.too_many_decimals': 'Subtotal rules support at most 9 decimal places.',
	'register_checks.invalid_tolerance': 'Enter a non-negative tolerance number.',
	'register_checks.note_required':
		'Add a short note explaining why this finding stands as written.',
	'register_checks.invalid_file': 'This is not a Kalamu register checks file.'
};
