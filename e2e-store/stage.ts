// The app on a Mac, started and driven for the store's screenshots: the test build in the App
// Sandbox (`scripts/app-driven/build-store-app.sh`), in a data folder of its own, every provider
// at the stand-in. WKWebView has no driver, so the test build evaluates in its page what is asked
// on its standard input (`src-tauri/src/test_overrides/stage.rs`), and `StagePage` asks it.
// What Windows does over the DevTools protocol is in `e2e-app/app.ts`; both have the same members.

import { spawn, type ChildProcessByStdio } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { createInterface } from 'node:readline';
import type { Readable, Writable } from 'node:stream';
import type { Folders, StandIn } from '../e2e-app/app';
import { StagePage } from './page';

const repo = resolve(import.meta.dirname, '..');
const DIALOG_ANSWERS = 'dialog-answers.json';
/** What starts a line that answers a request, among the log's. */
const ANSWER = 'KALAMU-STAGE ';

/** The app's executable: in the bundle KALAMU_APP names, else in the one the script builds. */
export function macExecutable(): string {
	if (process.platform === 'linux') {
		const exe = process.env.KALAMU_APP ?? join(repo, 'target/debug/kalamu');
		if (!existsSync(exe)) throw new Error(`${exe} not found: build the test build`);
		return exe;
	}
	const bundle = process.env.KALAMU_APP ?? join(repo, 'target/store-screenshots/Kalamu.app');
	const exe = join(bundle, 'Contents/MacOS/kalamu');
	if (!existsSync(exe)) {
		throw new Error(`${bundle} not found: build it with scripts/app-driven/build-store-app.sh`);
	}
	return exe;
}

/** The window and the room its screen has for it, in points; `scale` pixels to a point. */
export interface Measured {
	size: [number, number];
	room: [number, number];
	scale: number;
}

type Asked = { eval: string } | { size: [number, number] | null };
interface Waiting {
	done: (value: unknown) => void;
	failed: (error: Error) => void;
}

export class MacApp {
	readonly page: StagePage;
	private next = 1;
	private waiting = new Map<number, Waiting>();
	private exited: Promise<number | null>;

	private constructor(
		private process: ChildProcessByStdio<Writable, Readable, null>,
		private data: string
	) {
		this.page = new StagePage((script) => this.ask({ eval: script }));
		this.exited = new Promise((done) => process.once('exit', (code) => done(code)));
		void this.exited.then((code) => {
			for (const { failed } of this.waiting.values()) {
				failed(new Error(`the app ended (exit code ${code})`));
			}
			this.waiting.clear();
		});
		// A request written as the app ends; `exited` says so.
		process.stdin.on('error', () => undefined);
		createInterface({ input: process.stdout }).on('line', (line) => this.read(line));
	}

	/** How long after its start the window showed the interface, in milliseconds. */
	openedAfter = 0;

	get pid(): number {
		const { pid } = this.process;
		if (pid === undefined) throw new Error('the app has no process');
		return pid;
	}

	private read(line: string): void {
		if (!line.startsWith(ANSWER)) {
			console.log(line);
			return;
		}
		const { id, ok, error } = JSON.parse(line.slice(ANSWER.length)) as {
			id: number;
			ok?: unknown;
			error?: string;
		};
		const waiting = this.waiting.get(id);
		this.waiting.delete(id);
		if (error === undefined) waiting?.done(ok);
		else waiting?.failed(new Error(error));
	}

	private ask(asked: Asked, timeout = 30_000): Promise<unknown> {
		const id = this.next++;
		return new Promise((done, failed) => {
			const late = setTimeout(() => {
				this.waiting.delete(id);
				failed(new Error(`the app gave no answer within ${timeout / 1000} s`));
			}, timeout);
			const settled = <T>(then: (value: T) => void) => {
				return (value: T) => {
					clearTimeout(late);
					then(value);
				};
			};
			this.waiting.set(id, { done: settled(done), failed: settled(failed) });
			if (this.process.exitCode !== null) this.waiting.get(id)?.failed(new Error('the app ended'));
			else this.process.stdin.write(`${JSON.stringify({ id, ...asked })}\n`);
		});
	}

