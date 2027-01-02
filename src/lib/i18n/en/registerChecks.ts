// The English interface: pre-export register checks (#678). Assembled with the other parts in
// `index.ts`.

export const registerChecks = {
	title: 'Register checks',
	hint: 'Opt-in checks run locally on literal corrected values — nothing is sent to a model, inferred values are never substituted, and historical irregularities are never rewritten.',
	chooseSet: 'Check set',
	noSet: 'None (off)',
	newSet: 'New check set',
	editSet: 'Edit check set',
	preview: 'Preview mapping',
	runAndAttach: 'Run and attach checks',
	detach: 'Turn off checks',
	recheck: 'Recheck',
	exportExceptions: 'Export exceptions…',
	fileName: (job: string) => `${job} — register exceptions.json`,
	saved: (path: string) => `Exceptions written to ${path}`,
	openFirst: 'Open first flagged page',
	summary: {
		broken: (n: number) => (n === 1 ? '1 broken rule' : `${n} broken rules`),
		incomplete: (n: number) => (n === 1 ? '1 incomplete input' : `${n} incomplete inputs`),
		acknowledged: (n: number) => `${n} acknowledged`,
		deferred: (n: number) => `${n} deferred`,
		none: 'No open findings on the current register.',
		version: (name: string, v: number) => `${name} (v${v})`
	},
	view: {
		label: 'Rows checked',
		original_rows: 'Original rows (page by page)',
		joined_entries: 'Joined logical entries (across page breaks)'
	},
	previewBox: {
		title: 'Mapping preview',
		counts: (orig: number, joined: number, continued: number) =>
			`${orig} original rows · ${joined} logical entries (${continued} continued over a page break)`,
		unread: (n: number) =>
			n === 1
				? '1 unread page (reported separately as incomplete input)'
				: `${n} unread pages (reported separately as incomplete input)`,
		inferred: (n: number) =>
			n === 1
				? '1 cell has an inferred value beside it — checks read literal corrected values only.'
				: `${n} cells have inferred values beside them — checks read literal corrected values only.`,
		unmatched: (cols: string) => `Columns not found in this schema: ${cols}`,
		mapped: (col: string, label: string) => `${col} → ${label}`,
		unmatchedCol: (col: string) => `${col} → not in schema`
	},
	editor: {
		name: 'Name',
		description: 'Description',
		addRule: 'Add rule',
		save: 'Save check set',
		cancel: 'Cancel',
		removeRule: 'Remove rule',
		ruleKind: 'Rule type',
		ruleLabel: 'Rule label',
		column: 'Column',
		keyColumns: 'Key columns (comma-separated)',
		groupBy: 'Group by (optional, comma-separated)',
		resetOn: 'Reset boundaries (optional, comma-separated)',
		allowedValues: 'Allowed values (comma-separated)',
		caseSensitive: 'Case-sensitive',
		step: 'Step',
		flagGaps: 'Flag gaps',
		flagRepeats: 'Flag repeats',
		amountColumn: 'Amount column',
		totalColumn: 'Total column',
		rowKindColumn: 'Row-kind column (optional)',
		totalMarker: 'Total row marker (optional)',
		unit: 'Unit (required)',
		decimalPlaces: 'Decimal places',
		rounding: 'Rounding rule',
		tolerance: 'Max difference',
		kinds: {
			required: 'Required cell',
			allowed_values: 'Allowed values',
			unique_key: 'Unique key in group',
			sequence: 'Sequence (gaps & repeats)',
			subtotal: 'Subtotal (opt-in)'
		},
		roundings: {
			exact: 'Exact',
			half_up: 'Half up',
			half_even: 'Half to even',
			truncate: 'Truncate',
			tolerance: 'Tolerance'
		}
	},
	finding: {
		pageHeading: (n: number) =>
			n === 1
				? '1 register check finding on this page'
				: `${n} register check findings on this page`,
		brokenBadge: 'Rule broken',
		incompleteBadge: 'Incomplete input',
		open: 'Open',
		acknowledged: 'Acknowledged',
		deferred: 'Deferred',
		observed: 'Observed',
		expected: 'Expected',
		group: 'Scope',
		pages: 'Pages',
		related: 'Related rows',
		blank: '(blank)',
		rowAt: (file: string, page: string, row: number | null) =>
			row === null ? `${file}, p. ${page}` : `${file}, p. ${page}, row ${row}`,
		acknowledge: 'Acknowledge as written',
		defer: 'Defer',
		reopen: 'Reopen',
		noteLabel: 'Note explaining why it stands as written',
		notePlaceholder: 'e.g. Entry 11 skipped in the original ledger',
		deferPlaceholder: 'Optional note for later review',
		confirm: 'Save decision',
		cancel: 'Cancel',
		filterAll: 'All',
		filterOpen: 'Open',
		filterBroken: 'Broken rules',
		filterIncomplete: 'Incomplete input'
	}
};
