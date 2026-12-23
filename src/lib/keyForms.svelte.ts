// What Settings › API keys holds of each provider's form: the key being typed, whether a saved
// key's field is open, and what its last test said. Held apart from the tab, which is drawn
// again each time it is opened; never written anywhere, and gone with the Settings screen.

export class KeyForms {
	/** The key typed for a provider, not saved yet. */
	drafts = $state<Record<string, string>>({});
	/** The providers whose field is open, asked for or to replace a saved key. */
	editing = $state<Record<string, boolean>>({});
	/** What saving, testing or removing a provider's key last said. */
	status = $state<Record<string, { ok: boolean; text: string }>>({});
	/** The provider whose key is being saved, tested or removed. */
	busy = $state<string | null>(null);

	/** Opens these providers' fields. */
	open(...ids: string[]) {
		for (const id of ids) this.editing[id] = true;
	}

	/** Closes a provider's field and forgets what was typed in it. */
	close(id: string) {
		this.editing[id] = false;
		this.drafts[id] = '';
	}
}
