<script lang="ts">
	import { indentLess, indentMore, redo, undo } from '@codemirror/commands';
	import { openSearchPanel } from '@codemirror/search';
	import type { EditorView } from '@codemirror/view';
	import IconArrowClockwise from '~icons/ph/arrow-clockwise';
	import IconArrowCounterClockwise from '~icons/ph/arrow-counter-clockwise';
	import IconCaretDown from '~icons/ph/caret-down';
	import IconCode from '~icons/ph/code';
	import IconCodeBlock from '~icons/ph/code-block';
	import IconFunction from '~icons/ph/function';
	import IconImage from '~icons/ph/image';
	import IconImages from '~icons/ph/images';
	import IconLink from '~icons/ph/link-simple';
	import IconListBullets from '~icons/ph/list-bullets';
	import IconListChecks from '~icons/ph/list-checks';
	import IconListNumbers from '~icons/ph/list-numbers';
	import IconMagnifyingGlass from '~icons/ph/magnifying-glass';
	import IconMathOperations from '~icons/ph/math-operations';
	import IconMinus from '~icons/ph/minus';
	import IconPlus from '~icons/ph/plus';
	import IconQuotes from '~icons/ph/quotes';
	import IconSigma from '~icons/ph/sigma';
	import IconTable from '~icons/ph/table';
	import IconTextB from '~icons/ph/text-b';
	import IconTextIndent from '~icons/ph/text-indent';
	import IconTextItalic from '~icons/ph/text-italic';
	import IconTextOutdent from '~icons/ph/text-outdent';
	import IconTextStrikethrough from '~icons/ph/text-strikethrough';
	import IconDivider from '~icons/ph/line-segment';
	import type { IconComponent, MenuEntry } from '$lib/files/menu';
	import {
		activeFormats,
		blockTypeAt,
		insertCodeBlock,
		insertDisplayMath,
		insertHorizontalRule,
		insertImage,
		insertLink,
		insertSnippet,
		insertTable,
		setBlockType,
		toggleInlineMath,
		toggleList,
		toggleWrap,
		type BlockType,
		type Format,
		type MarkdownCommand
	} from '$lib/files/markdown-commands';
	import { nextZoom, ZOOM_STEPS } from '$lib/files/editor-zoom';
	import ContextMenu from '$lib/components/ui/ContextMenu.svelte';

	type Props = {
		view: EditorView | null;
		revision: number;
		zoom: number;
		wordCount: number;
		oninsertdriveimage?: () => void;
	};

	type ToolButton = {
		label: string;
		shortcut?: string;
		icon: IconComponent;
		command: MarkdownCommand;
		format?: Format;
	};

	let { view, revision, zoom = $bindable(), wordCount, oninsertdriveimage }: Props = $props();

	const TABLE_MAX_ROWS = 8;
	const TABLE_MAX_COLUMNS = 8;

	const BLOCK_TYPES: { value: BlockType; label: string }[] = [
		{ value: 'paragraph', label: 'Normal text' },
		{ value: 'h1', label: 'Heading 1' },
		{ value: 'h2', label: 'Heading 2' },
		{ value: 'h3', label: 'Heading 3' },
		{ value: 'h4', label: 'Heading 4' },
		{ value: 'h5', label: 'Heading 5' },
		{ value: 'h6', label: 'Heading 6' },
		{ value: 'code', label: 'Code block' }
	];

	const FORMULAS: { label: string; snippet: string; cursor: number; select?: number }[] = [
		{ label: 'Fraction', snippet: '\\frac{a}{b}', cursor: 6, select: 1 },
		{ label: 'Square root', snippet: '\\sqrt{x}', cursor: 6, select: 1 },
		{ label: 'Power', snippet: 'x^{n}', cursor: 3, select: 1 },
		{ label: 'Subscript', snippet: 'x_{i}', cursor: 3, select: 1 },
		{ label: 'Sum', snippet: '\\sum_{i=1}^{n}', cursor: 6, select: 3 },
		{ label: 'Integral', snippet: '\\int_{a}^{b} f(x)\\,dx', cursor: 6, select: 1 },
		{ label: 'Limit', snippet: '\\lim_{x \\to \\infty}', cursor: 6, select: 1 },
		{ label: 'Matrix', snippet: '\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}', cursor: 16, select: 1 },
		{ label: 'Greek letters', snippet: '\\alpha \\beta \\gamma \\theta \\pi', cursor: 0 }
	];

	const inlineTools: ToolButton[] = [
		{ label: 'Bold', shortcut: 'Ctrl+B', icon: IconTextB, command: toggleWrap('**'), format: 'bold' },
		{ label: 'Italic', shortcut: 'Ctrl+I', icon: IconTextItalic, command: toggleWrap('_'), format: 'italic' },
		{ label: 'Strikethrough', shortcut: 'Ctrl+Shift+X', icon: IconTextStrikethrough, command: toggleWrap('~~'), format: 'strike' },
		{ label: 'Inline code', shortcut: 'Ctrl+E', icon: IconCode, command: toggleWrap('`'), format: 'code' },
		{ label: 'Quote', icon: IconQuotes, command: toggleList('quote'), format: 'quote' }
	];

	const listTools: ToolButton[] = [
		{ label: 'Bulleted list', shortcut: 'Ctrl+Shift+8', icon: IconListBullets, command: toggleList('bullet'), format: 'bullet' },
		{ label: 'Numbered list', shortcut: 'Ctrl+Shift+7', icon: IconListNumbers, command: toggleList('ordered'), format: 'ordered' },
		{ label: 'Task list', shortcut: 'Ctrl+Shift+9', icon: IconListChecks, command: toggleList('task'), format: 'task' },
		{ label: 'Decrease indent', icon: IconTextOutdent, command: indentLess },
		{ label: 'Increase indent', icon: IconTextIndent, command: indentMore }
	];

	const insertTools: ToolButton[] = [
		{ label: 'Link', shortcut: 'Ctrl+K', icon: IconLink, command: insertLink, format: 'link' },
		{ label: 'Image', icon: IconImage, command: insertImage },
		{ label: 'Code block', icon: IconCodeBlock, command: insertCodeBlock },
		{ label: 'Divider', icon: IconDivider, command: insertHorizontalRule }
	];

	let formulaMenu = $state<{ x: number; y: number } | null>(null);
	let tableAnchor = $state<{ x: number; y: number } | null>(null);
	let tableRows = $state(2);
	let tableColumns = $state(2);

	const cursorState = $derived.by(() => {
		void revision;
		if (!view) return { block: 'paragraph' as BlockType, formats: new Set<Format>() };
		return { block: blockTypeAt(view.state), formats: activeFormats(view.state) };
	});

	const formulaEntries = $derived<MenuEntry[]>(
		FORMULAS.map((formula) => ({
			label: formula.label,
			icon: IconFunction,
			onselect: () => {
				formulaMenu = null;
				run(insertSnippet(formula.snippet, formula.cursor, formula.select ?? 0));
			}
		}))
	);

	function run(command: MarkdownCommand) {
		if (view) command(view);
	}

	function runEditorCommand(command: (target: EditorView) => boolean) {
		if (!view) return;
		command(view);
		view.focus();
	}

	function changeBlockType(event: Event) {
		run(setBlockType((event.currentTarget as HTMLSelectElement).value as BlockType));
	}

	function openBelow(event: MouseEvent): { x: number; y: number } {
		const bounds = (event.currentTarget as HTMLElement).getBoundingClientRect();
		return { x: bounds.left, y: bounds.bottom + 4 };
	}

	function chooseTable(rows: number, columns: number) {
		tableAnchor = null;
		run(insertTable(rows, columns));
	}

	function stepZoom(direction: 1 | -1) {
		zoom = nextZoom(zoom, direction);
		requestAnimationFrame(() => view?.requestMeasure());
	}

	function buttonClass(isActive = false): string {
		return `flex size-7 shrink-0 items-center justify-center rounded-sm ${isActive ? 'bg-accent-soft text-accent' : 'text-ink-muted hover:bg-subtle hover:text-ink'}`;
	}

	const SEPARATOR_CLASS = 'mx-1 h-5 w-px shrink-0 bg-line';
