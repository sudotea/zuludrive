<script lang="ts">
	import { onMount } from 'svelte';
	import IconPlus from '~icons/ph/plus';
	import IconWarning from '~icons/ph/warning';
	import { errorMessage } from '$lib/api/client';
	import { fetchServerSettings, saveServerSettings } from '$lib/api/admin';
	import {
		deleteSignInProvider,
		fetchSignInProviders,
		type SignInProviderList,
		type SignInProviderView
	} from '$lib/api/admin-configuration';
	import { confirmations } from '$lib/stores/confirmations.svelte';
	import { site } from '$lib/stores/site.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import Switch from '$lib/components/ui/Switch.svelte';
	import ProviderDialog from './ProviderDialog.svelte';
	import ProviderRow from './ProviderRow.svelte';

	let list = $state<SignInProviderList | null>(null);
	let passwordLoginEnabled = $state(true);
	let loadError = $state('');
	let isSavingPasswordSetting = $state(false);
	let isDialogOpen = $state(false);
	let editingProvider = $state<SignInProviderView | null>(null);

	onMount(async () => {
		try {
			const [providers, settings] = await Promise.all([fetchSignInProviders(), fetchServerSettings()]);
			list = providers;
			passwordLoginEnabled = settings.password_login_enabled;
		} catch (error) {
			loadError = errorMessage(error);
		}
	});

	const enabledProviderCount = $derived(list?.providers.filter((provider) => provider.enabled).length ?? 0);

	async function togglePasswordLogin() {
		const nextValue = !passwordLoginEnabled;
		if (!nextValue) {
			const confirmed = await confirmations.ask({
				title: 'Turn off password sign-in?',
				message:
					'People will have to use a sign-in provider. Admins can still sign in with their password, and open sign-up is closed while this is off.',
				confirmLabel: 'Turn off'
			});
			if (!confirmed) return;
		}
		isSavingPasswordSetting = true;
		try {
			const latest = await fetchServerSettings();
			const saved = await saveServerSettings({ ...latest, password_login_enabled: nextValue });
			passwordLoginEnabled = saved.password_login_enabled;
			await site.reload();
			toasts.show(nextValue ? 'Password sign-in turned on' : 'Password sign-in turned off');
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			isSavingPasswordSetting = false;
		}
	}

	function openDialog(provider: SignInProviderView | null) {
		editingProvider = provider;
		isDialogOpen = true;
	}

	async function removeProvider(provider: SignInProviderView) {
		const confirmed = await confirmations.ask({
			title: `Remove ${provider.display_name}?`,
			message: 'People who linked this provider will no longer be able to sign in with it.',
			confirmLabel: 'Remove',
			danger: true
		});
		if (!confirmed) return;
		try {
			await deleteSignInProvider(provider.id);
			list = await fetchSignInProviders();
			toasts.show(`${provider.display_name} removed`);
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}
</script>

{#if loadError}
	<FormError message={loadError} />
{:else if !list}
	<div class="space-y-3">
		<Skeleton class="h-20 rounded-md" />
		<Skeleton class="h-40 rounded-md" />
	</div>
{:else}
	<div class="mx-auto max-w-3xl space-y-4">
		<section class="rounded-md border border-line bg-surface p-4 sm:p-5">
			<div class="flex items-start justify-between gap-4">
				<div>
					<h2 class="text-[13px] font-semibold">Password sign-in</h2>
					<p class="mt-0.5 text-[12px] text-ink-muted">
						When off, people sign in only with the providers below. Admins can always use their password, so they cannot be locked out.
					</p>
				</div>
				<div class={isSavingPasswordSetting ? 'pointer-events-none opacity-60' : ''}>
					<Switch checked={passwordLoginEnabled} label="Allow password sign-in" onchange={togglePasswordLogin} />
				</div>
			</div>
			{#if !passwordLoginEnabled && enabledProviderCount === 0}
				<p class="mt-3 flex items-center gap-1.5 rounded-sm bg-danger-soft px-2 py-1.5 text-[12px] text-danger">
					<IconWarning class="size-4 shrink-0" />
					No sign-in provider is turned on, so only admins can sign in right now.
				</p>
			{/if}
		</section>

		<section class="rounded-md border border-line bg-surface">
			<header class="flex items-center justify-between gap-3 px-4 pt-4 pb-2 sm:px-5">
				<div>
					<h2 class="text-[13px] font-semibold">Sign-in providers</h2>
					<p class="text-[12px] text-ink-muted">OpenID Connect providers such as Google, Microsoft, Keycloak or Authentik</p>
				</div>
				<Button variant="primary" disabled={!list.public_url_set} onclick={() => openDialog(null)}>
					<IconPlus class="size-4" />
					Add provider
				</Button>
			</header>

			{#if !list.public_url_set}
				<p class="mx-4 mb-3 flex items-center gap-1.5 rounded-sm bg-subtle px-2 py-1.5 text-[12px] text-ink-muted sm:mx-5">
					<IconWarning class="size-4 shrink-0 text-ink-faint" />
					Set <code class="font-mono">public_url</code> in the server config to add sign-in providers.
				</p>
			{/if}

			{#if list.providers.length === 0}
				<p class="px-4 pb-4 text-[13px] text-ink-faint sm:px-5">No sign-in providers yet.</p>
			{:else}
				<ul class="p-1.5">
					{#each list.providers as provider (provider.id)}
						<ProviderRow {provider} onedit={() => openDialog(provider)} onremove={() => removeProvider(provider)} />
					{/each}
				</ul>
			{/if}
		</section>
	</div>
{/if}

<ProviderDialog
	open={isDialogOpen}
	provider={editingProvider}
	onsaved={(updated) => {
		list = updated;
		toasts.show('Sign-in provider saved');
	}}
	onclose={() => (isDialogOpen = false)}
/>
