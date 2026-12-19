<script lang="ts">
	import { onMount } from 'svelte';
	import { errorMessage } from '$lib/api/client';
	import { acceptInvite, fetchInviteInfo, type InviteInfo } from '$lib/api/invites';
	import { formatDateTime } from '$lib/format';
	import AuthCard from '$lib/components/AuthCard.svelte';
	import NewAccountForm from '$lib/components/NewAccountForm.svelte';
	import PageHead from '$lib/components/PageHead.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';

	let token = $state('');
	let info = $state<InviteInfo | null>(null);
	let loadError = $state('');

	onMount(async () => {
		token = window.location.hash.slice(1);
		history.replaceState(null, '', window.location.pathname);
		if (!token) {
			loadError = 'This page needs the link from your invite.';
			return;
		}
		try {
			info = await fetchInviteInfo(token);
		} catch (error) {
			loadError = errorMessage(error);
		}
	});
</script>

<PageHead title="Accept invite" description="Create your account" />

{#if loadError}
	<AuthCard title="Invite not valid">
		<p class="text-ink-muted">{loadError} Ask whoever invited you for a new link.</p>
	</AuthCard>
{:else if !info}
	<AuthCard title="Accept invite">
		<Skeleton class="h-48 rounded-md" />
	</AuthCard>
{:else}
	<AuthCard
		title="Join {info.site_name}"
		description="{info.invited_by ?? 'An admin'} invited you. This invite expires {formatDateTime(info.expires_at)}."
	>
		<NewAccountForm
			fixedEmail={info.email}
			submitLabel="Create account"
			onsubmit={(details) => acceptInvite(token, details)}
		/>
	</AuthCard>
{/if}
