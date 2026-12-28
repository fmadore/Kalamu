import { readdirSync, readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { describeError, errorStep, failureText } from './errors.js';
import { en } from './i18n/index.js';
import { fr } from './i18n/fr/index.js';

/** Every id the Rust side can send, read from its source so a new id needs a sentence. */
function rustIds(): string[] {
	const sources = [
		'crates/engine/src/lib.rs',
		'crates/engine/src/error.rs',
		'crates/prompts/src/lib.rs',
		'crates/core/src/analysis/cited/edit.rs',
		'crates/core/src/workflow.rs',
		'crates/core/src/provider/error.rs',
		'crates/core/src/units.rs',
		'crates/core/src/profile.rs',
		'crates/core/src/dictionary.rs',
		'crates/core/src/project.rs',
		'crates/core/src/project_file.rs',
		'crates/offline/src/lib.rs',
		'crates/search/src/lib.rs',
		'crates/engine/src/meaning/error.rs',
		'crates/core/src/address.rs',
		'crates/core/src/disk.rs',
		'crates/providers/src/own/discover.rs',
		'crates/providers/src/own/pull.rs',
		'crates/catalog/src/own/problems.rs',
		'crates/catalog/src/own/draft.rs',
		'crates/references/src/lib.rs',
		'crates/iiif/src/lib.rs',
		'crates/core/src/passage_correction.rs',
		'crates/core/src/records.rs',
		'crates/core/src/bibliography/edit.rs',
		'crates/core/src/regions/drawn.rs',
		'crates/core/src/region_reading.rs',
		'crates/media/src/region.rs',
		'crates/media/src/reason.rs',
		'crates/engine/src/failure.rs',
		'src-tauri/src/errors.rs',
		...readdirSync('src-tauri/src/commands').map((f) => `src-tauri/src/commands/${f}`)
	].map((p) => readFileSync(p, 'utf8'));
	const ids = new Set<string>();
	for (const source of sources) {
		for (const match of source.matchAll(/"([a-z]+\.[a-z_]+)"/g)) {
			const id = match[1];
			if (
				/^(job|media|prompt|provider|output|keys|settings|catalog|file|app|offline|source|project|workflow|search|meaning|unit|profile|dictionary|cited|server|disk|storage|references|reference|library|passage|records|region|spending|ollama)\./.test(
					id
				)
			) {
				ids.add(id);
			}
		}
	}
	return [...ids];
}

describe('error sentences', () => {
	it('exist for every id the core sends', () => {
		const missing = rustIds().filter((id) => !(id in en.error));
		expect(missing).toEqual([]);
	});

	it('exist in French for every id the core sends', () => {
		const missing = rustIds().filter((id) => !(id in fr.error));
		expect(missing).toEqual([]);
	});

	it('name the server, the host or the model a server’s failure is about', () => {
		const sentence = (id: string, params?: Record<string, string>) =>
			describeError(params ? { id, params } : { id }, en);
		const nothing = sentence('server.nothing_answers', { host: '192.168.1.20:11434' });
		expect(nothing).toContain('Nothing answers at 192.168.1.20:11434');
		// Never blamed on the internet connection: what to check is the server's program.
		expect(nothing).not.toMatch(/internet/i);
		expect(nothing).toContain('running');
		// A server that is starting is there (#606).
		const starting = sentence('server.not_ready', { host: 'api.example' });
		expect(starting).toContain('The server at api.example is there, but not ready');
		expect(starting).not.toMatch(/nothing answers/i);
		expect(sentence('server.key_refused', { host: 'locked.lan' })).toContain('locked.lan');
		expect(sentence('server.did_nothing', { model: 'llama3.1:8b' })).toContain('llama3.1:8b');
		expect(sentence('server.at_once', { server: 'Lab', most: '8' })).toContain('from 1 to 8');
		// An address typed is said plainly; one from the saved list names its server.
		expect(sentence('server.address_scheme')).toBe(
			'The address must start with http:// or https://.'
		);
		expect(sentence('server.address_scheme', { server: 'Lab' })).toContain('“Lab”');
		const french = describeError({ id: 'server.key_needed', params: { host: 'uni.example' } }, fr);
		expect(french).toContain('uni.example');
		expect(french).toContain('Ce serveur demande une clé');
	});

	it('give both sizes when work is refused for want of room', () => {
		const short = { id: 'disk.short', params: { free: '412000000', needed: '3268435456' } };
		expect(describeError(short, en)).toContain('412 MB free, where this needs about 3.3 GB');
		expect(describeError(short, fr)).toContain('412 Mo libres, quand il faudrait environ 3,3 Go');
	});

	it('add the detail after the sentence and fall back to it for unknown ids', () => {
		expect(describeError({ id: 'provider.auth', detail: '401' }, en)).toBe(
			'The provider rejected the API key. Check it in Settings. (401)'
		);
		expect(describeError({ id: 'future.thing', detail: 'disk full' }, en)).toBe('disk full');
		expect(describeError(new Error('boom'), en)).toBe('boom');
	});

	it('put the values an error names into its sentence', () => {
		const m = {
			...en,
			error: {
				...en.error,
				'server.nothing_answers': (p: Record<string, string>) => `No ${p.host}`
			}
		} as unknown as typeof en;
		expect(
			describeError({ id: 'server.nothing_answers', params: { host: '10.0.0.2:11434' } }, m)
		).toBe('No 10.0.0.2:11434');
	});

	it('name the step of a workflow once, before the sentence', () => {
		const refused = { id: 'job.no_language', step: 2 };
		expect(describeError(refused, en)).toBe('Step 2: Choose the language to translate into.');
		expect(errorStep(refused)).toBe(2);
		expect(errorStep({ id: 'job.no_language' })).toBeNull();
	});

	it('says a piece whose answer stayed unusable failed for good, with the engine’s reason', () => {
		const failed = {
			id: 'provider.invalid_answer',
			detail: 'the model left every field empty, though the text runs to about 4,800 words'
		};
		const said = describeError(failed, en);
		expect(said).toContain('even when asked again');
		expect(said).not.toContain('asks it again');
		expect(said).toContain('(the model left every field empty');
	});

	it('word a failed piece in the interface’s language, the stored sentence standing otherwise', () => {
		const stored =
			'The computer ran short of memory, or of graphics memory, for the offline model. Close other apps, then click Retry failed pages';
		const memory = { id: 'provider.out_of_memory' };
		expect(failureText(stored, memory, fr)).toBe(fr.error['provider.out_of_memory']);
		expect(failureText(stored, memory, en)).toBe(en.error['provider.out_of_memory']);
		// The provider's own words follow the sentence, as for a command's error.
		expect(
			failureText('The provider refused…', { id: 'provider.blocked', detail: 'SAFETY' }, fr)
		).toBe(`${fr.error['provider.blocked']} (SAFETY)`);
		// A model no longer served is named.
		expect(
			failureText('…', { id: 'provider.retired_unkept', params: { model: 'gemini-1.0-pro' } }, fr)
		).toContain('Son fournisseur ne sert plus gemini-1.0-pro');
		// An id this version does not know, or none (a piece failed before ids were kept).
		expect(failureText(stored, { id: 'provider.from_the_future' }, fr)).toBe(stored);
		expect(failureText(stored, undefined, fr)).toBe(stored);
		expect(failureText(stored, null, fr)).toBe(stored);
		expect(failureText(null, undefined, fr)).toBe('');
	});

	it('word in French what a file, a source, a combining or a batch failed for', () => {
		// A page FFmpeg could not cut: FFmpeg's own words follow, untranslated.
		expect(
			failureText(
				'FFmpeg failed: moov atom not found',
				{ id: 'media.ffmpeg', detail: 'moov atom not found' },
				fr
			)
		).toBe('FFmpeg n’a pas pu convertir ou découper ce fichier. (moov atom not found)');
		// A source that could not be opened is named by its file's name.
		expect(
			failureText(
				'Could not read C:\\Archives\\registre.pdf: os error 2',
				{ id: 'media.read', detail: 'os error 2', params: { file: 'registre.pdf' } },
				fr
			)
		).toBe('registre.pdf n’a pas pu être lu. (os error 2)');
		expect(describeError({ id: 'media.read' }, fr)).toBe('Le fichier n’a pas pu être lu.');
		// A page with no text names its page; a page set's file names its file.
		expect(
			failureText('…', { id: 'media.page_without_text', params: { page: '3' } }, fr)
		).toContain('La page 3 n’a pas de texte à lire');
		expect(
			failureText('…', { id: 'media.page_changed', params: { file: 'page 2.png' } }, fr)
		).toContain('Le fichier de la page, page 2.png, a changé');
		// A table of contents not combined, and a batch given up on.
		expect(failureText('Some pages could not be read…', { id: 'job.pages_unread' }, fr)).toBe(
			'Certaines pages n’ont pas pu être lues. Relancez-les, et les pages seront combinées.'
		);
		expect(
			failureText('the batch expired', { id: 'job.batch_ended', detail: 'the batch expired' }, fr)
		).toContain('Le fournisseur a clos le lot');
		expect(failureText('…', { id: 'source.lines_unreadable' }, fr)).toContain(
			'Utiliser ce texte dans un nouveau traitement'
		);
		// No sentence of these reads as English in French.
		for (const id of [
			'media.pdf',
			'media.changed',
			'job.no_page_read',
			'job.no_part_read',
			'job.batch_unreadable',
			'job.batch_overdue',
			'source.frozen_unreadable'
		]) {
			expect(describeError({ id }, fr)).not.toBe(describeError({ id }, en));
		}
	});
});
