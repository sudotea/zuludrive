<script lang="ts">
	import type { Snippet } from 'svelte';
	import { onMount } from 'svelte';
	import { afterNavigate } from '$app/navigation';
	import { connectLiveEvents, disconnectLiveEvents } from '$lib/stores/live-events';
	import IconMenu from '~icons/ph/list';
	import IconSidebar from '~icons/ph/sidebar-simple';
	import { layout } from '$lib/stores/layout.svelte';
	import ConflictDialog from '$lib/components/files/ConflictDialog.svelte';
	import UploadPanel from '$lib/components/files/UploadPanel.svelte';
	import AnnouncementBanner from './AnnouncementBanner.svelte';
	import PreviewViewer from '$lib/components/preview/PreviewViewer.svelte';
	import GlobalConfirmDialog from '$lib/components/ui/GlobalConfirmDialog.svelte';
	import LockDialog from '$lib/components/files/LockDialog.svelte';
	import Toaster from '$lib/components/ui/Toaster.svelte';
	import NewButton from './NewButton.svelte';
	import SearchBar from './SearchBar.svelte';
	import Sidebar from './Sidebar.svelte';
	import NotificationBell from './NotificationBell.svelte';
	import ThemeToggle from './ThemeToggle.svelte';
	import UserMenu from './UserMenu.svelte';

	let { children }: { children: Snippet } = $props();

	const headerButtonClass = 'rounded-md p-1.5 text-ink-muted hover:bg-subtle hover:text-ink';

	afterNavigate(() => layout.closeMobileNav());

	onMount(() => {
		connectLiveEvents();
		return disconnectLiveEvents;
	});
</script>

<div class="flex h-dvh overflow-hidden bg-sidebar">
	{#if layout.isMobileNavOpen}
		<button
			type="button"
			class="fixed inset-0 z-30 bg-black/40 md:hidden"
			aria-label="Close menu"
			onclick={() => layout.closeMobileNav()}
		></button>
	{/if}

	<Sidebar />

	<div class="flex min-w-0 flex-1 flex-col">
		<header class="flex h-12 shrink-0 items-center gap-1.5 px-2 sm:px-3">
			<button
				type="button"
				class="{headerButtonClass} md:hidden"
				aria-label="Open menu"
				onclick={() => layout.openMobileNav()}
			>
				<IconMenu class="size-4" />
			</button>
			<button
				type="button"
				class="{headerButtonClass} hidden md:inline-flex"
				aria-label={layout.isSidebarCollapsed ? 'Expand sidebar' : 'Collapse sidebar'}
				title={layout.isSidebarCollapsed ? 'Expand sidebar' : 'Collapse sidebar'}
				onclick={() => layout.toggleSidebar()}
			>
				<IconSidebar class="size-4" />
			</button>

			<div class="flex min-w-0 flex-1 md:pr-8">
				<SearchBar />
			</div>

			<NotificationBell />
			<ThemeToggle />
			<UserMenu />
		</header>

		<AnnouncementBanner />

		<main
			class="min-h-0 flex-1 overflow-hidden border-line bg-canvas md:mr-2 md:mb-2 md:rounded-md md:border"
		>
			{@render children()}
		</main>
	</div>
</div>

<NewButton variant="floating" />
<UploadPanel />
<ConflictDialog />
<PreviewViewer />
<GlobalConfirmDialog />
<LockDialog />
<Toaster />
