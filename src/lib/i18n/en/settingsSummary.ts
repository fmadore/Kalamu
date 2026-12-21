// The English interface: at-a-glance status lines in Settings (latest safety copy and current
// month's spending beside their controls). Assembled with the other parts in `index.ts`.

export const settingsSummary = {
	/** Label before the newest restorable safety copy in Settings › Storage › Safety copies. */
	latestCopy: 'Latest safety copy',
	/** Folder holds set-aside or brought-in files, but no daily or before-update copy yet. */
	noSafetyCopy: 'No safety copy of this database yet.',
	/** Safety copy information could not be read. */
	safetyCopyUnavailable: 'Safety copy status is unavailable.',
	/** Label before the current calendar month's spending beside the monthly ceiling. */
	thisMonth: (month: string) => `This month (${month})`,
	/** Priced spend against the monthly ceiling. */
	ofCeiling: (spent: string, ceiling: string) => `${spent} of ${ceiling}`,
	/** Added after priced spend when unpriced network calls also occurred this month. */
	plusUnpriced: (calls: string) => `(plus ${calls} not priced)`,
	/** No priced spend this month, only unpriced network calls (never counted as nothing). */
	unpricedOnly: (calls: string) => `no priced spending yet (${calls} not priced)`,
	/** No paid or unpriced calls this month, only local calls on this computer. */
	hereOnly: (calls: string) => `nothing to pay yet (${calls} on this computer)`,
	/** No spending recorded in the current calendar month yet. */
	nothingThisMonth: 'nothing spent yet',
	/** Shown as a warning chip when the current month's priced spend has reached the ceiling. */
	ceilingReached: 'Ceiling reached',
	/** Current month's spending could not be read from the ledger. */
	monthSpendingUnavailable: 'This month’s spending is unavailable.'
};
