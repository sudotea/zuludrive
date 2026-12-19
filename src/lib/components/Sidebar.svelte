<script lang="ts">
	import { page } from '$app/state';
	import IconClock from '~icons/ph/clock-counter-clockwise';
	import IconClockFill from '~icons/ph/clock-counter-clockwise-fill';
	import IconHardDrive from '~icons/ph/hard-drives';
	import IconHardDriveFill from '~icons/ph/hard-drives-fill';
	import IconImages from '~icons/ph/images';
	import IconImagesFill from '~icons/ph/images-fill';
	import IconStar from '~icons/ph/star';
	import IconStarFill from '~icons/ph/star-fill';
	import IconTrash from '~icons/ph/trash';
	import IconTrashFill from '~icons/ph/trash-fill';
	import IconUsers from '~icons/ph/users';
	import IconGroups from '~icons/ph/users-three';
	import IconGroupsFill from '~icons/ph/users-three-fill';
	import IconUsersFill from '~icons/ph/users-fill';
	import IconX from '~icons/ph/x';
	import { ROOT_ID } from '$lib/api/nodes';
	import { handleFolderDrop } from '$lib/files/drop-actions';
	import { DropTarget } from '$lib/files/drop-target.svelte';
	import type { IconComponent } from '$lib/files/menu';
	import { layout } from '$lib/stores/layout.svelte';
	import Logo from './Logo.svelte';
	import NewButton from './NewButton.svelte';
	import QuotaBar from './QuotaBar.svelte';
	import SidebarGroups from './SidebarGroups.svelte';
	import SidebarSavedSearches from './SidebarSavedSearches.svelte';
	import SidebarTags from './SidebarTags.svelte';

	type NavigationLink = {
		href: string;
		label: string;
		icon: IconComponent;
		activeIcon: IconComponent;
		isActive: (pathname: string) => boolean;
		dropFolderId?: string;
		showsGroupFolders?: boolean;
	};

	const dropTarget = new DropTarget();

	const placeLinks: NavigationLink[] = [
		{
			href: '/',
			label: 'My Drive',
			icon: IconHardDrive,
			activeIcon: IconHardDriveFill,
			isActive: (pathname) => pathname === '/' || pathname.startsWith('/folder/'),
			dropFolderId: ROOT_ID
		},
		{
			href: '/shared',
			label: 'Shared',
			icon: IconUsers,
			activeIcon: IconUsersFill,
			isActive: (pathname) => pathname === '/shared'
		},
		{
			href: '/groups',
			label: 'Groups',
			icon: IconGroups,
			activeIcon: IconGroupsFill,
			isActive: (pathname) => pathname === '/groups',
			showsGroupFolders: true
		}
	];

	const viewLinks: NavigationLink[] = [
		{
			href: '/recent',
			label: 'Recent',
			icon: IconClock,
			activeIcon: IconClockFill,
			isActive: (pathname) => pathname === '/recent'
		},
		{
			href: '/starred',
			label: 'Starred',
			icon: IconStar,
			activeIcon: IconStarFill,
			isActive: (pathname) => pathname === '/starred'
		},
		{
			href: '/photos',
			label: 'Photos',
			icon: IconImages,
			activeIcon: IconImagesFill,
			isActive: (pathname) => pathname === '/photos'
		}
	];

	const trashLink: NavigationLink = {
		href: '/trash',
		label: 'Trash',
		icon: IconTrash,
		activeIcon: IconTrashFill,
		isActive: (pathname) => pathname === '/trash'
	};


	const isCollapsed = $derived(layout.isSidebarCollapsed);
	const hiddenWhenCollapsed = $derived(isCollapsed ? 'md:hidden' : '');

	function linkClass(isActive: boolean, isDropTarget: boolean): string {
		const layoutClass = isCollapsed ? 'md:justify-center md:px-0' : '';
		const stateClass = isActive
			? 'bg-accent-soft font-semibold text-ink'
			: 'text-ink-muted hover:bg-subtle hover:text-ink';
		const dropClass = isDropTarget ? 'outline-2 -outline-offset-2 outline-accent' : '';
		return `relative flex h-8 items-center gap-2.5 rounded-md px-2.5 ${layoutClass} ${stateClass} ${dropClass}`;
	}
</script>

{#snippet navigationLink(link: NavigationLink)}
	{@const isActive = link.isActive(page.url.pathname)}
	{@const dropFolderId = link.dropFolderId}
	{@const LinkIcon = isActive ? link.activeIcon : link.icon}
	<a
		href={link.href}
		title={link.label}
		class={linkClass(isActive, dropFolderId !== undefined && dropTarget.isActive(dropFolderId))}
		aria-current={isActive ? 'page' : undefined}
		ondragover={(event) => dropFolderId && dropTarget.over(event, dropFolderId, true)}
		ondragleave={(event) => dropFolderId && dropTarget.leave(event, dropFolderId)}
		ondrop={(event) => dropFolderId && dropTarget.drop(event, dropFolderId, true, handleFolderDrop)}
	>
		<LinkIcon class="size-4 shrink-0 {isActive ? 'text-accent' : ''}" />
		<span class={hiddenWhenCollapsed}>{link.label}</span>
	</a>
	{#if link.showsGroupFolders}
		<div class={hiddenWhenCollapsed}>
			<SidebarGroups />
		</div>
	{/if}
{/snippet}

<aside
	class="fixed inset-y-0 left-0 z-40 flex w-64 shrink-0 flex-col bg-sidebar transition-[transform,width] duration-150 md:static md:z-auto md:translate-x-0 {layout.isMobileNavOpen
		? 'translate-x-0 shadow-menu'
		: '-translate-x-full'} {isCollapsed ? 'md:w-14' : 'md:w-52'}"
	aria-label="Sidebar"
>
	<div class="flex h-12 shrink-0 items-center gap-2 px-4 {isCollapsed ? 'md:justify-center md:px-0' : ''}">
		<a href="/" class="min-w-0 flex-1 {isCollapsed ? 'md:flex-none' : ''}">
			<Logo />
		</a>
		<button
			type="button"
			class="rounded-md p-1.5 text-ink-faint hover:bg-subtle hover:text-ink md:hidden"
			aria-label="Close menu"
			onclick={() => layout.closeMobileNav()}
		>
			<IconX class="size-4" />
		</button>
	</div>

	<div class="px-2.5 pb-3 {isCollapsed ? 'md:flex md:justify-center md:px-0' : ''}">
		<NewButton collapsedOnDesktop={isCollapsed} />
	</div>

	<div class="min-h-0 flex-1 overflow-y-auto pb-2">
		<nav class="flex flex-col gap-px px-2" aria-label="Locations">
			{#each placeLinks as link (link.href)}
				{@render navigationLink(link)}
			{/each}
		</nav>

		<nav class="mt-3 flex flex-col gap-px px-2" aria-label="Views">
			{#each viewLinks as link (link.href)}
				{@render navigationLink(link)}
			{/each}
		</nav>

		<div class={hiddenWhenCollapsed}>
			<SidebarSavedSearches />
			<SidebarTags />
		</div>
	</div>

	<nav class="shrink-0 px-2 pb-2" aria-label="Trash">
		{@render navigationLink(trashLink)}
	</nav>

	<div class="shrink-0 px-2.5 pb-2.5 {hiddenWhenCollapsed}">
		<QuotaBar />
	</div>
</aside>
