<script lang="ts">
	import { errorMessage } from '$lib/api/client';
	import { fetchAuditLog, type AuditEntry } from '$lib/api/admin';
	import { formatDateTime } from '$lib/format';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	const FILTER_DELAY_MS = 300;
	const ACTION_GROUPS = [
		{ value: '', label: 'All actions' },
		{ value: 'login', label: 'Sign-ins' },
		{ value: 'logout', label: 'Sign-outs' },
		{ value: 'share', label: 'Share links' },
		{ value: 'grant', label: 'People access' },
		{ value: 'group', label: 'Groups' },
		{ value: 'node', label: 'Deleted files' },
		{ value: 'admin', label: 'Admin changes' },
		{ value: 'cli', label: 'Command line' }
	];

	let entries = $state<AuditEntry[]>([]);
	let nextBefore = $state<number | null>(null);
	let action = $state('');
	let actor = $state('');
	let isLoading = $state(true);
	let isLoadingMore = $state(false);
	let loadError = $state('');
	let expandedId = $state<number | null>(null);

	async function loadFirstPage(currentAction: string, currentActor: string) {
		isLoading = true;
		try {
			const page = await fetchAuditLog({ action: currentAction, actor: currentActor });
			entries = page.entries;
			nextBefore = page.next_before;
			loadError = '';
		} catch (error) {
			loadError = errorMessage(error);
		} finally {
			isLoading = false;
		}
	}

	async function loadMore() {
		if (nextBefore === null) {
			return;
		}
		isLoadingMore = true;
		try {
			const page = await fetchAuditLog({ action, actor, before: nextBefore });
			entries = [...entries, ...page.entries];
			nextBefore = page.next_before;
		} catch (error) {
			loadError = errorMessage(error);
		} finally {
			isLoadingMore = false;
		}
	}

	$effect(() => {
		const currentAction = action;
		const currentActor = actor;
		const timer = setTimeout(() => loadFirstPage(currentAction, currentActor), FILTER_DELAY_MS);
		return () => clearTimeout(timer);
	});

	function isFailure(entry: AuditEntry): boolean {
		return entry.action.endsWith('failed');
	}
</script>

<div class="mb-2 flex flex-wrap gap-2">
	<select bind:value={action} class="{INPUT_CLASS} w-auto" aria-label="Action type">
		{#each ACTION_GROUPS as group (group.value)}
			<option value={group.value}>{group.label}</option>
		{/each}
	</select>
	<input type="search" placeholder="Filter by person" bind:value={actor} class="{INPUT_CLASS} w-56" aria-label="Filter by person" />
</div>

{#if loadError}
	<FormError message={loadError} />
{:else if isLoading}
	<div class="space-y-1">
		{#each [0, 1, 2, 3, 4] as row (row)}
			<Skeleton class="h-8 w-full rounded-md" />
		{/each}
	</div>
{:else if entries.length === 0}
	<p class="py-6 text-center text-ink-faint">No matching entries</p>
{:else}
	<ul class="space-y-px">
		{#each entries as entry (entry.id)}
			<li>
				<button
					type="button"
					class="grid w-full grid-cols-[minmax(0,1fr)_auto] items-center gap-3 rounded-sm py-1 pr-1 pl-2 text-left hover:bg-subtle md:grid-cols-[10rem_minmax(0,1fr)_12rem_7rem]"
					aria-expanded={expandedId === entry.id}
					onclick={() => (expandedId = expandedId === entry.id ? null : entry.id)}
				>
					<span class="hidden font-mono text-[11px] text-ink-faint md:block">{formatDateTime(entry.created_at)}</span>
					<span class="min-w-0">
						<span class="font-mono text-[12px] {isFailure(entry) ? 'text-danger' : 'text-ink'}">{entry.action}</span>
						<span class="block truncate font-mono text-[10px] text-ink-faint md:hidden">{formatDateTime(entry.created_at)}</span>
					</span>
					<span class="hidden truncate text-[12px] md:block">
						{entry.actor_name ?? 'System'}
						{#if entry.actor_email}<span class="text-ink-faint">{entry.actor_email}</span>{/if}
					</span>
					<span class="truncate text-right font-mono text-[10px] text-ink-faint">{entry.client_ip ?? ''}</span>
				</button>
				{#if expandedId === entry.id}
					<pre class="mx-2 mb-1 overflow-x-auto rounded-sm bg-subtle p-2 font-mono text-[11px] text-ink-muted">{JSON.stringify(
							{ target: entry.target_kind, id: entry.target_id, details: entry.details },
							null,
							2
						)}</pre>
				{/if}
			</li>
		{/each}
	</ul>
	{#if nextBefore !== null}
		<div class="mt-2 flex justify-center">
			<Button onclick={loadMore} disabled={isLoadingMore}>{isLoadingMore ? 'Loading...' : 'Load more'}</Button>
		</div>
	{/if}
{/if}
