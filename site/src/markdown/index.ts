// What the site does to the Markdown under docs/, which stays plain enough for GitHub to show.

import { fileURLToPath } from 'node:url';
import {
	defineHastPlugin,
	defineMdastPlugin,
	type HastNode,
	type HastPluginInput,
	type MdastPluginInput
} from 'satteri';
import { resolve } from './links.ts';

type Element = Extract<HastNode, { type: 'element' }>;

const isBlank = (node: HastNode): boolean => node.type === 'text' && node.value.trim() === '';
const isElement = (node: HastNode | undefined, tag: string): node is Element =>
	node?.type === 'element' && node.tagName === tag;

export const mdastPlugins: MdastPluginInput[] = [
	// `## Des modèles {#des-modeles}`: an anchor of its own, kept through a change of wording.
	defineMdastPlugin({
		name: 'kalamu-heading-ids',
		heading(node, ctx) {
			const last = node.children.at(-1);
			if (last?.type !== 'text') return;
			const found = /\s*\{#([^}]+)\}\s*$/.exec(last.value);
			if (!found) return;
			ctx.setField(last, 'value', last.value.slice(0, found.index));
			ctx.setField(node, 'data', { hProperties: { id: found[1] } });
		}
	}),
	// The guide's first line sends a reader on GitHub to the other language; the site's header does.
	defineMdastPlugin({
		name: 'kalamu-language-line',
		paragraph(node, ctx) {
			const [link, ...rest] = node.children;
			if (rest.length > 0 || link?.type !== 'link') return;
			if (/^(Français|English)$/.test(ctx.textContent(node))) ctx.removeNode(node);
		}
	}),
	// `--setup` is not cut after its dashes at the end of a line.
	defineMdastPlugin({
		name: 'kalamu-options',
		inlineCode(node, ctx) {
			if (node.value.length > 24 || !node.value.includes('-')) return;
			ctx.setField(node, 'data', { hProperties: { className: ['whole'] } });
		}
	}),
	defineMdastPlugin({
		name: 'kalamu-links',
		link(node, ctx) {
			if (!ctx.fileURL) return;
			const url = resolve(node.url, fileURLToPath(ctx.fileURL));
			if (url !== node.url) ctx.setField(node, 'url', url);
		}
	})
];

/** A guide screenshot is 2,560 pixels wide; the text column shows it on 704. `widths` is Astro's
 * own, which it reads as a list. */
const SCREENSHOT: Record<string, unknown> = {
	widths: [704, 1056, 1408],
	sizes: '(min-width: 48rem) 44rem, 92vw',
	loading: 'lazy',
	decoding: 'async'
};

export const hastPlugins: HastPluginInput[] = [
	defineHastPlugin({
		name: 'kalamu-tables',
		element: {
			filter: ['table'],
			visit(node, ctx) {
				ctx.wrapNode(node, {
					type: 'element',
					tagName: 'div',
					properties: { className: ['table'] },
					children: []
				});
			}
		}
	}),
	// An image alone in its paragraph, or followed by a line in italics, is a figure and its caption.
	defineHastPlugin({
		name: 'kalamu-figures',
		element: {
			filter: ['p'],
			visit(node, ctx) {
				const [image, caption, ...rest] = node.children.filter((child) => !isBlank(child));
				if (!isElement(image, 'img') || rest.length > 0) return;
				if (caption && !isElement(caption, 'em')) return;
				const shown = { ...image, properties: { ...image.properties, ...SCREENSHOT } } as Element;
				const figure: Element = {
					type: 'element',
					tagName: 'figure',
					properties: {},
					children: [shown]
				};
				if (caption) {
					figure.children.push({
						type: 'element',
						tagName: 'figcaption',
						properties: {},
						children: caption.children
					});
				}
				ctx.replaceNode(node, figure);
			}
		}
	})
];
