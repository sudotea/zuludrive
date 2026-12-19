<script lang="ts">
	import '../app.css';
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import IconLoader from '~icons/ph/circle-notch';
	import { errorMessage } from '$lib/api/client';
	import { fetchSetupStatus } from '$lib/api/setup';
	import { session } from '$lib/stores/session.svelte';
	import { preferences } from '$lib/stores/preferences.svelte';
	import { site } from '$lib/stores/site.svelte';
	import AppShell from '$lib/components/AppShell.svelte';
	import GlobalConfirmDialog from '$lib/components/ui/GlobalConfirmDialog.svelte';
	import LockDialog from '$lib/components/files/LockDialog.svelte';
	import Toaster from '$lib/components/ui/Toaster.svelte';
	import AppShellSkeleton from '$lib/components/AppShellSkeleton.svelte';
	import AdminShell from '$lib/components/admin/AdminShell.svelte';
	import TwoFactorRequiredScreen from '$lib/components/two-factor/TwoFactorRequiredScreen.svelte';
	import PasswordChangeScreen from '$lib/components/PasswordChangeScreen.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';

	let { children } = $props();

	preferences.init();

	$effect(() => {
		const followsSite = site.brandColorForEveryone || preferences.current.accent === 'site';
		document.documentElement.dataset.accent = followsSite ? site.brandColor : preferences.current.accent;
	});

	const PUBLIC_PATHS = ['/login', '/setup', '/forgot-password', '/reset-password', '/invite', '/signup'];
	const SHARE_PATH_PREFIX = '/s/';

	function isShareLink(pathname: string): boolean {
		return pathname.startsWith(SHARE_PATH_PREFIX);
	}

	let isReady = $state(false);
	let startupError = $state('');

	const isAdminPage = $derived(page.url.pathname.startsWith('/admin') && session.user?.is_admin === true);
	const FULL_PAGE_PATH_PREFIXES = ['/edit/', '/office/', '/draw/'];
	const isFullPage = $derived(FULL_PAGE_PATH_PREFIXES.some((prefix) => page.url.pathname.startsWith(prefix)));

	const isPublicPage = $derived(
		PUBLIC_PATHS.includes(page.url.pathname) || isShareLink(page.url.pathname)
	);

	async function routeForCurrentState(): Promise<string | null> {
		const currentPath = page.url.pathname;
		if (isShareLink(currentPath)) {
			return null;
		}
		const setupStatus = await fetchSetupStatus();

		if (setupStatus.needs_setup) {
			return currentPath === '/setup' ? null : '/setup';
		}

		await session.load();
		const isOnPublicPage = PUBLIC_PATHS.includes(currentPath);

		if (!session.isSignedIn && !isOnPublicPage) {
			return '/login';
		}
		if (session.isSignedIn && isOnPublicPage) {
			return '/';
		}
		return null;
	}

	onMount(async () => {
		site.load();
		try {
			const redirectPath = await routeForCurrentState();
			if (redirectPath) {
				await goto(redirectPath, { replaceState: true });
			}
		} catch (error) {
			startupError = errorMessage(error);
		} finally {
			isReady = true;
		}
	});
</script>

{#if startupError}
	<main class="flex min-h-screen items-center justify-center p-4">
		<div class="w-full max-w-sm">
			<FormError message={startupError} />
		</div>
	</main>
{:else if isReady}
	{#if isPublicPage}
		{@render children()}
	{:else if session.needsPasswordChange}
		<PasswordChangeScreen />
	{:else if session.needsTwoFactorSetup}
		<TwoFactorRequiredScreen />
	{:else if isFullPage}
		{@render children()}
		<GlobalConfirmDialog />
		<LockDialog />
		<Toaster />
	{:else if isAdminPage}
		<AdminShell>
			{@render children()}
		</AdminShell>
	{:else}
		<AppShell>
			{@render children()}
		</AppShell>
	{/if}
{:else if isPublicPage}
	<main class="flex min-h-dvh items-center justify-center bg-sidebar">
		<IconLoader class="size-5 animate-spin text-ink-faint" />
	</main>
{:else}
	<AppShellSkeleton />
{/if}