	/** Starts the app on `dirs.data` and waits for its window. What the interface remembered of an
	 *  earlier run (a folded sidebar, a column's width) is forgotten: WebKit keeps it in the app's
	 *  container, not in the data folder. */
	static async launch(dirs: Folders, standIn: StandIn, sidebar = 'Jobs'): Promise<MacApp> {
		writeFileSync(join(dirs.data, DIALOG_ANSWERS), '[]');
		const started = performance.now();
		const child = spawn(macExecutable(), [], {
			env: {
				...process.env,
				KALAMU_TEST_DATA: dirs.data,
				KALAMU_TEST_PROVIDERS: standIn.url,
				KALAMU_TEST_STAGE: '1',
				RUST_LOG: 'kalamu=info,kalamu_lib=info,kalamu_engine=info,warn'
			},
			stdio: ['pipe', 'pipe', 'inherit']
		});
		const app = new MacApp(child, dirs.data);
		try {
			// A script asked before the first page has loaded is run and never answered.
			await until(
				async () => (await app.ask({ eval: 'true' }, 500)) === true,
				'the app’s window did not load'
			);
			await app.opened(sidebar);
			app.openedAfter = performance.now() - started;
			await app.page.evaluate(() => {
				localStorage.clear();
				(window as unknown as { __left?: boolean }).__left = true;
				location.reload();
			});
			const left = () =>
				app.page.evaluate(() => !(window as unknown as { __left?: boolean }).__left);
			await until(left, 'the interface did not start again');
			await app.opened(sidebar);
		} catch (e) {
			await app.kill();
			throw e;
		}
		return app;
	}

	private async opened(sidebar: string): Promise<void> {
		const jobs = this.page.getByRole('navigation', { name: sidebar, exact: true });
		await until(() => jobs.isVisible(), 'the app’s window did not show the interface');
	}

	answerDialogs(...answers: unknown[]): void {
		const file = join(this.data, DIALOG_ANSWERS);
		const queued = JSON.parse(readFileSync(file, 'utf8')) as unknown[];
		writeFileSync(file, JSON.stringify([...queued, ...answers]));
	}

	/** The window as it stands. */
	async measure(): Promise<Measured> {
		return (await this.ask({ size: null })) as Measured;
	}

	/** Gives the window its size, title bar included, in points, and brings it in front. */
	async resize(width: number, height: number): Promise<Measured> {
		let now = (await this.ask({ size: [width, height] })) as Measured;
		const sized = async () => {
			now = await this.measure();
			return Math.round(now.size[0]) === width && Math.round(now.size[1]) === height;
		};
		await until(sized, `the window did not take the size ${width} × ${height}`, 5_000);
		return now;
	}

	/** Quits as *Quit now* does; the exit code. */
	async quit(): Promise<number | null> {
		// The process ends under the call.
		this.page
			.evaluate(() => {
				const tauri = window as unknown as {
					__TAURI_INTERNALS__: { invoke: (command: string) => Promise<unknown> };
				};
				void tauri.__TAURI_INTERNALS__.invoke('quit_app');
			})
			.catch(() => undefined);
		return this.ended(60_000);
	}

	/** Ends the process however it stands. */
	async kill(): Promise<void> {
		this.process.stdin.end();
		await this.ended(10_000).catch(() => undefined);
	}

	private async ended(timeout: number): Promise<number | null> {
		let late: NodeJS.Timeout | undefined;
		const waited = new Promise<'late'>((done) => {
			late = setTimeout(() => done('late'), timeout);
		});
		const code = await Promise.race([this.exited, waited]);
		clearTimeout(late);
		if (code !== 'late') return code;
		this.process.kill('SIGKILL');
		await this.exited;
		throw new Error(`the app did not end within ${timeout / 1000} s`);
	}
}

/** Asks again until it is so; an error meanwhile (a page still loading) is only a no. */
async function until(so: () => Promise<boolean>, why: string, timeout = 90_000): Promise<void> {
	const deadline = Date.now() + timeout;
	let last: unknown;
	while (Date.now() < deadline) {
		try {
			if (await so()) return;
		} catch (e) {
			last = e;
			if (String(e).includes('the app ended')) break;
		}
		await new Promise((done) => setTimeout(done, 200));
	}
	throw new Error(last ? `${why}: ${String(last)}` : why);
}
