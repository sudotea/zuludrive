<script lang="ts">
	import { onMount } from 'svelte';
	import IconClockCounter from '~icons/ph/clock-counter-clockwise';
	import IconFiles from '~icons/ph/files';
	import IconTrash from '~icons/ph/trash';
	import { errorMessage } from '$lib/api/client';
	import { emptyTrash, fetchStorageDetails, type StorageDetails } from '$lib/api/me';
	import type { IconComponent } from '$lib/files/menu';
	import { formatBytes, pluralizeItems } from '$lib/format';
	import { confirmations } from '$lib/stores/confirmations.svelte';
	import { notifyFolderChanged } from '$lib/stores/file-events';
	import { storage } from '$lib/stores/storage.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import SettingsGroup from '$lib/components/ui/SettingsGroup.svelte';
	import SettingsRow from '$lib/components/ui/SettingsRow.svelte';
	import IconDownload from '~icons/ph/download-simple';
	import { site } from '$lib/stores/site.svelte';
	import { preferences } from '$lib/stores/preferences.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import { storageParts } from '$lib/files/categories';
	import StorageTypeBar from '$lib/components/storage/StorageTypeBar.svelte';

	type Segment = {
		label: string;
		description: string;
		bytes: number;
		iconColor: string;
		icon: IconComponent;
	};

	let details = $state<StorageDetails | null>(null);
	let loadError = $state('');
	let isEmptying = $state(false);

	async function load() {
		try {
			details = await fetchStorageDetails();
		} catch (error) {
			loadError = errorMessage(error);
		}
	}

	onMount(load);

	const segments = $derived<Segment[]>(
		details
			? [
					{
						label: 'Files',
						description: 'Current version of every file',
						bytes: details.current_bytes,
						iconColor: 'text-accent bg-accent-soft',
						icon: IconFiles
					},
					{
						label: 'Old versions',
						description: 'Removed automatically over time',
						bytes: details.old_version_bytes,
						iconColor: 'text-ink-muted bg-subtle',
						icon: IconClockCounter
					},
					{
						label: 'Trash',
						description: 'Freed when you empty the trash',
						bytes: details.trash_bytes,
						iconColor: 'text-ink-muted bg-subtle',
						icon: IconTrash
					}
				]
			: []
	);
	const barParts = $derived(details ? storageParts(details.categories, details.old_version_bytes, details.trash_bytes) : []);
	const scaleBytes = $derived(details ? Math.max(details.limit_bytes ?? details.used_bytes, 1) : 1);
	const usedPercent = $derived(
		details?.limit_bytes ? Math.min(100, Math.round((details.used_bytes / details.limit_bytes) * 100)) : null
	);

	function shareOfUsed(bytes: number): string {
		if (!details || details.used_bytes === 0) return '0%';
		return `${Math.round((bytes / details.used_bytes) * 100)}%`;
	}

	const TRASH_RETENTION_CHOICES = [1, 7, 14, 30, 60, 90];

	const daysLabel = (days: number) => `${days} ${days === 1 ? 'day' : 'days'}`;
	const serverRetention = $derived(site.trashRetentionDays);
	const trashChoices = $derived(
		TRASH_RETENTION_CHOICES.filter((days) => serverRetention === null || days <= serverRetention)
	);
	const trashRetentionHint = $derived(
		serverRetention === null
			? 'Items in the trash are deleted forever after this long'
			: `Items in the trash are deleted forever after this long. This server keeps them at most ${daysLabel(serverRetention)}.`
	);

	function handleTrashRetentionChange(event: Event) {
		const value = (event.currentTarget as HTMLSelectElement).value;
		preferences.update({ trash_retention_days: value === 'server' ? null : Number(value) });
	}

	async function handleEmptyTrash() {
		const confirmed = await confirmations.ask({
			title: 'Empty trash',
			message: 'Everything in your trash will be deleted forever. This cannot be undone.',
			confirmLabel: 'Empty trash',
			danger: true
		});
		if (!confirmed) {
			return;
		}
		isEmptying = true;
		try {
			const result = await emptyTrash();
			toasts.show(`Deleted ${pluralizeItems(result.deleted)} forever`);
			notifyFolderChanged();
			storage.refresh();
			await load();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			isEmptying = false;
		}
	}
