<script lang="ts">
	import { onMount } from 'svelte';
	import { signUp } from '$lib/api/invites';
	import { site } from '$lib/stores/site.svelte';
	import AuthCard from '$lib/components/AuthCard.svelte';
	import NewAccountForm from '$lib/components/NewAccountForm.svelte';
	import PageHead from '$lib/components/PageHead.svelte';

	onMount(() => site.load());
</script>

<PageHead title="Create account" description="Create an account on {site.name}" />

<AuthCard title="Create an account">
	<NewAccountForm submitLabel="Create account" onsubmit={signUp} />
	<p class="mt-4 text-center text-xs text-ink-muted">
		Already have an account? <a href="/login" class="font-medium text-accent hover:underline">Sign in</a>
	</p>
</AuthCard>
