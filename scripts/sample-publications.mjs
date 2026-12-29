// Makes the two publications of samples/ that Extract bibliographic references is tried on: an
// article of four pages whose bibliography a page break cuts, and the scan of a page of numbered
// references in two columns. Both are invented, with every work they cite. What they cite is in
// src-tauri/examples/live/references.json, which the live check compares a model's answer with,
// so a reference is changed there and both files are made again.
//
//   node scripts/sample-publications.mjs

import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const cited = JSON.parse(
	await readFile(new URL('../src-tauri/examples/live/references.json', import.meta.url), 'utf8')
);

const text = (words) =>
	words
		.replaceAll('&', '&amp;')
		.replaceAll('<', '&lt;')
		.replaceAll('« ', '«\u00a0')
		.replaceAll(' »', '\u00a0»');

/** A reference as it is set: what contains the work, or the work itself, in italics. */
function set(reference, words = reference.printed) {
	const italic = reference.container ?? reference.title;
	const dir = /[\u0600-\u06ff]/.test(words) ? ' dir="rtl" lang="ar"' : '';
	return { dir, html: text(words).replace(text(italic), `<i>${text(italic)}</i>`) };
}

const style = `
	@page { size: 135mm 190mm; margin: 0 }
	* { box-sizing: border-box; margin: 0 }
	body { font: 10.8pt/1.42 'Liberation Serif', 'Times New Roman', serif; color: #16130f }
	.page { position: relative; width: 135mm; height: 190mm; padding: 22mm 17mm 14mm; break-after: page; overflow: hidden }
	.head { position: absolute; inset: 12mm 17mm auto; display: flex; justify-content: space-between; font-size: 8.4pt; letter-spacing: 0.06em }
	h1 { font-size: 16pt; line-height: 1.2; font-weight: 400; margin: 0 0 2.5mm }
	h2 { font-size: 11pt; font-weight: 700; margin: 5mm 0 2.5mm }
	p { text-align: justify; hyphens: none }
	p + p { text-indent: 4mm }
	.by { font-style: italic; margin-bottom: 4mm }
	.abstract { font-size: 9.2pt; margin: 0 6mm 4mm }
	.notes { position: absolute; inset: auto 17mm 12mm; border-top: 0.4pt solid; padding-top: 1.6mm; font-size: 8.4pt; line-height: 1.35 }
	sup { font-size: 70%; line-height: 0 }
	.list p { padding-inline-start: 6mm; text-indent: -6mm; margin-bottom: 1.6mm; text-align: start }
	.list p.rest { text-indent: 0 }
	.list h3 { font-size: 10.8pt; font-weight: 400; font-style: italic; margin-bottom: 2mm }
	[lang='ar'] { font-family: 'FreeSerif', 'Noto Naskh Arabic', serif; font-size: 13pt }
	[lang='ar'] i { font-style: normal }
`;

const head = (number) =>
	`<div class="head"><span>COUNTING THE FAITHFUL</span><span>${number}</span></div>`;

const entries = cited['cited-article.pdf'];
const on = (page) =>
	entries
		.filter((r) => r.on.includes(page))
		.map((r) => {
			if (!r.cut) {
				const { dir, html } = set(r);
				return `<p${dir}>${html}</p>`;
			}
			const at = r.printed.indexOf(r.cut) + r.cut.length;
			return page === r.on[0]
				? `<p>${set(r, r.printed.slice(0, at)).html}</p>`
				: `<p class="rest">${set(r, r.printed.slice(at).trim()).html}</p>`;
		})
		.join('\n');

