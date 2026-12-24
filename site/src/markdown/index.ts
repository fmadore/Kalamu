import { defineHastPlugin, defineMdastPlugin } from 'satteri';

export const mdastPlugins = [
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
	})
];

export const hastPlugins = [
	defineHastPlugin({
		name: 'kalamu-tables',
		element: {
			filter: ['table'],
			visit(node, ctx) {
				ctx.replaceNode(node, {
					type: 'element',
					tagName: 'div',
					properties: { className: ['table'] },
					children: [node]
				});
			}
		}
	})
];
