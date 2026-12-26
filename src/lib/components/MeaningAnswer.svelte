<script lang="ts">
	// "Write an answer from these passages" (#323), under the results of a search by meaning:
	// one button, off the default path; nothing is sent until it is opened and "Write the answer"
	// is pressed. Open, it says what goes to whom (the question and the closest passages,
	// numbered) and what it costs, with the model chosen among those that analyse text (only
	// those on this computer for a project kept on it). The answer shows its sentences each with
	// the quotations Kalamu found in the passages, a sentence with none apart and said not to be
	// relied on, "the passages found do not answer this question" as an answer in its own right,
	// and the passages sent beneath. One search, one answer: a new search closes it, the same
	// question with other filters included, and none can be asked while one is running. The
	// passages, the call and the check are the engine's; this shows them.
	import AskStatus from './AskStatus.svelte';
	import Icon from './Icon.svelte';
	import ModelPickers from './ModelPickers.svelte';
	import type { AnswerAsk } from '#lib/bindings/AnswerAsk.js';
	import type { AnswerEstimate } from '#lib/bindings/AnswerEstimate.js';
	import type { AnswerPassage } from '#lib/bindings/AnswerPassage.js';
	import type { AnswerQuote } from '#lib/bindings/AnswerQuote.js';
	import type { ProjectAnswer } from '#lib/bindings/ProjectAnswer.js';
	import type { SearchId } from '#lib/bindings/SearchId.js';
	import { askConsent } from '#lib/dialogs.js';
	import { modelNameOf } from '#lib/catalogText.js';
	import { describeError, isAppError } from '#lib/errors.js';
	import { formatUsd, messages } from '#lib/i18n/index.js';
	import { meaningFind } from '#lib/meaning.js';
	import { ModelChoice, readSetup } from '#lib/modelAsk.svelte.js';
	import { answerText, quoteFind } from '#lib/projectAnswer.js';
	import { hitPlace } from '#lib/projectSearch.js';
	import { go } from '#lib/nav.svelte.js';
	import { onReadinessChange } from '#lib/taskChoices.svelte.js';
	import { app } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { keep, recall } from '#lib/stored.js';
	import { keepAnswer, keptAnswer } from '#lib/meaningKept.js';
	import { api } from '#lib/tauri.js';

	let {
		projectId,
		search,
		searching
	}: {
		projectId: string;
		/** The search whose passages are listed above. */
		search: SearchId;
		/** Another search is running, whose results will take the place of these. */
		searching: boolean;
	} = $props();
	const m = messages();
	const t = m.meaningAnswer;
	/** An answer reads the passages as text. */
	const TEXT = ['text/plain'];
	const LAST_KEY = 'kalamu.answer.setup';

	const choice = new ModelChoice('analysis', TEXT, [recall(LAST_KEY, readSetup, null)], '');
	onReadinessChange(() => choice.refresh());
	// A project kept on this computer: only the engines on it are offered.
	const kept = app.projects.find((p) => p.project.id === projectId && p.project.kept_here != null);
	if (kept) choice.keepTo({ id: kept.project.id, name: kept.project.name });

	// The answer written from these passages, as left when one's review was opened.
	// svelte-ignore state_referenced_locally
	const left = keptAnswer(projectId, search);
	let open = $state(left !== null);
	let stage = $state<'ask' | 'waiting' | 'answer'>(left ? 'answer' : 'ask');
	let estimate = $state<AnswerEstimate | null>(null);
	let estimateError = $state<string | null>(null);
	let error = $state<string | null>(null);
	let answer = $state<ProjectAnswer | null>(left);
	/** The model that wrote the answer shown, by its name: the panel says what it answered. */
	const answerModel = $derived(
		answer ? modelNameOf(app.catalog!, answer.provider, answer.model) : ''
	);
	$effect(() => keepAnswer(projectId, search, $state.snapshot(answer)));
	let stopped = $state(false);
	let said = $state('');
	let asking: string | null = null;

	function askOf(id: string): AnswerAsk {
		return { id, search, provider: choice.provider, model: choice.model };
	}

	// What the answer would send and cost, as the model chosen changes; nothing is sent.
	$effect(() => {
		estimateError = null;
		if (!open || stage !== 'ask' || !choice.model) {
			estimate = null;
			return;
		}
		const ask = askOf('estimate');
		let gone = false;
		api
			.meaningAnswerEstimate(projectId, ask)
			.then((e) => {
				if (!gone) estimate = e;
			})
			.catch((e) => {
				if (gone) return;
				estimate = null;
				estimateError = describeError(e, m);
			});
		return () => (gone = true);
	});

	async function write() {
		error = null;
		stopped = false;
		if (!(await askConsent([choice.provider], app.catalog))) return;
		keep(LAST_KEY, { provider: choice.provider, model: choice.model, preset: null });
		const id = crypto.randomUUID();
		asking = id;
		stage = 'waiting';
		said = t.waiting(choice.modelName);
		try {
			answer = await api.meaningAnswer(projectId, askOf(id));
			stage = 'answer';
			said = t.ready;
		} catch (e) {
			stage = 'ask';
			if (isAppError(e) && e.id === 'provider.interrupted') {
				stopped = true;
				said = t.stopped;
			} else {
				error = describeError(e, m);
				said = '';
			}
		} finally {
			asking = null;
		}
	}

	function stop() {
		if (asking) void api.cancelMeaningAnswer(asking);
	}

	function close() {
		open = false;
		stage = 'ask';
		answer = null;
		error = null;
		stopped = false;
	}

	async function copy() {
		if (!answer) return;
		try {
			await navigator.clipboard.writeText(answerText(answer, m, answerModel));
			toast(t.copied);
		} catch (e) {
			error = describeError(e, m);
		}
	}

	function openPassage(p: AnswerPassage) {
		go({
			name: 'review',
			jobId: p.passage.job_id,
			sourceId: p.passage.source_id,
			find: meaningFind(p.passage)
		});
	}

	function openQuote(q: AnswerQuote) {
		const p = answer?.passages.find((x) => x.number === q.passage);
		if (!p) return;
		go({
			name: 'review',
			jobId: p.passage.job_id,
			sourceId: p.passage.source_id,
			find: quoteFind(p, q)
		});
	}

	const sent = $derived.by(() => {
		if (!estimate) return '';
		const chars = estimate.chars.toLocaleString(m.locale.tag);
		if (choice.local) return t.sentOffline(choice.modelName);
		if (choice.server)
			return t.sentServer(choice.providerName, choice.server.host, estimate.passages, chars);
		return t.sentCloud(choice.providerName, estimate.passages, estimate.documents, chars);
	});
