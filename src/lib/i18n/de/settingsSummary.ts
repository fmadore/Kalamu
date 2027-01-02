// The German interface: at-a-glance status lines in Settings (latest safety copy and current
// month's spending beside their controls). Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const settingsSummary: Messages['settingsSummary'] = {
	latestCopy: 'Neueste Sicherungskopie',
	noSafetyCopy: 'Noch keine Sicherungskopie dieser Datenbank vorhanden.',
	safetyCopyUnavailable: 'Der Status der Sicherungskopien ist nicht verfügbar.',
	thisMonth: (month: string) => `Dieser Monat (${month})`,
	ofCeiling: (spent: string, ceiling: string) => `${spent} von ${ceiling}`,
	plusUnpriced: (calls: string) => `(zuzüglich ${calls} ohne Preisangabe)`,
	unpricedOnly: (calls: string) => `noch keine berechneten Ausgaben (${calls} ohne Preisangabe)`,
	hereOnly: (calls: string) => `noch keine Kosten (${calls} auf diesem Computer)`,
	nothingThisMonth: 'noch keine Ausgaben',
	ceilingReached: 'Obergrenze erreicht',
	monthSpendingUnavailable: 'Die Ausgaben dieses Monats sind nicht verfügbar.'
};
