<script lang="ts">
	import { onMount } from 'svelte';
	import IconDatabase from '~icons/ph/database';
	import IconGauge from '~icons/ph/gauge';
	import IconUsersThree from '~icons/ph/users-three';
	import IconWarning from '~icons/ph/warning';
	import { errorMessage } from '$lib/api/client';
	import { fetchAdminGroups, fetchAdminUsers, fetchSiteStorageUsage, setGroupQuota, updateAdminUser, type SiteStorageUsage } from '$lib/api/admin';
	import { storageParts } from '$lib/files/categories';
	import StorageTypeBar from '$lib/components/storage/StorageTypeBar.svelte';
	import { formatBytes } from '$lib/format';
	import { toasts } from '$lib/stores/toasts.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';
	import QuotaEditor from './QuotaEditor.svelte';
	import StorageDefaults from './StorageDefaults.svelte';
	import StatTile from './StatTile.svelte';

	type OwnerKind = 'user' | 'group';
	type SortOrder = 'usage' | 'name' | 'quota_use';

	type StorageOwner = {
		id: string;
		kind: OwnerKind;
		name: string;
		detail: string;
		usedBytes: number;
		quotaBytes: number | null;
	};

	const NEAR_LIMIT_FRACTION = 0.9;

	let owners = $state<StorageOwner[]>([]);
	let usage = $state<SiteStorageUsage | null>(null);
	let isLoading = $state(true);
	let loadError = $state('');
	let ownerKind = $state<OwnerKind>('user');
	let filter = $state('');
	let sortOrder = $state<SortOrder>('usage');

	async function load() {
		try {
			const [users, groups, siteUsage] = await Promise.all([fetchAdminUsers(), fetchAdminGroups(), fetchSiteStorageUsage()]);
			usage = siteUsage;
			owners = [
				...users.map((user) => ({
					id: user.id,
					kind: 'user' as const,
					name: user.display_name,
					detail: user.email,
					usedBytes: user.used_bytes,
					quotaBytes: user.quota_bytes
				})),
				...groups.map((group) => ({
					id: group.id,
					kind: 'group' as const,
					name: group.name,
					detail: `${group.member_count} members`,
					usedBytes: group.used_bytes,
					quotaBytes: group.quota_bytes
				}))
			];
		} catch (error) {
			loadError = errorMessage(error);
		} finally {
			isLoading = false;
		}
	}

	onMount(load);

	function quotaFraction(owner: StorageOwner): number | null {
		return owner.quotaBytes ? owner.usedBytes / owner.quotaBytes : null;
	}

	const usageParts = $derived(usage ? storageParts(usage.categories, usage.old_version_bytes, usage.trash_bytes) : []);
	const usageTotal = $derived(usageParts.reduce((sum, part) => sum + part.bytes, 0));
	const totalBytes = $derived(owners.reduce((sum, owner) => sum + owner.usedBytes, 0));
	const nearLimitCount = $derived(owners.filter((owner) => (quotaFraction(owner) ?? 0) >= NEAR_LIMIT_FRACTION).length);
	const limitedCount = $derived(owners.filter((owner) => owner.quotaBytes !== null).length);
	const largestBytes = $derived(Math.max(1, ...owners.map((owner) => owner.usedBytes)));

	const visibleOwners = $derived.by(() => {
		const query = filter.trim().toLowerCase();
		const matching = owners.filter(
			(owner) =>
				owner.kind === ownerKind &&
				(!query || owner.name.toLowerCase().includes(query) || owner.detail.toLowerCase().includes(query))
		);
		const sorters: Record<SortOrder, (left: StorageOwner, right: StorageOwner) => number> = {
			usage: (left, right) => right.usedBytes - left.usedBytes,
			name: (left, right) => left.name.localeCompare(right.name),
			quota_use: (left, right) => (quotaFraction(right) ?? -1) - (quotaFraction(left) ?? -1)
		};
		return [...matching].sort(sorters[sortOrder]);
	});

	async function saveQuota(owner: StorageOwner, quotaBytes: number | null) {
		try {
			if (owner.kind === 'user') {
				await updateAdminUser(owner.id, { quota_bytes: quotaBytes });
			} else {
				await setGroupQuota(owner.id, quotaBytes);
			}
			owners = owners.map((existing) => (existing.id === owner.id ? { ...existing, quotaBytes } : existing));
			toasts.show(`Quota for ${owner.name} saved`);
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
			throw error;
		}
	}

	function barColor(fraction: number | null): string {
		if (fraction === null) return 'bg-ink-faint/60';
		if (fraction >= 1) return 'bg-danger';
		return 'bg-accent';
	}
</script>

<StorageDefaults onapplied={load} />

