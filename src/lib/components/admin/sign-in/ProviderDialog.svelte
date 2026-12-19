<script lang="ts">
	import { errorMessage } from '$lib/api/client';
	import {
		createSignInProvider,
		updateSignInProvider,
		type SignInProviderInput,
		type SignInProviderList,
		type SignInProviderView
	} from '$lib/api/admin-configuration';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import FormField from '$lib/components/ui/FormField.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	type Props = {
		open: boolean;
		provider: SignInProviderView | null;
		onsaved: (list: SignInProviderList) => void;
		onclose: () => void;
	};

	let { open, provider, onsaved, onclose }: Props = $props();

	let providerId = $state('');
	let displayName = $state('');
	let issuerUrl = $state('');
	let clientId = $state('');
	let clientSecret = $state('');
	let autoCreateAccounts = $state(false);
	let isEnabled = $state(true);
	let formError = $state('');
	let isSaving = $state(false);

	const isEditing = $derived(provider !== null);

	$effect(() => {
		if (!open) return;
		providerId = provider?.id ?? '';
		displayName = provider?.display_name ?? '';
		issuerUrl = provider?.issuer_url ?? '';
		clientId = provider?.client_id ?? '';
		clientSecret = '';
		autoCreateAccounts = provider?.auto_create_accounts ?? false;
		isEnabled = provider?.enabled ?? true;
		formError = '';
	});

	function suggestId() {
		if (isEditing || providerId) return;
		providerId = displayName
			.toLowerCase()
			.replace(/[^a-z0-9]+/g, '-')
			.replace(/^-+|-+$/g, '')
			.slice(0, 40);
	}

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		isSaving = true;
		formError = '';
		const input: SignInProviderInput = {
			display_name: displayName,
			issuer_url: issuerUrl,
			client_id: clientId,
			client_secret: clientSecret || undefined,
			auto_create_accounts: autoCreateAccounts,
			enabled: isEnabled
		};
		try {
			const list = provider
				? await updateSignInProvider(provider.id, input)
				: await createSignInProvider({ ...input, id: providerId });
			onsaved(list);
			onclose();
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isSaving = false;
		}
	}
</script>

<Dialog {open} title={isEditing ? `Edit ${provider?.display_name}` : 'Add sign-in provider'} {onclose} size="lg">
	<form id="provider-form" class="space-y-3" onsubmit={handleSubmit}>
		<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
			<FormField label="Button label" hint="Shown as Sign in with ...">
				<input bind:value={displayName} onblur={suggestId} required maxlength="60" placeholder="Company account" class={INPUT_CLASS} />
			</FormField>
			<FormField label="ID" hint={isEditing ? 'Cannot be changed' : 'Lowercase letters, digits and dashes; part of the callback URL'}>
				<input
					bind:value={providerId}
					disabled={isEditing}
					required
					maxlength="40"
					pattern="[a-z0-9-]+"
					placeholder="company"
					class="{INPUT_CLASS} font-mono"
				/>
			</FormField>
		</div>
		<FormField label="Issuer URL" hint="The provider's base address, for example https://accounts.google.com">
			<input bind:value={issuerUrl} required type="url" placeholder="https://login.example.com/realms/main" class={INPUT_CLASS} />
		</FormField>
		<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
			<FormField label="Client ID">
				<input bind:value={clientId} required autocomplete="off" class="{INPUT_CLASS} font-mono" />
			</FormField>
			<FormField label="Client secret" hint={isEditing ? 'Leave empty to keep the saved secret' : 'Stored encrypted'}>
				<input
					bind:value={clientSecret}
					type="password"
					autocomplete="new-password"
					required={!isEditing}
					placeholder={isEditing ? 'Unchanged' : ''}
					class="{INPUT_CLASS} font-mono"
				/>
			</FormField>
		</div>
		<label class="flex items-start gap-2">
			<input type="checkbox" bind:checked={autoCreateAccounts} class="mt-0.5 accent-accent" />
			<span>
				Create accounts on first sign-in
				<span class="block text-[11px] text-ink-faint">Anyone who can sign in with this provider gets an account. Leave off to only let people link it from Settings.</span>
			</span>
		</label>
		<label class="flex items-center gap-2">
			<input type="checkbox" bind:checked={isEnabled} class="accent-accent" />
			Show this provider on the sign-in page
		</label>
		{#if formError}
			<FormError message={formError} />
		{/if}
	</form>

	{#snippet footer()}
		<Button onclick={onclose} disabled={isSaving}>Cancel</Button>
		<Button type="submit" form="provider-form" variant="primary" disabled={isSaving}>
			{isSaving ? 'Saving...' : isEditing ? 'Save changes' : 'Add provider'}
		</Button>
	{/snippet}
</Dialog>
