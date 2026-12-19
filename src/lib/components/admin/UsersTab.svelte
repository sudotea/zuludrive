<script lang="ts">
	import IconMagnifyingGlass from '~icons/ph/magnifying-glass';
	import IconDots from '~icons/ph/dots-three-bold';
	import IconKey from '~icons/ph/key';
	import IconPencil from '~icons/ph/pencil-simple';
	import IconPlus from '~icons/ph/plus-bold';
	import IconProhibit from '~icons/ph/prohibit';
	import IconShield from '~icons/ph/shield-check';
	import IconSignOut from '~icons/ph/sign-out';
	import IconTrash from '~icons/ph/trash';
	import IconUserCheck from '~icons/ph/user-check';
	import { errorMessage } from '$lib/api/client';
	import {
		fetchAdminUsers,
		fetchInvites,
		resetUserPassword,
		signOutUser,
		updateAdminUser,
		type AdminUser,
		type Invite
	} from '$lib/api/admin';
	import IconUserPlus from '~icons/ph/user-plus';
	import InviteDialog from './InviteDialog.svelte';
	import PendingInvites from './PendingInvites.svelte';
	import { MENU_SEPARATOR, type MenuEntry } from '$lib/files/menu';
	import { confirmations } from '$lib/stores/confirmations.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import ContextMenu from '$lib/components/ui/ContextMenu.svelte';
	import TemporaryPasswordDialog from './TemporaryPasswordDialog.svelte';
	import { formatBytes, formatTimestamp } from '$lib/format';
	import { session } from '$lib/stores/session.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';
	import DeleteUserDialog from './DeleteUserDialog.svelte';
	import UserFormDialog from './UserFormDialog.svelte';

	const SEARCH_DELAY_MS = 250;
	const GRID_COLUMNS = 'grid-cols-[minmax(0,1fr)_auto] md:grid-cols-[minmax(0,1fr)_12rem_8rem_2.5rem]';

	let users = $state<AdminUser[]>([]);
	let allUsers = $state<AdminUser[]>([]);
	let query = $state('');
	let isLoading = $state(true);
	let loadError = $state('');
	let isFormOpen = $state(false);
	let editingUser = $state<AdminUser | null>(null);
	let deletingUser = $state<AdminUser | null>(null);
	let passwordResetUser = $state<AdminUser | null>(null);
	let invites = $state<Invite[]>([]);
	let isInviteOpen = $state(false);

	async function loadInvites() {
		try {
			invites = await fetchInvites();
		} catch {
			invites = [];
		}
	}

	$effect(() => {
		loadInvites();
	});
	let temporaryPassword = $state<string | null>(null);
	let actionsMenu = $state<{ x: number; y: number; entries: MenuEntry[] } | null>(null);

	async function load() {
		try {
			users = await fetchAdminUsers(query);
			if (!query.trim()) {
				allUsers = users;
			}
			loadError = '';
		} catch (error) {
			loadError = errorMessage(error);
		} finally {
			isLoading = false;
		}
	}

	$effect(() => {
		const delay = query.trim() ? SEARCH_DELAY_MS : 0;
		const timer = setTimeout(load, delay);
		return () => clearTimeout(timer);
	});

	function openCreate() {
		editingUser = null;
		isFormOpen = true;
	}

	function openEdit(user: AdminUser) {
		editingUser = user;
		isFormOpen = true;
	}

	async function runAction(action: () => Promise<unknown>, successMessage: string) {
		try {
			await action();
			toasts.show(successMessage);
			await load();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	async function resetPassword(user: AdminUser) {
		const confirmed = await confirmations.ask({
			title: 'Reset password',
			message: `${user.display_name} will be signed out everywhere and get a temporary password. They choose a new one at their next sign-in.`,
			confirmLabel: 'Reset password',
			danger: true
		});
		if (!confirmed) return;
		try {
			const result = await resetUserPassword(user.id);
			passwordResetUser = user;
			temporaryPassword = result.temporary_password;
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	async function signOutEverywhere(user: AdminUser) {
		const confirmed = await confirmations.ask({
			title: 'Sign out everywhere',
			message: `${user.display_name} will be signed out on every device.`,
			confirmLabel: 'Sign out',
			danger: true
		});
		if (confirmed) {
			await runAction(() => signOutUser(user.id), `${user.display_name} was signed out everywhere`);
		}
	}

	function actionsFor(user: AdminUser): MenuEntry[] {
		const isSelf = user.id === session.user?.id;
		const entries: MenuEntry[] = [
			{ label: 'Edit details', icon: IconPencil, onselect: () => openEdit(user) },
			{ label: 'Reset password', icon: IconKey, onselect: () => resetPassword(user), disabled: isSelf },
			{ label: 'Sign out everywhere', icon: IconSignOut, onselect: () => signOutEverywhere(user), disabled: isSelf }
		];
		if (!isSelf) {
			entries.push(
				MENU_SEPARATOR,
				{
					label: user.is_admin ? 'Remove admin role' : 'Make admin',
					icon: IconShield,
					onselect: () =>
						runAction(
							() => updateAdminUser(user.id, { is_admin: !user.is_admin }),
							user.is_admin ? `${user.display_name} is no longer an admin` : `${user.display_name} is now an admin`
						)
				},
				{
					label: user.is_disabled ? 'Enable account' : 'Disable account',
					icon: user.is_disabled ? IconUserCheck : IconProhibit,
					onselect: () =>
						runAction(
							() => updateAdminUser(user.id, { is_disabled: !user.is_disabled }),
							user.is_disabled ? `${user.display_name} can sign in again` : `${user.display_name} was disabled`
						)
				},
				MENU_SEPARATOR,
				{ label: 'Delete user', icon: IconTrash, danger: true, onselect: () => (deletingUser = user) }
			);
		}
		return entries;
	}

	function openActions(event: MouseEvent, user: AdminUser) {
		const bounds = (event.currentTarget as HTMLElement).getBoundingClientRect();
		actionsMenu = { x: bounds.right - 180, y: bounds.bottom + 4, entries: actionsFor(user) };
	}

	function usagePercent(user: AdminUser): number {
		return user.quota_bytes ? Math.min(100, Math.round((user.used_bytes / user.quota_bytes) * 100)) : 0;
	}
	import UserAvatar from '$lib/components/UserAvatar.svelte';
</script>

<div class="mb-4 flex flex-wrap items-center gap-2">
	<div class="relative min-w-0 flex-1 sm:max-w-sm">
		<IconMagnifyingGlass class="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-ink-faint" />
		<input type="search" placeholder="Search by name or email" bind:value={query} class="{INPUT_CLASS} h-8 pl-8" aria-label="Search users" />
	</div>
	<p class="hidden text-xs text-ink-faint sm:block">{users.length} {users.length === 1 ? 'user' : 'users'}</p>
	<div class="flex-1"></div>
	<Button class="h-8" onclick={() => (isInviteOpen = true)}>
		<IconUserPlus class="size-4" />
		<span class="hidden sm:inline">Invite</span>
	</Button>
	<Button variant="primary" class="h-8" onclick={openCreate}>
		<IconPlus class="size-4" />
		<span class="hidden sm:inline">New user</span>
	</Button>
</div>

{#if loadError}
	<FormError message={loadError} />
{:else if isLoading}
	<div class="space-y-2 rounded-md border border-line bg-surface p-2">
		{#each [0, 1, 2, 3] as row (row)}
			<Skeleton class="h-14 w-full rounded-md" />
		{/each}
	</div>
{:else}
	<div class="overflow-hidden rounded-md border border-line bg-surface">
		<div class="grid {GRID_COLUMNS} gap-4 bg-canvas/60 px-4 py-2 text-[11px] font-medium tracking-wide text-ink-faint uppercase">
			<span>User</span>
			<span class="hidden md:block">Storage</span>
			<span class="hidden md:block">Last sign-in</span>
			<span></span>
		</div>
		<ul class="p-1.5">
			{#each users as user (user.id)}
				{@const isSelf = user.id === session.user?.id}
				<li class="grid {GRID_COLUMNS} items-center gap-4 rounded-md px-2.5 py-2.5 hover:bg-subtle/70">
					<div class="flex min-w-0 items-center gap-3">
						<span class={user.is_disabled ? 'opacity-50 grayscale' : ''}>
							<UserAvatar name={user.display_name || user.email} avatarUrl={user.avatar_url} size="medium" />
						</span>
						<div class="min-w-0">
							<p class="flex flex-wrap items-center gap-x-2 gap-y-1">
								<span class="truncate font-medium {user.is_disabled ? 'text-ink-faint line-through' : ''}">
									{user.display_name}
								</span>
								{#if isSelf}
									<span class="text-xs text-ink-faint">You</span>
								{/if}
								{#if user.is_admin}
									<span class="rounded-sm bg-accent-soft px-1.5 py-px font-mono text-[10px] font-medium text-accent uppercase">admin</span>
								{/if}
								{#if user.two_factor_enabled}
									<span class="rounded-sm bg-subtle px-1.5 py-px font-mono text-[10px] text-ink-muted uppercase" title="Two-step sign-in is on">2fa</span>
								{/if}
								{#if user.is_disabled}
									<span class="rounded-sm bg-danger-soft px-1.5 py-px font-mono text-[10px] text-danger uppercase">disabled</span>
								{/if}
							</p>
							<p class="mt-0.5 truncate font-mono text-[11px] text-ink-faint">{user.email}</p>
						</div>
					</div>
					<div class="hidden md:block">
						<p class="font-mono text-[12px] tabular-nums">
							{formatBytes(user.used_bytes)}
							<span class="text-ink-faint">of {user.quota_bytes !== null ? formatBytes(user.quota_bytes) : 'no limit'}</span>
						</p>
						<div class="mt-1.5 h-1 overflow-hidden rounded-sm bg-subtle">
							{#if user.quota_bytes}
								<div class="h-full rounded-sm bg-accent" style="width: {usagePercent(user)}%"></div>
							{/if}
						</div>
					</div>
					<span class="hidden font-mono text-[12px] text-ink-muted md:block">
						{user.last_login_at ? formatTimestamp(user.last_login_at) : 'Never'}
					</span>
					<span class="flex justify-end">
						<button
							type="button"
							class="rounded-md p-1.5 text-ink-faint hover:bg-surface hover:text-ink"
							aria-label="Manage {user.display_name}"
							title="Manage"
							onclick={(event) => openActions(event, user)}
						>
							<IconDots class="size-5" />
						</button>
					</span>
				</li>
			{/each}
		</ul>
	</div>
{/if}

<UserFormDialog open={isFormOpen} user={editingUser} onsaved={load} onclose={() => (isFormOpen = false)} />
<PendingInvites {invites} onchanged={loadInvites} />

<InviteDialog open={isInviteOpen} oncreated={loadInvites} onclose={() => (isInviteOpen = false)} />
<TemporaryPasswordDialog
	userName={passwordResetUser?.display_name ?? ''}
	{temporaryPassword}
	onclose={() => {
		temporaryPassword = null;
		passwordResetUser = null;
	}}
/>
{#if actionsMenu}
	<ContextMenu x={actionsMenu.x} y={actionsMenu.y} entries={actionsMenu.entries} onclose={() => (actionsMenu = null)} />
{/if}
<DeleteUserDialog user={deletingUser} candidates={allUsers} ondeleted={load} onclose={() => (deletingUser = null)} />
