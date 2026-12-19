<script lang="ts">
	import { onMount } from 'svelte';
	import IconCopy from '~icons/ph/copy';
	import { errorMessage } from '$lib/api/client';
	import { beginAuthenticatorSetup, confirmAuthenticator, type AuthenticatorSetup } from '$lib/api/two-factor';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	type Props = {
		onenabled: (recoveryCodes: string[]) => void;
		oncancel?: () => void;
	};

	let { onenabled, oncancel }: Props = $props();

	let setup = $state<AuthenticatorSetup | null>(null);
	let code = $state('');
	let formError = $state('');
	let isConfirming = $state(false);

	const steps = [
		'Open an authenticator app such as Aegis, 2FAS, Google Authenticator or 1Password',
		'Scan the QR code below with the app',
		'Type the 6-digit code the app shows'
	];

	const groupedSecret = $derived(setup?.secret.match(/.{1,4}/g)?.join(' ') ?? '');

	onMount(async () => {
		try {
			setup = await beginAuthenticatorSetup();
		} catch (error) {
			formError = errorMessage(error);
		}
	});

	async function copySecret() {
		if (!setup) return;
		await navigator.clipboard.writeText(setup.secret);
		toasts.show('Setup key copied');
	}

	async function handleConfirm(event: SubmitEvent) {
		event.preventDefault();
		isConfirming = true;
		formError = '';
		try {
			const result = await confirmAuthenticator(code);
			onenabled(result.recovery_codes);
		} catch (error) {
			formError = errorMessage(error);
			code = '';
		} finally {
			isConfirming = false;
		}
	}
</script>

<div class="space-y-4">
	<ol class="space-y-2">
		{#each steps as step, stepIndex (step)}
			<li class="flex items-start gap-2.5">
				<span
					class="flex size-5 shrink-0 items-center justify-center rounded-sm bg-accent-soft font-mono text-[11px] font-semibold text-accent"
				>
					{stepIndex + 1}
				</span>
				<span class="pt-px text-ink-muted">{step}</span>
			</li>
		{/each}
	</ol>

	<div class="flex flex-col items-center gap-3 rounded-md border border-line bg-field p-4">
		{#if setup}
			<div
				class="size-44 overflow-hidden rounded-sm border border-line bg-white p-1.5 [&>svg]:size-full"
				aria-label="QR code for your authenticator app"
			>
				{@html setup.qr_code_svg}
			</div>
			<div class="w-full">
				<p class="mb-1 text-center text-[11px] text-ink-faint">Can't scan it? Enter this key instead</p>
				<div class="flex items-center gap-1 rounded-md border border-line bg-surface py-1 pr-1 pl-2.5">
					<p class="min-w-0 flex-1 font-mono text-[12px] leading-5 tracking-wide break-normal tabular-nums">{groupedSecret}</p>
					<button
						type="button"
						class="shrink-0 rounded-sm p-1.5 text-ink-muted hover:bg-subtle hover:text-ink"
						aria-label="Copy setup key"
						title="Copy setup key"
						onclick={copySecret}
					>
						<IconCopy class="size-4" />
					</button>
				</div>
				<a href={setup.provisioning_url} class="mt-2 block text-center text-xs text-accent hover:underline sm:hidden">
					Open in authenticator app
				</a>
			</div>
		{:else if !formError}
			<Skeleton class="size-44 rounded-sm" />
			<Skeleton class="h-8 w-full rounded-md" />
		{/if}
	</div>

	<form class="space-y-3" onsubmit={handleConfirm}>
		<label class="flex flex-col gap-1.5">
			<span class="text-xs font-medium text-ink-muted">6-digit code from the app</span>
			<input
				bind:value={code}
				inputmode="numeric"
				autocomplete="one-time-code"
				maxlength="7"
				placeholder="000000"
				required
				class="{INPUT_CLASS} h-10 text-center font-mono text-lg tracking-[0.4em]"
			/>
		</label>
		{#if formError}
			<FormError message={formError} />
		{/if}
		<div class="flex gap-2">
			{#if oncancel}
				<Button class="flex-1" onclick={oncancel}>Cancel</Button>
			{/if}
			<Button type="submit" variant="primary" class="h-8 flex-1" disabled={isConfirming || !setup}>
				{isConfirming ? 'Checking...' : 'Turn on two-step sign-in'}
			</Button>
		</div>
	</form>
</div>
