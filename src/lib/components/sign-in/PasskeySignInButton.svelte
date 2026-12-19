<script lang="ts">
	import IconFingerprint from '~icons/ph/fingerprint';
	import { errorMessage } from '$lib/api/client';
	import { PasskeyCancelledError } from '$lib/passkeys/webauthn';
	import { session } from '$lib/stores/session.svelte';

	type Props = {
		onsignedin: () => void;
		onerror: (message: string) => void;
	};

	let { onsignedin, onerror }: Props = $props();

	let isWaiting = $state(false);

	async function handleClick() {
		isWaiting = true;
		onerror('');
		try {
			await session.signInWithPasskey();
			onsignedin();
		} catch (error) {
			if (!(error instanceof PasskeyCancelledError)) {
				onerror(errorMessage(error));
			}
		} finally {
			isWaiting = false;
		}
	}
</script>

<button
	type="button"
	disabled={isWaiting}
	onclick={handleClick}
	class="inline-flex h-8 items-center justify-center gap-2 rounded-md border border-line-strong bg-surface px-3 text-[13px] font-medium hover:bg-subtle disabled:cursor-not-allowed disabled:opacity-50"
>
	<IconFingerprint class="size-4 text-ink-muted" />
	{isWaiting ? 'Waiting for passkey...' : 'Sign in with a passkey'}
</button>
