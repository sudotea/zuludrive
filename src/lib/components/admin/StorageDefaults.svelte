<script lang="ts">
	import { onMount } from 'svelte';
	import IconSliders from '~icons/ph/sliders-horizontal';
	import { errorMessage } from '$lib/api/client';
	import { applyDefaultQuota, fetchServerSettings, saveServerSettings, type QuotaTarget, type ServerSettings } from '$lib/api/admin';
	import { bytesToGigabyteText, bytesToMegabyteText, gigabyteTextToBytes, megabyteTextToBytes } from '$lib/bytes';
	import { formatBytes } from '$lib/format';
	import { confirmations } from '$lib/stores/confirmations.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import FormField from '$lib/components/ui/FormField.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	let { onapplied }: { onapplied: () => void } = $props();

	let saved = $state<ServerSettings | null>(null);
	let defaultUserQuota = $state('');
	let defaultGroupQuota = $state('');
	let maxUpload = $state('');
	let includeExistingLimits = $state(false);
	let formError = $state('');
	let isSaving = $state(false);
	let applyingTarget = $state<QuotaTarget | null>(null);

	function fill(settings: ServerSettings) {
		saved = settings;
		defaultUserQuota = bytesToGigabyteText(settings.default_user_quota_bytes);
		defaultGroupQuota = bytesToGigabyteText(settings.default_group_quota_bytes);
		maxUpload = bytesToMegabyteText(settings.max_upload_bytes);
	}

	onMount(async () => {
		try {
			fill(await fetchServerSettings());
		} catch (error) {
			formError = errorMessage(error);
		}
	});

	const hasChanges = $derived(
		saved !== null &&
			(defaultUserQuota !== bytesToGigabyteText(saved.default_user_quota_bytes) ||
				defaultGroupQuota !== bytesToGigabyteText(saved.default_group_quota_bytes) ||
				maxUpload !== bytesToMegabyteText(saved.max_upload_bytes))
	);

	async function handleSave(event: SubmitEvent) {
		event.preventDefault();
		if (!saved) return;
		const userQuota = gigabyteTextToBytes(defaultUserQuota);
		const groupQuota = gigabyteTextToBytes(defaultGroupQuota);
		const uploadLimit = megabyteTextToBytes(maxUpload);
		if (userQuota === undefined || groupQuota === undefined) {
			formError = 'Quotas must be numbers of gigabytes';
			return;
		}
		if (uploadLimit === undefined) {
			formError = 'Max upload size must be a number of megabytes';
			return;
		}
		isSaving = true;
		formError = '';
		try {
			const latest = await fetchServerSettings();
			fill(
				await saveServerSettings({
					...latest,
					default_user_quota_bytes: userQuota,
					default_group_quota_bytes: groupQuota,
					max_upload_bytes: uploadLimit
				})
			);
			toasts.show('Storage defaults saved');
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isSaving = false;
		}
	}

	async function applyTo(target: QuotaTarget) {
		const quotaBytes = target === 'users' ? saved?.default_user_quota_bytes : saved?.default_group_quota_bytes;
		if (quotaBytes === null || quotaBytes === undefined) return;
		const who = target === 'users' ? 'users' : 'groups';
		const scope = includeExistingLimits ? `all ${who}` : `${who} on the default quota`;
		const confirmed = await confirmations.ask({
			title: `Apply ${formatBytes(quotaBytes)} to ${scope}?`,
			message: includeExistingLimits
				? `Every ${target === 'users' ? 'user' : 'group'} gets this quota, replacing limits you set by hand.`
				: 'Users and groups with a quota set by hand keep it.',
			confirmLabel: 'Apply quota'
		});
		if (!confirmed) return;
		applyingTarget = target;
		try {
			const result = await applyDefaultQuota(target, includeExistingLimits);
			toasts.show(`Quota applied to ${result.updated} ${result.updated === 1 ? who.slice(0, -1) : who}`);
			onapplied();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			applyingTarget = null;
		}
	}
</script>

<section class="mb-4 rounded-md border border-line bg-surface p-4 sm:p-5">
	<header class="mb-3 flex items-center gap-2">
		<IconSliders class="size-4 text-ink-muted" />
		<h2 class="text-[13px] font-semibold">Storage defaults</h2>
		<span class="text-[12px] text-ink-faint">Used for new users and groups</span>
	</header>

	{#if !saved && !formError}
		<div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
			<Skeleton class="h-12" />
			<Skeleton class="h-12" />
			<Skeleton class="h-12" />
		</div>
	{:else}
		<form onsubmit={handleSave}>
			<div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
				<FormField label="Default user quota (GB)" hint="Empty means no limit">
					<input inputmode="decimal" placeholder="No limit" bind:value={defaultUserQuota} class={INPUT_CLASS} />
				</FormField>
				<FormField label="Default group quota (GB)" hint="Separate from members' quotas">
					<input inputmode="decimal" placeholder="No limit" bind:value={defaultGroupQuota} class={INPUT_CLASS} />
				</FormField>
				<FormField label="Max upload size (MB)" hint="Per file, for everyone">
					<input inputmode="decimal" placeholder="No limit" bind:value={maxUpload} class={INPUT_CLASS} />
				</FormField>
			</div>

			{#if formError}
				<div class="mt-3"><FormError message={formError} /></div>
			{/if}

			<div class="mt-4 flex flex-wrap items-center gap-2">
				<Button
					type="button"
					onclick={() => applyTo('users')}
					disabled={hasChanges || applyingTarget !== null || saved?.default_user_quota_bytes == null}
				>
					Apply to users
				</Button>
				<Button
					type="button"
					onclick={() => applyTo('groups')}
					disabled={hasChanges || applyingTarget !== null || saved?.default_group_quota_bytes == null}
				>
					Apply to groups
				</Button>
				<label class="flex items-center gap-1.5 text-[12px] text-ink-muted">
					<input type="checkbox" bind:checked={includeExistingLimits} class="accent-accent" />
					Also replace quotas set by hand
				</label>
				<Button type="submit" variant="primary" class="ml-auto" disabled={!hasChanges || isSaving}>
					{isSaving ? 'Saving' : 'Save defaults'}
				</Button>
			</div>
		</form>
	{/if}
</section>
