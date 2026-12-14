// The bridge's commands for the data folder and the job database kept safe (Settings › Storage):
// the answers no job uses, the database's copies and their second place, and moving the folder.
// Spread into `api` in `tauri.ts`, which callers import.

import type { BringIn } from './bindings/BringIn.js';
import type { DatabaseCopies } from './bindings/DatabaseCopies.js';
import type { MoveCheck } from './bindings/MoveCheck.js';
import type { PrunedResults } from './bindings/PrunedResults.js';
import type { SecondPlaceCheck } from './bindings/SecondPlaceCheck.js';
import type { ShownFolder } from './bindings/ShownFolder.js';
import type { StorageReport } from './bindings/StorageReport.js';
import type { UnusedResults } from './bindings/UnusedResults.js';
import { invoke } from './tauriCore.js';

export const storageApi = {
	/** Deletes the answers no job refers to any more; refused while a job runs. */
	clearUnusedResults: () => invoke<PrunedResults>('clear_unused_results'),
	unusedResults: () => invoke<UnusedResults>('unused_results'),
	/** The copies of the job database, where they are kept, and what this launch did to it. */
	databaseCopies: () => invoke<DatabaseCopies>('database_copies'),
	/** Opens a copy in place of the job database: Kalamu restarts, the database set aside. */
	openDatabaseCopy: (name: string) => invoke<void>('open_database_copy', { name }),
	/** `folder` checked as a second place for the copies: who syncs it, or why it is refused. */
	checkSecondPlace: (folder: string) => invoke<SecondPlaceCheck>('check_second_place', { folder }),
	/** Keeps a copy in `folder` from now, the newest sent at once; `null` for no longer. */
	setSecondPlace: (folder: string | null) => invoke<DatabaseCopies>('set_second_place', { folder }),
	/** Brings a copy from another folder into the copies folder, checked before it is listed. */
	bringInDatabaseCopy: (path: string) => invoke<BringIn>('bring_in_database_copy', { path }),
	/** The data folder, what each part takes, and where a move stands (measured off the window's
	 * thread). */
	storageReport: () => invoke<StorageReport>('storage_report'),
	/** Opens a folder of Kalamu's itself in File Explorer or the Finder. */
	showFolder: (which: ShownFolder) => invoke<void>('show_folder', { which }),
	/** Removes the copies of recordings converted for listening; the bytes freed. */
	clearListeningCopies: () => invoke<number>('clear_listening_copies'),
	/** What moving the data folder into `folder` would copy, or why it is refused. */
	checkDataMove: (folder: string) => invoke<MoveCheck>('check_data_move', { folder }),
	/** Starts the copy of a move; its progress arrives as `storage-move`. */
	moveDataFolder: (folder: string) => invoke<void>('move_data_folder', { folder }),
	/** Stops the copy under way, or forgets a move waiting for the restart. */
	cancelDataMove: () => invoke<void>('cancel_data_move'),
	/** Restarts Kalamu to finish a move whose copy waits; refused while a job runs. */
	restartToMove: () => invoke<void>('restart_to_move')
};
