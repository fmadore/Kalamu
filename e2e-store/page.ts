// The part of Playwright's `Page` and `Locator` the scenes use, so that one list of scenes drives
// both systems: Playwright's own page on Windows (WebView2's DevTools protocol) and `StagePage`
// on a Mac, whose WKWebView no driver reaches. Playwright's `Page` is a `ScenePage` as it is.
//
// `StagePage` needs one thing of a window: that a script be evaluated in it. What it asks is
// `inPage`, sent as text. Clicks and typing are the page's own events, not the system's. CI runs
// the ten scenes through both (`e2e/store-scenes.spec.ts`).

/** The roles the scenes name. */
export type Role =
	| 'alert'
	| 'button'
	| 'checkbox'
	| 'combobox'
	| 'complementary'
	| 'dialog'
	| 'heading'
	| 'list'
	| 'main'
	| 'navigation'
	| 'option'
	| 'region'
	| 'search'
	| 'searchbox'
	| 'tab'
	| 'textbox'
	| 'toolbar';

export interface Named {
	name?: string | RegExp;
	exact?: boolean;
	level?: number;
}

interface Finds {
	getByRole(role: Role, options?: Named): SceneLocator;
	getByText(text: string, options?: { exact?: boolean }): SceneLocator;
	locator(css: string): SceneLocator;
}

export interface SceneLocator extends Finds {
	filter(options: { hasText: string | RegExp }): SceneLocator;
	first(): SceneLocator;
	nth(index: number): SceneLocator;
	click(options?: { timeout?: number }): Promise<void>;
	check(): Promise<void>;
	fill(value: string): Promise<void>;
	selectOption(value: string | null): Promise<unknown>;
	count(): Promise<number>;
	isVisible(): Promise<boolean>;
	isEnabled(): Promise<boolean>;
	innerText(): Promise<string>;
	getAttribute(name: string): Promise<string | null>;
	evaluate<R, A>(read: (element: HTMLElement, arg: A) => R, arg: A): Promise<Awaited<R>>;
	evaluate<R>(read: (element: HTMLElement) => R): Promise<Awaited<R>>;
}

export interface ScenePage extends Finds {
	evaluate<R>(read: () => R): Promise<Awaited<R>>;
	mouse: { move(x: number, y: number): Promise<void> };
}

/** A text to find: itself, or a regular expression's two parts. */
type Wanted = { text: string; exact: boolean } | { source: string; flags: string };

type Step =
	| { by: 'role'; role: Role; name?: Wanted; level?: number }
	| { by: 'text'; text: Wanted }
	| { by: 'css'; css: string }
	| { by: 'has'; text: Wanted }
	| { by: 'nth'; index: number };

type Act = 'click' | 'check' | 'fill' | 'select' | 'count' | 'visible' | 'enabled' | 'text';

interface Ask {
	steps: Step[];
	act: Act | 'attribute' | 'run' | 'collect';
	value?: string;
}

/** What the page answers: its value; nothing yet, and why; or a value still awaited there. */
interface Answer {
	value?: unknown;
	wait?: string;
	pending?: number;
	error?: string;
}

/** Runs in the page, on its own: nothing outside its braces exists there. `run` is the function
 *  of an `evaluate`, given the element found, or the document's when no step is asked. */
