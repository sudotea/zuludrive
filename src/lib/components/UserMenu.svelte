<script lang="ts">
	import { goto } from '$app/navigation';
	import IconChevronDown from '~icons/ph/caret-down';
	import IconLogOut from '~icons/ph/sign-out';
	import IconShield from '~icons/ph/shield-check';
	import IconMoon from '~icons/ph/moon';
	import IconSun from '~icons/ph/sun';
	import { session } from '$lib/stores/session.svelte';
	import { preferences } from '$lib/stores/preferences.svelte';
	import IconGear from '~icons/ph/gear';
	import UserAvatar from './UserAvatar.svelte';

	let isOpen = $state(false);
	let isSigningOut = $state(false);
	let menuElement: HTMLDivElement | undefined = $state();

	const user = $derived(session.user);

	function handlePointerDown(event: PointerEvent) {
		if (isOpen && menuElement && !menuElement.contains(event.target as Node)) {
			isOpen = false;
		}
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape') {
			isOpen = false;
		}
	}

	async function signOut() {
		isSigningOut = true;
		try {
			await session.signOut();
		} finally {
			isSigningOut = false;
			isOpen = false;
			await goto('/login', { replaceState: true });
		}
	}
</script>

<svelte:window onpointerdown={handlePointerDown} onkeydown={handleKeydown} />

{#if user}
	<div class="relative" bind:this={menuElement}>
		<button
			type="button"
			class="flex items-center gap-1.5 rounded-md py-0.5 pr-1 pl-0.5 hover:bg-subtle"
			aria-haspopup="menu"
			aria-expanded={isOpen}
			onclick={() => (isOpen = !isOpen)}
		>
			<UserAvatar name={user.display_name || user.email} avatarUrl={user.avatar_url} />
			<span class="hidden max-w-40 truncate font-medium sm:inline">{user.display_name}</span>
			<IconChevronDown class="hidden size-3.5 text-ink-faint sm:block" />
		</button>

		{#if isOpen}
			<div
				role="menu"
				class="absolute top-full right-0 z-50 mt-1.5 w-64 overflow-hidden rounded-md border border-line bg-surface shadow-menu"
			>
				<div class="flex items-center gap-2.5 bg-sidebar px-3 py-3">
					<UserAvatar name={user.display_name || user.email} avatarUrl={user.avatar_url} size="medium" />
					<div class="min-w-0 flex-1">
						<div class="flex items-center gap-1.5">
							<p class="truncate font-semibold">{user.display_name}</p>
							{#if user.is_admin}
								<span
									class="inline-flex shrink-0 items-center gap-0.5 rounded-sm bg-accent-soft px-1 py-0.5 text-[10px] font-semibold tracking-wide text-accent uppercase"
									title="Administrator"
								>
									<IconShield class="size-3" />
									Admin
								</span>
							{/if}
						</div>
						<p class="truncate text-xs text-ink-faint">{user.email}</p>
					</div>
				</div>

				<div class="p-1">
					<a
						href="/settings"
						role="menuitem"
						class="flex w-full items-center gap-2 rounded-sm px-2.5 py-1.5 text-left text-ink hover:bg-subtle"
						onclick={() => (isOpen = false)}
					>
						<IconGear class="size-4 text-ink-muted" />
						Settings
					</a>
					{#if user.is_admin}
						<a
							href="/admin"
							role="menuitem"
							class="flex w-full items-center gap-2 rounded-sm px-2.5 py-1.5 text-left text-ink hover:bg-subtle"
							onclick={() => (isOpen = false)}
						>
							<IconShield class="size-4 text-ink-muted" />
							Admin panel
						</a>
					{/if}
					<button
						type="button"
						role="menuitem"
						class="flex w-full items-center gap-2 rounded-sm px-2.5 py-1.5 text-left text-ink hover:bg-subtle"
						onclick={() => preferences.toggleTheme()}
					>
						{#if preferences.isDark}
							<IconSun class="size-4 text-ink-muted" />
						{:else}
							<IconMoon class="size-4 text-ink-muted" />
						{/if}
						<span class="flex-1">Appearance</span>
						<span class="text-xs text-ink-faint">{preferences.isDark ? 'Dark' : 'Light'}</span>
					</button>
					<button
						type="button"
						role="menuitem"
						class="flex w-full items-center gap-2 rounded-sm px-2.5 py-1.5 text-left text-ink hover:bg-danger-soft hover:text-danger"
						disabled={isSigningOut}
						onclick={signOut}
					>
						<IconLogOut class="size-4" />
						Sign out
					</button>
				</div>
			</div>
		{/if}
	</div>
{/if}
