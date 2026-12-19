<script lang="ts">
	import { onMount } from 'svelte';
	import IconCheckCircle from '~icons/ph/check-circle';
	import IconShieldSlash from '~icons/ph/shield-slash';
	import IconWarning from '~icons/ph/warning';
	import { errorMessage } from '$lib/api/client';
	import { fetchVirusScannerStatus, type VirusScannerStatus } from '$lib/api/admin';
	import { formatBytes } from '$lib/format';
	import Button from '$lib/components/ui/Button.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';

	let status = $state<VirusScannerStatus | null>(null);
	let loadError = $state('');
	let isChecking = $state(false);

	async function check() {
		isChecking = true;
		loadError = '';
		try {
			status = await fetchVirusScannerStatus();
		} catch (error) {
			loadError = errorMessage(error);
		} finally {
			isChecking = false;
		}
	}

	onMount(check);
</script>

{#if loadError}
	<p class="text-[12px] text-danger">{loadError}</p>
{:else if !status}
	<Skeleton class="h-10 w-full rounded-md" />
{:else if !status.enabled}
	<p class="flex items-start gap-2 rounded-md bg-subtle px-3 py-2 text-[12px] text-ink-muted">
		<IconShieldSlash class="mt-0.5 size-4 shrink-0 text-ink-faint" />
		<span>
			Uploads are not scanned. Set <code class="font-mono">ZULUDRIVE_CLAMAV__ADDRESS</code> to a running clamd, for example
			<code class="font-mono">clamav:3310</code>, and restart the server.
		</span>
	</p>
{:else}
	<div class="flex items-start gap-3 rounded-md border border-line px-3 py-2">
		{#if status.version}
			<IconCheckCircle class="mt-0.5 size-4 shrink-0 text-success" />
		{:else}
			<IconWarning class="mt-0.5 size-4 shrink-0 text-danger" />
		{/if}
		<div class="min-w-0 flex-1 text-[12px]">
			<p class="font-medium text-ink">
				{status.version ? 'Scanner is working' : 'Scanner cannot be reached'}
				<span class="font-mono font-normal text-ink-faint">{status.address}</span>
			</p>
			<p class="truncate text-ink-muted" title={status.version ?? status.error ?? ''}>
				{status.version ?? status.error}
			</p>
			<p class="text-ink-faint">
				Files up to {formatBytes(status.max_scan_bytes)} are scanned.
				{status.fail_open
					? 'If the scanner is down, signed-in uploads are accepted unscanned.'
					: 'If the scanner is down, uploads are refused.'}
			</p>
		</div>
		<Button type="button" disabled={isChecking} onclick={check}>
			{isChecking ? 'Checking...' : 'Check again'}
		</Button>
	</div>
{/if}
