// Every class a component's markup names is styled where it can reach it: in the component's own
// styles, or in `app.css`. A name nothing styles is a style left behind when a component was cut
// in two, or a class renamed on one side only (the dictionary's grey buttons), and nothing else
// says so: Svelte warns of a rule that no element matches, never of the reverse. What only a
// script looks for is a `data-` attribute (`data-row`, `data-remove`), not a class. And `app.css`
// keeps no class that nothing names, nor does a component say again what `app.css` says of the
// same selector: a copy no longer follows when the shared one changes.

import { readdirSync, readFileSync } from 'node:fs';
import { parse, parseCss } from 'svelte/compiler';
import { describe, expect, it } from 'vitest';

type Node = Record<string, unknown> & { type?: string };

const COMPONENTS = ['src/lib/components', 'src/routes'].flatMap((dir) =>
	readdirSync(dir)
		.filter((f) => f.endsWith('.svelte'))
		.map((f) => `${dir}/${f}`)
);

/** Calls `see` on `node` and on every node under it, unless `see` answers false. */
function walk(node: unknown, see: (n: Node) => boolean | void): void {
	if (Array.isArray(node)) for (const n of node) walk(n, see);
	else if (node && typeof node === 'object') {
		const n = node as Node;
		if (typeof n.type === 'string' && see(n) === false) return;
		for (const value of Object.values(n)) walk(value, see);
	}
}

/** The classes a style sheet's selectors name, those inside `:global(…)` and `:is(…)` included. */
function styled(sheet: unknown): Set<string> {
	const names = new Set<string>();
	walk(sheet, (n) => {
		if (n.type === 'ClassSelector') names.add(n.name as string);
	});
	return names;
}

/** The classes an attribute can give: whole names, and the starts of those an expression ends
 * (`tone-{tone}`). A name made whole by an expression (`{size}`) is left out. */
class Named {
	whole = new Set<string>();
	starts = new Set<string>();

	/** The words of a written part; the last one goes on where an expression follows it at once,
	 * and the first one ends another where an expression comes just before. */
	words(text: string, follows: boolean, comesAfter: boolean): void {
		const words = text.split(/\s+/);
		if (comesAfter) words.shift();
		if (follows) {
			const start = words.pop();
			if (start) this.starts.add(start);
		}
		for (const w of words) if (w) this.whole.add(w);
	}

	/** The parts of an attribute or a template, written and computed in turn. */
	parts(parts: { text?: string; expression?: unknown }[]): void {
		parts.forEach((part, i) => {
			if (part.text === undefined) this.expression(part.expression);
			else
				this.words(
					part.text,
					parts[i + 1]?.text === undefined && i + 1 < parts.length,
					parts[i - 1]?.text === undefined && i > 0
				);
		});
	}

	/** The names an expression can give: strings, on either side of a condition, in a list, or as
	 * the keys of an object (`{ current: open }`). What it computes otherwise is left out. */
	expression(e: unknown): void {
		const n = e as Node;
		if (n.type === 'Literal' && typeof n.value === 'string') this.words(n.value, false, false);
		else if (n.type === 'ConditionalExpression') {
			this.expression(n.consequent);
			this.expression(n.alternate);
		} else if (n.type === 'LogicalExpression') {
			this.expression(n.left);
			this.expression(n.right);
		} else if (n.type === 'ArrayExpression')
			for (const item of n.elements as unknown[]) this.expression(item);
		else if (n.type === 'ObjectExpression')
			for (const p of n.properties as Node[]) {
				const key = p.key as Node | undefined;
				if (p.computed || !key) continue;
				if (key.type === 'Identifier') this.whole.add(key.name as string);
				else this.expression(key);
			}
		else if (n.type === 'TemplateLiteral') {
			const written = n.quasis as { value: { cooked: string } }[];
			const computed = n.expressions as unknown[];
			this.parts(
				written.flatMap((q, i) =>
					i < computed.length
						? [{ text: q.value.cooked }, { expression: computed[i] }]
						: [{ text: q.value.cooked }]
				)
			);
		}
	}
}