function inPage(ask: Ask, run?: (element: HTMLElement) => unknown): Answer {
	const tidy = (text: string | null | undefined) => (text ?? '').replace(/\s+/g, ' ').trim();
	const fits = (said: string, wanted: Wanted): boolean => {
		if ('source' in wanted) return new RegExp(wanted.source, wanted.flags).test(said);
		const text = tidy(wanted.text);
		return wanted.exact ? said === text : said.toLowerCase().includes(text.toLowerCase());
	};
	const shown = (e: Element): boolean => {
		const box = e.getBoundingClientRect();
		return box.width > 0 && box.height > 0 && getComputedStyle(e).visibility === 'visible';
	};
	// Out of the accessibility tree, as a search by role leaves it out.
	const hidden = (e: Element): boolean => {
		if (e.closest('[aria-hidden="true"]')) return true;
		if (e instanceof HTMLOptionElement) return false;
		return !e.checkVisibility({ visibilityProperty: true });
	};
	const ROLES: Record<Role, string> = {
		alert: '',
		button: 'button, summary, input[type="button"], input[type="submit"]',
		checkbox: 'input[type="checkbox"]',
		combobox: 'select:not([multiple], [size])',
		complementary: 'aside',
		dialog: 'dialog',
		heading: 'h1, h2, h3, h4, h5, h6',
		list: 'ul, ol, menu',
		main: 'main',
		navigation: 'nav',
		option: 'option',
		region: 'section[aria-label], section[aria-labelledby]',
		search: 'search',
		searchbox: 'input[type="search"]:not([list])',
		tab: '',
		textbox: 'textarea, input:not([type], [list]), input[type="text"]:not([list])',
		toolbar: ''
	};
	const hasRole = (e: Element, role: Role): boolean => {
		const given = e.getAttribute('role');
		return given ? given.split(' ')[0] === role : ROLES[role] !== '' && e.matches(ROLES[role]);
	};
	// What an element adds to the name of the one it is in: its label, or its words.
	const words = (node: Node): string => {
		if (node instanceof Text) return node.data;
		if (!(node instanceof HTMLElement || node instanceof SVGElement)) return '';
		if (node.getAttribute('aria-hidden') === 'true') return '';
		const style = getComputedStyle(node);
		if (style.display === 'none' || style.visibility === 'hidden') return '';
		const label = node.getAttribute('aria-label');
		if (tidy(label)) return label ?? '';
		if (node instanceof HTMLImageElement) return node.alt;
		if (node instanceof SVGElement) return node.querySelector('title')?.textContent ?? '';
		const said = [...node.childNodes].map(words).join('');
		return style.display.startsWith('inline') && style.display === 'inline' ? said : ` ${said} `;
	};
	const FROM_WORDS = ['button', 'checkbox', 'heading', 'option', 'tab'];
	const nameOf = (e: Element, role: Role): string => {
		const by = tidy(
			(e.getAttribute('aria-labelledby') ?? '')
				.split(/\s+/)
				.map((id) => (id ? document.getElementById(id) : null))
				.map((other) => (other ? words(other) : ''))
				.join(' ')
		);
		if (by) return by;
		const label = tidy(e.getAttribute('aria-label'));
		if (label) return label;
		const labels = 'labels' in e ? [...((e as HTMLInputElement).labels ?? [])] : [];
		// A label around its own field is read without what the field holds.
		const labelled = tidy(
			labels
				.map((l) => [...l.childNodes].map((n) => (n.contains(e) ? '' : words(n))).join(''))
				.join(' ')
		);
		if (labelled) return labelled;
		if (e instanceof HTMLOptionElement) return tidy(e.label);
		const own = FROM_WORDS.includes(role) ? tidy([...e.childNodes].map(words).join('')) : '';
		return own || tidy(e.getAttribute('title')) || tidy(e.getAttribute('placeholder'));
	};
	const under = (roots: ParentNode[], css: string): Element[] => {
		const all = new Set(roots.flatMap((root) => [...root.querySelectorAll(css)]));
		return [...all].sort((a, b) =>
			a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1
		);
	};
	const find = (): Element[] => {
		let found: ParentNode[] = [document];
		for (const step of ask.steps) {
			if (step.by === 'nth') {
				const one = found[step.index];
				found = one ? [one] : [];
			} else if (step.by === 'css') {
				found = under(found, step.css);
			} else if (step.by === 'has') {
				found = found.filter((e) => fits(tidy(e.textContent), step.text));
			} else if (step.by === 'text') {
				const saying = under(found, 'body *').filter(
					(e) => !e.matches('script, style') && fits(tidy(e.textContent), step.text)
				);
				// The innermost elements that say it.
				found = saying.filter((e) => !saying.some((other) => other !== e && e.contains(other)));
			} else {
				const { role, name, level } = step;
				found = under(found, ROLES[role] ? `${ROLES[role]}, [role]` : '[role]').filter(
					(e) =>
						hasRole(e, role) &&
						(level === undefined || e.tagName === `H${level}`) &&
						(!name || fits(nameOf(e, role), name)) &&
						!hidden(e)
				);
			}
		}
		return found as Element[];
	};
	const kept = window as unknown as { __stage?: { next: number; done: Record<number, Answer> } };
	const later = (value: unknown): Answer => {
		if (!(value instanceof Promise)) return { value: value ?? null };
		const store = (kept.__stage ??= { next: 1, done: {} });
		const pending = store.next++;
		value.then(
			(v: unknown) => (store.done[pending] = { value: v ?? null }),
			(e: unknown) => (store.done[pending] = { error: String(e) })
		);
		return { pending };
	};

	if (ask.act === 'collect') {
		const id = Number(ask.value);
		const answer = kept.__stage?.done[id];
		if (!answer) return { pending: id };
		delete kept.__stage?.done[id];
		return answer;
	}
	if (ask.steps.length === 0) return later(run?.(document.documentElement));

	const found = find();
	if (ask.act === 'count') return { value: found.length };
	if (ask.act === 'visible' && found.length === 0) return { value: false };
	if (found.length === 0) return { wait: 'not found' };
	if (found.length > 1) return { error: `${found.length} elements found, not one` };
	const e = found[0] as HTMLElement;
	if (ask.act === 'visible') return { value: shown(e) };
	const off = e.matches(':disabled') || !!e.closest('[aria-disabled="true"]');
	if (ask.act === 'enabled') return { value: !off };
	if (ask.act === 'text') return { value: e.innerText };
	if (ask.act === 'attribute') return { value: e.getAttribute(ask.value ?? '') };
	if (ask.act === 'run') return later(run?.(e));

	if (!shown(e) && !(e instanceof HTMLInputElement && ask.act === 'check')) {
		return { wait: 'not shown' };
	}
	if (off) return { wait: 'disabled' };
	e.scrollIntoView({ block: 'nearest', inline: 'nearest' });
	if (ask.act === 'check') {
		if (!(e as HTMLInputElement).checked) e.click();
		return (e as HTMLInputElement).checked ? { value: null } : { wait: 'not checked' };
	}
	if (ask.act === 'click') {
		// As a hand would: not through what lies over it.
		const box = e.getBoundingClientRect();
		const x = box.left + box.width / 2;
		const y = box.top + box.height / 2;
		const at = document.elementFromPoint(x, y);
		if (!at || !(e.contains(at) || at.contains(e))) return { wait: 'covered' };
		const event = { bubbles: true, cancelable: true, composed: true, clientX: x, clientY: y };
		const pointer = { ...event, pointerId: 1, isPrimary: true, pointerType: 'mouse' };
		at.dispatchEvent(new PointerEvent('pointerdown', { ...pointer, buttons: 1 }));
		if (at.dispatchEvent(new MouseEvent('mousedown', { ...event, buttons: 1, detail: 1 }))) {
			(e.closest('button, input, select, textarea, a, [tabindex]') as HTMLElement | null)?.focus();
		}
		at.dispatchEvent(new PointerEvent('pointerup', pointer));
		at.dispatchEvent(new MouseEvent('mouseup', { ...event, detail: 1 }));
		at.dispatchEvent(new MouseEvent('click', { ...event, detail: 1 }));
		return { value: null };
	}
	const field = e as HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement;
	if (field instanceof HTMLSelectElement) {
		if (![...field.options].some((o) => o.value === ask.value)) return { wait: 'no such option' };
	} else {
		field.focus();
	}
	field.value = ask.value ?? '';
	field.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' }));
	field.dispatchEvent(new Event('change', { bubbles: true }));
	return { value: null };
}

