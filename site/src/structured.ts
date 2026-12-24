// What a page says of itself to search engines, in schema.org's words, which the types hold it to.

import type * as schema from 'schema-dts';
import { guideWords } from './copy/guide.ts';
import { meta } from './copy/meta.ts';
import { DOI } from './data/doi.ts';
import { page } from './paths.ts';
import { cardOf, type SitePage } from './registry.ts';
import { AUTHOR, REPOSITORY, SITE_URL, STORE, VERSION } from './site.ts';

const at = (path: string) => new URL(path, SITE_URL).href;
const day = (date: Date) => date.toISOString().slice(0, 10);

const person = {
	'@type': 'Person',
	'@id': at('/about/#author'),
	name: AUTHOR.name,
	url: AUTHOR.url,
	sameAs: [AUTHOR.orcid],
	affiliation: { '@type': 'CollegeOrUniversity', name: 'University of Bayreuth' }
} satisfies schema.Person;

function software(language: SitePage['language']): schema.SoftwareApplication {
	return {
		'@type': 'SoftwareApplication',
		'@id': at('/#kalamu'),
		name: 'Kalamu',
		description: meta[language].home.description,
		url: at(page('home', language)),
		applicationCategory: 'EducationalApplication',
		operatingSystem: 'Windows 11, macOS 14, Linux (x86-64)',
		softwareVersion: VERSION,
		downloadUrl: at(page('download', language)),
		releaseNotes: at('/releases.html'),
		softwareHelp: {
			'@type': 'CreativeWork',
			name: guideWords[language].title,
			url: at(page('guide', language))
		},
		license: 'https://opensource.org/license/mit',
		isAccessibleForFree: true,
		offers: { '@type': 'Offer', price: '0', priceCurrency: 'EUR' },
		inLanguage: ['en', 'fr'],
		author: { '@id': person['@id'] },
		sameAs: [`https://doi.org/${DOI}`, REPOSITORY, STORE]
	};
}

/** The trail a search result shows above the title. */
function trail(me: SitePage): schema.BreadcrumbList {
	const steps = [{ name: 'Kalamu', path: page('home', me.language) }];
	const guide = { name: guideWords[me.language].title, path: page('guide', me.language) };
	if (me.kind === 'chapter') steps.push(guide);
	if (me.path !== guide.path) steps.push({ name: me.name, path: me.path });
	return {
		'@type': 'BreadcrumbList',
		itemListElement: steps.map((step, i) => ({
			'@type': 'ListItem',
			position: i + 1,
			name: step.name,
			item: at(step.path)
		}))
	};
}

export function structured(me: SitePage): string {
	const website = {
		'@type': 'WebSite',
		'@id': at('/#website'),
		name: 'Kalamu',
		url: SITE_URL,
		inLanguage: ['en', 'fr'],
		publisher: { '@id': person['@id'] }
	} satisfies schema.WebSite;
	const common = {
		url: at(me.path),
		name: me.name,
		description: me.description,
		inLanguage: me.language,
		image: at(cardOf(me.path)),
		dateModified: day(me.changed),
		isPartOf: { '@id': website['@id'] },
		about: { '@id': at('/#kalamu') }
	};
	const itself: schema.TechArticle | schema.WebPage =
		me.kind === 'chapter'
			? { '@type': 'TechArticle', headline: me.name, author: { '@id': person['@id'] }, ...common }
			: { '@type': me.section === 'about' ? 'AboutPage' : 'WebPage', ...common };
	const parts: schema.Thing[] = [website, person, itself];
	if (me.kind === 'home' || me.section === 'download') parts.push(software(me.language));
	if (me.kind !== 'home') parts.push(trail(me));
	const graph: schema.Graph = { '@context': 'https://schema.org', '@graph': parts };
	return JSON.stringify(graph);
}
