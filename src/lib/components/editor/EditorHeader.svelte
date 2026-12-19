<script lang="ts">
	import IconArrowLeft from '~icons/ph/arrow-left';
	import IconChat from '~icons/ph/chat-circle-text';
	import IconChatPlus from '~icons/ph/chat-centered-dots';
	import IconShare from '~icons/ph/share-network';
	import type { NodeView } from '$lib/api/nodes';
	import type { EditorMenu } from '$lib/files/editor-menus';
	import type { EditorLayout, EditorMode } from '$lib/files/editor-modes';
	import type { LiveMember } from '$lib/live/connection';
	import FileIcon from '$lib/components/files/FileIcon.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import EditorMenuBar from './EditorMenuBar.svelte';
	import EditorModeSwitch from './EditorModeSwitch.svelte';
	import LivePeople from './LivePeople.svelte';

	type Props = {
		file: NodeView | null;
		status: string;
		isDirty: boolean;
		backHref: string | null;
		showsMarkdown: boolean;
		modes: EditorMode[];
		mode: EditorMode;
		layout: EditorLayout;
		openThreadCount: number;
		isPanelOpen: boolean;
		canStartComment: boolean;
		oncomment: () => void;
		ontogglepanel: () => void;
		onshare?: () => void;
		menus: () => EditorMenu[];
		people?: LiveMember[];
	};

	let {
		file,
		status,
		isDirty,
		backHref,
		showsMarkdown,
		modes,
		mode = $bindable(),
		layout = $bindable(),
		openThreadCount,
		isPanelOpen,
		canStartComment,
		oncomment,
		ontogglepanel,
		onshare,
		menus,
		people = []
	}: Props = $props();

	const LAYOUTS: [EditorLayout, string][] = [
		['edit', 'Edit'],
		['split', 'Split'],
		['preview', 'Preview']
	];

	const layoutButtonClass = (isActive: boolean) =>
		`rounded-sm px-2.5 py-1 text-[12px] ${isActive ? 'bg-surface font-medium text-ink shadow-[0_1px_2px_rgb(0_0_0/0.08)]' : 'text-ink-muted hover:text-ink'}`;
</script>

<header class="flex shrink-0 flex-wrap items-center gap-2 px-3 py-2 sm:px-4">
	{#if backHref}
		<a href={backHref} class="rounded-md p-1.5 text-ink-muted hover:bg-subtle hover:text-ink" aria-label="Back to folder" title="Back to folder">
			<IconArrowLeft class="size-4" />
		</a>
	{/if}
	{#if file}
		<FileIcon category={file.category} class="size-5" />
		<div class="min-w-0 flex-1">
			<h1 class="truncate text-[15px] font-semibold tracking-tight">{file.name}</h1>
			<div class="flex min-w-0 items-center gap-2">
				<EditorMenuBar {menus} />
				<p class="truncate font-mono text-[10px] {isDirty ? 'text-accent' : 'text-ink-faint'}">{status}</p>
			</div>
		</div>
		<LivePeople {people} />
		<EditorModeSwitch {modes} bind:mode />
		{#if showsMarkdown}
			<div class="flex rounded-md bg-subtle p-0.5" role="radiogroup" aria-label="Layout">
				{#each LAYOUTS as [value, label] (value)}
					<button type="button" role="radio" aria-checked={layout === value} class={layoutButtonClass(layout === value)} onclick={() => (layout = value)}>
						{label}
					</button>
				{/each}
			</div>
		{/if}
		<Button variant="ghost" disabled={!canStartComment} onclick={oncomment} title="Comment on the selected text (Ctrl+Alt+M)" aria-label="Add comment">
			<IconChatPlus class="size-4" />
			<span class="hidden md:inline">Comment</span>
		</Button>
		<button
			type="button"
			class="relative rounded-md p-1.5 hover:bg-subtle {isPanelOpen ? 'text-accent' : 'text-ink-muted hover:text-ink'}"
			aria-label="Show comments"
			aria-pressed={isPanelOpen}
			title="Comments"
			onclick={ontogglepanel}
		>
			<IconChat class="size-4" />
			{#if openThreadCount > 0}
				<span class="absolute -top-0.5 -right-0.5 min-w-3.5 rounded-sm bg-accent px-0.5 font-mono text-[9px] leading-3.5 text-accent-foreground">
					{openThreadCount}
				</span>
			{/if}
		</button>
		{#if onshare}
			<Button variant="primary" onclick={onshare}>
				<IconShare class="size-4" />
				<span class="hidden sm:inline">Share</span>
			</Button>
		{/if}
	{:else}
		<div class="flex-1"></div>
	{/if}
</header>