/** Evaluates a script in a window and gives its value, which is plain JSON. */
export type Evaluate = (script: string) => Promise<unknown>;

const pause = (ms: number) => new Promise((done) => setTimeout(done, ms));

function wanted(text: string | RegExp, exact = false): Wanted {
	return typeof text === 'string'
		? { text, exact }
		: { source: text.source, flags: text.flags.replace(/[gy]/g, '') };
}

class StageLocator implements SceneLocator {
	constructor(
		private evaluateScript: Evaluate,
		private steps: Step[],
		private timeout: number
	) {}

	private and(...steps: Step[]): StageLocator {
		return new StageLocator(this.evaluateScript, [...this.steps, ...steps], this.timeout);
	}

	getByRole(role: Role, { name, exact, level }: Named = {}): SceneLocator {
		return this.and({
			by: 'role',
			role,
			level,
			name: name === undefined ? undefined : wanted(name, exact)
		});
	}
	getByText(text: string, { exact }: { exact?: boolean } = {}): SceneLocator {
		return this.and({ by: 'text', text: wanted(text, exact) });
	}
	locator(css: string): SceneLocator {
		return this.and({ by: 'css', css });
	}
	filter({ hasText }: { hasText: string | RegExp }): SceneLocator {
		return this.and({ by: 'has', text: wanted(hasText) });
	}
	first(): SceneLocator {
		return this.nth(0);
	}
	nth(index: number): SceneLocator {
		return this.and({ by: 'nth', index });
	}

