// `?table`: the bulletin's first page as models that write tables in HTML read one, to see it set
// as a table in the review. The second model reads a figure otherwise, leaves a row out and has a
// figure where the first has an empty cell; its own way of writing the table is no difference.

/** Whether the preview shows the page with a table. */
export const withTable =
	typeof location !== 'undefined' && new URLSearchParams(location.search).has('table');

const row = (...cells: string[]) => `<tr>${cells.map((c) => `<td>${c}</td>`).join('')}</tr>`;

/** The page as the first model reads it. */
export const TABLE_PAGE = [
	'# Enseignement dans les cercles',
	'Dakar, le 3 mai 1957',
	'',
	'Le service a relevé les effectifs de quatre cercles, donnés ci-dessous.',
	'',
	'<table>',
	'<caption>Écoles et élèves</caption>',
	'<tr><th rowspan="2">Cercle</th><th colspan="2">Écoles</th><th rowspan="2">Élèves</th><th rowspan="2">Observations</th></tr>',
	'<tr><th>1956</th><th>1957</th></tr>',
	row('Kayes', '12', '14', '1 312', 'Deux classes du soir ouvertes en janvier'),
	row('Ségou', '9', '9', '1 040', ''),
	row('Gao &amp; Ansongo', '', '3', '187', 'École de campement'),
	row('<b>Total</b>', '21', '26', '2 539', ''),
	'</table>',
	'',
	'Les chiffres de Mopti sont attendus pour la fin du mois.'
].join('\n');

/** The same page as the second model reads it. */
export const TABLE_OTHERWISE = TABLE_PAGE.replace('<table>', '<table border="1">')
	.replaceAll('<th', '<td')
	.replaceAll('</th>', '</td>')
	.replace('1 312', '1 812')
	.replace(`${row('Ségou', '9', '9', '1 040', '')}\n`, '')
	.replace('<td></td><td>3</td>', '<td>2</td><td>3</td>')
	.replace('de Mopti sont', 'de Mopti et de Tombouctou sont');
