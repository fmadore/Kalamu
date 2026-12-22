// Settings › Ollama and other servers, kept out of the components so it can be tested on its own: how a
// server is named in words (what it is, where it is), what a model's trial means for what it is
// offered, which ticked models must be tried and which keep the trial stored with the server,
// the draft saved, and the consent asked before files go to a server on the network. What a
// model does is never decided here: its trial says it, and the shell keeps it.

import type { Apart } from './bindings/Apart.js';
import type { Catalog } from './bindings/Catalog.js';
import type { Dialect } from './bindings/Dialect.js';
import type { FoundServer } from './bindings/FoundServer.js';
import type { FoundServerModel } from './bindings/FoundServerModel.js';
import type { ModelDraft } from './bindings/ModelDraft.js';
import type { ModelTrial } from './bindings/ModelTrial.js';
import type { OwnInfo } from './bindings/OwnInfo.js';
import type { OwnModel } from './bindings/OwnModel.js';
import type { OwnServer } from './bindings/OwnServer.js';
import type { ServerDraft } from './bindings/ServerDraft.js';
import type { TrialModel } from './bindings/TrialModel.js';
import type { TrialReason } from './bindings/TrialReason.js';
import { modelNameOf, ownOf, providerNameOf } from './catalogText.js';
import { listNames, type Messages } from './i18n/index.js';
import limits from './serverLimits.json';

/** The most requests a server is sent at the same time, as the catalogue allows (`MOST_AT_ONCE`),
 *  read from `serverLimits.json`, which its tests write, so the two cannot drift. */
export const MOST_AT_ONCE: number = limits.most_at_once;

/** The largest side of a picture sent to a server's model, in pixels: what the catalogue takes
 *  (`IMAGE_SIDES`), and what it suggests (`DEFAULT_IMAGE_SIDE`), from `serverLimits.json`. */
export const IMAGE_SIDES: {
	readonly least: number;
	readonly most: number;
	readonly suggested: number;
} = limits.image_sides;

/** The memory a server on another computer may be given, in GB: what the catalogue takes
 *  (`SERVER_MEMORY_GB`), from `serverLimits.json`. */
export const MEMORY_GB: { readonly least: number; readonly most: number } = limits.memory_gb;

/** Whether a memory typed is one saving would take: a whole number within {@link MEMORY_GB}.
 *  Empty is no memory, which is taken. The shell checks again on saving. */
export function memoryProblem(typed: number | null | undefined): boolean {
	if (typed === null || typed === undefined || Number.isNaN(typed)) return false;
	return !Number.isInteger(typed) || typed < MEMORY_GB.least || typed > MEMORY_GB.most;
}

/** Where a server is, in words: on this computer, on another computer through an address on
 *  this one (an SSH tunnel's end, #502), or on the network at its host. */
export function whereWords(
	m: Messages,
	at: { this_computer: boolean; host: string; another_computer?: boolean }
): string {
	if (at.this_computer) return m.servers.thisComputer;
	return at.another_computer ? m.servers.anotherComputerWhere : m.servers.network(at.host);
}

/** What a server found is, in one line: Ollama and its version, or an OpenAI-style server. */
export function foundWords(m: Messages, found: FoundServer): string {
	const where = whereWords(m, found);
	return found.dialect === 'ollama'
		? m.servers.foundOllama(found.version ?? '', where)
		: m.servers.foundOpenAi(where);
}

/** A server's model, in the model lists, which give it no description: what serves it, where. */
export function serverSummary(
	m: Messages,
	own: Pick<OwnInfo, 'dialect' | 'this_computer' | 'host'> &
		Partial<Pick<OwnInfo, 'another_computer'>>
): string {
	return summaryOf(m, own.dialect, whereWords(m, own));
}

function summaryOf(m: Messages, dialect: Dialect, where: string): string {
	return dialect === 'ollama' ? m.servers.summaryOllama(where) : m.servers.summaryOpenAi(where);
}

/** Over plain `http://` to another computer: the files, and a key, travel unencrypted. An
 *  address on this computer is never that, even one said to lead elsewhere: an SSH tunnel
 *  carries it encrypted. */
export function unencrypted(found: Pick<FoundServer, 'address' | 'address_here'>): boolean {
	return !found.address_here && /^http:\/\//i.test(found.address);
}

