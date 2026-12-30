// Turning what the core reports into a sentence, as in Live Translation: the core sends an id
// and technical detail, the catalog owns the sentence. An unknown id falls back to the detail,
// so a newer core is never silent in an older interface.

import type { AppError } from './bindings/AppError.js';
import type { FailureReason } from './bindings/FailureReason.js';
import type { Messages } from './i18n/index.js';

export function isAppError(value: unknown): value is AppError {
	return (
		typeof value === 'object' &&
		value !== null &&
		typeof (value as AppError).id === 'string' &&
		((value as AppError).detail === undefined || typeof (value as AppError).detail === 'string')
	);
}

/** A sentence of `m.error`: words, or words around the values the error names (`params`). */
type Sentence = string | ((params: Record<string, string>) => string);

export function describeError(value: unknown, m: Messages): string {
	if (isAppError(value)) {
		const entry = (m.error as Record<string, Sentence | undefined>)[value.id];
		const known = typeof entry === 'function' ? entry(value.params ?? {}) : entry;
		const sentence = known
			? value.detail
				? `${known} (${value.detail})`
				: known
			: (value.detail ?? value.id);
		return typeof value.step === 'number' ? m.common.atStep(value.step, sentence) : sentence;
	}
	if (value instanceof Error) return value.message;
	return String(value);
}

/**
 * Why a piece failed, in the interface's language: the sentence its id names, with the
 * provider's detail after it, as for a command's error. The English sentence the core stored
 * stands when there is no id (a piece that failed before ids were kept, a failure without
 * one) or when this version does not know it.
 */
export function failureText(
	error: string | null | undefined,
	reason: FailureReason | null | undefined,
	m: Messages
): string {
	if (reason && (m.error as Record<string, Sentence | undefined>)[reason.id]) {
		return describeError(reason, m);
	}
	return error ?? '';
}

/** The saved pipeline whose name was asked for again, by its own name; null for another error. */
export function pipelineTaken(value: unknown): string | null {
	const taken = isAppError(value) && value.id === 'prompt.pipeline_taken';
	return taken ? (value.params?.name ?? '') : null;
}

/** The step of a workflow an error names, numbered from 1; none for any other error. */
/** Whether a request to a model ended because the researcher stopped waiting for it, which is
 * no failure: an answer that still comes is kept. */
export function wasStopped(value: unknown): boolean {
	return isAppError(value) && value.id === 'provider.interrupted';
}

export function errorStep(value: unknown): number | null {
	return isAppError(value) && typeof value.step === 'number' ? value.step : null;
}
