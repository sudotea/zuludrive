<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import IconCheckCircle from '~icons/ph/check-circle';
	import { errorMessage } from '$lib/api/client';
	import { fetchIdentities, startLinking, unlinkIdentity, type IdentityOverview, type SignInProvider } from '$lib/api/oidc';
	import { formatDateTime } from '$lib/format';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import SettingsGroup from '$lib/components/ui/SettingsGroup.svelte';
	import SettingsRow from '$lib/components/ui/SettingsRow.svelte';

	let overview = $state<IdentityOverview | null>(null);
	let busyProviderId = $state<string | null>(null);

	async function load() {
		try {
			overview = await fetchIdentities();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	onMount(() => {
		const linkError = page.url.searchParams.get('link_error');
		const linkedProvider = page.url.searchParams.get('linked');
		if (linkError) toasts.show(linkError, 'error');
		if (linkedProvider) toasts.show('Account linked');
		load();
	});

	function linkedFor(provider: SignInProvider) {
		return overview?.linked.find((identity) => identity.provider_id === provider.id);
	}

	async function handleLink(provider: SignInProvider) {
		busyProviderId = provider.id;
		try {
			const started = await startLinking(provider.id);
			window.location.href = started.redirect_url;
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
			busyProviderId = null;
		}
	}

	async function handleUnlink(provider: SignInProvider, identityId: string) {
		busyProviderId = provider.id;
		try {
			await unlinkIdentity(identityId);
			toasts.show(`${provider.display_name} unlinked`);
			await load();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			busyProviderId = null;
		}
	}
</script>

{#if overview && overview.providers.length > 0}
	<SettingsGroup title="Linked accounts" description="Sign in with another account instead of your password">
		{#each overview.providers as provider (provider.id)}
			{@const linked = linkedFor(provider)}
			<SettingsRow
				label={provider.display_name}
				hint={linked
					? `${linked.email ?? 'Linked'}, last used ${linked.last_used_at ? formatDateTime(linked.last_used_at) : 'never'}`
					: 'Not linked'}
			>
				{#if linked}
					<div class="flex items-center gap-1.5">
						<IconCheckCircle class="size-4 text-success" />
						<Button disabled={busyProviderId === provider.id} onclick={() => handleUnlink(provider, linked.id)}>Unlink</Button>
					</div>
				{:else}
					<Button disabled={busyProviderId === provider.id} onclick={() => handleLink(provider)}>Link</Button>
				{/if}
			</SettingsRow>
		{/each}
	</SettingsGroup>
{/if}