</script>

{#if loadError}
	<FormError message={loadError} />
{:else if !details}
	<Skeleton class="mb-3 h-24 w-full rounded-md" />
	<div class="grid grid-cols-1 gap-2 sm:grid-cols-3">
		<Skeleton class="h-20 rounded-md" />
		<Skeleton class="h-20 rounded-md" />
		<Skeleton class="h-20 rounded-md" />
	</div>
{:else}
	<div class="mb-3 rounded-md border border-line bg-surface p-3.5">
		<div class="flex flex-wrap items-end justify-between gap-2">
			<div>
				<p class="text-xs text-ink-faint">Used</p>
				<p class="font-mono text-2xl font-semibold tracking-tight tabular-nums">
					{formatBytes(details.used_bytes)}
				</p>
			</div>
			<p class="text-right text-xs text-ink-faint">
				{#if details.limit_bytes !== null}
					<span class="font-mono text-sm font-medium text-ink tabular-nums">{usedPercent}%</span>
					of {formatBytes(details.limit_bytes)}
				{:else}
					No storage limit
				{/if}
			</p>
		</div>
		<div class="mt-3">
			<StorageTypeBar parts={barParts} {scaleBytes} />
		</div>
	</div>

	<div class="mb-3 grid grid-cols-1 gap-2 sm:grid-cols-3">
		{#each segments as segment (segment.label)}
			<div class="flex items-start gap-2.5 rounded-md border border-line bg-surface p-3">
				<span class="flex size-8 shrink-0 items-center justify-center rounded-md {segment.iconColor}">
					<segment.icon class="size-4" />
				</span>
				<div class="min-w-0">
					<p class="text-xs text-ink-faint">{segment.label}</p>
					<p class="font-mono text-[15px] font-semibold tabular-nums">{formatBytes(segment.bytes)}</p>
					<p class="truncate text-[11px] text-ink-faint">{shareOfUsed(segment.bytes)} of used, {segment.description.toLowerCase()}</p>
				</div>
			</div>
		{/each}
	</div>

	{#if site.driveDownloadAllowed}
		<SettingsGroup>
			<SettingsRow label="Download your drive" hint="Everything in My Drive as one zip file, with folders kept. Large drives take a while.">
				<a
					href="/api/v1/archive/drive"
					download
					class="inline-flex h-7 items-center gap-1.5 rounded-md border border-line bg-surface px-2.5 text-[13px] font-medium hover:bg-subtle"
				>
					<IconDownload class="size-4" />
					Download zip
				</a>
			</SettingsRow>
		</SettingsGroup>
	{/if}

	<SettingsGroup>
		<SettingsRow label="Empty trash automatically" hint={trashRetentionHint}>
			<select
				value={preferences.current.trash_retention_days === null || preferences.current.trash_retention_days === undefined
					? 'server'
					: String(preferences.current.trash_retention_days)}
				class="{INPUT_CLASS} w-auto"
				aria-label="Empty trash automatically"
				onchange={handleTrashRetentionChange}
			>
				<option value="server">{serverRetention === null ? 'Never' : `After ${daysLabel(serverRetention)} (server setting)`}</option>
				{#each trashChoices as days (days)}
					<option value={String(days)}>After {daysLabel(days)}</option>
				{/each}
			</select>
		</SettingsRow>
		<SettingsRow
			label="Empty trash"
			hint={details.trash_bytes > 0
				? `Delete everything in the trash forever and free ${formatBytes(details.trash_bytes)}`
				: 'Your trash is already empty'}
		>
			<Button onclick={handleEmptyTrash} disabled={isEmptying || details.trash_bytes === 0}>
				<IconTrash class="size-4" />
				{isEmptying ? 'Emptying...' : 'Empty trash'}
			</Button>
		</SettingsRow>
	</SettingsGroup>
{/if}
