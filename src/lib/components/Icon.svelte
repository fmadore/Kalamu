<script lang="ts">
	// The interface's icons: Lucide, at one rendered stroke weight whatever the size. Each is
	// decorative; the control that holds it carries the accessible name. A new icon is one import
	// and one entry below.
	import Archive from '@lucide/svelte/icons/archive';
	import ArchiveRestore from '@lucide/svelte/icons/archive-restore';
	import ArrowDown from '@lucide/svelte/icons/arrow-down';
	import ArrowLeft from '@lucide/svelte/icons/arrow-left';
	import ArrowUp from '@lucide/svelte/icons/arrow-up';
	import BookBookmark from '@lucide/svelte/icons/book-bookmark';
	import BookOpen from '@lucide/svelte/icons/book-open';
	import Captions from '@lucide/svelte/icons/captions';
	import ChartColumn from '@lucide/svelte/icons/chart-column';
	import Check from '@lucide/svelte/icons/check';
	import ChevronDown from '@lucide/svelte/icons/chevron-down';
	import ChevronLeft from '@lucide/svelte/icons/chevron-left';
	import ChevronRight from '@lucide/svelte/icons/chevron-right';
	import CircleQuestionMark from '@lucide/svelte/icons/circle-question-mark';
	import Cloud from '@lucide/svelte/icons/cloud';
	import Columns2 from '@lucide/svelte/icons/columns-2';
	import Copy from '@lucide/svelte/icons/copy';
	import Crop from '@lucide/svelte/icons/crop';
	import Download from '@lucide/svelte/icons/download';
	import Ellipsis from '@lucide/svelte/icons/ellipsis';
	import FilePlus from '@lucide/svelte/icons/file-plus';
	import FileSearch from '@lucide/svelte/icons/file-search';
	import FileText from '@lucide/svelte/icons/file-text';
	import Flag from '@lucide/svelte/icons/flag';
	import Folder from '@lucide/svelte/icons/folder';
	import FolderOpen from '@lucide/svelte/icons/folder-open';
	import GripVertical from '@lucide/svelte/icons/grip-vertical';
	import Languages from '@lucide/svelte/icons/languages';
	import Laptop from '@lucide/svelte/icons/laptop';
	import Library from '@lucide/svelte/icons/library';
	import List from '@lucide/svelte/icons/list';
	import ListChecks from '@lucide/svelte/icons/list-checks';
	import ListTree from '@lucide/svelte/icons/list-tree';
	import ChartScatter from '@lucide/svelte/icons/chart-scatter';
	import Link from '@lucide/svelte/icons/link';
	import Lock from '@lucide/svelte/icons/lock';
	import Merge from '@lucide/svelte/icons/merge';
	import Mic from '@lucide/svelte/icons/mic';
	import PanelLeftClose from '@lucide/svelte/icons/panel-left-close';
	import PanelLeftOpen from '@lucide/svelte/icons/panel-left-open';
	import Pause from '@lucide/svelte/icons/pause';
	import Pencil from '@lucide/svelte/icons/pencil';
	import Play from '@lucide/svelte/icons/play';
	import Plus from '@lucide/svelte/icons/plus';
	import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
	import RotateCcwSquare from '@lucide/svelte/icons/rotate-ccw-square';
	import RotateCwSquare from '@lucide/svelte/icons/rotate-cw-square';
	import Scale from '@lucide/svelte/icons/scale';
	import ScanText from '@lucide/svelte/icons/scan-text';
	import ScrollText from '@lucide/svelte/icons/scroll-text';
	import Search from '@lucide/svelte/icons/search';
	import Settings from '@lucide/svelte/icons/settings';
	import SpellCheck from '@lucide/svelte/icons/spell-check';
	import Star from '@lucide/svelte/icons/star';
	import Table2 from '@lucide/svelte/icons/table-2';
	import Tag from '@lucide/svelte/icons/tag';
	import TextSearch from '@lucide/svelte/icons/text-search';
	import Unlink from '@lucide/svelte/icons/unlink';
	import Video from '@lucide/svelte/icons/video';
	import WorkflowIcon from '@lucide/svelte/icons/workflow';
	import X from '@lucide/svelte/icons/x';
	import ZoomIn from '@lucide/svelte/icons/zoom-in';
	import ZoomOut from '@lucide/svelte/icons/zoom-out';

	const ICONS = {
		archive: Archive,
		restore: ArchiveRestore,
		project: Library,
		collection: Folder,
		'add-file': FilePlus,
		merge: Merge,
		unlink: Unlink,
		back: ArrowLeft,
		down: ArrowDown,
		up: ArrowUp,
		check: Check,
		previous: ChevronLeft,
		chevron: ChevronRight,
		expand: ChevronDown,
		cloud: Cloud,
		glossary: BookOpen,
		help: CircleQuestionMark,
		edit: Pencil,
		folder: FolderOpen,
		file: FileText,
		flag: Flag,
		grip: GripVertical,
		laptop: Laptop,
		link: Link,
		lock: Lock,
		list: List,
		map: ChartScatter,
		timeline: ChartColumn,
		more: Ellipsis,
		prompts: ScrollText,
		settings: Settings,
		close: X,
		compare: Columns2,
		table: Table2,
		scale: Scale,
		copy: Copy,
		crop: Crop,
		download: Download,
		'sidebar-close': PanelLeftClose,
		'sidebar-open': PanelLeftOpen,
		pause: Pause,
		play: Play,
		plus: Plus,
		replay: RotateCcw,
		search: Search,
		elsewhere: FileSearch,
		'turn-left': RotateCcwSquare,
		'turn-right': RotateCwSquare,
		star: Star,
		tag: Tag,
		text_extraction: FileText,
		audio_transcription: Mic,
		youtube: Video,
		analysis: TextSearch,
		contents: ListTree,
		references: BookBookmark,
		text_correction: SpellCheck,
		translation: Languages,
		quick_decision: ListChecks,
		imported: Captions,
		imported_ocr: ScanText,
		workflow: WorkflowIcon,
		'zoom-in': ZoomIn,
		'zoom-out': ZoomOut
	};
	/** Shapes read as solid marks rather than outlines. */
	const SOLID = new Set<keyof typeof ICONS>(['play', 'pause']);

	let {
		name,
		size = 16,
		filled = false
	}: { name: keyof typeof ICONS; size?: number; filled?: boolean } = $props();
	const Glyph = $derived(ICONS[name]);
</script>

<Glyph
	{size}
	strokeWidth={1.5}
	absoluteStrokeWidth
	fill={filled || SOLID.has(name) ? 'currentColor' : 'none'}
	aria-hidden="true"
	class="icon"
/>

<style>
	/* The glyph only: `.btn.icon` names an icon-only button, which must stay a centring flex box. */
	:global(svg.icon) {
		display: block;
		flex: none;
	}
</style>
