<script lang="ts">
	import IconCopy from '~icons/ph/copy';
	import { errorMessage } from '$lib/api/client';
	import { createInvite, type CreatedInvite } from '$lib/api/admin';
	import { gigabyteTextToBytes } from '$lib/bytes';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import FormField from '$lib/components/ui/FormField.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	type Props = {
		open: boolean;
		oncreated: () => void;
		onclose: () => void;
	};

	let { open, oncreated, onclose }: Props = $props();

	let email = $state('');
	let isAdmin = $state(false);
	let quota = $state('');
	let validDays = $state('7');
	let sendEmail = $state(true);
	let formError = $state('');
	let isCreating = $state(false);
	let created = $state<CreatedInvite | null>(null);

	$effect(() => {
		if (open) {
			email = '';
			isAdmin = false;
			quota = '';
			validDays = '7';
			sendEmail = true;
			formError = '';
			created = null;
		}
	});

	const inviteLink = $derived(
		created ? (created.link ?? `${window.location.origin}/invite#${created.token}`) : ''
	);

	async function handleCreate(event: SubmitEvent) {
		event.preventDefault();
		const quotaBytes = gigabyteTextToBytes(quota);
		if (quotaBytes === undefined) {
			formError = 'Quota must be a number of gigabytes, or empty for the default';
			return;
		}
		isCreating = true;
		formError = '';
		try {
			created = await createInvite({
				email: email.trim() || undefined,
				is_admin: isAdmin,
				quota_bytes: quotaBytes,
				valid_days: Number(validDays),
				send_email: sendEmail && email.trim() !== ''
			});
			oncreated();
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isCreating = false;
		}
	}

	async function copyLink() {
		await navigator.clipboard.writeText(inviteLink);
		toasts.show('Invite link copied');
	}
</script>

<Dialog {open} title={created ? 'Invite ready' : 'Invite someone'} {onclose}>
	{#if created}
		<div class="space-y-3">
			<p class="text-ink-muted">
				{created.was_emailed
					? `The invite was emailed to ${created.invite.email}. You can also share the link yourself.`
					: 'Send this link to the person you are inviting. It works once.'}
			</p>
			<div class="flex items-center gap-2 rounded-md border border-line bg-field py-1.5 pr-1.5 pl-3">
				<code class="min-w-0 flex-1 truncate font-mono text-[12px]" title={inviteLink}>{inviteLink}</code>
				<Button onclick={copyLink}>
					<IconCopy class="size-4" />
					Copy
				</Button>
			</div>
			<p class="text-xs text-ink-faint">The link is shown only now. You can remove the invite from the list of pending invites.</p>
		</div>
	{:else}
		<form id="invite-form" class="space-y-3" onsubmit={handleCreate}>
			<FormField label="Email" hint="Optional. When set, the account must use this email.">
				<input type="email" bind:value={email} placeholder="name@example.com" class={INPUT_CLASS} />
			</FormField>
			{#if email.trim()}
				<label class="flex items-center gap-2">
					<input type="checkbox" bind:checked={sendEmail} class="accent-accent" />
					Email the invite (if email sending is set up)
				</label>
			{/if}
			<div class="grid grid-cols-2 gap-3">
				<FormField label="Storage quota (GB)" hint="Empty uses the default">
					<input inputmode="decimal" bind:value={quota} placeholder="Default" class={INPUT_CLASS} />
				</FormField>
				<FormField label="Link works for">
					<select bind:value={validDays} class={INPUT_CLASS}>
						<option value="1">1 day</option>
						<option value="7">7 days</option>
						<option value="30">30 days</option>
					</select>
				</FormField>
			</div>
			<label class="flex items-center gap-2">
				<input type="checkbox" bind:checked={isAdmin} class="accent-accent" />
				Make them an admin
			</label>
			{#if formError}
				<FormError message={formError} />
			{/if}
		</form>
	{/if}

	{#snippet footer()}
		{#if created}
			<Button variant="primary" onclick={onclose}>Done</Button>
		{:else}
			<Button onclick={onclose}>Cancel</Button>
			<Button type="submit" form="invite-form" variant="primary" disabled={isCreating}>
				{isCreating ? 'Creating...' : 'Create invite'}
			</Button>
		{/if}
	{/snippet}
</Dialog>