const article = `<!doctype html><html lang="en"><meta charset="utf-8"><title>Counting the Faithful</title>
<style>${style}</style>
<section class="page">
	<h1>Counting the Faithful: Registers and Authority in a River Town</h1>
	<p class="by">Awa Diallo</p>
	<p class="abstract">Who may write a name in the register of a mosque, and who may read it? From three
	registers kept in one invented town between 1957 and 1998, this article follows the hands that counted
	the faithful and the uses their counting was put to.</p>
	<p>The first register opens on a Friday in March 1957, the week the great mosque was inaugurated. Its
	keeper wrote forty-one names, then stopped, crossed out the last and began the list again. What he
	corrected was not a spelling. He had entered a man who prayed there and paid elsewhere.</p>
	<p>Registers of this kind have been read for what they count (Çelik, Müller, and N’Guessan 2020) and
	seldom for who does the counting. Bamba (2016) heard on the radio what the registers leave out: the
	quarrels over a place in the front row, the names said aloud and never written.<sup>1</sup> An earlier
	survey of the archives had passed them over as “lists of no interest” (Centre for Local History 2008,
	12), and the account books beside them were found only when a cupboard was moved (Diallo and Koné
	2019).</p>
	<p>I take the three registers in turn. The first belongs to the founders. The second, begun in 1971,
	was kept by a trader’s clerk whose columns are those of a shop. The third was never finished.</p>
	<div class="notes"><sup>1</sup> On the word written here for a pupil of the school, see Lamine Faye,
	<i>Petit lexique des écoles</i> (Dakar: Éditions du Baobab, 1998), 14, who records three spellings and
	prefers none.</div>
</section>
<section class="page">
	${head(126)}
	<p>Nobody I spoke to could say when the third register was put away. The last entry gives a sum and no
	name. A later hand has added, in pencil, the words “see the other book”, and no other book has been
	found (Ndiaye 2014, 88).</p>
	<p>What the registers share is a silence about their keepers. Each signs once, on the first page, and
	never again. Authority over the list was held by not appearing in it.</p>
	<h2>Conclusion</h2>
	<p>To count was to decide who belonged, and the decision was made each week by whoever held the pen.
	The town’s press wrote of the building and never of the book (Inauguration of the great mosque 1957).
	Read beside the account books, the registers show a second economy, of presence, which had its own
	debts and its own forgiveness.</p>
	<h2>References</h2>
	<div class="list">${on(2)}</div>
</section>
<section class="page">${head(127)}<div class="list">${on(3)}</div></section>
<section class="page">${head(128)}<div class="list"><h3>Works in Arabic</h3>${on(4)}</div>
	<h2>About the author</h2>
	<p>Awa Diallo teaches history at the invented university of Saint-Rémy. With Seydou Koné she wrote
	<i>The mosque’s account books</i> (2021), and she is preparing an edition of the second register.</p>
</section></html>`;

const list = cited['cited-scan.jpg']
	.map((r) => {
		const [, number, words] = /^(\d+\.) (.*)$/.exec(r.printed);
		return `<p><b>${number}</b><span>${set(r, words).html}</span></p>`;
	})
	.join('\n');

/** A page set in two columns, then photographed: a little askew, its paper grey, its ink uneven. */
const scan = `<!doctype html><html lang="fr"><meta charset="utf-8">
<style>
	* { box-sizing: border-box; margin: 0 }
	body { width: 700px; height: 940px; overflow: hidden; background: #cfc8b8 }
	.sheet { position: absolute; inset: 14px 16px 18px 12px; padding: 62px 52px; transform: rotate(0.55deg);
		background: #efe8d8; color: #2a241c; font: 16px/1.4 'Liberation Serif', 'Times New Roman', serif;
		filter: blur(0.32px) }
	.top { display: flex; justify-content: space-between; font-size: 13px; margin-bottom: 24px }
	h2 { font-size: 16px; font-weight: 400; letter-spacing: 0.08em; text-align: center; margin-bottom: 18px }
	.list { columns: 2; column-gap: 24px; height: 632px; column-fill: auto }
	p { display: grid; grid-template-columns: 27px 1fr; margin-bottom: 10px }
	b { font-weight: 400 }
	.grain { position: absolute; inset: 0; mix-blend-mode: multiply; opacity: 0.5 }
</style>
<div class="sheet">
	<div class="top"><span>312</span><span>ANNALES DU FLEUVE, III (1994-2010)</span><span></span></div>
	<h2>BIBLIOGRAPHIE (suite)</h2>
	<div class="list">${list}</div>
</div>
<svg class="grain" width="700" height="940"><filter id="g"><feTurbulence type="fractalNoise"
	baseFrequency="0.8" numOctaves="3" seed="7"/><feColorMatrix values="0 0 0 0 0.45  0 0 0 0 0.4  0 0 0 0
	0.32  0 0 0 0.75 -0.2"/></filter><rect width="700" height="940" filter="url(#g)"/></svg></html>`;

const samples = (name) => fileURLToPath(new URL(`../samples/${name}`, import.meta.url));
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 700, height: 940 }, deviceScaleFactor: 2 });
await page.setContent(article);
await page.pdf({ path: samples('cited-article.pdf'), preferCSSPageSize: true });
await page.setContent(scan);
await page.screenshot({ path: samples('cited-scan.jpg'), type: 'jpeg', quality: 72 });
await browser.close();
