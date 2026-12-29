// Messages that count, at 0, 1 and 2, in both languages (#387): one thing is never written in
// the plural ("1 segments sur 1"), and a French participle agrees with what it counts. French
// writes 0 and 1 in the singular, English only 1.

import { describe, expect, it } from 'vitest';

import { en } from './en/index.js';
import { fr } from './fr/index.js';

describe('counts in English', () => {
	it('say one thing in the singular', () => {
		expect([0, 1, 2].map((n) => en.jobs.progress(n, 1))).toEqual([
			'0 of 1 piece',
			'1 of 1 piece',
			'2 of 1 piece'
		]);
		expect(en.jobs.progress(1, 2)).toBe('1 of 2 pieces');
		expect(en.meaning.setup.running(1, 1)).toBe('Preparing: 1 of 1 passage…');
		expect(en.meaning.setup.running(0, 2)).toBe('Preparing: 0 of 2 passages…');
		expect([0, 1, 2].map((n) => en.meaning.setup.changed(n))).toEqual([
			'0 corrected since they were prepared',
			'1 corrected since it was prepared',
			'2 corrected since they were prepared'
		]);
		expect(en.meaning.map.changed(1)).toBe('1 corrected since it was prepared.');
		expect(en.meaning.map.changed(2)).toBe('2 corrected since they were prepared.');
		expect([1, 2].map((n) => en.settings.testOk(n))).toEqual([
			'Key works: 1 model available',
			'Key works: 2 models available'
		]);
		expect(en.settings.testOk(0)).toBe('Key works: 0 models available');
		expect(en.newJob.modelLanguages(1)).toBe('The only language it supports');
		expect(en.newJob.modelLanguages(2)).toBe('The 2 languages it supports');
	});

	it('say a sample of one page as one page', () => {
		expect(en.newJob.sample(1)).toBe('Only the first page of each document');
		expect(en.newJob.sample(2)).toBe('Only the first 2 pages of each document');
		expect(en.newJob.trySample.spread(1)).toBe('1 page from each document');
		expect(en.newJob.trySample.spread(2)).toBe('2 pages spread through each document');
		expect(en.jobs.sample.first(1)).toBe('A sample: the first page of each document.');
		expect(en.jobs.sample.first(2)).toBe('A sample: the first 2 pages of each document.');
		expect(en.jobs.sample.spread(1)).toBe('A sample: 1 page from each document.');
		expect(en.jobs.sample.spread(2)).toBe('A sample: 2 pages spread through each document.');
	});

	it('say a reviewed selection of one document', () => {
		const t = en.handoff;
		expect([1, 2].map((n) => t.go(n))).toEqual([
			'Continue with 1 document',
			'Continue with 2 documents'
		]);
		expect(t.countsByHand(1, 1, 0, 0, 0, 0)).toBe('1 document: 1 kept, 0 set aside, 0 undecided');
		expect(t.countsByHand(4, 2, 1, 1, 1, 1)).toBe(
			'4 documents: 2 kept (1 by hand), 1 set aside (1 by hand), 1 undecided'
		);
		expect([1, 2].map((n) => t.leaveBehind(n))).toEqual([
			'Go on without the document kept that cannot go',
			'Go on without the 2 documents kept that cannot go'
		]);
		expect([1, 2].map((n) => t.removed(n))).toEqual(['1 no longer goes on', '2 no longer go on']);
	});

	it('say the references of a bibliography', () => {
		const t = en.bibliography;
		expect([0, 1, 2].map((n) => t.found(n))).toEqual([
			'0 references',
			'1 reference',
			'2 references'
		]);
		expect([1, 2].map((n) => t.empty(n))).toEqual(['1 empty part', '2 empty parts']);
		expect([1, 2].map((n) => t.job.counted(n, n))).toEqual([
			'1 reference read in 1 document',
			'2 references read in 2 documents'
		]);
		expect([1, 2].map((n) => t.job.pagesNotRead(n))).toEqual([
			'1 page not read: what it cites is missing',
			'2 pages not read: what they cite is missing'
		]);
		expect([0, 1].map((n) => t.job.written(n))).toEqual([
			'File written, with 0 references.',
			'File written, with 1 reference.'
		]);
	});
});