/** The classes a component's markup names. */
function named(fragment: unknown): Named {
	const all = new Named();
	walk(fragment, (n) => {
		if (n.type === 'ClassDirective') all.whole.add(n.name as string);
		if (n.type !== 'Attribute' || n.name !== 'class' || n.value === true) return;
		const value = (Array.isArray(n.value) ? n.value : [n.value]) as Node[];
		all.parts(
			value.map((v) =>
				v.type === 'Text' ? { text: v.data as string } : { expression: v.expression }
			)
		);
	});
	return all;
}

/** A rule's selectors, and its declarations as `property: value`. */
interface Rule {
	selectors: string[];
	says: string[];
}

/** The rules of a style sheet that hold whatever the window: those inside `@media` are left out. */
function rules(source: string, sheet: unknown): Rule[] {
	const written = (n: Node) =>
		source.slice(n.start as number, n.end as number).replace(/\s+/g, ' ');
	return (((sheet as Node | null)?.children ?? []) as Node[])
		.filter((n) => n.type === 'Rule')
		.map((n) => ({
			selectors: ((n.prelude as Node).children as Node[]).map(written),
			says: ((n.block as Node).children as Node[])
				.filter((d) => d.type === 'Declaration')
				.map((d) => `${d.property}: ${(d.value as string).replace(/\s+/g, ' ')}`)
		}));
}

const appCss = readFileSync('src/app.css', 'utf8');
const appSheet = parseCss(appCss);
const shared = styled(appSheet);
const parsed = COMPONENTS.map((file) => {
	const source = readFileSync(file, 'utf8');
	const root = parse(source, { modern: true });
	return {
		file,
		own: styled(root.css),
		names: named(root.fragment),
		rules: rules(source, root.css)
	};
});

describe('the classes the components name', () => {
	it('are styled by the component or by app.css', () => {
		const lost = parsed.flatMap(({ file, own, names }) => {
			const known = [...own, ...shared];
			return [
				...[...names.whole].filter((c) => !own.has(c) && !shared.has(c)),
				...[...names.starts].filter((s) => !known.some((c) => c.startsWith(s)))
			].map((c) => `${file}: .${c}`);
		});
		expect(lost).toEqual([]);
	});

	it('are found however they are written', () => {
		const { fragment } = parse(
			`<p class="a b-{x} {y}c d"></p>
			<p class={['e', { f: x, 'g h': y }, x && 'i', x ? 'j' : \`k-\${y} l\`]} class:m={x}></p>`,
			{ modern: true }
		);
		const found = named(fragment);
		expect([...found.whole].sort()).toEqual(['a', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'l', 'm']);
		expect([...found.starts].sort()).toEqual(['b-', 'k-']);
	});
});

describe('app.css', () => {
	it('styles no class that nothing names', () => {
		const used = new Set(parsed.flatMap(({ names }) => [...names.whole]));
		/** Set by a script on the page while a pane's edge is dragged. */
		const byScript = ['resizing'];
		expect([...shared].filter((c) => !used.has(c) && !byScript.includes(c))).toEqual([]);
	});

	it('is not said again by a component, of the same selector', () => {
		/** What each selector is left with: the last value of each property. */
		const said = new Map<string, Map<string, string>>();
		for (const { selectors, says } of rules(appCss, appSheet))
			for (const selector of selectors) {
				const all = said.get(selector) ?? new Map<string, string>();
				for (const one of says) all.set(one.slice(0, one.indexOf(':')), one);
				said.set(selector, all);
			}
		const again = parsed.flatMap(({ file, rules }) =>
			rules.flatMap(({ selectors, says }) =>
				says
					.filter((one) =>
						selectors.every((s) => said.get(s)?.get(one.slice(0, one.indexOf(':'))) === one)
					)
					.map((one) => `${file}: ${selectors.join(', ')} { ${one} }`)
			)
		);
		expect(again).toEqual([]);
	});

	it('is what makes a list plain, never the component it is in', () => {
		const plain = parsed.flatMap(({ file, rules }) =>
			rules
				.filter(({ says }) => says.includes('list-style: none'))
				.map(({ selectors }) => `${file}: ${selectors.join(', ')}`)
		);
		expect(plain).toEqual([]);
	});
});
