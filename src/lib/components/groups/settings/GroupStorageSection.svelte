<script lang="ts">
	import { errorMessage } from '$lib/api/client';
	import { fetchNodeDetails, groupFilesHref, groupRootId, type GroupSpace } from '$lib/api/nodes';
	import type { Group } from '$lib/api/people';
	import { formatBytes } from '$lib/format';
	import FormError from '$lib/components/ui/FormError.svelte';
	import SettingsGroup from '$lib/components/ui/SettingsGroup.svelte';
	import SettingsRow from '$lib/components/ui/SettingsRow.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';

	let { group }: { group: Group } = $props();

	let space = $state<GroupSpace | null>(null);
	let loadError = $state('');

	const usedRatio = $derived(space?.quota_bytes ? Math.min(1, space.used_bytes / space.quota_bytes) : 0);
	const usedPercent = $derived(Math.round(usedRatio * 100));
	const barColor = $derived(usedRatio >= 0.95 ? 'bg-danger' : usedRatio >= 0.8 ? 'bg-amber-500' : 'bg-accent');

	$effect(() => {
		const groupId = group.id;
		fetchNodeDetails(groupRootId(groupId))
			.then((details) => (space = details.group ?? null))
			.catch((error: unknown) => (loadError = errorMessage(error)));
	});
</script>

{#if loadError}
	<FormError message={loadError} />
{:else if !space}
	<Skeleton class="h-28 w-full rounded-md" />
{:else}
	<SettingsGroup title="Space used" description="Every file and old version in the group folder counts, including the trash">
		<div class="px-2 py-2">
			<p class="text-[13px]">
				<span class="text-lg font-semibold">{formatBytes(space.used_bytes)}</span>
				<span class="text-ink-muted">
					{space.quota_bytes !== null ? `of ${formatBytes(space.quota_bytes)} (${usedPercent}%)` : 'used, no limit'}
				</span>
			</p>
			{#if space.quota_bytes !== null}
				<div
					class="mt-2 h-2 overflow-hidden rounded-sm bg-subtle"
					role="progressbar"
					aria-valuemin={0}
					aria-valuemax={100}
					aria-valuenow={usedPercent}
					aria-label="Group storage used"
				>
					<div class="h-full rounded-sm {barColor}" style="width: {Math.max(usedRatio * 100, space.used_bytes > 0 ? 1 : 0)}%"></div>
				</div>
			{/if}
		</div>
		<SettingsRow label="Group folder" hint="Open the files this group shares">
			<a href={groupFilesHref(group.id)} class="text-[13px] font-medium text-accent hover:underline">Open folder</a>
		</SettingsRow>
		<SettingsRow label="Storage limit" hint="Set by an admin under Admin, Groups">
			<span class="font-mono text-[12px] text-ink-muted">
				{space.quota_bytes !== null ? formatBytes(space.quota_bytes) : 'Unlimited'}
			</span>
		</SettingsRow>
	</SettingsGroup>
{/if}
