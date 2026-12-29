// File paths as the app hands them over, written with either system's separator.

import lists from './coreLists.json';

/** A path's folders and file name, without empty parts. */
export function pathParts(path: string): string[] {
	return path.split(/[\\/]/).filter(Boolean);
}

/** The last part of a path: a file's name, or a folder's; empty for an empty path. */
export function baseName(path: string): string {
	return pathParts(path).pop() ?? '';
}

/** A file's name without its extension, `chapitre-2` for `chapitre-2.odt`. */
export function withoutExtension(name: string): string {
	return name.replace(/\.[^.]+$/, '');
}

/** A name offered for a file to save, made of a project's name, a document's title, a prompt's:
 * one name, never a path to somewhere else, without what Windows or macOS refuse in one. */
export function offeredName(name: string): string {
	const refused = (c: string) => lists.refused_in_file_names.includes(c) || /\p{Cc}/u.test(c);
	const kept = Array.from(name, (c) => (refused(c) ? ' ' : c))
		.join('')
		.replace(/\s+/g, ' ')
		.trim()
		.replace(/[\s.]+$/, '');
	return kept || 'Kalamu';
}
