<script lang="ts">
	import { errorMessage } from '$lib/api/client';
	import type { NodeView } from '$lib/api/nodes';
	import { fetchActivity, type ActivityEntry } from '$lib/api/notifications';
	import { formatDateTime } from '$lib/format';
	import UserAvatar from '$lib/components/UserAvatar.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';

	let { item, onclose }: { item: NodeView | null; onclose: () => void } = $props();

	let entries = $state<ActivityEntry[]>([]);
	let isLoading = $state(true);
	let loadError = $state('');

	$effect(() => {
		const current = item;
		if (!current) return;
		isLoading = true;
		loadError = '';
		fetchActivity(current.id)
			.then((loaded) => (entries = loaded))
			.catch((error: unknown) => (loadError = errorMessage(error)))
			.finally(() => (isLoading = false));
	});

	function describe(entry: ActivityEntry): string {
		const target = entry.node_id === item?.id ? (entry.node_kind === 'folder' ? 'this folder' : 'this file') : `"${entry.node_name}"`;
		const details = (entry.details ?? {}) as Record<string, unknown>;
		const descriptions: Record<string, string> = {
			created_folder: `created ${target}`,
			uploaded: `uploaded ${target}`,
			uploaded_new_version: `uploaded a new version of ${target}`,
			uploaded_by_link: `uploaded ${target} through a share link${typeof details.uploader_name === 'string' ? ` (sent by ${details.uploader_name})` : ''}`,
			renamed: `renamed ${target}${typeof details.from === 'string' ? ` from "${details.from}"` : ''}`,
			moved: `moved ${target}`,
			trashed: `moved ${target} to the trash`,
			restored: `restored ${target} from the trash`,
			copied: `made ${target} as a copy`,
			version_restored: `restored an older version of ${target}`,
			commented: `commented on ${target}${typeof details.excerpt === 'string' ? `: "${details.excerpt}"` : ''}`
		};
		return descriptions[entry.action] ?? `changed ${target}`;
	}

	function actorName(entry: ActivityEntry): string {
		if (entry.actor_name) return entry.actor_name;
		const details = (entry.details ?? {}) as Record<string, unknown>;
		const guestName = details.guest_name;
		return typeof guestName === 'string' ? `${guestName} (guest)` : 'Someone';
	}
</script>

<Dialog open={item !== null} title="Activity" {onclose} size="lg">
	{#if item}
		<p class="mb-3 truncate text-xs text-ink-faint">
			{item.kind === 'folder' ? 'Changes to this folder and the items directly inside it' : 'Changes to this file'}
		</p>
	{/if}
	{#if loadError}
		<FormError message={loadError} />
	{:else if isLoading}
		<div class="space-y-2">
			<Skeleton class="h-10 rounded-md" />
			<Skeleton class="h-10 rounded-md" />
		</div>
	{:else if entries.length === 0}
		<p class="py-4 text-center text-xs text-ink-faint">No activity recorded yet</p>
	{:else}
		<ol class="max-h-96 space-y-0.5 overflow-y-auto">
			{#each entries as entry (entry.id)}
				<li class="flex items-start gap-2.5 rounded-md px-1.5 py-1.5">
					<UserAvatar name={actorName(entry)} avatarUrl={entry.actor_avatar_url} />
					<div class="min-w-0 flex-1">
						<p class="text-[13px] leading-snug">
							<span class="font-medium">{actorName(entry)}</span>
							{describe(entry)}
						</p>
						<p class="font-mono text-[10px] text-ink-faint">{formatDateTime(entry.created_at)}</p>
					</div>
				</li>
			{/each}
		</ol>
	{/if}

	{#snippet footer()}
		<Button variant="primary" onclick={onclose}>Done</Button>
	{/snippet}
</Dialog>
