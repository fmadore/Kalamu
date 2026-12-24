import { describe, expect, it } from 'vitest';
import { SpeakerNames } from './speakerNames.svelte.js';

const view = {
	setup_id: 's',
	speaker_names: { 'Speaker 1': 'Awa', 'Speaker 3': 'Imam' },
	speaker_roles: { 'Speaker 1': 'interviewer' as const }
};

describe('the names typed for a recording’s speakers', () => {
	it('shows what was typed over what is saved, and saves both', () => {
		const typed = new SpeakerNames();
		expect(typed.name(view, 'Speaker 1')).toBe('Awa');
		expect(typed.role(view, 'Speaker 2')).toBe('');
		typed.typeName('s', 'Speaker 2', 'Mariam');
		typed.chooseRole('s', 'Speaker 2', 'interlocutor');
		typed.chooseRole('s', 'Speaker 1', '');
		expect(typed.name(view, 'Speaker 2')).toBe('Mariam');
		expect(typed.whole(view)).toEqual({
			names: { 'Speaker 1': 'Awa', 'Speaker 2': 'Mariam', 'Speaker 3': 'Imam' },
			roles: { 'Speaker 2': 'interlocutor' }
		});
	});

	it('knows what is not saved, and keeps what was typed while the rest was being saved', () => {
		const typed = new SpeakerNames();
		typed.typeName('s', 'Speaker 1', 'Awa ');
		expect(typed.unsaved([view])).toBe(false);
		typed.typeName('s', 'Speaker 1', 'Awa Traoré');
		expect(typed.unsaved([view])).toBe(true);
		const sent = typed.whole(view);
		typed.typeName('s', 'Speaker 3', 'The imam');
		typed.saved('s', sent);
		const now = { ...view, speaker_names: sent.names };
		expect(typed.name(now, 'Speaker 1')).toBe('Awa Traoré');
		expect(typed.name(now, 'Speaker 3')).toBe('The imam');
		expect(typed.unsaved([now])).toBe(true);
		typed.discard();
		expect(typed.unsaved([now])).toBe(false);
		expect(typed.name(now, 'Speaker 3')).toBe('Imam');
	});
});