describe('counts in French', () => {
	/** French puts a no-break space before a colon; the tests read it as a space. */
	const plain = (s: string) => s.replace(/ /g, ' ');

	it('say 0 and 1 in the singular', () => {
		expect([0, 1, 2].map((n) => fr.jobs.progress(n, 2))).toEqual([
			'0 segment sur 2',
			'1 segment sur 2',
			'2 segments sur 2'
		]);
		expect(fr.jobs.progress(1, 1)).toBe('1 segment sur 1');
		expect([0, 1, 2].map((n) => plain(fr.meaning.setup.running(n, 2)))).toEqual([
			'Préparation : 0 passage sur 2…',
			'Préparation : 1 passage sur 2…',
			'Préparation : 2 passages sur 2…'
		]);
		expect([0, 1, 2].map((n) => fr.meaning.setup.prepared(n))).toEqual([
			'0 déjà préparée',
			'1 déjà préparée',
			'2 déjà préparées'
		]);
		expect(fr.meaning.setup.missing(1)).toBe('1 pas encore préparée');
		expect(fr.meaning.setup.missing(2)).toBe('2 pas encore préparées');
		expect(fr.meaning.setup.changed(1)).toBe('1 corrigée depuis sa préparation');
		expect(fr.meaning.setup.changed(2)).toBe('2 corrigées depuis leur préparation');
		expect(fr.meaning.map.notPrepared(1)).toBe('1 pas encore préparé pour ce modèle.');
		expect(fr.meaning.map.notPrepared(2)).toBe('2 pas encore préparés pour ce modèle.');
		expect(fr.meaning.map.changed(1)).toBe('1 corrigé depuis sa préparation.');
		expect(fr.meaning.map.changed(2)).toBe('2 corrigés depuis leur préparation.');
		expect([0, 1, 2].map((n) => plain(fr.settings.testOk(n)))).toEqual([
			'La clé fonctionne : 0 modèle disponible',
			'La clé fonctionne : 1 modèle disponible',
			'La clé fonctionne : 2 modèles disponibles'
		]);
		expect(fr.newJob.modelLanguages(1)).toBe('La seule langue qu’il prend en charge');
		expect(fr.newJob.modelLanguages(2)).toBe('Les 2 langues qu’il prend en charge');
	});

	it('agree the compared documents with their number', () => {
		expect([0, 1, 2, 9].map((n) => fr.meaning.coverage.compared(n, 11))).toEqual([
			'Texte de 0 document comparé sur 11.',
			'Texte de 1 document comparé sur 11.',
			'Texte de 2 documents comparés sur 11.',
			'Texte de 9 documents comparés sur 11.'
		]);
	});

	it('say a sample of one page as one page', () => {
		expect(fr.newJob.sample(1)).toBe('Seulement la première page de chaque document');
		expect(fr.newJob.sample(2)).toBe('Seulement les 2 premières pages de chaque document');
		expect(fr.newJob.trySample.spread(1)).toBe('1 page prise dans chaque document');
		expect(fr.newJob.trySample.spread(2)).toBe('2 pages prises ici et là dans chaque document');
		expect(plain(fr.jobs.sample.first(1))).toBe('Un essai : la première page de chaque document.');
		expect(plain(fr.jobs.sample.first(2))).toBe(
			'Un essai : les 2 premières pages de chaque document.'
		);
		expect(plain(fr.jobs.sample.spread(1))).toBe('Un essai : 1 page prise dans chaque document.');
		expect(plain(fr.jobs.sample.spread(2))).toBe(
			'Un essai : 2 pages prises ici et là dans chaque document.'
		);
	});

	it('agree a reviewed selection with its number', () => {
		const t = fr.handoff;
		expect([1, 2].map((n) => t.go(n))).toEqual([
			'Continuer avec 1 document',
			'Continuer avec 2 documents'
		]);
		expect([0, 1, 2].map((n) => plain(t.countsByHand(n, n, 0, n, n, 0)))).toEqual([
			'0 document : 0 gardé, 0 écarté, 0 sans décision',
			'1 document : 1 gardé, 1 écarté (1 à la main), 0 sans décision',
			'2 documents : 2 gardés, 2 écartés (2 à la main), 0 sans décision'
		]);
		expect([1, 2].map((n) => t.leaveBehind(n))).toEqual([
			'Continuer sans le document gardé qui ne peut pas suivre',
			'Continuer sans les 2 documents gardés qui ne peuvent pas suivre'
		]);
		expect([0, 1, 2].map((n) => t.changedInputs(n))).toEqual([
			'0 modifié',
			'1 modifié',
			'2 modifiés'
		]);
		expect([1, 2].map((n) => t.left(n, n, n))).toEqual([
			'1 laissé de côté, 1 écarté, 1 sans décision',
			'2 laissés de côté, 2 écartés, 2 sans décision'
		]);
		expect([1, 2].map((n) => t.readBefore(n))).toEqual([
			'1 lu par un traitement antérieur',
			'2 lus par un traitement antérieur'
		]);
	});

	it('agree the references of a bibliography with their number', () => {
		const t = fr.bibliography;
		expect([0, 1, 2].map((n) => t.found(n))).toEqual([
			'0 référence',
			'1 référence',
			'2 références'
		]);
		expect([0, 1, 2].map((n) => t.job.counted(n, n))).toEqual([
			'0 référence relevée dans 0 document',
			'1 référence relevée dans 1 document',
			'2 références relevées dans 2 documents'
		]);
		expect([1, 2].map((n) => t.job.corrected(n))).toEqual(['1 corrigée', '2 corrigées']);
		expect([1, 2].map((n) => plain(t.job.pagesNotRead(n)))).toEqual([
			'1 page non lue : ce qu’elle cite manque',
			'2 pages non lues : ce qu’elles citent manque'
		]);
		expect([0, 1, 2].map((n) => t.job.written(n))).toEqual([
			'Fichier écrit, avec 0 référence.',
			'Fichier écrit, avec 1 référence.',
			'Fichier écrit, avec 2 références.'
		]);
		expect([1, 2].map((n) => plain(t.job.losses.unknownAuthors(n)))).toEqual([
			'1 dont les auteurs sont un tiret que rien n’explique : écrite sans eux',
			'2 dont les auteurs sont un tiret que rien n’explique : écrites sans eux'
		]);
	});
});
