<script lang="ts">
	import IconFingerprint from '~icons/ph/fingerprint';
	import IconPencilSimple from '~icons/ph/pencil-simple';
	import IconTrash from '~icons/ph/trash';
	import { errorMessage } from '$lib/api/client';
	import { removePasskey, renamePasskey, type PasskeySummary } from '$lib/api/passkeys';
	import { formatDateTime } from '$lib/format';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	type Props = {
		passkey: PasskeySummary;
		needsPassword: boolean;
		onchanged: () => void;
	};

	let { passkey, needsPassword, onchanged }: Props = $props();

	let mode = $state<'view' | 'rename' | 'remove'>('view');
	let name = $state('');
	let password = $state('');
	let actionError = $state('');
	let isWorking = $state(false);

	function open(next: 'rename' | 'remove') {
		mode = next;
		name = passkey.name;
		password = '';
		actionError = '';
	}

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		isWorking = true;
		actionError = '';
		try {
			if (mode === 'rename') {
				await renamePasskey(passkey.id, name);
				toasts.show('Passkey renamed');
			} else {
				await removePasskey(passkey.id, needsPassword ? password : null);
				toasts.show('Passkey removed');
			}
			mode = 'view';
			onchanged();
		} catch (error) {
			actionError = errorMessage(error);
		} finally {
			isWorking = false;
		}
	}
</script>

<li class="rounded-sm px-2 py-1.5 hover:bg-subtle">
	<div class="flex items-center gap-2.5">
		<IconFingerprint class="size-5 shrink-0 text-ink-muted" />
		<div class="min-w-0 flex-1">
			<p class="truncate">{passkey.name}</p>
			<p class="truncate font-mono text-[10px] text-ink-faint">
				added {formatDateTime(passkey.created_at)}, {passkey.last_used_at
					? `last used ${formatDateTime(passkey.last_used_at)}`
					: 'not used yet'}
			</p>
		</div>
		<button
			type="button"
			class="rounded-sm p-1 text-ink-faint hover:bg-surface hover:text-ink"
			aria-label="Rename passkey"
			title="Rename"
			onclick={() => open('rename')}
		>
			<IconPencilSimple class="size-4" />
		</button>
		<button
			type="button"
			class="rounded-sm p-1 text-ink-faint hover:bg-danger-soft hover:text-danger"
			aria-label="Remove passkey"
			title="Remove"
			onclick={() => open('remove')}
		>
			<IconTrash class="size-4" />
		</button>
	</div>

	{#if mode !== 'view'}
		<form class="mt-2 space-y-2 rounded-md border border-line bg-field p-2.5" onsubmit={submit}>
			{#if mode === 'rename'}
				<input bind:value={name} required maxlength="64" aria-label="Passkey name" class={INPUT_CLASS} />
			{:else}
				<p class="text-xs text-ink-muted">
					Remove this passkey? You will not be able to sign in with it any more. Also delete it from your device or password
					manager.
				</p>
				{#if needsPassword}
					<input
						type="password"
						bind:value={password}
						required
						autocomplete="current-password"
						placeholder="Current password"
						class={INPUT_CLASS}
					/>
				{/if}
			{/if}
			{#if actionError}
				<FormError message={actionError} />
			{/if}
			<div class="flex justify-end gap-1.5">
				<Button onclick={() => (mode = 'view')}>Cancel</Button>
				<Button type="submit" variant={mode === 'remove' ? 'danger' : 'primary'} disabled={isWorking}>
					{mode === 'remove' ? 'Remove' : 'Save'}
				</Button>
			</div>
		</form>
	{/if}
</li>
