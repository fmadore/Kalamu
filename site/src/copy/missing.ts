// The page shown where there is none. The host has one for every address, so it speaks both
// languages.

import { page, type Language } from '../paths.ts';
import { REPOSITORY } from '../site.ts';
import { french } from './french.ts';

const en = {
	heading: 'There is no page here',
	text: 'The address may have changed, or have a letter wrong.',
	links: [
		['Home page', page('home', 'en')],
		['What Kalamu does', page('features', 'en')],
		['Guide', page('guide', 'en')],
		['Download', page('download', 'en')],
		['Documents for developers', `${REPOSITORY}/tree/main/docs`]
	]
};

const fr: typeof en = french({
	heading: 'Il n’y a pas de page ici',
	text: 'L’adresse a peut-être changé, ou une lettre manque.',
	links: [
		['Page d’accueil', page('home', 'fr')],
		['Ce que fait Kalamu', page('features', 'fr')],
		['Guide', page('guide', 'fr')],
		['Télécharger', page('download', 'fr')],
		['Documents pour les développeurs', `${REPOSITORY}/tree/main/docs`]
	]
});

export const missing: Record<Language, typeof en> = { en, fr };
