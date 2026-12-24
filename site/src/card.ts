// The picture shown with a shared link: the page's name beside a piece of a source. Drawn at the
// build, one for each page, from the site's own typefaces and scans.

import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { join } from 'node:path';
import satori from 'satori';
import sharp from 'sharp';
import { guideWords } from './copy/guide.ts';
import { DIFFERENCES } from './data/letter.ts';
import type { SitePage } from './registry.ts';
import { SITE_URL } from './site.ts';

const WIDTH = 1200;
const HEIGHT = 630;
/** The scan's strip, at the card's right. */
const STRIP = 420;

const require = createRequire(join(process.cwd(), 'package.json'));
const font = (file: string) => readFile(require.resolve(`@fontsource/${file}-normal.woff`));
const fonts = Promise.all([
	font('source-serif-4/files/source-serif-4-latin-400'),
	font('source-serif-4/files/source-serif-4-latin-600'),
	font('instrument-sans/files/instrument-sans-latin-400')
]);

type Crop = { left: number; top: number; width: number };

/** A strip of a scan, its marked words under the highlighter. */
async function strip(file: string, { left, top, width }: Crop, boxes: number[][]): Promise<string> {
	const height = Math.round((width * HEIGHT) / STRIP);
	const marks = boxes
		.map(([x1, y1, x2, y2]) => {
			const at = `x="${x1! - left}" y="${y1! - top}" width="${x2! - x1!}" height="${y2! - y1!}"`;
			return `<rect ${at} rx="6" fill="#ffd84d"/>`;
		})
		.join('');
	const over = Buffer.from(
		`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">${marks}</svg>`
	);
	const cropped = await sharp(join('src/assets', file))
		.extract({ left, top, width, height })
		.composite([{ input: over, blend: 'multiply' }])
		.toBuffer();
	const small = await sharp(cropped).resize(STRIP, HEIGHT).jpeg({ quality: 88 }).toBuffer();
	return `data:image/jpeg;base64,${small.toString('base64')}`;
}

const letter = strip(
	'letter-1755.jpg',
	{ left: 610, top: 270, width: 820 },
	DIFFERENCES.map((difference) => difference.box)
);
const newspaper = strip('issue-1911.jpg', { left: 40, top: 60, width: 760 }, []);
const mark = readFile('public/mark.svg').then(
	(svg) => `data:image/svg+xml;base64,${svg.toString('base64')}`
);

/** An element as satori reads them. */
const h = (type: string, style: object, children?: unknown, rest: object = {}) => ({
	type,
	props: { style, children, ...rest }
});

export async function card(me: SitePage): Promise<Uint8Array<ArrayBuffer>> {
	const [serif, bold, sans] = await fonts;
	const scan = await (me.section === 'newspapers' ? newspaper : letter);
	const brand = me.kind === 'chapter' ? guideWords[me.language].title : 'Kalamu';
	const size = me.name.length <= 26 ? 84 : me.name.length <= 48 ? 70 : 58;
	const drawn = await satori(
		h('div', { display: 'flex', width: WIDTH, height: HEIGHT, background: '#fdfcfa' }, [
			h(
				'div',
				{
					display: 'flex',
					flexDirection: 'column',
					justifyContent: 'space-between',
					width: WIDTH - STRIP,
					padding: '60px 64px 56px'
				},
				[
					h('div', { display: 'flex', alignItems: 'center', gap: 18 }, [
						h('img', { width: 48, height: 48 }, undefined, { src: await mark }),
						h(
							'div',
							{ fontFamily: 'Serif', fontWeight: 600, fontSize: 38, color: '#171612' },
							brand
						)
					]),
					h(
						'div',
						{
							fontFamily: 'Serif',
							fontSize: size,
							lineHeight: 1.1,
							letterSpacing: '-0.018em',
							color: '#171612'
						},
						me.name
					),
					h(
						'div',
						{ fontFamily: 'Sans', fontSize: 27, color: '#615d54' },
						new URL(SITE_URL).hostname
					)
				]
			),
			h('img', { width: STRIP, height: HEIGHT }, undefined, { src: scan })
		]) as Parameters<typeof satori>[0],
		{
			width: WIDTH,
			height: HEIGHT,
			fonts: [
				{ name: 'Serif', data: serif, weight: 400, style: 'normal' },
				{ name: 'Serif', data: bold, weight: 600, style: 'normal' },
				{ name: 'Sans', data: sans, weight: 400, style: 'normal' }
			]
		}
	);
	const picture = await sharp(Buffer.from(drawn)).jpeg({ quality: 84, mozjpeg: true }).toBuffer();
	return new Uint8Array(picture);
}