{#if loadError}
	<FormError message={loadError} />
{:else if isLoading}
	<div class="mb-4 grid grid-cols-1 gap-3 sm:grid-cols-3">
		<Skeleton class="h-24 rounded-md" />
		<Skeleton class="h-24 rounded-md" />
		<Skeleton class="h-24 rounded-md" />
	</div>
	<Skeleton class="h-64 rounded-md" />
{:else}
	<div class="mb-4 grid grid-cols-1 gap-3 sm:grid-cols-3">
		<StatTile icon={IconDatabase} label="Stored in total" value={formatBytes(totalBytes)} detail="Current versions, old versions and trash" />
		<StatTile
			icon={IconGauge}
			label="With a quota"
			value="{limitedCount} of {owners.length}"
			fraction={owners.length ? limitedCount / owners.length : null}
			detail="Users and groups with a storage limit"
		/>
		<StatTile
			icon={IconWarning}
			label="Near their limit"
			value={String(nearLimitCount)}
			detail="Using {Math.round(NEAR_LIMIT_FRACTION * 100)}% or more of their quota"
		/>
	</div>

	{#if usageParts.length > 0}
		<section class="mb-4 rounded-md border border-line bg-surface p-3.5" aria-label="Storage by type">
			<p class="mb-3 text-xs text-ink-faint">What uses space across everyone</p>
			<StorageTypeBar parts={usageParts} scaleBytes={usageTotal} />
		</section>
	{/if}

	<div class="mb-2 flex flex-wrap items-center gap-2">
		<div class="flex rounded-md bg-subtle p-0.5" role="radiogroup" aria-label="Show">
			{#each [{ value: 'user', label: 'Users' }, { value: 'group', label: 'Groups' }] as option (option.value)}
				{@const isActive = ownerKind === option.value}
				<button
					type="button"
					role="radio"
					aria-checked={isActive}
					class="rounded-sm px-2.5 py-1 text-[13px] {isActive
						? 'bg-surface font-medium text-ink shadow-[0_1px_2px_rgb(0_0_0/0.08)]'
						: 'text-ink-muted hover:text-ink'}"
					onclick={() => (ownerKind = option.value as OwnerKind)}
				>
					{option.label}
				</button>
			{/each}
		</div>
		<input bind:value={filter} placeholder="Filter by name or email" class="{INPUT_CLASS} max-w-xs flex-1" />
		<select bind:value={sortOrder} class="{INPUT_CLASS} w-auto" aria-label="Sort">
			<option value="usage">Most space used</option>
			<option value="quota_use">Closest to limit</option>
			<option value="name">Name</option>
		</select>
	</div>

	<div class="rounded-md border border-line bg-surface">
		{#if visibleOwners.length === 0}
			<p class="flex items-center gap-2 p-4 text-ink-faint">
				<IconUsersThree class="size-4" />
				Nothing matches
			</p>
		{:else}
			<ul class="p-1">
				{#each visibleOwners as owner (owner.id)}
					{@const fraction = quotaFraction(owner)}
					<li class="grid grid-cols-1 items-center gap-x-4 gap-y-1.5 rounded-sm px-2.5 py-2 hover:bg-subtle/60 sm:grid-cols-[minmax(0,14rem)_minmax(0,1fr)_auto]">
						<div class="min-w-0">
							<p class="truncate font-medium">{owner.name}</p>
							<p class="truncate font-mono text-[10px] text-ink-faint">{owner.detail}</p>
						</div>
						<div class="min-w-0">
							<div class="h-1.5 overflow-hidden rounded-sm bg-subtle">
								<div
									class="h-full rounded-sm {barColor(fraction)}"
									style="width: {Math.min(100, (fraction ?? owner.usedBytes / largestBytes) * 100)}%"
								></div>
							</div>
							<p class="mt-1 font-mono text-[11px] text-ink-muted tabular-nums">
								{formatBytes(owner.usedBytes)}
								{#if fraction !== null}
									<span class="text-ink-faint">({Math.round(fraction * 100)}% of quota)</span>
								{/if}
							</p>
						</div>
						<div class="flex items-center gap-1.5 sm:justify-end">
							<span class="text-[11px] text-ink-faint">Quota</span>
							<QuotaEditor quotaBytes={owner.quotaBytes} label={owner.name} onsave={(quotaBytes) => saveQuota(owner, quotaBytes)} />
						</div>
					</li>
				{/each}
			</ul>
		{/if}
	</div>
	<p class="mt-2 text-[11px] text-ink-faint">
		Without a quota the bar compares people with whoever uses the most space. Changing a quota never deletes files; people over it just cannot upload more.
	</p>
{/if}
