<script lang="ts">
	import { errorMessage } from '$lib/api/client';
	import { deleteAdminUser, type AdminUser } from '$lib/api/admin';
	import { formatBytes } from '$lib/format';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	type Props = {
		user: AdminUser | null;
		candidates: AdminUser[];
		ondeleted: () => void;
		onclose: () => void;
	};

	let { user, candidates, ondeleted, onclose }: Props = $props();

	let mode = $state<'transfer' | 'delete'>('transfer');
	let recipientId = $state('');
	let confirmation = $state('');
	let formError = $state('');
	let isDeleting = $state(false);

	const recipients = $derived(candidates.filter((candidate) => candidate.id !== user?.id && !candidate.is_disabled));
	const canDelete = $derived(
		user !== null && (mode === 'transfer' ? recipientId !== '' : confirmation.trim() === user.email)
	);

	$effect.pre(() => {
		if (user) {
			mode = 'transfer';
			recipientId = '';
			confirmation = '';
			formError = '';
		}
	});

	async function handleDelete() {
		if (!user || !canDelete) {
			return;
		}
		isDeleting = true;
		formError = '';
		try {
			await deleteAdminUser(user.id, mode === 'transfer' ? recipientId : null);
			ondeleted();
			onclose();
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isDeleting = false;
		}
	}
</script>

<Dialog open={user !== null} title="Delete user" {onclose}>
	{#if user}
		<p class="text-ink-muted">
			<span class="font-medium text-ink">{user.display_name}</span> ({user.email}) has
			<span class="font-mono">{formatBytes(user.used_bytes)}</span> of files. What should happen to them?
		</p>

		<div class="mt-3 space-y-1.5">
			<label
				class="flex cursor-pointer items-start gap-2 rounded-md border px-2.5 py-2 {mode === 'transfer'
					? 'border-accent bg-accent-soft'
					: 'border-line'}"
			>
				<input type="radio" value="transfer" bind:group={mode} class="mt-0.5 accent-accent" />
				<span class="min-w-0 flex-1">
					<span class="block font-medium">Give the files to another user</span>
					<span class="block text-xs text-ink-faint">They appear in a folder named "Files from {user.display_name}"</span>
					{#if mode === 'transfer'}
						<select bind:value={recipientId} class="{INPUT_CLASS} mt-1.5" aria-label="Recipient">
							<option value="">Choose a person</option>
							{#each recipients as recipient (recipient.id)}
								<option value={recipient.id}>{recipient.display_name} ({recipient.email})</option>
							{/each}
						</select>
					{/if}
				</span>
			</label>
			<label
				class="flex cursor-pointer items-start gap-2 rounded-md border px-2.5 py-2 {mode === 'delete'
					? 'border-danger bg-danger-soft'
					: 'border-line'}"
			>
				<input type="radio" value="delete" bind:group={mode} class="mt-0.5 accent-accent" />
				<span class="min-w-0 flex-1">
					<span class="block font-medium">Delete the files too</span>
					<span class="block text-xs text-ink-faint">This cannot be undone. Type the email address to confirm.</span>
					{#if mode === 'delete'}
						<input
							bind:value={confirmation}
							placeholder={user.email}
							class="{INPUT_CLASS} mt-1.5"
							aria-label="Type the email to confirm"
						/>
					{/if}
				</span>
			</label>
		</div>

		{#if formError}
			<div class="mt-3"><FormError message={formError} /></div>
		{/if}
	{/if}

	{#snippet footer()}
		<Button onclick={onclose} disabled={isDeleting}>Cancel</Button>
		<Button variant="danger" onclick={handleDelete} disabled={!canDelete || isDeleting}>Delete user</Button>
	{/snippet}
</Dialog>
