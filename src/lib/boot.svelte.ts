// The window's start: what every screen needs read once, the listeners to the app's events held
// while the window lives, and the screen it opens on. The window (`+page.svelte`) draws what is
// kept here: the failure of the first reading, with its way to try again.

import type { AtWork } from './bindings/AtWork.js';
import type { StateChanged } from './bindings/StateChanged.js';
import { tellUnreadable, watchDatabase } from './databaseCopies.js';
import { describeError } from './errors.js';
import { samePlace } from './history.js';
import { messages } from './i18n/index.js';
import { forgetBrief } from './interviewBrief.svelte.js';
import { forget, go, leaveThen } from './nav.svelte.js';
import { applyProgress, forgetJobs, resync } from './progress.svelte.js';
import { readyToWork } from './readiness.js';
import {
	app,
	applyCurrency,
	applyLanguage,
	refreshJobs,
	refreshKeys,
	refreshOffline,
	refreshProjects,
	refreshRelease,
	refreshSettings,
	refreshWaiting,
	serversChanged,
	shortcutsHeld,
	type View
} from './state.svelte.js';
import { api, on, onDragging } from './tauri.js';
import { sayAtLaunch, sayFailure, toast } from './toast.svelte.js';
import { installFaultNet } from './unexpected.js';

/** A command `kalamu-cli` handed to the app changed `what`: the window's copy is read again. */
export function applyStateChanged(what: StateChanged): void {
	if (what === 'settings') void refreshSettings().catch(sayFailure);
	else if (what === 'keys') void refreshKeys().catch(sayFailure);
	else if (what === 'jobs') void readJobsAgain().catch(sayFailure);
	else if (what === 'projects') void readProjectsAgain();
	else serversChanged.times++;
}

const jobIds = () => app.jobs.map((job) => job.id);
const projectIds = () => app.projects.map(({ project }) => project.id);

/** The list of jobs read again; what was followed of the jobs gone, and their screens, go too,
 * as when the window deletes one. */
async function readJobsAgain(): Promise<void> {
	const before = jobIds();
	await refreshJobs();
	const now = jobIds();
	const ids = before.filter((id) => !now.includes(id));
	forgetJobs(ids);
	forget((view) => 'jobId' in view && !!view.jobId && ids.includes(view.jobId), { name: 'jobs' });
}

/** The list of projects read again, and the screens of the projects gone left likewise. */
async function readProjectsAgain(): Promise<void> {
	const before = projectIds();
	await refreshProjects();
	const now = projectIds();
	const ids = before.filter((id) => !now.includes(id));
	ids.forEach(forgetBrief);
	forget((view) => 'projectId' in view && !!view.projectId && ids.includes(view.projectId), {
		name: 'projects'
	});
}

/** The window closed or the app quit while changes are not saved or something runs: the changes
 * are asked about first, as leaving a screen does; once left, what runs, or the app quits. */
function onCloseRequested(work: AtWork) {
	leaveThen(() => {
		if (work.jobs || work.preparing.length > 0 || work.answers > 0) app.closeRequested = work;
		else
			void api
				.quitApp()
				.catch((e: unknown) => toast(describeError(e, messages()), { kind: 'error' }));
	}, 'window');
}

export class Boot {
	/** Why the start-up reading failed, shown with Try again until it succeeds. */
	error = $state<string | null>(null);
	/** While the start-up reading is tried again from its failure. */
	retrying = $state(false);
	/** `?mock&broken=<view>`: that screen fails as it is drawn, for the test of the net for
	 * unexpected failures; development builds only. */
	brokenView = $state<string | null>(null);

	#startView: View | null = null;
	readonly #unlisten: (() => void)[] = [];
	/** Whether the listeners the first reading needs before it ends are registered. */
	#listening = false;
	/** Set once the page is gone: a listener registered after is let go at once. */
	#gone = false;

	/** Registers a listener, let go when the page goes, even if it went while registering. */
	async #hold(subscribe: () => Promise<() => void>): Promise<void> {
		const stop = await subscribe();
		if (this.#gone) stop();
		else this.#unlisten.push(stop);
	}