	/** Asks until the page has an answer, or says what was waited for. */
	private async ask<T>(
		act: Ask['act'],
		{ value, run, timeout = this.timeout }: { value?: string; run?: string; timeout?: number } = {}
	): Promise<T> {
		const deadline = Date.now() + timeout;
		let ask: Ask = { steps: this.steps, act, value };
		for (;;) {
			const script = `(${inPage.toString()})(${JSON.stringify(ask)}, ${run ?? 'undefined'})`;
			// Whatever is thrown is brought back: the app's webview says nothing of it.
			const said = (await this.evaluateScript(
				`(() => { try { return ${script}; } catch (e) { return { error: String(e) }; } })()`
			)) as Answer;
			if (said.error !== undefined) throw new Error(`${said.error}: ${act} ${this.described()}`);
			if (said.pending !== undefined) {
				ask = { steps: [], act: 'collect', value: String(said.pending) };
			} else if (said.wait === undefined) {
				return said.value as T;
			}
			if (Date.now() > deadline) {
				throw new Error(
					`${said.wait ?? 'no answer'} after ${timeout / 1000} s: ${act} ${this.described()}`
				);
			}
			await pause(100);
		}
	}

	private described(): string {
		return this.steps.length === 0 ? 'the page' : JSON.stringify(this.steps);
	}

	click(options: { timeout?: number } = {}): Promise<void> {
		return this.ask('click', options);
	}
	check(): Promise<void> {
		return this.ask('check');
	}
	fill(value: string): Promise<void> {
		return this.ask('fill', { value });
	}
	async selectOption(value: string | null): Promise<void> {
		if (value === null) throw new Error(`no option to select in ${this.described()}`);
		await this.ask('select', { value });
	}
	count(): Promise<number> {
		return this.ask('count');
	}
	isVisible(): Promise<boolean> {
		return this.ask('visible');
	}
	isEnabled(): Promise<boolean> {
		return this.ask('enabled');
	}
	innerText(): Promise<string> {
		return this.ask('text');
	}
	getAttribute(name: string): Promise<string | null> {
		return this.ask('attribute', { value: name });
	}
	evaluate<R, A>(read: (element: HTMLElement, arg: A) => R, arg?: A): Promise<Awaited<R>> {
		const run = `(element) => (${read.toString()})(element, ${JSON.stringify(arg) ?? 'undefined'})`;
		return this.ask('run', { run });
	}
}

/** A window's page driven by evaluating scripts in it. */
export class StagePage implements ScenePage {
	private root: StageLocator;

	constructor(evaluateScript: Evaluate, timeout = 20_000) {
		this.root = new StageLocator(evaluateScript, [], timeout);
	}

	getByRole(role: Role, options?: Named): SceneLocator {
		return this.root.getByRole(role, options);
	}
	getByText(text: string, options?: { exact?: boolean }): SceneLocator {
		return this.root.getByText(text, options);
	}
	locator(css: string): SceneLocator {
		return this.root.locator(css);
	}
	evaluate<R>(read: () => R): Promise<Awaited<R>> {
		return this.root.evaluate(read as unknown as (element: HTMLElement) => R);
	}

	/** Nothing to move: no event of a pointer is sent but a click's own. */
	mouse = { move: () => Promise.resolve() };
}
