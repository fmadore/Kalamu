// The French interface: at-a-glance status lines in Settings (latest safety copy and current
// month's spending beside their controls). Assembled with the other parts in `index.ts`.

import type { settingsSummary as enSettingsSummary } from '../en/settingsSummary.js';

export const settingsSummary: typeof enSettingsSummary = {
	latestCopy: 'Dernière copie de sécurité',
	noSafetyCopy: 'Aucune copie de sécurité de cette base pour l’instant.',
	safetyCopyUnavailable: 'L’état des copies de sécurité est indisponible.',
	thisMonth: (month: string) => `Ce mois-ci (${month})`,
	ofCeiling: (spent: string, ceiling: string) => `${spent} sur ${ceiling}`,
	plusUnpriced: (calls: string) => `(plus ${calls} sans prix)`,
	unpricedOnly: (calls: string) => `aucune dépense tarifée pour l’instant (${calls} sans prix)`,
	hereOnly: (calls: string) => `rien à payer pour l’instant (${calls} sur cet ordinateur)`,
	nothingThisMonth: 'aucune dépense pour l’instant',
	ceilingReached: 'Plafond atteint',
	monthSpendingUnavailable: 'Les dépenses de ce mois-ci sont indisponibles.'
};
