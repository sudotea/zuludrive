<script lang="ts">
	import IconEnvelope from '~icons/ph/envelope-simple-open-duotone';
	import IconWarning from '~icons/ph/warning-circle';
	import IconCheck from '~icons/ph/check-circle';
	import { errorMessage } from '$lib/api/client';
	import { fetchMailLog, type MailDeliveryStatus, type MailLogEntry } from '$lib/api/admin';
	import { formatDateTime } from '$lib/format';
	import Button from '$lib/components/ui/Button.svelte';
	import EmptyState from '$lib/components/ui/EmptyState.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';

	const PAGE_SIZE = 100;
	const FILTERS: { value: MailDeliveryStatus | null; label: string }[] = [
		{ value: null, label: 'All' },
		{ value: 'sent', label: 'Sent' },
		{ value: 'failed', label: 'Failed' }
	];

	let status = $state<MailDeliveryStatus | null>(null);
	let entries = $state<MailLogEntry[]>([]);
	let isLoading = $state(true);
	let hasMore = $state(false);
	let loadError = $state('');

	async function load(append: boolean) {
		isLoading = true;
		try {
			const before = append && entries.length ? entries[entries.length - 1].created_at : null;
			const page = await fetchMailLog(status, before);
			entries = append ? [...entries, ...page] : page;
			hasMore = page.length === PAGE_SIZE;
			loadError = '';
		} catch (error) {
			loadError = errorMessage(error);
		} finally {
			isLoading = false;
		}
	}

	$effect(() => {
		status;
		load(false);
	});
</script>

<div class="mb-3 flex rounded-md bg-subtle p-0.5" style="width: fit-content" role="radiogroup" aria-label="Status">
	{#each FILTERS as filter (filter.label)}
		{@const isActive = status === filter.value}
		<button
			type="button"
			role="radio"
			aria-checked={isActive}
			class="rounded-sm px-2.5 py-1 text-[13px] {isActive
				? 'bg-surface font-medium text-ink shadow-[0_1px_2px_rgb(0_0_0/0.08)]'
				: 'text-ink-muted hover:text-ink'}"
			onclick={() => (status = filter.value)}
		>
			{filter.label}
		</button>
	{/each}
</div>

{#if loadError}
	<FormError message={loadError} />
{:else if isLoading && entries.length === 0}
	<Skeleton class="h-48 rounded-md" />
{:else if entries.length === 0}
	<div class="rounded-md border border-line bg-surface">
		<EmptyState
			icon={IconEnvelope}
			title="No emails yet"
			description="Password resets, quota warnings and test emails appear here. Set up sending under Configuration, Email."
		/>
	</div>
{:else}
	<ul class="rounded-md border border-line bg-surface p-1">
		{#each entries as entry (entry.id)}
			<li class="flex items-start gap-2.5 rounded-sm px-2.5 py-2 hover:bg-subtle/60">
				{#if entry.status === 'sent'}
					<IconCheck class="mt-0.5 size-4 shrink-0 text-success" aria-label="Sent" />
				{:else}
					<IconWarning class="mt-0.5 size-4 shrink-0 text-danger" aria-label="Failed" />
				{/if}
				<div class="min-w-0 flex-1">
					<p class="truncate font-medium">{entry.subject}</p>
					<p class="truncate font-mono text-[11px] text-ink-faint">
						to {entry.recipient}, {entry.kind}, {formatDateTime(entry.created_at)}
					</p>
					{#if entry.error}
						<p class="mt-0.5 text-xs text-danger">{entry.error}</p>
					{/if}
				</div>
			</li>
		{/each}
	</ul>
	{#if hasMore}
		<div class="mt-2 flex justify-center">
			<Button disabled={isLoading} onclick={() => load(true)}>{isLoading ? 'Loading...' : 'Load older'}</Button>
		</div>
	{/if}
{/if}