	/** Registers the listeners the first reading needs, all or none: one that fails lets go of
	 * those registered before it, for Try again to register them afresh. */
	async #listenFirst(): Promise<void> {
		const held: (() => void)[] = [];
		try {
			// Before the first reading, so a graphics processor found meanwhile is not missed.
			held.push(await on.offlineChanged(() => void refreshOffline().catch(sayFailure)));
			// The model list refreshed at start-up may answer after the first reading.
			held.push(
				await on.catalogChanged(() => {
					void (async () => {
						app.catalog = await api.getCatalog();
						applyCurrency();
						app.rules = await api.taskRules();
						await refreshRelease();
					})().catch(() => undefined);
				})
			);
			// What `kalamu-cli` changed through the app, read again by what holds a copy of it.
			held.push(await on.stateChanged(applyStateChanged));
			// Damage the job database's check after launch finds, said once (#275).
			held.push(await watchDatabase());
		} catch (e) {
			held.forEach((stop) => stop());
			throw e;
		}
		if (this.#gone) held.forEach((stop) => stop());
		else this.#unlisten.push(...held);
		this.#listening = true;
	}

	/** Reads what every screen needs, at start-up and again from its failure's Try again: kept
	 * failing, the failure stays on screen. */
	load = async (): Promise<void> => {
		this.retrying = true;
		try {
			const [info, catalog, rules, settings] = await Promise.all([
				api.appInfo(),
				api.getCatalog(),
				api.taskRules(),
				api.getSettings()
			]);
			app.info = info;
			app.catalog = catalog;
			app.rules = rules;
			app.settings = settings;
			applyLanguage();
			applyCurrency();
			if (!this.#listening) await this.#listenFirst();
			await Promise.all([
				refreshKeys(),
				refreshJobs(),
				// Read here too, not only by the sidebar as it is drawn: whether a project is kept on
				// this computer decides what every screen offers, from the first.
				refreshProjects(),
				refreshOffline(),
				refreshWaiting(),
				refreshRelease()
			]);
			this.error = null;
			// Settings or servers that could not be read were moved aside: said once, until
			// dismissed.
			if (info.settings_set_aside) {
				sayAtLaunch(messages().settings.setAside(info.settings_set_aside));
			}
			if (info.servers_set_aside) {
				sayAtLaunch(messages().servers.setAside(info.servers_set_aside));
			}
			// Jobs the database holds that this version cannot read, named once (#275).
			tellUnreadable(info.unreadable_jobs);
			// Jobs cut short by the last close: show them first.
			if (this.#startView) {
				// New job is on view since the first reading: opened again, it would take the place of
				// a form already being filled in.
				if (!samePlace(app.view, this.#startView)) go(this.#startView);
			} else if (info.interrupted.length > 0) go({ name: 'jobs', jobId: info.interrupted[0] });
			// Nothing to work with yet, neither a key nor anything installed offline: Settings,
			// which opens with a welcome offering both.
			else if (!readyToWork()) go({ name: 'settings' });
		} catch (e) {
			this.error = describeError(e, messages());
		} finally {
			this.retrying = false;
		}
	};

	/** Starts the window, for it to call once mounted; the function returned lets go of every
	 * listener, for when the page goes. */
	start(): () => void {
		// Failures no code caught: to the log, and said once.
		this.#unlisten.push(installFaultNet());
		void (async () => {
			// Sample data for looking at the interface in a browser; development builds only.
			if (
				import.meta.env.DEV &&
				location.search.includes('mock') &&
				!('__TAURI_INTERNALS__' in window)
			) {
				const mock = await import('./dev/mock.js');
				mock.installMock();
				this.#startView = mock.mockView();
				this.brokenView = mock.mockBroken();
				app.filesOver = mock.mockDragging();
			}
			await this.load();
			if (this.#gone) return;
			await this.#hold(() => on.progress(applyProgress));
			await this.#hold(() => on.progressResync(resync));
			await this.#hold(() => onDragging((over) => (app.filesOver = over)));
			await this.#hold(() => on.closeRequested(onCloseRequested));
			await this.#hold(() =>
				on.openSettings(() => {
					if (!shortcutsHeld()) go({ name: 'settings' });
				})
			);
		})();
		return () => {
			this.#gone = true;
			this.#unlisten.forEach((u) => u());
		};
	}
}