</script>

{#snippet toolGroup(tools: ToolButton[])}
	{#each tools as tool (tool.label)}
		{@const isActive = tool.format ? cursorState.formats.has(tool.format) : false}
		<button
			type="button"
			class={buttonClass(isActive)}
			aria-label={tool.label}
			aria-pressed={tool.format ? isActive : undefined}
			title={tool.shortcut ? `${tool.label} (${tool.shortcut})` : tool.label}
			onclick={() => run(tool.command)}
		>
			<tool.icon class="size-4" />
		</button>
	{/each}
{/snippet}

<div class="flex items-center gap-0.5 overflow-x-auto px-3 py-1 sm:px-4" role="toolbar" aria-label="Formatting">
	<button type="button" class={buttonClass()} aria-label="Undo" title="Undo (Ctrl+Z)" onclick={() => runEditorCommand(undo)}>
		<IconArrowCounterClockwise class="size-4" />
	</button>
	<button type="button" class={buttonClass()} aria-label="Redo" title="Redo (Ctrl+Shift+Z)" onclick={() => runEditorCommand(redo)}>
		<IconArrowClockwise class="size-4" />
	</button>
	<span class={SEPARATOR_CLASS}></span>

	<select
		class="h-7 w-32 shrink-0 rounded-sm border border-line bg-surface px-1.5 text-[12px] text-ink focus:border-accent focus:outline-none"
		aria-label="Text style"
		value={cursorState.block}
		onchange={changeBlockType}
	>
		{#each BLOCK_TYPES as type (type.value)}
			<option value={type.value}>{type.label}</option>
		{/each}
	</select>
	<span class={SEPARATOR_CLASS}></span>

	{@render toolGroup(inlineTools)}
	<span class={SEPARATOR_CLASS}></span>

	<button type="button" class={buttonClass()} aria-label="Inline math" title="Inline math ($x$)" onclick={() => run(toggleInlineMath)}>
		<IconSigma class="size-4" />
	</button>
	<button type="button" class={buttonClass()} aria-label="Math block" title="Math block ($$)" onclick={() => run(insertDisplayMath)}>
		<IconMathOperations class="size-4" />
	</button>
	<button
		type="button"
		class="{buttonClass(formulaMenu !== null)} w-9! gap-0.5"
		aria-label="Insert formula"
		aria-haspopup="menu"
		title="Insert formula"
		onclick={(event) => (formulaMenu = formulaMenu ? null : openBelow(event))}
	>
		<IconFunction class="size-4" />
		<IconCaretDown class="size-2.5" />
	</button>
	<span class={SEPARATOR_CLASS}></span>

	{@render toolGroup(listTools)}
	<span class={SEPARATOR_CLASS}></span>

	{@render toolGroup(insertTools)}
	{#if oninsertdriveimage}
		<button
			type="button"
			class={buttonClass()}
			aria-label="Image from ZuluDrive"
			title="Image from ZuluDrive"
			onclick={oninsertdriveimage}
		>
			<IconImages class="size-4" />
		</button>
	{/if}
	<button
		type="button"
		class="{buttonClass(tableAnchor !== null)} w-9! gap-0.5"
		aria-label="Insert table"
		aria-haspopup="dialog"
		title="Insert table"
		onclick={(event) => (tableAnchor = tableAnchor ? null : openBelow(event))}
	>
		<IconTable class="size-4" />
		<IconCaretDown class="size-2.5" />
	</button>
	<span class={SEPARATOR_CLASS}></span>

	<button
		type="button"
		class={buttonClass()}
		aria-label="Find and replace"
		title="Find and replace (Ctrl+F)"
		onclick={() => runEditorCommand(openSearchPanel)}
	>
		<IconMagnifyingGlass class="size-4" />
	</button>

	<div class="ml-auto flex shrink-0 items-center gap-0.5 pl-2">
		<span class="mr-2 hidden font-mono text-[11px] text-ink-faint tabular-nums sm:inline">{wordCount.toLocaleString()} words</span>
		<button type="button" class={buttonClass()} aria-label="Zoom out" title="Zoom out" disabled={zoom <= ZOOM_STEPS[0]} onclick={() => stepZoom(-1)}>
			<IconMinus class="size-3.5" />
		</button>
		<button
			type="button"
			class="h-7 w-12 rounded-sm font-mono text-[11px] text-ink-muted tabular-nums hover:bg-subtle hover:text-ink"
			title="Reset zoom"
			onclick={() => {
				zoom = 1;
				requestAnimationFrame(() => view?.requestMeasure());
			}}
		>
			{Math.round(zoom * 100)}%
		</button>
		<button
			type="button"
			class={buttonClass()}
			aria-label="Zoom in"
			title="Zoom in"
			disabled={zoom >= ZOOM_STEPS[ZOOM_STEPS.length - 1]}
			onclick={() => stepZoom(1)}
		>
			<IconPlus class="size-3.5" />
		</button>
	</div>
</div>

{#if formulaMenu}
	<ContextMenu x={formulaMenu.x} y={formulaMenu.y} entries={formulaEntries} onclose={() => (formulaMenu = null)} />
{/if}

{#if tableAnchor}
	<button type="button" class="fixed inset-0 z-40 cursor-default" aria-label="Close table picker" onclick={() => (tableAnchor = null)}></button>
	<div
		class="fixed z-50 rounded-md border border-line bg-surface p-2 shadow-lg"
		style="left: {tableAnchor.x}px; top: {tableAnchor.y}px"
		role="dialog"
		aria-label="Table size"
	>
		<div class="grid gap-0.5" style="grid-template-columns: repeat({TABLE_MAX_COLUMNS}, 1fr)">
			{#each { length: TABLE_MAX_ROWS } as _, row (row)}
				{#each { length: TABLE_MAX_COLUMNS } as _, column (column)}
					<button
						type="button"
						class="size-4 rounded-xs border {row < tableRows && column < tableColumns
							? 'border-accent bg-accent-soft'
							: 'border-line bg-canvas'}"
						aria-label="{row + 1} by {column + 1} table"
						onmouseenter={() => {
							tableRows = row + 1;
							tableColumns = column + 1;
						}}
						onfocus={() => {
							tableRows = row + 1;
							tableColumns = column + 1;
						}}
						onclick={() => chooseTable(row + 1, column + 1)}
					></button>
				{/each}
			{/each}
		</div>
		<p class="mt-1.5 text-center font-mono text-[11px] text-ink-muted">{tableRows} rows by {tableColumns} columns</p>
	</div>
{/if}
