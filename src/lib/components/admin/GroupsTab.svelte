<script lang="ts">
	import { onMount } from 'svelte';
	import IconDots from '~icons/ph/dots-three-bold';
	import IconMagnifyingGlass from '~icons/ph/magnifying-glass';
	import IconTrash from '~icons/ph/trash';
	import IconUsersThree from '~icons/ph/users-three';
	import { errorMessage } from '$lib/api/client';
	import { deleteAdminGroup, fetchAdminGroups, setGroupQuota, type AdminGroup } from '$lib/api/admin';
	import { type MenuEntry } from '$lib/files/menu';
	import { formatBytes, formatTimestamp } from '$lib/format';
	import { confirmations } from '$lib/stores/confirmations.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import ContextMenu from '$lib/components/ui/ContextMenu.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';
	import QuotaEditor from './QuotaEditor.svelte';

	const GRID_COLUMNS = 'grid-cols-[minmax(0,1fr)_auto] md:grid-cols-[minmax(0,1fr)_6rem_12rem_8rem_2.5rem]';

	let groups = $state<AdminGroup[]>([]);
	let query = $state('');
	let isLoading = $state(true);
	let loadError = $state('');
	let actionsMenu = $state<{ x: number; y: number; entries: MenuEntry[] } | null>(null);

	const visibleGroups = $derived.by(() => {
		const search = query.trim().toLowerCase();
		if (!search) return groups;
		return groups.filter(
			(group) => group.name.toLowerCase().includes(search) || (group.created_by_name ?? '').toLowerCase().includes(search)
		);
	});

	async function load() {
		try {
			groups = await fetchAdminGroups();
			loadError = '';
		} catch (error) {
			loadError = errorMessage(error);
		} finally {
			isLoading = false;
		}
	}

	onMount(load);

	async function removeGroup(group: AdminGroup) {
		const confirmed = await confirmations.ask({
			title: 'Delete group',
			message: `Delete "${group.name}"? Its ${group.member_count} members lose access to anything shared with the group. Groups that still own files cannot be deleted.`,
			confirmLabel: 'Delete group',
			danger: true
		});
		if (!confirmed) return;
		try {
			await deleteAdminGroup(group.id);
			toasts.show(`${group.name} deleted`);
			await load();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	async function saveQuota(group: AdminGroup, quotaBytes: number | null) {
		try {
			await setGroupQuota(group.id, quotaBytes);
			groups = groups.map((existing) => (existing.id === group.id ? { ...existing, quota_bytes: quotaBytes } : existing));
			toasts.show(`Quota saved for ${group.name}`);
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
			throw error;
		}
	}

	function openActions(event: MouseEvent, group: AdminGroup) {
		const bounds = (event.currentTarget as HTMLElement).getBoundingClientRect();
		actionsMenu = {
			x: bounds.right - 180,
			y: bounds.bottom + 4,
			entries: [{ label: 'Delete group', icon: IconTrash, danger: true, onselect: () => removeGroup(group) }]
		};
	}

	function usagePercent(group: AdminGroup): number {
		return group.quota_bytes ? Math.min(100, Math.round((group.used_bytes / group.quota_bytes) * 100)) : 0;
	}
</script>

<div class="mb-4 flex flex-wrap items-center gap-2">
	<div class="relative min-w-0 flex-1 sm:max-w-sm">
		<IconMagnifyingGlass class="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-ink-faint" />
		<input type="search" placeholder="Search by name or creator" bind:value={query} class="{INPUT_CLASS} h-8 pl-8" aria-label="Search groups" />
	</div>
	<p class="hidden text-xs text-ink-faint sm:block">{groups.length} {groups.length === 1 ? 'group' : 'groups'}</p>
</div>

{#if loadError}
	<FormError message={loadError} />
{:else if isLoading}
	<div class="space-y-2 rounded-md border border-line bg-surface p-2">
		{#each [0, 1, 2] as row (row)}
			<Skeleton class="h-14 w-full rounded-md" />
		{/each}
	</div>
{:else}
	<div class="overflow-hidden rounded-md border border-line bg-surface">
		<div class="grid {GRID_COLUMNS} gap-4 bg-canvas/60 px-4 py-2 text-[11px] font-medium tracking-wide text-ink-faint uppercase">
			<span>Group</span>
			<span class="hidden md:block">Members</span>
			<span class="hidden md:block">Storage</span>
			<span class="hidden md:block">Created</span>
			<span></span>
		</div>
		{#if visibleGroups.length === 0}
			<p class="py-8 text-center text-ink-faint">{groups.length === 0 ? 'No groups yet' : 'No groups match your search'}</p>
		{:else}
			<ul class="p-1.5">
				{#each visibleGroups as group (group.id)}
					<li class="grid {GRID_COLUMNS} items-center gap-4 rounded-md px-2.5 py-2.5 hover:bg-subtle/70">
						<div class="flex min-w-0 items-center gap-3">
							<span class="flex size-8 shrink-0 items-center justify-center rounded-md bg-accent-soft text-accent">
								<IconUsersThree class="size-4" />
							</span>
							<div class="min-w-0">
								<p class="truncate font-medium" translate="no">{group.name}</p>
								<p class="mt-0.5 truncate font-mono text-[11px] text-ink-faint">
									{group.created_by_name ? `by ${group.created_by_name}` : 'Creator removed'}
								</p>
								<div class="mt-1 flex items-center gap-1 font-mono text-[11px] text-ink-muted md:hidden">
									<span>{group.member_count} {group.member_count === 1 ? 'member' : 'members'}, {formatBytes(group.used_bytes)} of</span>
									<QuotaEditor
										quotaBytes={group.quota_bytes ?? null}
										label={group.name}
										onsave={(quotaBytes) => saveQuota(group, quotaBytes)}
									/>
								</div>
							</div>
						</div>
						<span class="hidden font-mono text-[12px] tabular-nums md:block">{group.member_count}</span>
						<div class="hidden md:block">
							<p class="flex items-center gap-1 font-mono text-[12px] tabular-nums">
								{formatBytes(group.used_bytes)}
								<span class="text-ink-faint">of</span>
								<QuotaEditor
									quotaBytes={group.quota_bytes ?? null}
									label={group.name}
									onsave={(quotaBytes) => saveQuota(group, quotaBytes)}
								/>
							</p>
							<div class="mt-1.5 h-1 overflow-hidden rounded-sm bg-subtle">
								{#if group.quota_bytes}
									<div class="h-full rounded-sm bg-accent" style="width: {usagePercent(group)}%"></div>
								{/if}
							</div>
						</div>
						<span class="hidden font-mono text-[12px] text-ink-muted md:block">{formatTimestamp(group.created_at)}</span>
						<span class="flex justify-end">
							<button
								type="button"
								class="rounded-md p-1.5 text-ink-faint hover:bg-surface hover:text-ink"
								aria-label="Manage {group.name}"
								title="Manage"
								onclick={(event) => openActions(event, group)}
							>
								<IconDots class="size-5" />
							</button>
						</span>
					</li>
				{/each}
			</ul>
		{/if}
	</div>
{/if}

{#if actionsMenu}
	<ContextMenu x={actionsMenu.x} y={actionsMenu.y} entries={actionsMenu.entries} onclose={() => (actionsMenu = null)} />
{/if}
