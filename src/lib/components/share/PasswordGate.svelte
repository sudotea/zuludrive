<script lang="ts">
	import IconLock from '~icons/ph/lock-simple';
	import { errorMessage } from '$lib/api/client';
	import { unlockShare } from '$lib/api/shares';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';

	type Props = {
		token: string;
		onunlocked: () => void;
	};

	let { token, onunlocked }: Props = $props();

	let password = $state('');
	let submitError = $state('');
	let isSubmitting = $state(false);

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		isSubmitting = true;
		submitError = '';
		try {
			await unlockShare(token, password);
			onunlocked();
		} catch (error) {
			submitError = errorMessage(error);
			password = '';
		} finally {
			isSubmitting = false;
		}
	}
</script>

<div class="mx-auto w-full max-w-sm rounded-md border border-line bg-surface p-5 shadow-menu">
	<div class="mb-4 flex items-center gap-2.5">
		<span class="flex size-9 items-center justify-center rounded-md bg-accent-soft text-accent">
			<IconLock class="size-5" />
		</span>
		<div>
			<h1 class="text-[15px] font-semibold">Password required</h1>
			<p class="text-xs text-ink-faint">Enter the password you were given to open this link</p>
		</div>
	</div>

	<form class="flex flex-col gap-2.5" onsubmit={handleSubmit}>
		<input
			type="password"
			autocomplete="current-password"
			required
			bind:value={password}
			aria-label="Link password"
			placeholder="Password"
			class="h-8 rounded-md border border-line-strong bg-field px-2.5 text-ink outline-none placeholder:text-ink-faint focus:border-accent focus:bg-surface focus:ring-2 focus:ring-accent-soft"
		/>
		{#if submitError}
			<FormError message={submitError} />
		{/if}
		<Button type="submit" variant="primary" disabled={isSubmitting}>
			{isSubmitting ? 'Checking...' : 'Open'}
		</Button>
	</form>
</div>
