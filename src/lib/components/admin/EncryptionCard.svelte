<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import IconLock from '~icons/ph/lock';
	import IconLockOpen from '~icons/ph/lock-open';
	import IconWarning from '~icons/ph/warning';
	import { errorMessage } from '$lib/api/client';
	import { applyEncryption, fetchEncryptionStatus, type EncryptionStatus } from '$lib/api/admin-configuration';
	import { formatDateTime } from '$lib/format';
	import { confirmations } from '$lib/stores/confirmations.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';

	const POLL_INTERVAL_MS = 2000;

	let status = $state<EncryptionStatus | null>(null);
	let loadError = $state('');
	let isStarting = $state(false);
	let pollTimer: ReturnType<typeof setTimeout> | undefined;

	const progress = $derived(status?.progress ?? null);
	const percentDone = $derived(
		progress && progress.total_count > 0 ? Math.round((progress.checked_count / progress.total_count) * 100) : 0
	);
	const hasOldKeys = $derived((status?.previous_key_count ?? 0) > 0);
	const actionLabel = $derived(status?.is_enabled ? 'Encrypt existing files' : 'Decrypt existing files');

	async function load() {
		try {
			status = await fetchEncryptionStatus();
			loadError = '';
		} catch (error) {
			loadError = errorMessage(error);
		}
		schedulePoll();
	}

	function schedulePoll() {
		clearTimeout(pollTimer);
		if (status?.progress.is_running) {
			pollTimer = setTimeout(load, POLL_INTERVAL_MS);
		}
	}

	onMount(load);
	onDestroy(() => clearTimeout(pollTimer));

	async function handleApply() {
		const confirmed = await confirmations.ask({
			title: `${actionLabel}?`,
			message: status?.is_enabled
				? 'Every stored file that is not yet encrypted with the current key is rewritten. Files stay available while this runs.'
				: 'Every encrypted file is rewritten without encryption. Files stay available while this runs.',
			confirmLabel: status?.is_enabled ? 'Encrypt' : 'Decrypt'
		});
		if (!confirmed) return;
		isStarting = true;
		try {
			status = await applyEncryption();
			schedulePoll();
			toasts.show('Started updating stored files');
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			isStarting = false;
		}
	}
</script>

<section class="space-y-3 rounded-md border border-line bg-surface p-4 sm:p-5">
	<h2 class="text-xs font-semibold">Encryption</h2>

	{#if loadError}
		<FormError message={loadError} />
	{:else if !status || !progress}
		<Skeleton class="h-20 rounded-md" />
	{:else}
		<div class="flex items-start gap-2.5">
			{#if status.is_enabled}
				<IconLock class="mt-0.5 size-5 shrink-0 text-success" />
				<div class="min-w-0">
					<p class="font-medium">New files are encrypted</p>
					<p class="text-[12px] text-ink-muted">
						Key <span class="font-mono">{status.key_id}</span>
						{#if status.key_location}
							from <span class="font-mono break-all">{status.key_location}</span>
						{/if}
					</p>
				</div>
			{:else}
				<IconLockOpen class="mt-0.5 size-5 shrink-0 text-ink-muted" />
				<div class="min-w-0">
					<p class="font-medium">Files are not encrypted</p>
					<p class="text-[12px] text-ink-muted">
						Create a key with <span class="font-mono">zuludrive generate-encryption-key</span>, set it as
						<span class="font-mono">ZULUDRIVE_ENCRYPTION__KEY</span> and restart the server.
					</p>
				</div>
			{/if}
		</div>

		{#if status.key_in_data_folder}
			<p class="flex items-start gap-1.5 rounded-sm bg-danger-soft px-2 py-1.5 text-[12px] text-danger">
				<IconWarning class="mt-0.5 size-4 shrink-0" />
				The key file is inside the data folder. Anyone who copies that folder can read the files. Move it somewhere else.
			</p>
		{/if}

		{#if status.is_enabled}
			<p class="flex items-start gap-1.5 rounded-sm bg-accent-soft px-2 py-1.5 text-[12px] text-accent">
				<IconWarning class="mt-0.5 size-4 shrink-0" />
				Keep a copy of the key outside this server. If it is lost, the encrypted files cannot be recovered.
			</p>
		{/if}

		{#if hasOldKeys}
			<p class="text-[12px] text-ink-muted">
				{status.previous_key_count} older {status.previous_key_count === 1 ? 'key is' : 'keys are'} kept to read files
				encrypted before the key changed.
			</p>
		{/if}

		{#if progress.is_running}
			<div class="space-y-1.5">
				<div class="h-1.5 overflow-hidden rounded-sm bg-subtle">
					<div class="h-full bg-accent transition-[width]" style="width: {percentDone}%"></div>
				</div>
				<p class="font-mono text-[11px] text-ink-faint">
					{progress.checked_count} of {progress.total_count} checked, {progress.updated_count} updated
				</p>
			</div>
		{:else if progress.finished_at}
			<p class="font-mono text-[11px] text-ink-faint">
				Last run {formatDateTime(progress.finished_at)}: {progress.updated_count} updated, {progress.missing_count} missing,
				{progress.failed_count} failed
			</p>
		{/if}

		{#if progress.last_error}
			<p class="font-mono text-[11px] break-all text-danger">{progress.last_error}</p>
		{/if}

		{#if status.is_enabled || hasOldKeys}
			<div class="flex justify-end">
				<Button type="button" disabled={isStarting || progress.is_running} onclick={handleApply}>
					{progress.is_running ? 'Updating...' : actionLabel}
				</Button>
			</div>
		{/if}
	{/if}
</section>
