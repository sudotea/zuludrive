<script lang="ts">
	import IconDownload from '~icons/ph/download-simple';
	import { onMount } from 'svelte';
	import IconArchive from '~icons/ph/archive';
	import IconCheckCircle from '~icons/ph/check-circle';
	import IconStethoscope from '~icons/ph/stethoscope';
	import IconWarning from '~icons/ph/warning';
	import { errorMessage } from '$lib/api/client';
	import { checkStorage, createBackup, fetchBackups, rebuildSearchIndex, type BackupEntry, type FsckSummary } from '$lib/api/admin';
	import { formatBytes, formatDateTime } from '$lib/format';
	import { confirmations } from '$lib/stores/confirmations.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';

	const SECTION_CLASS = 'rounded-md border border-line bg-surface p-4 sm:p-5';
	const BACKGROUND_TASKS = [
		['Old file versions', 'Removed by the version limits, every hour'],
		['Trash', 'Emptied after the retention days, every hour'],
		['Expired sign-ins', 'Cleared every hour'],
		['Previews of deleted versions', 'Cleared every hour'],
		['Scheduled backups', 'Checked every 10 minutes when turned on'],
		['Server statistics', 'Sampled every 15 seconds']
	];
	const BACKUP_KIND_LABELS: Record<BackupEntry['kind'], string> = {
		manual: 'Manual',
		scheduled: 'Scheduled',
		'pre-upgrade': 'Before upgrade'
	};

	let report = $state<FsckSummary | null>(null);
	let isChecking = $state(false);
	let backups = $state<BackupEntry[]>([]);
	let isBackingUp = $state(false);
	let isRebuilding = $state(false);

	async function runRebuild() {
		isRebuilding = true;
		try {
			await rebuildSearchIndex();
			toasts.show('Search index rebuilt');
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			isRebuilding = false;
		}
	}

	async function loadBackups() {
		try {
			backups = await fetchBackups();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	onMount(loadBackups);

	async function runCheck(repair: boolean) {
		if (repair) {
			const confirmed = await confirmations.ask({
				title: 'Clean up storage',
				message: 'Unused stored files and unfinished uploads older than a day will be deleted. Files people can see are never touched.',
				confirmLabel: 'Clean up',
				danger: true
			});
			if (!confirmed) return;
		}
		isChecking = true;
		try {
			report = await checkStorage(repair);
			if (repair) toasts.show(`Removed ${report.removed_unused_count} unused files`);
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			isChecking = false;
		}
	}

	async function runBackup() {
		isBackingUp = true;
		try {
			const result = await createBackup();
			toasts.show(result.file_count ? `Backup made with ${result.file_count} files (${formatBytes(result.byte_count)})` : 'Database backup made');
			await loadBackups();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			isBackingUp = false;
		}
	}

	const needsCleanup = $derived(report !== null && (report.unused_file_count > 0 || report.old_upload_count > 0));
</script>

<div class="mx-auto max-w-3xl space-y-4">
	<section class={SECTION_CLASS} aria-label="Storage check">
		<div class="mb-3 flex flex-wrap items-start justify-between gap-3">
			<div>
				<h2 class="flex items-center gap-2 text-[13px] font-semibold">
					<IconStethoscope class="size-4 text-ink-faint" />
					Storage check
				</h2>
				<p class="mt-0.5 text-xs text-ink-faint">Compares stored files with the database to find unused and missing files.</p>
			</div>
			<div class="flex gap-1.5">
				<Button disabled={isChecking} onclick={() => runCheck(false)}>{isChecking ? 'Checking...' : 'Run check'}</Button>
				{#if needsCleanup}
					<Button variant="danger" disabled={isChecking} onclick={() => runCheck(true)}>Clean up</Button>
				{/if}
			</div>
		</div>
		{#if report}
			<dl class="grid grid-cols-2 gap-3 sm:grid-cols-4">
				{#each [['Stored files', report.stored_file_count.toLocaleString()], ['Unused', `${report.unused_file_count} (${formatBytes(report.unused_bytes)})`], ['Missing', String(report.missing_count)], ['Old uploads', String(report.old_upload_count)]] as [label, value] (label)}
					<div class="rounded-md bg-subtle/60 px-3 py-2">
						<dt class="text-[11px] text-ink-faint">{label}</dt>
						<dd class="font-mono text-[14px] font-semibold tabular-nums">{value}</dd>
					</div>
				{/each}
			</dl>
			{#if report.missing_count > 0}
				<div class="mt-3 flex gap-2 rounded-md bg-danger-soft p-3 text-danger">
					<IconWarning class="mt-0.5 size-4 shrink-0" />
					<div class="text-xs">
						<p class="font-medium">{report.missing_count} files are missing from storage and need to be restored from a backup.</p>
						{#if report.missing_files.length}
							<p class="mt-1 font-mono">{report.missing_files.join(', ')}</p>
						{/if}
					</div>
				</div>
			{:else if !needsCleanup}
				<p class="mt-3 flex items-center gap-2 text-xs text-success">
					<IconCheckCircle class="size-4" />
					Everything matches.
				</p>
			{/if}
		{/if}
	</section>

	<section class={SECTION_CLASS} aria-label="Backups">
		<div class="mb-3 flex flex-wrap items-start justify-between gap-3">
			<div>
				<h2 class="flex items-center gap-2 text-[13px] font-semibold">
					<IconArchive class="size-4 text-ink-faint" />
					Backups
				</h2>
				<p class="mt-0.5 text-xs text-ink-faint">
					Schedule and contents are set in Settings. Restore with <code class="font-mono">zuludrive restore</code> while the server is stopped.
				</p>
			</div>
			<Button variant="primary" disabled={isBackingUp} onclick={runBackup}>{isBackingUp ? 'Backing up...' : 'Back up now'}</Button>
		</div>
		{#if backups.length === 0}
			<p class="text-xs text-ink-faint">No backups yet.</p>
		{:else}
			<ul class="space-y-0.5">
				{#each backups.slice(0, 20) as entry (entry.kind + entry.name)}
					<li class="flex items-center gap-3 rounded-md px-2 py-1.5 hover:bg-subtle/60">
						<span class="w-24 shrink-0 text-[11px] text-ink-faint">{BACKUP_KIND_LABELS[entry.kind]}</span>
						<span class="min-w-0 flex-1 truncate font-mono text-[12px]">{entry.name}</span>
						<span class="shrink-0 font-mono text-[11px] text-ink-faint">{formatDateTime(entry.created_at)}</span>
						<a
							href="/api/v1/admin/maintenance/backups/{encodeURIComponent(entry.kind)}/{encodeURIComponent(entry.name)}/download"
							download
							class="shrink-0 rounded-sm p-1 text-ink-faint hover:bg-subtle hover:text-ink"
							aria-label="Download {entry.name}"
							title="Download as zip"
						>
							<IconDownload class="size-4" />
						</a>
					</li>
				{/each}
			</ul>
		{/if}
	</section>

	<section class={SECTION_CLASS} aria-label="Search index">
		<div class="flex flex-wrap items-start justify-between gap-3">
			<div>
				<h2 class="text-[13px] font-semibold">Search index</h2>
				<p class="mt-0.5 text-xs text-ink-faint">
					Kept up to date automatically. Rebuild it if search misses files that exist, or run
					<code class="font-mono">zuludrive rebuild-search-index</code>.
				</p>
			</div>
			<Button disabled={isRebuilding} onclick={runRebuild}>{isRebuilding ? 'Rebuilding...' : 'Rebuild'}</Button>
		</div>
	</section>

	<section class={SECTION_CLASS} aria-label="Background tasks">
		<h2 class="mb-2 text-[13px] font-semibold">Background tasks</h2>
		<dl class="grid grid-cols-1 gap-x-6 gap-y-2 sm:grid-cols-2">
			{#each BACKGROUND_TASKS as [name, schedule] (name)}
				<div>
					<dt class="text-[12px] font-medium">{name}</dt>
					<dd class="text-[11px] text-ink-faint">{schedule}</dd>
				</div>
			{/each}
		</dl>
	</section>
</div>
