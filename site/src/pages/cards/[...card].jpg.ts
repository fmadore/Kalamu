import type { APIRoute, GetStaticPaths } from 'astro';
import { card } from '../../card.ts';
import { cardOf, sitePages, type SitePage } from '../../registry.ts';

export const getStaticPaths = (async () =>
	(await sitePages()).map((me) => ({
		params: { card: cardOf(me.path).replace(/^\/cards\/|\.jpg$/g, '') },
		props: { me }
	}))) satisfies GetStaticPaths;

export const GET: APIRoute<{ me: SitePage }> = async ({ props }) =>
	new Response(await card(props.me));
