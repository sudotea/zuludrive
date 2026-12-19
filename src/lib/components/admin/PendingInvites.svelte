<script lang="ts">
	import IconEnvelope from '~icons/ph/envelope-simple';
	import IconLink from '~icons/ph/link-simple';
	import IconX from '~icons/ph/x';
	import { errorMessage } from '$lib/api/client';
	import { revokeInvite, type Invite } from '$lib/api/admin';
	import { formatBytes, formatDateTime } from '$lib/format';
	import { toasts } from '$lib/stores/toasts.svelte';

	let { invites, onchanged }: { invites: Invite[]; onchanged: () => void } = $props();

	async function handleRevoke(invite: Invite) {
		try {
			await revokeInvite(invite.id);
			toasts.show('Invite removed');
			onchanged();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}
</script>

{#if invites.length > 0}
	<section class="mt-6" aria-label="Pending invites">
		<h2 class="mb-2 text-[11px] font-medium tracking-wide text-ink-faint uppercase">Pending invites</h2>
		<ul class="rounded-md border border-line bg-surface p-1.5">
			{#each invites as invite (invite.id)}
				<li class="flex items-center gap-3 rounded-md px-2.5 py-2 hover:bg-subtle/70">
					<span class="flex size-9 shrink-0 items-center justify-center rounded-full bg-subtle text-ink-muted">
						{#if invite.email}
							<IconEnvelope class="size-4" />
						{:else}
							<IconLink class="size-4" />
						{/if}
					</span>
					<div class="min-w-0 flex-1">
						<p class="flex items-center gap-2 truncate">
							<span class="truncate font-medium">{invite.email ?? 'Anyone with the link'}</span>
							{#if invite.is_admin}
								<span class="rounded-sm bg-accent-soft px-1.5 py-px font-mono text-[10px] font-medium text-accent uppercase">admin</span>
							{/if}
						</p>
						<p class="truncate font-mono text-[11px] text-ink-faint">
							by {invite.created_by_name ?? 'unknown'}, expires {formatDateTime(invite.expires_at)}{invite.quota_bytes !== null
								? `, ${formatBytes(invite.quota_bytes)} quota`
								: ''}
						</p>
					</div>
					<button
						type="button"
						class="rounded-md p-1.5 text-ink-faint hover:bg-danger-soft hover:text-danger"
						aria-label="Remove invite"
						title="Remove invite"
						onclick={() => handleRevoke(invite)}
					>
						<IconX class="size-4" />
					</button>
				</li>
			{/each}
		</ul>
	</section>
{/if}
