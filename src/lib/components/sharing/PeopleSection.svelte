<script lang="ts">
	import { untrack } from 'svelte';
	import IconUsers from '~icons/ph/users-three';
	import IconX from '~icons/ph/x';
	import { errorMessage } from '$lib/api/client';
	import type { NodeView } from '$lib/api/nodes';
	import {
		GRANT_ROLES,
		GRANT_ROLE_HINTS,
		GRANT_ROLE_LABELS,
		addGrant,
		changeGrantRole,
		fetchGrants,
		fetchGroups,
		fetchOwner,
		removeGrant,
		type Grant,
		type GrantPrincipal,
		type GrantRole,
		type Group
	} from '$lib/api/people';
	import { notifyFolderChanged } from '$lib/stores/file-events';
	import { toasts } from '$lib/stores/toasts.svelte';
	import { session } from '$lib/stores/session.svelte';
	import UserAvatar from '$lib/components/UserAvatar.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import PeoplePicker, { type ShareTarget } from './PeoplePicker.svelte';

	type Props = {
		node: NodeView;
		oncount: (count: number) => void;
	};

	let { node, oncount }: Props = $props();

	const selectClass = 'h-8 rounded-md border border-line-strong bg-field px-2 text-[13px] text-ink outline-none focus:border-accent';

	let grants = $state<Grant[]>([]);
	let owner = $state<GrantPrincipal | null>(null);
	let groups = $state<Group[]>([]);
	let text = $state('');
	let picked = $state<ShareTarget | null>(null);
	let role = $state<GrantRole>('viewer');
	let isLoading = $state(true);
	let isAdding = $state(false);
	let addError = $state('');

	async function load(nodeId: string) {
		isLoading = true;
		try {
			[grants, groups, owner] = await Promise.all([fetchGrants(nodeId), fetchGroups(), fetchOwner(nodeId).catch(() => null)]);
		} catch (error) {
			addError = errorMessage(error);
		} finally {
			isLoading = false;
		}
	}

	$effect(() => {
		const nodeId = node.id;
		untrack(() => load(nodeId));
	});

	$effect(() => {
		oncount(grants.length);
	});

	$effect(() => {
		const current = text;
		untrack(() => {
			if (picked && current !== (picked.kind === 'user' ? picked.email : picked.name)) picked = null;
		});
	});

	function resolveTarget(): { email: string } | { group_id: string } | null {
		if (picked?.kind === 'group') return { group_id: picked.id };
		if (picked?.kind === 'user') return { email: picked.email };
		const value = text.trim();
		return value.includes('@') ? { email: value } : null;
	}

	async function handleAdd(event: SubmitEvent) {
		event.preventDefault();
		event.stopPropagation();
		const resolved = resolveTarget();
		if (!resolved) {
			addError = 'Pick a person or group from the list, or type an email address';
			return;
		}
		isAdding = true;
		addError = '';
		try {
			const grant = await addGrant(node.id, resolved, role);
			grants = [...grants.filter((existing) => existing.id !== grant.id), grant];
			text = '';
			picked = null;
			toasts.show(`Shared with ${grant.principal.name}`);
			notifyFolderChanged();
		} catch (error) {
			addError = errorMessage(error);
		} finally {
			isAdding = false;
		}
	}

	async function handleRoleChange(grant: Grant, nextRole: GrantRole) {
		try {
			const updated = await changeGrantRole(grant.id, nextRole);
			grants = grants.map((existing) => (existing.id === updated.id ? updated : existing));
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	async function handleRemove(grant: Grant) {
		try {
			await removeGrant(grant.id);
			grants = grants.filter((existing) => existing.id !== grant.id);
			toasts.show(`${grant.principal.name} no longer has access`);
			notifyFolderChanged();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}
</script>

<section class="space-y-3" aria-label="People with access">
	<form class="flex flex-col gap-1.5 sm:flex-row" onsubmit={handleAdd}>
		<PeoplePicker bind:text {groups} onpick={(target) => (picked = target)} />
		<div class="flex gap-1.5">
			<select bind:value={role} class={selectClass} aria-label="Role" title={GRANT_ROLE_HINTS[role]}>
				{#each GRANT_ROLES as option (option)}
					<option value={option}>{GRANT_ROLE_LABELS[option]}</option>
				{/each}
			</select>
			<Button type="submit" variant="primary" class="h-8" disabled={isAdding || !text.trim()}>Share</Button>
		</div>
	</form>
	<p class="-mt-1.5 text-[11px] text-ink-faint">{GRANT_ROLE_LABELS[role]}s: {GRANT_ROLE_HINTS[role].toLowerCase()}.</p>

	{#if addError}
		<FormError message={addError} />
	{/if}

	<div>
		<p class="mb-1 text-[11px] font-semibold tracking-wide text-ink-faint uppercase">People with access</p>
		{#if isLoading}
			<Skeleton class="h-10 w-full rounded-md" />
		{:else}
			<ul class="space-y-0.5">
				{#if owner}
					<li class="flex items-center gap-2.5 rounded-md px-1.5 py-1.5">
						{#if owner.kind === 'group'}
							<span class="flex size-7 shrink-0 items-center justify-center rounded-full bg-subtle text-ink-muted">
								<IconUsers class="size-4" />
							</span>
						{:else}
							<UserAvatar name={owner.name} avatarUrl={owner.avatar_url} />
						{/if}
						<div class="min-w-0 flex-1">
							<p class="truncate text-[13px]">
								{owner.name}{#if owner.kind === 'user' && owner.id === session.user?.id}<span class="text-ink-faint"> (you)</span>{/if}
							</p>
							<p class="truncate text-[11px] text-ink-faint">
								{owner.kind === 'user' ? owner.email : 'Group folder, every member can edit'}
							</p>
						</div>
						<span class="px-2 text-xs text-ink-faint">Owner</span>
					</li>
				{/if}
				{#each grants as grant (grant.id)}
					<li class="flex items-center gap-2.5 rounded-md px-1.5 py-1.5 hover:bg-subtle">
						{#if grant.principal.kind === 'group'}
							<span class="flex size-7 shrink-0 items-center justify-center rounded-full bg-subtle text-ink-muted">
								<IconUsers class="size-4" />
							</span>
						{:else}
							<UserAvatar name={grant.principal.name} avatarUrl={grant.principal.avatar_url} />
						{/if}
						<div class="min-w-0 flex-1">
							<p class="truncate text-[13px]">{grant.principal.name}</p>
							<p class="truncate text-[11px] text-ink-faint">
								{grant.principal.kind === 'user' ? grant.principal.email : 'Everyone in this group'}
							</p>
						</div>
						<select
							value={grant.role}
							class="h-7 rounded-sm border border-transparent bg-transparent px-1 text-xs text-ink-muted hover:border-line-strong focus:border-accent"
							aria-label="Role for {grant.principal.name}"
							onchange={(event) => handleRoleChange(grant, event.currentTarget.value as GrantRole)}
						>
							{#each GRANT_ROLES as option (option)}
								<option value={option}>{GRANT_ROLE_LABELS[option]}</option>
							{/each}
						</select>
						<button
							type="button"
							class="rounded-sm p-1 text-ink-faint hover:bg-danger-soft hover:text-danger"
							aria-label="Remove {grant.principal.name}"
							title="Remove access"
							onclick={() => handleRemove(grant)}
						>
							<IconX class="size-3.5" />
						</button>
					</li>
				{/each}
			</ul>
			{#if grants.length === 0}
				<p class="mt-1 rounded-md bg-subtle px-3 py-2.5 text-xs text-ink-muted">
					Not shared with anyone else yet{node.kind === 'folder' ? '. People with access to the folders above can also open it' : ''}.
				</p>
			{/if}
		{/if}
	</div>
</section>
