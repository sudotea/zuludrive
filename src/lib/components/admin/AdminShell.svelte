<script lang="ts">
	import type { Snippet } from 'svelte';
	import { page } from '$app/state';
	import IconArrowLeft from '~icons/ph/arrow-left';
	import IconShield from '~icons/ph/shield-check-fill';
	import Logo from '$lib/components/Logo.svelte';
	import ThemeToggle from '$lib/components/ThemeToggle.svelte';
	import UserMenu from '$lib/components/UserMenu.svelte';
	import GlobalConfirmDialog from '$lib/components/ui/GlobalConfirmDialog.svelte';
	import Toaster from '$lib/components/ui/Toaster.svelte';
	import AdminNav from './AdminNav.svelte';
	import { adminTabFromUrl } from './admin-tabs';

	let { children }: { children: Snippet } = $props();

	const activeTab = $derived(adminTabFromUrl(page.url));

	import PageHead from '$lib/components/PageHead.svelte';
</script>

<PageHead title="{activeTab.label} - Admin" description={activeTab.description} />

<div class="flex h-dvh flex-col overflow-hidden bg-sidebar md:flex-row">
	<aside class="flex shrink-0 flex-col md:min-h-0 md:w-56" aria-label="Admin">
		<div class="flex h-14 shrink-0 items-center gap-2 px-4">
			<a href="/admin" class="flex min-w-0 items-center gap-2">
				<Logo />
				<span class="flex items-center gap-1 rounded-sm bg-accent px-1.5 py-0.5 font-mono text-[10px] font-semibold text-accent-foreground uppercase">
					<IconShield class="size-3" />
					admin
				</span>
			</a>
			<div class="ml-auto flex items-center gap-1 md:hidden">
				<ThemeToggle />
				<UserMenu />
			</div>
		</div>

		<div class="min-h-0 md:flex-1 md:overflow-y-auto md:pb-2">
			<AdminNav activeTabId={activeTab.id} />
		</div>

		<div class="hidden shrink-0 p-3 md:block">
			<a
				href="/"
				class="flex h-9 items-center gap-2 rounded-md border border-line bg-surface px-3 font-medium text-ink hover:bg-subtle"
			>
				<IconArrowLeft class="size-4 text-ink-muted" />
				Back to drive
			</a>
		</div>
	</aside>

	<div class="flex min-h-0 min-w-0 flex-1 flex-col">
		<header class="flex shrink-0 items-center gap-3 px-4 py-3 md:h-14 md:px-6 md:py-0">
			<div class="min-w-0 flex-1">
				<h1 class="truncate text-base font-semibold tracking-tight">{activeTab.label}</h1>
				<p class="truncate text-xs text-ink-faint">{activeTab.description}</p>
			</div>
			<a href="/" class="rounded-md px-2 py-1 text-xs text-ink-muted hover:bg-subtle hover:text-ink md:hidden">Back to drive</a>
			<div class="hidden items-center gap-1 md:flex">
				<ThemeToggle />
				<UserMenu />
			</div>
		</header>

		<main class="min-h-0 flex-1 overflow-y-auto border-line bg-canvas px-4 py-5 sm:px-6 md:mr-2 md:mb-2 md:rounded-md md:border lg:px-8 lg:py-7">
			{@render children()}
		</main>
	</div>
</div>

<GlobalConfirmDialog />
<Toaster />
