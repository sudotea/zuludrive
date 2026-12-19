<script lang="ts">
	import IconCopy from '~icons/ph/copy';
	import IconPencil from '~icons/ph/pencil-simple';
	import IconSignIn from '~icons/ph/sign-in';
	import IconTrash from '~icons/ph/trash';
	import type { SignInProviderView } from '$lib/api/admin-configuration';
	import { toasts } from '$lib/stores/toasts.svelte';

	type Props = {
		provider: SignInProviderView;
		onedit: () => void;
		onremove: () => void;
	};

	let { provider, onedit, onremove }: Props = $props();

	const isFromConfigFile = $derived(provider.source === 'config_file');

	async function copyCallbackUrl() {
		if (!provider.callback_url) return;
		try {
			await navigator.clipboard.writeText(provider.callback_url);
			toasts.show('Callback URL copied');
		} catch {
			toasts.show('Could not copy the callback URL', 'error');
		}
	}
</script>

<li class="flex items-start gap-3 rounded-sm px-2.5 py-2 hover:bg-subtle/60">
	<IconSignIn class="mt-0.5 size-4 shrink-0 {provider.enabled ? 'text-accent' : 'text-ink-faint'}" />
	<div class="min-w-0 flex-1">
		<p class="flex flex-wrap items-center gap-1.5">
			<span class="font-medium">{provider.display_name}</span>
			<span class="rounded-sm bg-subtle px-1.5 py-0.5 font-mono text-[10px] text-ink-muted">{provider.id}</span>
			{#if isFromConfigFile}
				<span class="rounded-sm bg-subtle px-1.5 py-0.5 text-[10px] text-ink-muted">Config file</span>
			{/if}
			{#if !provider.enabled}
				<span class="rounded-sm bg-subtle px-1.5 py-0.5 text-[10px] text-ink-faint">Off</span>
			{/if}
			{#if provider.auto_create_accounts}
				<span class="rounded-sm bg-accent-soft px-1.5 py-0.5 text-[10px] text-accent">Creates accounts</span>
			{/if}
		</p>
		<p class="truncate font-mono text-[11px] text-ink-faint">{provider.issuer_url}</p>
		{#if provider.callback_url}
			<button
				type="button"
				class="mt-0.5 flex max-w-full items-center gap-1 font-mono text-[11px] text-ink-muted hover:text-ink"
				title="Copy the callback URL to paste into the provider's settings"
				onclick={copyCallbackUrl}
			>
				<IconCopy class="size-3.5 shrink-0" />
				<span class="truncate">{provider.callback_url}</span>
			</button>
		{/if}
	</div>
	{#if !isFromConfigFile}
		<div class="flex shrink-0 gap-0.5">
			<button
				type="button"
				class="rounded-sm p-1 text-ink-faint hover:bg-subtle hover:text-ink"
				aria-label="Edit {provider.display_name}"
				title="Edit"
				onclick={onedit}
			>
				<IconPencil class="size-4" />
			</button>
			<button
				type="button"
				class="rounded-sm p-1 text-ink-faint hover:bg-danger-soft hover:text-danger"
				aria-label="Remove {provider.display_name}"
				title="Remove"
				onclick={onremove}
			>
				<IconTrash class="size-4" />
			</button>
		</div>
	{/if}
</li>
