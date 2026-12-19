<script lang="ts">
	import { onMount } from 'svelte';
	import IconCheckCircle from '~icons/ph/check-circle';
	import IconCircle from '~icons/ph/circle';
	import IconPaperPlane from '~icons/ph/paper-plane-tilt';
	import { errorMessage } from '$lib/api/client';
	import { fetchMailStatus, sendTestMail, type MailSecurity, type MailStatus } from '$lib/api/admin';
	import { session } from '$lib/stores/session.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import MailPreviews from './MailPreviews.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	const SECTION_CLASS = 'space-y-3.5 rounded-md border border-line bg-surface p-4 sm:p-5';
	const SECURITY_LABELS: Record<MailSecurity, string> = {
		start_tls: 'STARTTLS',
		tls: 'TLS',
		none: 'None'
	};

	let status = $state<MailStatus | null>(null);
	let loadError = $state('');
	let testRecipient = $state(session.user?.email ?? '');
	let isTesting = $state(false);

	onMount(async () => {
		try {
			status = await fetchMailStatus();
		} catch (error) {
			loadError = errorMessage(error);
		}
	});

	const rows = $derived(
		status
			? [
					['Server', status.host ? `${status.host}:${status.port}` : 'Not set', 'ZULUDRIVE_MAIL__HOST, ZULUDRIVE_MAIL__PORT'],
					['Encryption', SECURITY_LABELS[status.security], 'ZULUDRIVE_MAIL__SECURITY'],
					['Username', status.has_username ? 'Set' : 'Not set', 'ZULUDRIVE_MAIL__USERNAME'],
					['Password', status.has_password ? 'Set (hidden)' : 'Not set', 'ZULUDRIVE_MAIL__PASSWORD'],
					['From', status.from_address ? `${status.from_name ? `${status.from_name} ` : ''}<${status.from_address}>` : 'Not set', 'ZULUDRIVE_MAIL__FROM_ADDRESS, ZULUDRIVE_MAIL__FROM_NAME']
				]
			: []
	);

	async function handleTest() {
		isTesting = true;
		try {
			await sendTestMail(testRecipient);
			toasts.show(`Test email sent to ${testRecipient}`);
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			isTesting = false;
		}
	}
</script>

{#if loadError}
	<FormError message={loadError} />
{:else if !status}
	<div class="mx-auto max-w-2xl space-y-4">
		<Skeleton class="h-56 rounded-md" />
		<Skeleton class="h-28 rounded-md" />
	</div>
{:else}
	<div class="mx-auto max-w-2xl space-y-4">
		<section class={SECTION_CLASS} aria-label="Mail server">
			<div class="flex items-start justify-between gap-3">
				<div>
					<h2 class="text-[13px] font-semibold">Mail server (SMTP)</h2>
					<p class="mt-0.5 text-xs text-ink-faint">
						Set with environment variables or a <code class="font-mono">.env</code> file next to the server, then restart it.
					</p>
				</div>
				<span
					class="flex shrink-0 items-center gap-1.5 rounded-sm px-2 py-1 text-xs font-medium {status.is_configured
						? 'bg-success/15 text-success'
						: 'bg-subtle text-ink-muted'}"
				>
					{#if status.is_configured}
						<IconCheckCircle class="size-4" />
						Sending is on
					{:else}
						<IconCircle class="size-4" />
						Not set up
					{/if}
				</span>
			</div>
			<dl class="divide-y-0 space-y-2.5">
				{#each rows as [label, value, variables] (label)}
					<div class="grid grid-cols-1 gap-0.5 sm:grid-cols-[8rem_minmax(0,1fr)]">
						<dt class="text-xs text-ink-faint">{label}</dt>
						<dd class="min-w-0">
							<p class="truncate font-mono text-[12px]">{value}</p>
							<p class="truncate font-mono text-[10px] text-ink-faint">{variables}</p>
						</dd>
					</div>
				{/each}
			</dl>
			{#if !status.is_configured}
				<p class="text-xs text-ink-muted">
					Email turns on once <code class="font-mono">ZULUDRIVE_MAIL__HOST</code> and
					<code class="font-mono">ZULUDRIVE_MAIL__FROM_ADDRESS</code> are set.
				</p>
			{/if}
		</section>

		<MailPreviews />

		<section class={SECTION_CLASS} aria-label="Send a test email">
			<h2 class="text-[13px] font-semibold">Send a test email</h2>
			<p class="text-xs text-ink-faint">The result also appears in the mail log.</p>
			<div class="flex flex-wrap gap-2">
				<input type="email" bind:value={testRecipient} aria-label="Test recipient" class="{INPUT_CLASS} min-w-0 flex-1" />
				<Button onclick={handleTest} disabled={isTesting || !status.is_configured || !testRecipient}>
					<IconPaperPlane class="size-4" />
					{isTesting ? 'Sending...' : 'Send test'}
				</Button>
			</div>
		</section>
	</div>
{/if}
