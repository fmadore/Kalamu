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
