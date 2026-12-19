<script lang="ts">
	import { onMount } from 'svelte';
	import { IconCloud } from '$lib/icons/cloud';
	import { formatBytes } from '$lib/format';
	import { storage } from '$lib/stores/storage.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import GroupBadge from '$lib/components/groups/GroupBadge.svelte';

	const WARNING_RATIO = 0.8;
	const CRITICAL_RATIO = 0.95;

	onMount(() => {
		storage.refresh();
	});

	const group = $derived(storage.group);
	const usage = $derived(
		group ? { used_bytes: group.used_bytes, limit_bytes: group.quota_bytes } : storage.usage
	);
	const limitBytes = $derived(usage?.limit_bytes ?? null);
	const usedRatio = $derived(usage && limitBytes ? Math.min(1, usage.used_bytes / limitBytes) : 0);
	const usedPercent = $derived(Math.round(usedRatio * 100));
	const level = $derived(
		usedRatio >= CRITICAL_RATIO ? 'critical' : usedRatio >= WARNING_RATIO ? 'warning' : 'normal'
	);

	const barColors = {
		normal: 'bg-accent',
		warning: 'bg-amber-500',
		critical: 'bg-danger'
	};

	const percentColors = {
		normal: 'text-ink-faint',
		warning: 'text-amber-600 dark:text-amber-400',
		critical: 'text-danger'
	};
</script>

<section class="rounded-md border border-line bg-surface px-3 py-2.5" aria-label={group ? `${group.name} storage` : 'Storage'}>
	{#if group}
		<p class="mb-1.5 flex min-w-0 items-center gap-1.5 text-[11px] text-ink-faint">
			<span class="[&>span]:size-4 [&>span]:rounded-sm"><GroupBadge icon={group.icon} color={group.color} /></span>
			<span class="truncate">{group.name}</span>
		</p>
	{/if}
	{#if !storage.hasLoaded && !group}
		<div role="status" aria-label="Loading storage">
			<div class="flex items-center gap-2">
				<Skeleton class="size-4" />
				<Skeleton class="h-3 w-28" />
			</div>
			<Skeleton class="mt-2 h-1 w-full" />
		</div>
	{:else if usage}
		<div class="flex items-center gap-2 text-xs">
			{#if !group}
				<IconCloud class="size-4 shrink-0 text-accent" />
			{/if}
			<span class="min-w-0 flex-1 truncate text-ink-muted">
				<span class="font-semibold text-ink">{formatBytes(usage.used_bytes)}</span>
				{#if limitBytes}
					of {formatBytes(limitBytes)}
				{:else}
					used
				{/if}
			</span>
			{#if limitBytes}
				<span class="font-medium tabular-nums {percentColors[level]}">{usedPercent}%</span>
			{:else}
				<span class="text-ink-faint">Unlimited</span>
			{/if}
		</div>

		{#if limitBytes}
			<div
				class="mt-2 h-1 overflow-hidden rounded-sm bg-subtle"
				role="progressbar"
				aria-valuemin={0}
				aria-valuemax={100}
				aria-valuenow={usedPercent}
				aria-label="Storage used"
			>
				<div
					class="h-full rounded-sm transition-[width] duration-500 {barColors[level]}"
					style="width: {Math.max(usedRatio * 100, usage.used_bytes > 0 ? 2 : 0)}%"
				></div>
			</div>
		{/if}
	{/if}
</section>
