import { satteri } from '@astrojs/markdown-satteri';
import { defineConfig, fontProviders, sharpImageService } from 'astro/config';
import { hastPlugins, mdastPlugins } from './src/markdown/index.ts';
import { SITE_URL } from './src/site.ts';

/** Fontsource's subsets: the second is fetched only by a page that shows one of its characters. */
const LATIN = [
	'U+0000-00FF, U+0131, U+0152-0153, U+02BB-02BC, U+02C6, U+02DA, U+02DC, U+0304, U+0308, U+0329, U+2000-206F, U+20AC, U+2122, U+2191, U+2193, U+2212, U+2215, U+FEFF, U+FFFD'
] as const;
const LATIN_EXT = [
	'U+0100-02BA, U+02BD-02C5, U+02C7-02CC, U+02CE-02D7, U+02DD-02FF, U+1D00-1DBF, U+1E00-1E9F, U+1EF2-1EFF, U+2020, U+20A0-20AB, U+20AD-20C4, U+2113, U+2C60-2C7F, U+A720-A7FF'
] as const;

function variants(
	files: string,
	name: (subset: string, style: string) => string,
	weight: string,
	styles: ('normal' | 'italic')[]
) {
	const all = styles.flatMap((style) =>
		(
			[
				['latin', LATIN],
				['latin-ext', LATIN_EXT]
			] as const
		).map(([subset, range]) => ({
			src: [`${files}/${name(subset, style)}.woff2`] as [string],
			weight,
			style,
			unicodeRange: [...range] as [string]
		}))
	);
	return all as [(typeof all)[number], ...typeof all];
}

export default defineConfig({
	site: SITE_URL,
	// Also for the app's files that the site reads, whose own settings need the app's packages.
	vite: { tsconfig: 'tsconfig.json' },
	markdown: {
		processor: satteri({ mdastPlugins, hastPlugins }),
		// Coloured by src/styles/prose.css, in the site's own inks.
		shikiConfig: { theme: 'css-variables' }
	},
	build: {
		// The addresses released versions of Kalamu and the stores link to: `/guide/first-job.html`,
		// `/privacy.html`. `file.astro` gives `file.html`, `folder/index.astro` gives `folder/`.
		format: 'preserve',
		// A page's few kilobytes of style go with it, rather than hold it back for two more requests.
		inlineStylesheets: 'always'
	},
	// AVIF at sharp's usual effort takes nine times as long for the same size.
	image: {
		service: sharpImageService({ avif: { effort: 2, quality: 50 }, webp: { quality: 78 } })
	},
	// The app's three faces, served from here: no font service.
	fonts: [
		{
			provider: fontProviders.local(),
			name: 'Instrument Sans',
			cssVariable: '--font-sans',
			fallbacks: ['Segoe UI Variable', 'Segoe UI', 'system-ui', 'sans-serif'],
			options: {
				variants: variants(
					'@fontsource-variable/instrument-sans/files',
					(subset, style) => `instrument-sans-${subset}-wght-${style}`,
					'400 700',
					['normal', 'italic']
				)
			}
		},
		{
			provider: fontProviders.local(),
			name: 'Source Serif 4',
			cssVariable: '--font-serif',
			fallbacks: ['Iowan Old Style', 'Georgia', 'Times New Roman', 'serif'],
			options: {
				variants: variants(
					'@fontsource-variable/source-serif-4/files',
					// The large sizes have a finer cut of their own, which no title in italics needs.
					(subset, style) =>
						`source-serif-4-${subset}-${style === 'normal' ? 'opsz' : 'wght'}-${style}`,
					'200 900',
					['normal', 'italic']
				)
			}
		},
		{
			provider: fontProviders.local(),
			name: 'IBM Plex Mono',
			cssVariable: '--font-mono',
			fallbacks: ['Cascadia Mono', 'Consolas', 'Menlo', 'monospace'],
			options: {
				variants: variants(
					'@fontsource/ibm-plex-mono/files',
					(subset, style) => `ibm-plex-mono-${subset}-400-${style}`,
					'400',
					['normal']
				)
			}
		}
	]
});
