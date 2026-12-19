<script lang="ts">
	import IconLink from '~icons/ph/link-simple';
	import IconUsers from '~icons/ph/users';
	import type { NodeView } from '$lib/api/nodes';
	import FileIcon from '$lib/components/files/FileIcon.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import LinkSection from './LinkSection.svelte';
	import PeopleSection from './PeopleSection.svelte';

	type Tab = 'people' | 'links';

	type Props = {
		node: NodeView | null;
		onclose: () => void;
	};

	let { node, onclose }: Props = $props();

	let activeTab = $state<Tab>('people');
	let peopleCount = $state(0);
	let linkCount = $state(0);

	const accessSummary = $derived.by(() => {
		const parts: string[] = [];
		if (peopleCount > 0) parts.push(`${peopleCount} ${peopleCount === 1 ? 'person or group' : 'people and groups'}`);
		if (linkCount > 0) parts.push(`${linkCount} ${linkCount === 1 ? 'link' : 'links'}`);
		return parts.length > 0 ? `Shared with ${parts.join(' and ')}` : 'Private, only you have access';
	});

	$effect(() => {
		node?.id;
		activeTab = 'people';
		peopleCount = 0;
		linkCount = 0;
	});

	function tabClass(tab: Tab): string {
		return `flex h-8 items-center gap-1.5 border-b-2 px-3 text-[13px] ${
			activeTab === tab ? 'border-accent font-medium text-ink' : 'border-transparent text-ink-muted hover:text-ink'
		}`;
	}
</script>

<Dialog open={node !== null} title={node ? `Share "${node.name}"` : 'Share'} {onclose} size="lg">
	{#if node}
		<div class="mb-3 flex items-center gap-2.5 rounded-md bg-subtle px-3 py-2">
			<FileIcon category={node.kind === 'folder' ? 'folder' : node.category} color={node.color} class="size-5" />
			<div class="min-w-0">
				<p class="truncate text-[13px] font-medium">{node.name}</p>
				<p class="truncate text-[11px] text-ink-faint">{accessSummary}</p>
			</div>
		</div>

		<div class="mb-3 flex border-b border-line" role="tablist">
			<button type="button" role="tab" aria-selected={activeTab === 'people'} class={tabClass('people')} onclick={() => (activeTab = 'people')}>
				<IconUsers class="size-4" />
				People
				{#if peopleCount > 0}<span class="font-mono text-[11px] text-ink-faint">{peopleCount}</span>{/if}
			</button>
			<button type="button" role="tab" aria-selected={activeTab === 'links'} class={tabClass('links')} onclick={() => (activeTab = 'links')}>
				<IconLink class="size-4" />
				Links
				{#if linkCount > 0}<span class="font-mono text-[11px] text-ink-faint">{linkCount}</span>{/if}
			</button>
		</div>

		{#key node.id}
			<div class={activeTab === 'people' ? '' : 'hidden'} role="tabpanel">
				<PeopleSection {node} oncount={(count) => (peopleCount = count)} />
			</div>
			<div class={activeTab === 'links' ? '' : 'hidden'} role="tabpanel">
				<LinkSection {node} oncount={(count) => (linkCount = count)} />
			</div>
		{/key}
	{/if}

	{#snippet footer()}
		<Button variant="primary" onclick={onclose}>Done</Button>
	{/snippet}
</Dialog>
