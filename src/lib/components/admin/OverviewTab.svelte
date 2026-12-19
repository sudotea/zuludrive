<script lang="ts">
	import { onMount } from 'svelte';
	import { errorMessage } from '$lib/api/client';
	import { fetchOverview, type Overview } from '$lib/api/admin';
	import { formatBytes } from '$lib/format';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import OptionalToolsCard from './OptionalToolsCard.svelte';

	const SECONDS_PER_MINUTE = 60;
	const SECONDS_PER_HOUR = 3600;
	const SECONDS_PER_DAY = 86_400;

	let overview = $state<Overview | null>(null);
	let loadError = $state('');

	onMount(async () => {
		try {
			overview = await fetchOverview();
		} catch (error) {
			loadError = errorMessage(error);
		}
	});

	function formatUptime(seconds: number): string {
		const days = Math.floor(seconds / SECONDS_PER_DAY);
		const hours = Math.floor((seconds % SECONDS_PER_DAY) / SECONDS_PER_HOUR);
		const minutes = Math.floor((seconds % SECONDS_PER_HOUR) / SECONDS_PER_MINUTE);
		if (days > 0) return `${days}d ${hours}h`;
		if (hours > 0) return `${hours}h ${minutes}m`;
		return `${minutes}m`;
	}

	const stats = $derived(
		overview
			? [
					{ label: 'Users', value: String(overview.user_count), detail: `${overview.active_user_count} active` },
					{ label: 'Stored', value: formatBytes(overview.stored_bytes), detail: `${overview.version_count} versions` },
					{ label: 'Files', value: String(overview.file_count), detail: `${overview.folder_count} folders` },
					{ label: 'In trash', value: String(overview.trashed_count), detail: 'items' },
					{ label: 'Groups', value: String(overview.group_count), detail: 'total' },
					{ label: 'Share links', value: String(overview.active_link_count), detail: 'active' },
					{ label: 'Sessions', value: String(overview.session_count), detail: 'signed in' },
					{ label: 'Uptime', value: formatUptime(overview.uptime_seconds), detail: `version ${overview.version}` }
				]
			: []
	);
</script>

{#if loadError}
	<FormError message={loadError} />
{:else if !overview}
	<div class="grid grid-cols-2 gap-3 lg:grid-cols-4">
		{#each [0, 1, 2, 3, 4, 5, 6, 7] as placeholder (placeholder)}
			<Skeleton class="h-20 rounded-md" />
		{/each}
	</div>
{:else}
	<div class="grid grid-cols-2 gap-3 lg:grid-cols-4">
		{#each stats as stat (stat.label)}
			<div class="rounded-md border border-line bg-surface px-4 py-3.5">
				<p class="text-xs text-ink-faint">{stat.label}</p>
				<p class="mt-0.5 font-mono text-xl font-semibold tracking-tight tabular-nums">{stat.value}</p>
				<p class="font-mono text-[10px] text-ink-faint">{stat.detail}</p>
			</div>
		{/each}
	</div>

	<div class="mt-3 rounded-md border border-line bg-surface px-4 py-3.5">
		<p class="text-xs font-medium text-ink-muted">Storage</p>
		<dl class="mt-1.5 grid grid-cols-[8rem_minmax(0,1fr)] gap-y-2 text-[13px]">
			<dt class="text-ink-faint">Backend</dt>
			<dd>{overview.storage_backend}</dd>
			<dt class="text-ink-faint">Data folder</dt>
			<dd class="truncate font-mono text-xs">{overview.data_dir}</dd>
		</dl>
	</div>

	<OptionalToolsCard />
{/if}