</script>

<section class="answer" aria-labelledby="answer-title" data-testid="meaning-answer">
	{#if !open}
		<div class="offer">
			<button class="btn sm" onclick={() => (open = true)}>{t.open}</button>
			<p class="muted small">{t.openHint}</p>
		</div>
	{:else}
		<h3 id="answer-title">{t.title}</h3>
		{#if stage === 'ask'}
			{#if choice.kept}
				<p class="notice" role="note">
					<Icon name="lock" size={14} />{m.projects.keptChoicesOf(choice.kept.name)}
				</p>
			{/if}
			{#if choice.none}
				<p class="notice" role="status">{m.projects.keptNone}</p>
			{:else}
				<ModelPickers {choice} prompts={false} />
				{#if sent}<p class="muted small">{sent}</p>{/if}
				<AskStatus {choice} {estimate} texts={t} testid="answer-cost" />
			{/if}
			{#if stopped}<p class="muted small" role="status">{t.stopped}</p>{/if}
			{#if estimateError}<p class="chip danger" role="alert">{estimateError}</p>{/if}
			{#if error}<p class="chip danger" role="alert">{error}</p>{/if}
			<div class="actions">
				<button class="btn sm" onclick={close}>{m.common.cancel}</button>
				<button
					class="btn primary sm"
					disabled={searching ||
						estimateError !== null ||
						choice.none ||
						!choice.model ||
						!choice.runs}
					onclick={write}
				>
					{t.write}
				</button>
			</div>
		{:else if stage === 'waiting'}
			<p class="waiting">{t.waiting(choice.modelName)}</p>
			<div class="actions">
				<button class="btn sm" onclick={stop}>{t.stop}</button>
			</div>
		{:else if answer}
			<div class="head">
				<h4>{t.heading}</h4>
				<p class="muted small num">
					{#if answer.cached}{t.cached}{:else if answer.cost_usd !== null}{t.cost(
							formatUsd(answer.cost_usd)
						)}{/if}
				</p>
			</div>
			<p class="muted small">{t.note(answer.passages.length)}</p>

			{#if answer.outcome === 'model_said_no'}
				<div class="none" data-testid="answer-outcome">
					<p class="said">{t.notAnswered(answerModel)}</p>
					<p class="muted small">{t.notAnsweredHint}</p>
				</div>
			{:else if answer.outcome === 'none_checked'}
				<div class="none" data-testid="answer-outcome">
					<p class="said">{t.noneChecked(answerModel)}</p>
					<p class="muted small">{t.noneCheckedHint}</p>
				</div>
			{:else}
				<ol class="sentences">
					{#each answer.sentences as s, i (i)}
						<li>
							<p class="sentence own-direction">{s.text}</p>
							<ul class="quotes">
								{#each s.quotes as q, j (j)}
									<li>
										<button
											class="quote"
											aria-label={t.openQuote(q.passage)}
											onclick={() => openQuote(q)}
										>
											<span class="ref num">{t.passage(q.passage)}</span>
											<span class="words own-direction">“{q.quote}”</span>
										</button>
									</li>
								{/each}
							</ul>
						</li>
					{/each}
				</ol>
			{/if}

			{#if answer.unchecked.length > 0}
				<div class="unchecked" role="note">
					<p class="strong">{t.unchecked}</p>
					<p>{t.uncheckedNote}</p>
					<ul>
						{#each answer.unchecked as u, i (i)}<li class="own-direction">{u}</li>{/each}
					</ul>
				</div>
			{/if}
			{#if answer.left_out > 0}<p class="muted small">{t.leftOut(answer.left_out)}</p>{/if}

			<h4>{t.passages}</h4>
			<ol class="passages">
				{#each answer.passages as p (p.number)}
					{const place = $derived(hitPlace(p.passage.hit, m))}
					<li>
						<button
							class="passage"
							aria-label={t.openPassage(p.number, place)}
							onclick={() => openPassage(p)}
						>
							<span class="ref num">[{p.number}]</span>
							<span class="body">
								<span class="origin">{p.title} · {place}</span>
								<span class="text own-direction">{p.text}</span>
							</span>
						</button>
					</li>
				{/each}
			</ol>

			{#if error}<p class="chip danger" role="alert">{error}</p>{/if}
			<div class="actions">
				<button class="btn sm" onclick={copy}>{t.copy}</button>
				<button class="btn sm" onclick={close}>{t.close}</button>
			</div>
		{/if}
	{/if}
	<p class="sr-only" aria-live="polite">{said}</p>
</section>

<style>
	.answer {
		display: grid;
		gap: var(--space-3);
		max-width: 48rem;
		min-width: 0;
	}
	.offer {
		display: grid;
		gap: var(--space-1);
		justify-items: start;
	}
	h3 {
		margin: 0;
		font-size: var(--type-md);
	}
	h4 {
		margin: 0;
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	p {
		margin: 0;
	}
	.small {
		font-size: var(--type-xs);
		max-width: 44rem;
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: var(--space-3);
	}
	.said {
		color: var(--text-bright);
		font-weight: 500;
	}
	.none {
		display: grid;
		gap: var(--space-1);
	}
	.waiting {
		color: var(--text-secondary);
	}
	.sentences,
	.passages {
		display: grid;
		gap: var(--space-3);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.sentence {
		color: var(--text-bright);
		font-family: var(--font-text, inherit);
		font-size: var(--type-reading, var(--type-md));
		line-height: 1.6;
	}
	.quotes {
		display: grid;
		gap: 1px;
		margin: var(--space-1) 0 0;
		padding: 0;
		list-style: none;
	}
	.quote,
	.passage {
		display: grid;
		grid-template-columns: 5.5rem minmax(0, 1fr);
		gap: var(--space-3);
		align-items: baseline;
		width: 100%;
		padding: var(--space-1) var(--space-2);
		border: 0;
		border-radius: var(--radius-control);
		background: none;
		color: var(--text-secondary);
		font-size: var(--type-sm);
		text-align: left;
		cursor: pointer;
	}
	.passage {
		grid-template-columns: 2.5rem minmax(0, 1fr);
	}
	.quote:hover,
	.quote:focus-visible,
	.passage:hover,
	.passage:focus-visible {
		background: var(--wash);
		color: var(--text-bright);
	}
	.ref {
		color: var(--text-muted);
		white-space: nowrap;
	}
	.words,
	.text {
		min-width: 0;
		overflow-wrap: anywhere;
		font-family: var(--font-text, inherit);
	}
	.body {
		display: grid;
		gap: 2px;
		min-width: 0;
	}
	.origin {
		color: var(--text-muted);
		font-size: var(--type-xs);
	}
	.unchecked {
		display: grid;
		gap: var(--space-1);
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--warn-border);
		border-radius: var(--radius-control);
		background: var(--warn-wash);
		color: var(--warn-text);
		font-size: var(--type-sm);
	}
	.unchecked ul {
		margin: 0;
		padding-left: 1.1rem;
	}
	.strong {
		font-weight: 600;
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
	@media (max-width: 640px) {
		.quote,
		.passage {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
