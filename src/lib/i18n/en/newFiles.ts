// The English interface: what is new in the folders a project's documents came from. Assembled
// with the other parts in `index.ts`.

const files = (n: number) => (n === 1 ? '1 file' : `${n} files`);
const fresh = (n: number) => (n === 1 ? '1 new file' : `${n} new files`);

export const newFiles = {
	/** On the project's page: how many files came into each of its folders. */
	notice: (folders: { name: string; files: number }[]) => {
		const [first, second] = folders;
		if (!first) return '';
		if (!second) return `${fresh(first.files)} in “${first.name}”.`;
		if (folders.length === 2)
			return `${fresh(first.files)} in “${first.name}” and ${second.files} in “${second.name}”.`;
		return `${fresh(folders.reduce((n, f) => n + f.files, 0))} in ${folders.length} folders.`;
	},
	open: 'Add what is new…',
	openHint: 'The files that came into the folders this project’s documents were added from.',
	title: 'What is new in this project’s folders',
	lede: 'Kalamu looks in the folders this project’s documents came from, for files it can read and the project does not hold. A file renamed or moved is known by its content and is not listed again. Nothing is added until you choose to.',
	looking: (n: number) => (n === 1 ? 'Looking… 1 file looked at' : `Looking… ${n} files looked at`),
	stop: 'Stop',
	stopped: 'You stopped the look: here is what it found until then.',
	noFolder:
		'Kalamu looks in no folder for this project yet. Choose one: the files in it that the project does not hold are listed, and Kalamu looks there again each time you open the project.',
	new: fresh,
	nothing: 'Nothing new',
	withSubFolders: 'with its sub-folders',
	file: 'File',
	changed: 'Modified',
	tick: (name: string) => `Add “${name}”`,
	tickAll: (folder: string) => `Add every new file in “${folder}”`,
	tickAllLeftOut: (folder: string) => `Add every file left out in “${folder}”`,
	leftOut: (n: number) => `${files(n)} left out`,
	showLeftOut: 'Show the files left out',
	noneLeftOut: 'No file was left out.',
	away: 'Kalamu cannot look in this folder: it is not there (a disk unplugged, a folder moved or renamed), or it may not be read.',
	choose: 'Choose where it is…',
	cutShort:
		'This folder holds too many files, or folders too deep, to look through at once: some were not looked at.',
	stopLooking: 'Stop looking here',
	stopLookingIn: (folder: string) => `Stop looking in “${folder}”`,
	notLookedIn: 'Folders not looked in',
	youStopped: 'You asked Kalamu not to look here.',
	mostlyOthers: 'Most of the files in it are not this project’s.',
	look: 'Look here',
	lookIn: (folder: string) => `Look in “${folder}”`,
	another: 'Look in another folder…',
	joins: (collection: string) => `The files are added to the collection “${collection}”.`,
	willLeave: (n: number) =>
		n === 1
			? 'The file you unticked stays where it is, and is no longer said to be new.'
			: `The ${n} files you unticked stay where they are, and are no longer said to be new.`,
	then: 'Once they are added',
	stay: 'Stay on this page',
	/** Opens New job on the files `job` can read, `some` of the `all` added, set up as it was. */
	read: (some: number, all: number, job: string) =>
		`Open New job with ${
			some < all ? (some === 1 ? '1 of them' : `${some} of them`) : all === 1 ? 'it' : 'them'
		}, set up as “${job}” was`,
	add: (n: number) => (n === 1 ? 'Add 1 file' : `Add ${n} files`),
	leave: (n: number) => (n === 1 ? 'Leave 1 file out' : `Leave ${n} files out`),
	left: (n: number) => (n === 1 ? '1 file left out.' : `${n} files left out.`),
	unread: (n: number) =>
		n === 1
			? '1 file could not be read: it stays among the new files.'
			: `${n} files could not be read: they stay among the new files.`,
	close: 'Close'
};
