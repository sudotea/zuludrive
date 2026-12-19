<script lang="ts">
	import { onMount } from 'svelte';
	import IconCheckCircle from '~icons/ph/check-circle';
	import { IconCloud } from '$lib/icons/cloud';
	import IconHardDrive from '~icons/ph/hard-drive';
	import IconWarning from '~icons/ph/warning';
	import { errorMessage } from '$lib/api/client';
	import {
		fetchStorageSettings,
		resetStorageSettings,
		saveStorageSettings,
		testStorageSettings,
		type StorageKind,
		type StorageSettings,
		type StorageSettingsInput
	} from '$lib/api/admin-configuration';
	import type { IconComponent } from '$lib/files/menu';
	import { confirmations } from '$lib/stores/confirmations.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import EncryptionCard from './EncryptionCard.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import FormField from '$lib/components/ui/FormField.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	const KINDS: { value: StorageKind; label: string; description: string; icon: IconComponent }[] = [
		{ value: 'local', label: 'This server', description: 'Files are kept in the data folder on this machine', icon: IconHardDrive },
		{ value: 's3', label: 'S3 bucket', description: 'Amazon S3, MinIO, Cloudflare R2, Backblaze B2 and others', icon: IconCloud }
	];

	let current = $state<StorageSettings | null>(null);
	let kind = $state<StorageKind>('local');
	let bucket = $state('');
	let region = $state('us-east-1');
	let endpoint = $state('');
	let accessKeyId = $state('');
	let secretAccessKey = $state('');
	let pathStyle = $state(false);
	let allowHttp = $state(false);
	let prefix = $state('');
	let formError = $state('');
	let testPassed = $state(false);
	let isTesting = $state(false);
	let isSaving = $state(false);

	function fill(settings: StorageSettings) {
		current = settings;
		kind = settings.kind;
		bucket = settings.s3.bucket;
		region = settings.s3.region || 'us-east-1';
		endpoint = settings.s3.endpoint ?? '';
		accessKeyId = settings.s3.access_key_id;
		secretAccessKey = '';
		pathStyle = settings.s3.path_style;
		allowHttp = settings.s3.allow_http;
		prefix = settings.s3.prefix;
		testPassed = false;
	}

	onMount(async () => {
		try {
			fill(await fetchStorageSettings());
		} catch (error) {
			formError = errorMessage(error);
		}
	});

	function collect(): StorageSettingsInput {
		return {
			kind,
			s3: {
				bucket,
				region,
				endpoint: endpoint.trim() || null,
				access_key_id: accessKeyId,
				secret_access_key: secretAccessKey || undefined,
				path_style: pathStyle,
				allow_http: allowHttp,
				prefix
			}
		};
	}

	$effect(() => {
		collect();
		testPassed = false;
	});

	async function handleTest() {
		isTesting = true;
		formError = '';
		try {
			await testStorageSettings(collect());
			testPassed = true;
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isTesting = false;
		}
	}

	async function handleSave(event: SubmitEvent) {
		event.preventDefault();
		if (current && kind !== current.running_kind) {
			const confirmed = await confirmations.ask({
				title: `Switch storage to ${kind === 's3' ? 'an S3 bucket' : 'this server'}?`,
				message: `Files already stored stay where they are. Copy them first with "zuludrive migrate-storage --to ${kind}", then restart the server.`,
				confirmLabel: 'Save'
			});
			if (!confirmed) return;
		}
		isSaving = true;
		formError = '';
		try {
			fill(await saveStorageSettings(collect()));
			toasts.show('Storage settings saved');
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isSaving = false;
		}
	}

	async function handleReset() {
		const confirmed = await confirmations.ask({
			title: 'Use the config file again?',
			message: 'The storage settings saved here are removed. The server uses the config file after its next restart.',
			confirmLabel: 'Use config file'
		});
		if (!confirmed) return;
		try {
			fill(await resetStorageSettings());
			toasts.show('Storage settings removed');
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}
</script>

{#if !current && !formError}
	<Skeleton class="mx-auto h-96 max-w-2xl rounded-md" />
{:else}
	<form class="mx-auto max-w-2xl space-y-4" onsubmit={handleSave}>
		{#if current}
			<section class="rounded-md border border-line bg-surface p-4 sm:p-5">
				<p class="text-[13px]">
					Running on <span class="font-medium">{current.running_label}</span>,
					set {current.source === 'admin' ? 'here in the admin panel' : 'by the config file'}.
				</p>
				{#if current.restart_required}
					<p class="mt-2 flex items-start gap-1.5 rounded-sm bg-accent-soft px-2 py-1.5 text-[12px] text-accent">
						<IconWarning class="mt-0.5 size-4 shrink-0" />
						Saved changes take effect after the server restarts.
					</p>
				{/if}
			</section>
		{/if}

		<fieldset class="space-y-3.5 rounded-md border border-line bg-surface p-4 sm:p-5">
			<legend class="px-1 text-xs font-semibold">Where files are stored</legend>
			<div class="grid grid-cols-1 gap-2 sm:grid-cols-2" role="radiogroup" aria-label="Storage backend">
				{#each KINDS as option (option.value)}
					<label
						class="flex cursor-pointer items-start gap-2.5 rounded-md border px-3 py-2.5 {kind === option.value
							? 'border-accent bg-accent-soft'
							: 'border-line hover:bg-subtle'}"
					>
						<input type="radio" name="storage-kind" value={option.value} bind:group={kind} class="sr-only" />
						<option.icon class="mt-0.5 size-5 shrink-0 {kind === option.value ? 'text-accent' : 'text-ink-muted'}" />
						<span>
							<span class="block font-medium">{option.label}</span>
							<span class="block text-[11px] text-ink-faint">{option.description}</span>
						</span>
					</label>
				{/each}
			</div>

			{#if kind === 's3'}
				<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
					<FormField label="Bucket">
						<input bind:value={bucket} required class="{INPUT_CLASS} font-mono" />
					</FormField>
					<FormField label="Region">
						<input bind:value={region} required class="{INPUT_CLASS} font-mono" />
					</FormField>
				</div>
				<FormField label="Endpoint" hint="Leave empty for Amazon S3. For MinIO, R2 or B2 use the address they give you">
					<input bind:value={endpoint} placeholder="https://s3.example.com" class="{INPUT_CLASS} font-mono" />
				</FormField>
				<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
					<FormField label="Access key ID">
						<input bind:value={accessKeyId} required autocomplete="off" class="{INPUT_CLASS} font-mono" />
					</FormField>
					<FormField
						label="Secret access key"
						hint={current?.s3.has_secret ? 'Leave empty to keep the saved key' : 'Stored encrypted'}
					>
						<input
							bind:value={secretAccessKey}
							type="password"
							autocomplete="new-password"
							placeholder={current?.s3.has_secret ? 'Unchanged' : ''}
							class="{INPUT_CLASS} font-mono"
						/>
					</FormField>
				</div>
				<FormField label="Folder prefix" hint="Optional. Keeps ZuluDrive files under one folder in the bucket">
					<input bind:value={prefix} placeholder="zuludrive/" class="{INPUT_CLASS} font-mono" />
				</FormField>
				<div class="flex flex-wrap gap-x-5 gap-y-2">
					<label class="flex items-center gap-2">
						<input type="checkbox" bind:checked={pathStyle} class="accent-accent" />
						Path-style addresses (needed by MinIO)
					</label>
					<label class="flex items-center gap-2">
						<input type="checkbox" bind:checked={allowHttp} class="accent-accent" />
						Allow plain HTTP
					</label>
				</div>
			{/if}
		</fieldset>

		{#if formError}
			<FormError message={formError} />
		{/if}

		<div class="flex flex-wrap items-center gap-2">
			{#if current?.source === 'admin'}
				<Button type="button" variant="ghost" onclick={handleReset}>Use config file</Button>
			{/if}
			<span class="ml-auto flex items-center gap-2">
				{#if testPassed}
					<span class="flex items-center gap-1 text-[12px] text-success">
						<IconCheckCircle class="size-4" />
						Connection works
					</span>
				{/if}
				<Button type="button" disabled={isTesting || isSaving} onclick={handleTest}>
					{isTesting ? 'Testing...' : 'Test connection'}
				</Button>
				<Button type="submit" variant="primary" disabled={isSaving || isTesting}>
					{isSaving ? 'Saving...' : 'Save'}
				</Button>
			</span>
		</div>
		<p class="text-[11px] text-ink-faint">Saving tests the connection first and is only stored when the test passes.</p>
	</form>
	<div class="mx-auto mt-4 max-w-2xl">
		<EncryptionCard />
	</div>
{/if}
