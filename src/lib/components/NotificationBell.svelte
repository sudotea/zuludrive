<script lang="ts">
	import { goto } from '$app/navigation';
	import IconBell from '~icons/ph/bell';
	import IconChecks from '~icons/ph/checks';
	import type { NotificationItem } from '$lib/api/notifications';
	import { formatTimestamp } from '$lib/format';
	import { notifications } from '$lib/stores/notifications.svelte';
	import UserAvatar from './UserAvatar.svelte';

	let isOpen = $state(false);
	let container: HTMLDivElement | undefined = $state();

	function handleWindowClick(event: MouseEvent) {
		if (isOpen && container && !container.contains(event.target as Node)) {
			isOpen = false;
		}
	}

	async function openNotification(notification: NotificationItem) {
		isOpen = false;
		await notifications.markRead(notification);
		if (notification.link) {
			await goto(notification.link);
		}
	}
</script>

<svelte:window onclick={handleWindowClick} onkeydown={(event) => event.key === 'Escape' && (isOpen = false)} />

<div class="relative" bind:this={container}>
	<button
		type="button"
		class="relative rounded-md p-1.5 text-ink-muted hover:bg-subtle hover:text-ink"
		aria-label="Notifications{notifications.unreadCount ? `, ${notifications.unreadCount} unread` : ''}"
		aria-expanded={isOpen}
		title="Notifications"
		onclick={() => (isOpen = !isOpen)}
	>
		<IconBell class="size-4" />
		{#if notifications.unreadCount > 0}
			<span
				class="absolute -top-0.5 -right-0.5 flex h-4 min-w-4 items-center justify-center rounded-full bg-danger px-1 font-mono text-[9px] font-bold text-white"
			>
				{notifications.unreadCount > 99 ? '99+' : notifications.unreadCount}
			</span>
		{/if}
	</button>

	{#if isOpen}
		<div
			class="absolute top-full right-0 z-50 mt-1.5 flex max-h-[70vh] w-80 flex-col overflow-hidden rounded-md border border-line bg-surface shadow-menu sm:w-96"
			role="dialog"
			aria-label="Notifications"
		>
			<header class="flex items-center justify-between gap-2 px-3.5 py-2.5">
				<h2 class="text-[13px] font-semibold">Notifications</h2>
				{#if notifications.unreadCount > 0}
					<button
						type="button"
						class="flex items-center gap-1 rounded-sm px-1.5 py-0.5 text-xs text-accent hover:bg-subtle"
						onclick={() => notifications.markAllRead()}
					>
						<IconChecks class="size-3.5" />
						Mark all read
					</button>
				{/if}
			</header>
			{#if notifications.items.length === 0}
				<p class="px-3.5 pb-6 pt-2 text-center text-xs text-ink-faint">You are all caught up</p>
			{:else}
				<ul class="min-h-0 flex-1 overflow-y-auto p-1">
					{#each notifications.items as notification (notification.id)}
						<li>
							<button
								type="button"
								class="flex w-full items-start gap-2.5 rounded-md px-2.5 py-2 text-left hover:bg-subtle {notification.is_read
									? ''
									: 'bg-accent-soft/50'}"
								onclick={() => openNotification(notification)}
							>
								{#if notification.actor_name}
									<UserAvatar name={notification.actor_name} avatarUrl={notification.actor_avatar_url} />
								{:else}
									<span class="flex size-7 shrink-0 items-center justify-center rounded-full bg-subtle text-ink-muted">
										<IconBell class="size-3.5" />
									</span>
								{/if}
								<span class="min-w-0 flex-1">
									<span class="block text-[13px] leading-snug {notification.is_read ? 'text-ink-muted' : 'font-medium'}">
										{notification.title}
									</span>
									{#if notification.body}
										<span class="block truncate text-xs text-ink-faint">{notification.body}</span>
									{/if}
									<span class="block font-mono text-[10px] text-ink-faint">{formatTimestamp(notification.created_at)}</span>
								</span>
								{#if !notification.is_read}
									<span class="mt-1.5 size-2 shrink-0 rounded-full bg-accent" aria-label="Unread"></span>
								{/if}
							</button>
						</li>
					{/each}
				</ul>
			{/if}
		</div>
	{/if}
</div>
