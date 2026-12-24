// Every address of the site, in both languages. A page is named here once; links, the language
// switch, the sitemap and hreflang all read it from here.

export const LANGUAGES = ['en', 'fr'] as const;
export type Language = (typeof LANGUAGES)[number];

export const PAGES = {
	home: { en: '/', fr: '/fr/' },
	features: { en: '/features/', fr: '/fr/fonctions/' },
	download: { en: '/download/', fr: '/fr/telecharger/' },
	about: { en: '/about/', fr: '/fr/a-propos/' },
	handwriting: { en: '/handwriting/', fr: '/fr/manuscrits/' },
	newspapers: { en: '/newspapers/', fr: '/fr/journaux/' },
	interviews: { en: '/interviews/', fr: '/fr/entretiens/' },
	literature: { en: '/literature/', fr: '/fr/litterature/' },
	guide: { en: '/guide/', fr: '/guide/fr/' }
} as const;

export type PageName = keyof typeof PAGES;

/** Pages written in English only. */
export const ENGLISH_ONLY = {
	releases: '/releases.html',
	privacy: '/privacy.html',
	formats: '/formats.html'
} as const;

export function page(name: PageName, language: Language): string {
	return PAGES[name][language];
}

/** A chapter of the guide, `index` being its first page: the addresses released versions of
 * Kalamu open (`src/lib/guide.ts` in the app), so they never change. */
export function chapter(slug: string, language: Language, anchor?: string): string {
	const file = slug === 'index' ? '' : `${slug}.html`;
	return `${PAGES.guide[language]}${file}${anchor ? `#${anchor}` : ''}`;
}
