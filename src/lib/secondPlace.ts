// A second place for the job database's safety copies (#304), as the interface words it: the
// question asked before a folder is used, why a folder is refused, what became of the copy sent
// there, and why a copy brought in from another folder is refused. What is sent, kept and
// checked is the shell's and the store's; this only says it.

import type { BringIn } from './bindings/BringIn.js';
import type { SecondPlaceCheck } from './bindings/SecondPlaceCheck.js';
import type { SecondStatus } from './bindings/SecondStatus.js';
import { listNames, messages } from './i18n/index.js';

type Words = ReturnType<typeof messages>;

/** Projects' names, quoted and listed as the interface language lists them. */
function projects(names: string[], m: Words): string {
	return listNames(names.map((n) => m.common.quoted(n)));
}

/** Why the folder checked cannot be a second place, or `null` when it can. */
export function refusalText(check: SecondPlaceCheck, m: Words = messages()): string | null {
	if (check.refusal) return m.secondPlace.refused[check.refusal.kind];
	if (check.kept_here.length > 0)
		return m.secondPlace.keptHere(projects(check.kept_here, m), check.kept_here.length);
	return null;
}

/** The question asked before a folder is used: where, who syncs it and what that sends, what a
 *  copy holds. */
export function askText(check: SecondPlaceCheck, m: Words = messages()): string {
	const s = m.secondPlace;
	const synced = check.synced ?? { kind: 'unknown' };
	const who =
		synced.kind === 'service'
			? s.askService(synced.name)
			: synced.kind === 'unnamed'
				? s.askUnnamed
				: synced.kind === 'maybe'
					? s.askMaybe(synced.name)
					: s.askUnknown;
	return [s.askWhere(check.folder), who, s.askWhat].join('\n\n');
}

/** What became of the copy sent at this launch, when there is something to say; a copy sent,
 *  already there, or not yet made needs no notice. */
export function statusText(
	status: SecondStatus | null,
	size: (bytes: number) => string,
	m: Words = messages()
): string | null {
	if (!status) return null;
	const s = m.secondPlace;
	switch (status.kind) {
		case 'unreachable':
			return s.unreachable;
		case 'skipped':
			return s.skipped(size(status.needed), size(status.free));
		case 'failed':
			return s.failed;
		case 'earlier_left':
			return s.earlierLeft;
		case 'kept_here':
			return s.heldBack(projects(status.projects, m), status.projects.length);
		case 'sent':
		case 'already_there':
		case 'no_copy':
			return null;
	}
}

/** The toast once a folder is chosen, from what became of the copy sent to it at once: that a
 *  copy is kept there only when one is (#381), with an earlier copy still to remove when there is
 *  one; otherwise that the folder is kept, and why no copy is there yet, as an error when the
 *  researcher has something to do about it. */
export function chosenText(
	status: SecondStatus | null,
	size: (bytes: number) => string,
	m: Words = messages()
): { text: string; error: boolean } {
	const s = m.secondPlace;
	if (status?.kind === 'sent' || status?.kind === 'already_there')
		return { text: s.done, error: false };
	if (status?.kind === 'earlier_left') return { text: `${s.done} ${s.earlierLeft}`, error: false };
	const why = statusText(status, size, m);
	return { text: s.chosenNoCopy(why ?? s.noneYet), error: why !== null };
}

/** Why a copy brought in from another folder is refused, or `null` when it is ready. */
export function bringInRefusal(
	result: BringIn,
	size: (bytes: number) => string,
	m: Words = messages()
): string | null {
	const r = m.secondPlace.bringRefused;
	switch (result.kind) {
		case 'ready':
			return null;
		case 'not_kalamu':
			return r.not_kalamu;
		case 'newer':
			return r.newer;
		case 'damaged':
			return r.damaged;
		case 'too_little_room':
			return r.too_little_room(size(result.needed), size(result.free));
	}
}
