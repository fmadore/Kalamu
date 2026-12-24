/** `name`, or `name (2)`, `name (3)`… when another of `saved` than the one with `id` has it: how
 * the app keeps a new definition from taking another's place (`Folder::free_name_for`). */
export function freeName(saved: { id: string; name: string }[], id: string, name: string): string {
	const base = name.trim();
	const taken = (n: string) =>
		saved.some((s) => s.id !== id && s.name.toLowerCase() === n.toLowerCase());
	let free = base;
	for (let n = 2; taken(free); n++) free = `${base} (${n})`;
	return free;
}
