<script lang="ts">
	import { onMount } from 'svelte';
	import IconLock from '~icons/ph/lock-simple';
	import IconTrash from '~icons/ph/trash';
	import { errorMessage } from '$lib/api/client';
	import { fetchMyLinks, type MyLink } from '$lib/api/me';
	import { folderHref } from '$lib/api/nodes';
	import { LINK_TYPE_LABELS, revokeShare } from '$lib/api/shares';
	import { formatDateTime } from '$lib/format';
	import { toasts } from '$lib/stores/toasts.svelte';
	import FileIcon from '$lib/components/files/FileIcon.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import SettingsGroup from '$lib/components/ui/SettingsGroup.svelte';

	let links = $state<MyLink[]>([]);
	let isLoading = $state(true);
	let loadError = $state('');

	onMount(async () => {
		try {
			links = await fetchMyLinks();
		} catch (error) {
			loadError = errorMessage(error);
		} finally {
			isLoading = false;
		}
	});

	async function handleRevoke(link: MyLink) {
		try {
			await revokeShare(link.id);
			links = links.filter((existing) => existing.id !== link.id);
			toasts.show('Link removed');
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	function details(link: MyLink): string {
		const parts = [formatDateTime(link.created_at)];
		if (link.expires_at) parts.push(`expires ${formatDateTime(link.expires_at)}`);
		if (link.download_limit) parts.push(`${link.download_count}/${link.download_limit} downloads`);
		else if (link.download_count) parts.push(`${link.download_count} downloads`);
		return parts.join(', ');
	}
</script>

{#if loadError}
	<FormError message={loadError} />
{:else if isLoading}
	<Skeleton class="h-10 w-full rounded-md" />
{:else if links.length === 0}
	<SettingsGroup>
		<p class="px-2 py-3 text-ink-faint">You have no active share links</p>
	</SettingsGroup>
{:else}
	<SettingsGroup
		title="{links.length} active {links.length === 1 ? 'link' : 'links'}"
		description="Removing a link stops it working. Create new ones from an item's Share menu."
	>
	<ul class="space-y-0.5">
		{#each links as link (link.id)}
			<li class="flex items-center gap-2.5 rounded-sm px-2 py-1.5 hover:bg-subtle">
				<FileIcon category={link.node_kind === 'folder' ? 'folder' : 'other'} />
				<div class="min-w-0 flex-1">
					<p class="flex items-center gap-1.5 truncate">
						<a href={link.node_kind === 'folder' ? folderHref(link.node_id) : '/'} class="truncate font-medium hover:underline">
							{link.node_name}
						</a>
						<span class="shrink-0 rounded-sm bg-subtle px-1 font-mono text-[10px] text-ink-muted">
							{LINK_TYPE_LABELS[link.link_type]}
						</span>
						{#if link.has_password}
							<IconLock class="size-3.5 shrink-0 text-ink-faint" aria-label="Password protected" />
						{/if}
					</p>
					<p class="truncate font-mono text-[10px] text-ink-faint">{details(link)}</p>
				</div>
				<button
					type="button"
					class="rounded-sm p-1 text-ink-faint hover:bg-danger-soft hover:text-danger"
					aria-label="Remove link to {link.node_name}"
					title="Remove link"
					onclick={() => handleRevoke(link)}
				>
					<IconTrash class="size-4" />
				</button>
			</li>
		{/each}
	</ul>
	</SettingsGroup>
{/if}
