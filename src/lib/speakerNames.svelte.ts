// The names and roles typed for a recording's speakers, until they are saved. The review holds
// them rather than the list that shows them (`SpeakerList.svelte`), which goes from the screen
// while the transcript is corrected: they stay then, and as the recording's pieces are turned,
// since a name is the recording's. Only what was typed is kept here, over what is saved, so a
// name saved meanwhile shows where nothing was typed.

import type { PieceView } from './bindings/PieceView.js';
import type { SpeakerRole } from './bindings/SpeakerRole.js';

/** A role as its list gives it; empty for none. */
export type Role = SpeakerRole | '';

/** What was typed for one set-up's speakers, by the model's label. */
interface Typed {
	names: Record<string, string>;
	roles: Record<string, Role>;
}

type Saved = Pick<PieceView, 'setup_id' | 'speaker_names' | 'speaker_roles'>;

const savedName = (view: Saved, label: string) => view.speaker_names[label] ?? '';
const savedRole = (view: Saved, label: string): Role => view.speaker_roles?.[label] ?? '';

export class SpeakerNames {
	#typed = $state<Record<string, Typed>>({});

	#of(setupId: string): Typed {
		return this.#typed[setupId] ?? { names: {}, roles: {} };
	}

	name(view: Saved, label: string): string {
		return this.#of(view.setup_id).names[label] ?? savedName(view, label);
	}

	role(view: Saved, label: string): Role {
		return this.#of(view.setup_id).roles[label] ?? savedRole(view, label);
	}

	typeName(setupId: string, label: string, name: string): void {
		const typed = this.#of(setupId);
		this.#typed[setupId] = { ...typed, names: { ...typed.names, [label]: name } };
	}

	chooseRole(setupId: string, label: string, role: Role): void {
		const typed = this.#of(setupId);
		this.#typed[setupId] = { ...typed, roles: { ...typed.roles, [label]: role } };
	}

	/** Every name and role of a set-up's speakers, as saving them writes them. */
	whole(view: Saved): { names: Record<string, string>; roles: Record<string, SpeakerRole> } {
		const typed = this.#of(view.setup_id);
		const roles: Record<string, SpeakerRole> = {};
		for (const [label, role] of Object.entries({ ...view.speaker_roles, ...typed.roles })) {
			if (role) roles[label] = role;
		}
		return { names: { ...view.speaker_names, ...typed.names }, roles };
	}

	/** Lets go of what was typed for a set-up and is saved now; what was typed since `sent` left
	 * stays. */
	saved(setupId: string, sent: ReturnType<SpeakerNames['whole']>): void {
		const typed = this.#of(setupId);
		this.#typed[setupId] = {
			names: Object.fromEntries(
				Object.entries(typed.names).filter(([label, name]) => name !== (sent.names[label] ?? ''))
			),
			roles: Object.fromEntries(
				Object.entries(typed.roles).filter(([label, role]) => role !== (sent.roles[label] ?? ''))
			)
		};
	}

	/** Whether what was typed differs from what is saved: `views`, the review's, say what is. */
	unsaved(views: readonly Saved[]): boolean {
		return Object.entries(this.#typed).some(([setupId, { names, roles }]) => {
			const view = views.find((v) => v.setup_id === setupId);
			if (!view) return false;
			return (
				Object.entries(names).some(([label, n]) => n.trim() !== savedName(view, label).trim()) ||
				Object.entries(roles).some(([label, role]) => role !== savedRole(view, label))
			);
		});
	}

	/** Drops what was typed: the saved names show again. */
	discard(): void {
		this.#typed = {};
	}
}