/**
 * An address typed, before Kalamu has asked it anything, that would send the files and a key
 * unencrypted: `http://` to a host other than this computer (`localhost`, `127.x.x.x`, `::1`).
 * Shown before connecting, since connecting already sends the key; the shell's answer
 * ({@link unencrypted}) says it once the server is found.
 */
export function typedUnencrypted(address: string): boolean {
	const typed = trimmed(address);
	if (!/^http:\/\//i.test(typed)) return false;
	return typedHost(typed) !== '' && !onThisComputer(typed);
}

/** `text` without the white space around it, as the shell trims an address. */
function trimmed(text: string): string {
	return text.replace(/^\p{White_Space}+|\p{White_Space}+$/gu, '');
}

/**
 * The host of an address typed, as the shell reads it (`kalamu_core::address::host_of`): in
 * lower case, without the brackets of an IPv6 address, its port, a user name before it or a
 * path after it. An address without a scheme is read from its start. The shell's rule is the
 * one that counts; this reading only decides what the form shows as the address is typed, and
 * is held to the shell's by its cases (`addressCases.json`, written by core's tests).
 */
export function typedHost(address: string): string {
	const typed = trimmed(address);
	const at = typed.indexOf('://');
	const rest = at < 0 ? typed : typed.slice(at + 3);
	const authority = rest.split(/[/\\?#]/)[0] ?? '';
	const hostPort = authority.split('@').pop() ?? '';
	const host = hostPort.startsWith('[')
		? (hostPort.slice(1).split(']')[0] ?? '')
		: (hostPort.split(':')[0] ?? '');
	return host.replace(/[A-Z]/g, (c) => c.toLowerCase());
}

/**
 * Whether an address typed leads to this computer, as the shell decides it
 * (`kalamu_core::address::on_this_computer`): the host `localhost` (with or without a final
 * dot), any address of `127.0.0.0/8`, or `::1` however it is written, as an IPv4 address in
 * IPv6 too. An address holding a space or a control character is never this computer.
 */
export function onThisComputer(address: string): boolean {
	const typed = trimmed(address);
	if (/[\p{White_Space}\p{Cc}]/u.test(typed)) return false;
	const host = typedHost(typed);
	if ((host.endsWith('.') ? host.slice(0, -1) : host) === 'localhost') return true;
	const v4 = ipv4(host);
	if (v4) return v4[0] === 127;
	const v6 = ipv6(host);
	if (!v6) return false;
	const zeros = (count: number) => v6.slice(0, count).every((group) => group === 0);
	// `::1`, or an IPv4 loopback address written in IPv6 (`::ffff:127.0.0.1`).
	return (zeros(7) && v6[7] === 1) || (zeros(5) && v6[5] === 0xffff && v6[6] >> 8 === 127);
}

/** The four numbers of an IPv4 address written in full, each 0 to 255 without a leading zero. */
function ipv4(host: string): number[] | null {
	const parts = host.split('.');
	if (parts.length !== 4 || !parts.every((part) => /^(0|[1-9]\d{0,2})$/.test(part))) return null;
	const numbers = parts.map(Number);
	return numbers.every((n) => n <= 255) ? numbers : null;
}

/** The eight groups of an IPv6 address: `::` once at most for the zeros left out, groups of one
 * to four hexadecimal digits, and an IPv4 address in place of the last two. */
function ipv6(host: string): number[] | null {
	const halves = host.split('::');
	if (halves.length > 2) return null;
	const groups = (text: string): number[] | null => {
		if (text === '') return [];
		const out: number[] = [];
		const parts = text.split(':');
		for (const [i, part] of parts.entries()) {
			if (/^[0-9a-f]{1,4}$/i.test(part)) {
				out.push(parseInt(part, 16));
				continue;
			}
			// An IPv4 address, last only.
			const v4 = i === parts.length - 1 ? ipv4(part) : null;
			if (!v4) return null;
			out.push((v4[0] << 8) | v4[1], (v4[2] << 8) | v4[3]);
		}
		return out;
	};
	const head = groups(halves[0] ?? '');
	const tail = halves.length === 2 ? groups(halves[1] ?? '') : [];
	if (!head || !tail) return null;
	if (halves.length === 1) return head.length === 8 ? head : null;
	// An IPv4 address ends the whole address: with `::`, never the part before it.
	if ((halves[0] ?? '').includes('.')) return null;
	const left = 8 - head.length - tail.length;
	return left >= 1 ? [...head, ...new Array<number>(left).fill(0), ...tail] : null;
}

/**
 * Whether an address typed names this computer by its host (`localhost`, `127.x.x.x`, `::1`),
 * whatever its port: the only addresses for which *This address leads to another computer* means
 * something, an SSH tunnel's end among them (#502). Only whether the box is shown: the shell
 * decides where the server is, by its one rule.
 */
export function typedHere(address: string): boolean {
	const typed = trimmed(address);
	return /^https?:\/\//i.test(typed) && onThisComputer(typed);
}

/** Whether two addresses typed are the same, as the shell compares them for a saved key
 *  (`OwnServers::saved_key_goes_to`): both written as it would keep them, the host in lower case
 *  and the path as typed. Held to its answers by `serverCases.json`. */
export function sameAddress(a: string, b: string): boolean {
	const kept = keptAddress(a);
	return kept !== null && kept === keptAddress(b);
}

/** An address as the shell keeps it (`kalamu_core::address::checked_address`), or none when it
 *  is not a server's. */
function keptAddress(address: string): string | null {
	const typed = trimmed(address);
	if (/[\p{White_Space}\p{Cc}\\]/u.test(typed)) return null;
	try {
		const url = new URL(typed);
		return /^https?:$/.test(url.protocol) ? url.href.replace(/\/+$/, '') : null;
	} catch {
		return null;
	}
}

/** The host a model runs at when not on the server (`https://ollama.com:443` → `ollama.com`). */
export function hostOf(address: string): string {
	try {
		return new URL(address).hostname || address;
	} catch {
		return address;
	}
}

/** What the server says of a model's pictures. */
export function visionWords(m: Messages, vision: boolean | null): string {
	return vision === true
		? m.servers.readsImages
		: vision === false
			? m.servers.noImages
			: m.servers.imagesUnknown;
}

/**
 * What the server gives about a model, beside its name: whether it is loaded where the server
 * says, its size on disk, its size in parameters, how its weights are stored, and whether it
 * reads images; each left out where the server does not say.
 */
export function aboutWords(
	m: Messages,
	x: Pick<FoundServerModel, 'size_bytes' | 'parameter_size' | 'quantisation' | 'vision'> &
		Partial<Pick<FoundServerModel, 'embeds' | 'vector_length' | 'loaded' | 'audio' | 'decides'>>
): string {
	const loaded =
		x.loaded === true ? m.servers.loaded : x.loaded === false ? m.servers.notLoaded : null;
	// An embedding model reads no images: what it is says more (#373).
	if (x.embeds) {
		return [loaded, sizeWords(m, x), m.servers.embedsAbout(x.vector_length ?? null)]
			.filter(Boolean)
			.join(' · ');
	}
	return [
		loaded,
		sizeWords(m, x),
		visionWords(m, x.vision),
		x.decides ? m.servers.decidesAbout : null
	]
		.filter(Boolean)
		.join(' · ');
}

/** A model the server says turns texts into vectors: tried, and offered, for the search by
 *  meaning only; it writes no answer, so it has no longest answer nor pictures (#373). */
export function embedsOnly(x: Pick<FoundServerModel, 'embeds'>): boolean {
	return x.embeds;
}

/** The model a trial is asked of, as found on the server. */
export function trialModel(x: FoundServerModel): TrialModel {
	return {
		id: x.id,
		vision: x.vision,
		audio: x.audio ?? undefined,
		digest: x.digest,
		think: x.think,
		// A plain copy: the model as found may be kept in a form's state.
		think_values: [...x.think_values],
		embeds: x.embeds,
		vector_length: x.vector_length,
		context: x.context,
		decides: x.decides
	};
}

/** A model's size on disk, its size in parameters and how its weights are stored, as far as the
 *  server says; empty when it says none. */
export function sizeWords(
	m: Messages,
	x: Pick<FoundServerModel, 'size_bytes' | 'parameter_size' | 'quantisation'>
): string {
	return [
		x.size_bytes !== null ? m.settings.size(x.size_bytes) : null,
		x.parameter_size ? m.servers.parameters(x.parameter_size) : null,
		x.quantisation
	]
		.filter((part): part is string => !!part)
		.join(' · ');
}

/** What a model the server says writes no answer is, for the list of those shown apart. */
export function apartWords(m: Messages, apart: Apart): string {
	return m.servers.apart[apart];
}

/** A model that may be ticked and tried: on this server, and one that writes answers. */
export function forWork(x: Pick<FoundServerModel, 'elsewhere' | 'apart'>): boolean {
	return x.elsewhere === null && x.apart === null;
}

/** What a model is offered for, from what its trial showed; empty when it did nothing. */
export function offeredFor(
	m: Messages,
	does: {
		reads_pages: boolean;
		fills_forms: boolean;
		transcribes_audio?: boolean;
		embeds?: number | null;
		decides?: boolean;
	}
): string {
	const o = m.servers.offered;
	const work =
		!does.reads_pages && !does.fills_forms && (does.embeds ?? null) !== null
			? o.meaning
			: !does.reads_pages && !does.fills_forms && does.transcribes_audio
				? o.audio
				: does.reads_pages && does.fills_forms
					? o.both
					: does.reads_pages
						? o.pages
						: does.fills_forms
							? o.forms
							: '';
	// A decision model's quick decisions, after what else it does.
	return does.decides ? [work, o.decisions].filter(Boolean).join(', ') : work;
}

/** Why a trial found a model did not do something, in the interface's words (#372); none for a
 *  code this version does not know. */
export function trialReason(m: Messages, reason: TrialReason): string | null {
	const say: Record<string, ((words: string) => string) | undefined> = m.servers.reasons;
	return say[reason.code]?.(reason.words ?? '') ?? null;
}

/** The reasons of a trial, worded, those this version does not know left out. */
export function trialReasons(m: Messages, trial: Pick<ModelTrial, 'reasons'>): string[] {
	return (trial.reasons ?? []).flatMap((r) => trialReason(m, r) ?? []);
}

/** A trial answered, and the model read the picture, filled the form, transcribed audio, gave a
 *  vector or answered the quick decision: it can be saved. */
export function didSomething(trial: ModelTrial): boolean {
	return (
		trial.failure === null &&
		(trial.reads_pages ||
			trial.fills_forms ||
			trial.transcribes_audio ||
			trial.embeds !== null ||
			trial.decides)
	);
}

/**
 * Whether the trials stored with the server still hold for what was found: the server is being
 * changed, at the same address, spoken to the same way. The shell keeps them then, and a model
 * already added need not be tried again, unless it changed on the server ({@link changedModel}).
 */
export function storedTrialsHold(editing: OwnServer | null, found: FoundServer): boolean {
	return editing !== null && editing.address === found.address && editing.dialect === found.dialect;
}

/**
 * Whether the model a server has now under a name is not the one tried: the digest kept at its
 * trial and the one the server gives now are both known, and differ (`ollama pull` of a newer
 * version, or `ollama cp` of another model under the name). A server that gives no digest is
 * never said to have changed.
 */
export function changedOnServer(
	stored: Pick<OwnModel, 'digest'> | undefined,
	now: Pick<FoundServerModel, 'digest'> | undefined
): boolean {
	const was = stored?.digest ?? null;
	const is = now?.digest ?? null;
	return was !== null && is !== null && was !== is;
}

/** A model already added, at the same address, that changed on the server since its trial. */
export function changedModel(
	editing: OwnServer | null,
	found: FoundServer,
	id: string
): OwnModel | undefined {
	if (!storedTrialsHold(editing, found)) return undefined;
	const stored = editing?.models.find((o) => o.id === id);
	const now = found.models.find((x) => x.id === id);
	return stored && changedOnServer(stored, now) ? stored : undefined;
}

/** A model already added whose stored trial holds: kept as it was, not tried again. A model
 *  changed on the server since its trial is tried again. */
export function keptModel(
	editing: OwnServer | null,
	found: FoundServer,
	id: string
): OwnModel | undefined {
	if (!storedTrialsHold(editing, found) || changedModel(editing, found, id)) return undefined;
	return editing?.models.find((o) => o.id === id);
}

/**
 * What the form holds for a server's models: what was found, what is ticked, each model's *More
 * choices* and the trials made in the form (`T`, as the form shows one).
 */
export interface FormModels<T> {
	found: FoundServer;
	ticked: Record<string, boolean>;
	choices: Record<string, ModelChoices>;
	trials: Record<string, T>;
}

/**
 * What the form keeps when the server answers Connect again (the box *This address leads to
 * another computer* changed, or the address was typed again): for each model still listed that
 * may be ticked, its tick and its *More choices* as the researcher left them; a model listed for
 * the first time is ticked when it is already added, as on the first connect, and filled by
 * `fill`. A trial stays only at the same address (the shell keeps one by address and model) and
 * for a model still there under the same digest. `before` is none on the first connect.
 */
export function keptOnConnect<T>(
	before: FormModels<T> | null,
	answer: FoundServer,
	fill: (x: FoundServerModel) => ModelChoices
): FormModels<T> {
	const was = new Map(before?.found.models.map((x) => [x.id, x]) ?? []);
	const sameServer = before !== null && sameAddress(before.found.address, answer.address);
	const ticked: Record<string, boolean> = {};
	const choices: Record<string, ModelChoices> = {};
	const trials: Record<string, T> = {};
	for (const x of answer.models) {
		const earlier = was.get(x.id);
		const listed = earlier !== undefined && forWork(earlier) && forWork(x);
		const kept = listed ? before?.choices[x.id] : undefined;
		choices[x.id] = kept ?? fill(x);
		if (forWork(x) && (listed ? before?.ticked[x.id] === true : x.added)) ticked[x.id] = true;
		const trial = before?.trials[x.id];
		if (sameServer && trial !== undefined && (earlier?.digest ?? null) === (x.digest ?? null))
			trials[x.id] = trial;
	}
	return { found: answer, ticked, choices, trials };
}

/** Every model that may be ticked ticked, or, when all already are, none (*Select all the
 *  models*). */
export function tickAll(
	models: Pick<FoundServerModel, 'id' | 'elsewhere' | 'apart'>[],
	ticked: Record<string, boolean>
): Record<string, boolean> {
	const tickable = models.filter(forWork);
	const all = tickable.length > 0 && tickable.every((x) => ticked[x.id] === true);
	return Object.fromEntries(tickable.map((x) => [x.id, !all]));
}

/** Whether `name` is already another saved server's, as the shell compares names (trimmed, in
 *  any case): saving would be refused (`server.same_name`). */
export function nameTaken(name: string, others: string[]): boolean {
	const plain = name.trim().toLowerCase();
	return plain !== '' && others.some((other) => other.trim().toLowerCase() === plain);
}

/** What *More choices* holds for a model, as typed. */
export interface ModelChoices {
	context: number;
	max_output: number;
	/** Empty or none for no price. */
	input_price: number | string | null;
	output_price: number | string | null;
	/** *Largest side of a picture*, in pixels. */
	image_side: number | string;
}

/** What is wrong with a model's two limits as typed, which the shell refuses on saving
 *  (`server.no_answer_room`, `server.context_too_small`): no room for an answer, or no more read
 *  than the longest answer. Said under the two fields as they are typed, before Save. */
export type LimitsProblem = 'no_answer_room' | 'context_too_small';

/** A number of tokens typed, as the draft rounds it; none when empty or not a number. */
function tokensOf(typed: number | string | null | undefined): number | null {
	if (typed === null || typed === undefined || String(typed).trim() === '') return null;
	const n = Math.round(Number(typed));
	return Number.isFinite(n) ? n : null;
}

/** The problem with a model's *Reads up to* and *Longest answer* as typed, or none. */
export function limitsProblem(
	c: Pick<ModelChoices, 'context' | 'max_output'> | undefined
): LimitsProblem | null {
	if (!c) return null;
	const most = tokensOf(c.max_output);
	if (most === null || most <= 0) return 'no_answer_room';
	const context = tokensOf(c.context);
	if (context === null || context <= most) return 'context_too_small';
	return null;
}

/** The problem with an embedding-only model's *Reads up to* as typed: must be positive. */
export function embedContextProblem(c: Pick<ModelChoices, 'context'> | undefined): boolean {
	if (!c) return false;
	const context = tokensOf(c.context);
	return context === null || context <= 0;
}

/** A largest side of a picture typed outside what the shell takes (`server.picture_side`). */
export function sideProblem(c: Pick<ModelChoices, 'image_side'> | undefined): boolean {
	if (!c) return false;
	const side = tokensOf(c.image_side);
	return side === null || side < IMAGE_SIDES.least || side > IMAGE_SIDES.most;
}

/** What a model was trained to read, said under *Reads up to*; none where the server does not
 *  say. */
export function trainedWords(m: Messages, trained: number | null): string | null {
	return trained
		? m.servers.contextTrained(new Intl.NumberFormat(m.locale.tag).format(trained))
		: null;
}

/** A price typed: none when empty or not a number. */
export function priceOf(typed: string | number | null | undefined): number | null {
	if (typed === null || typed === undefined) return null;
	const text = String(typed).trim().replace(',', '.');
	if (text === '') return null;
	const n = Number(text);
	return Number.isFinite(n) ? n : null;
}

/** A model as the draft saves it. */
export function modelDraft(id: string, c: ModelChoices): ModelDraft {
	return {
		id,
		context: Math.round(Number(c.context)),
		max_output: Math.round(Number(c.max_output)),
		input_per_mtok: priceOf(c.input_price),
		output_per_mtok: priceOf(c.output_price),
		image_max_side: tokensOf(c.image_side)
	};
}

/** The server as Settings saves it. */
export function serverDraft(o: {
	editing: OwnServer | null;
	name: string;
	found: FoundServer;
	asksKey: boolean;
	atOnce: number;
	models: ModelDraft[];
	/** *This address leads to another computer*, and the memory typed beside it. */
	anotherComputer?: boolean;
	memoryGb?: number | null;
}): ServerDraft {
	const another = o.anotherComputer === true;
	const memory = o.memoryGb;
	return {
		id: o.editing?.id ?? null,
		name: o.name.trim(),
		address: o.found.address,
		dialect: o.found.dialect,
		asks_key: o.asksKey,
		at_once: Math.min(MOST_AT_ONCE, Math.max(1, Math.round(Number(o.atOnce)) || 1)),
		models: o.models,
		another_computer: another,
		// Sent only with the box: the shell drops it otherwise.
		...(another && typeof memory === 'number' && !Number.isNaN(memory) ? { memory_gb: memory } : {})
	};
}

/** A saved server as a draft, each model as it is: to save it again after one is tried again. */
export function draftOfSaved(server: OwnServer, leaveOut: string[] = []): ServerDraft {
	return {
		id: server.id,
		name: server.name,
		address: server.address,
		dialect: server.dialect,
		asks_key: server.key,
		at_once: server.at_once,
		// Where it leads and its memory stay as they are: trying a model again changes neither.
		another_computer: server.another_computer,
		...(server.memory_gb !== undefined ? { memory_gb: server.memory_gb } : {}),
		models: server.models
			.filter((model) => !leaveOut.includes(model.id))
			.map((model) => ({
				id: model.id,
				context: model.context,
				max_output: model.max_output,
				input_per_mtok: model.input_per_mtok ?? null,
				output_per_mtok: model.output_per_mtok ?? null,
				image_max_side: model.image_max_side
			}))
	};
}

/**
 * For a model of a server of the researcher's own, the sentence added where a text is said to be
 * too long for it: its *Reads up to* is set in Settings › Ollama and other servers and can be raised there.
 * None for any other model, whose limit no setting changes.
 */
export function raiseContext(
	m: Messages,
	catalog: Catalog | null | undefined,
	provider: string,
	model: string
): string | null {
	if (!catalog || !ownOf(catalog, provider)) return null;
	return m.servers.raiseContext(
		modelNameOf(catalog, provider, model),
		providerNameOf(catalog, provider)
	);
}

/** A sentence, and the one added for a server's model when there is one. */
export function withRaise(said: string, raise: string | null): string {
	return raise ? `${said} ${raise}` : said;
}

/** The consent asked before files go to providers and servers, in words that fit the mix. */
export function consentMessage(
	needed: string[],
	catalog: Catalog | null,
	m: Messages,
	policy: string
): { title: string; message: string } {
	const own = needed.flatMap((id) => {
		const provider = catalog?.providers.find((p) => p.id === id);
		return provider?.own && !provider.own.this_computer
			? [m.consent.serverNamed(provider.name, provider.own.host)]
			: [];
	});
	const cloud = needed
		.filter((id) => {
			const provider = catalog?.providers.find((p) => p.id === id);
			return !(provider?.own && !provider.own.this_computer);
		})
		.map((id) => (catalog ? providerNameOf(catalog, id) : id));
	if (own.length === 0)
		return { title: m.consent.title, message: m.consent.ask(listNames(cloud), policy) };
	if (cloud.length === 0)
		return {
			title: m.consent.titleServer,
			message: m.consent.askServers(listNames(own), policy)
		};
	return {
		title: m.consent.titleBoth,
		message: m.consent.askBoth(listNames(cloud), listNames(own), policy)
	};
}
