// Two issues of The Daily Nebraskan (University of Nebraska, Lincoln; Library of Congress,
// Chronicling America, sn96080312; public domain), both among Kalamu's sample files.

/** First entries of the table of contents Kalamu made of the issue of 24 May 1911, as the Mac
 * App Store's screenshots show it (docs/store/screenshots/macos/en/09-contents.png). */
export const CONTENTS = {
	total: 12,
	first: {
		title: 'COLLINS IS READY TO APPEAR BEFORE BOARD',
		page: 1,
		summary:
			'The eligibility committee of the athletic board meets tonight to review evidence against Sidney Collins regarding professionalism. Clyde Elliott from the Omaha Daily Bee has been invited to present charges.'
	},
	next: [
		{ title: 'COTNER HERE TOMORROW', page: 1 },
		{ title: 'WIN TENNIS CHAMPIONSHIP', page: 1 },
		{ title: 'PLACE NOT YET SETTLED.', page: 1 },
		{ title: 'WEDDING INVITATIONS OUT.', page: 1 }
	]
};

/** The cast printed on the first page of 5 April 1911, as printed. */
export const CAST: [role: string, player: string][] = [
	['Christopher Jedbury, Junior', 'Byrne Marcellus'],
	['Christopher Jedbury, Senior', 'S. P. Dobbs'],
	['Major Hedway', 'C. F. Radcliffe'],
	['Tom Bellaby', 'Harry Hathawey'],
	['Mr. Simpson', 'W. L. Bates'],
	['Job', 'Verne Giddings'],
	['Whimper', 'W. L. Ross'],
	['Mr. Glibb', 'M. O. Bates'],
	['Nellie', 'Katherine Willis'],
	['Mrs. Jedbury', 'Alpha Warton'],
	['Mrs. Glibb', 'Mrs. Stastney'],
	['Dora Hedway', 'Mildred Bevins']
];

/** Twelve of the places where “student*” stands on that same page, transcribed from the scan:
 * before, found, after. */
export const CONCORDANCE: [before: string, found: string, after: string][] = [
	[
		'any technical school can show a larger percentage of its',
		'students',
		'who expect to follow the vocation for which their school life'
	],
	[
		'agricultural college into the intended occupation of the',
		'students',
		'of this college upon finishing school has brought out'
	],
	[
		'Advantages of the Teaching Profession.” No',
		'student',
		'should decide to enter this field of great opportunity without'
	],
	[
		'to the farm, while a few will teach. Most of the forestry',
		'students',
		'will enter the United States forest service. The registration'
	],
	[
		'Judge A. S. Tibbets spoke before a large gathering of law',
		'students',
		'in U309 last night. He took as the subject of his address,'
	],
	[
		'A decision by the',
		'students’',
		'publication board to the effect that cadets need not pay for'
	],
	[
		'known from previous inquiries that practically all of the',
		'students',
		'of the school of agriculture return to the land, it has been'
	],
	[
		'clearly that the agricultural courses are taken only by those',
		'students',
		'who expect to make some technical use of the knowledge'
	],
	[
		'for the current year exceeds that of the last year by 114',
		'students,',
		'or an increase of practically 100 per cent, indicates that the'
	],
	[
		'in order to canvass this same question thoroughly with the',
		'students,',
		'also sent a circular letter out to them, making inquiry along'
	],
	[
		'Luckey gave a great many valuable suggestions for the',
		'student',
		'in the selection of a course which would best fit him for'
	],
	[
		'hope to enter the college of agriculture. Of the 33 women',
		'students',
		'reporting, 23 came from and 22 expect to'
	]
];

/** An article of 5 April 1911, second column. */
export const ARTICLE = {
	/** The text the library supplies with the scan (`pdftotext -raw samples/daily-nebraskan-1911.pdf`),
	 * line by line and unchanged; what is not on the page stands in a list of its own. */
	supplied: [
		['MUMPS FOR ', ['8MALLP.OX.']],
		['Howard ', ['Gullfoll'], ' Enjoys Freedom but'],
		[['.Threepays.']],
		['We are now able to ', ['bolTevc'], ' the'],
		['proverb which says that troubles'],
		['never come singly. In fact ', ['It'], ' might'],
		['be said of them, as is declared of prim-'],
		['itive man, that they are gregarious.'],
		['Such has proven true in the ', ['caso'], ' of'],
		['Howard ', ['Gullfoll.'], ' Acquitted on the'],
		[['cTiargo'], ' of smallpox, ', ['ho'], ' was released'],
		['from the pest house a week ago ', ['"Satur-']],
		['day. He had enjoyed ', ['IiIb'], ' freedom'],
		['from pestilence but three days, when'],
		['he was stricken with that ', ['moBt'], ' potent'],
		['of beauty-', ['destroyin- g']],
		['ailments, the'],
		['mumps. At present he is convalescing'],
		['much ', ['ngainst'], ' his will for with an in-'],
		['duced fatalism, as the result of his'],
		['misadventures, the patient sees before'],
		['him the complete list of ', ['colnngioiiB']],
		['maladies.']
	] as (string | [string])[][],
	/** The same article as the page prints it, its own misprint (“cotnagious”) included. */
	printed: {
		headline: 'MUMPS FOR SMALLPOX.',
		under: 'Howard Guilfoil Enjoys Freedom but Three Days.',
		text: 'We are now able to believe the proverb which says that troubles never come singly. In fact it might be said of them, as is declared of primitive man, that they are gregarious. Such has proven true in the case of Howard Guilfoil. Acquitted on the charge of smallpox, he was released from the pest house a week ago Saturday. He had enjoyed his freedom from pestilence but three days, when he was stricken with that most potent of beauty-destroying ailments, the mumps. At present he is convalescing much against his will for with an induced fatalism, as the result of his misadventures, the patient sees before him the complete list of cotnagious maladies.'
	}
};

/** The issue of 24 May 1911 as another run listed it: the Windows screenshots of 1.12 show the
 * first three entries, and the titles read on page 1 (docs/store/screenshots/windows/en/09-contents.png).
 * That run lost a word of the first title. Where each article stands is marked by hand here, on
 * the page drawn 900 wide and 1,284 high: left, top, right, bottom. */
export const PAGE_ONE = {
	width: 900,
	height: 1284,
	total: 12,
	entries: [
		{
			title: 'COLLINS IS READY TO APPEAR BOARD',
			summary:
				"The eligibility committee of the athletic board will meet tonight in Dr. Wolf's office to receive evidence against Sidney Collins regarding professionalism, with sporting editor Clyde Elliott invited to present charges. Collins stated he is willing to appear before the committee at any time.",
			places: [[47, 146, 239, 1042]]
		},
		{
			title: 'COTNER HERE TOMORROW',
			summary:
				'The only inter-collegiate baseball game at Nebraska will take place Thursday when Cotner meets the University Outlaws. Cotner has saved their best pitcher, and the Outlaws have only been defeated once this season.',
			places: [
				[53, 1050, 243, 1191],
				[237, 146, 423, 320]
			]
		},
		{ title: 'WIN TENNIS CHAMPIONSHIP', places: [[240, 328, 425, 693]] },
		{
			title: 'PLACE NOT YET SETTLED.',
			places: [
				[241, 700, 427, 946],
				[423, 146, 610, 362]
			]
		},
		{ title: 'WEDDING INVITATIONS OUT.', places: [[425, 370, 612, 589]] },
		{ title: 'COMPET FRIDAY', places: [[427, 594, 613, 777]] }
	] as { title: string; summary?: string; places: [number, number, number, number][] }[]
};
