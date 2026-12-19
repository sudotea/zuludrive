<script lang="ts">
	import { onMount } from 'svelte';
	import IconCheckCircle from '~icons/ph/check-circle';
	import IconWarning from '~icons/ph/warning';
	import { errorMessage } from '$lib/api/client';
	import {
		fetchOfficeStatus,
		fetchServerSettings,
		saveServerSettings,
		testOfficeServer,
		type OfficeStatus,
		type OfficeTestResult
	} from '$lib/api/admin';
	import { site } from '$lib/stores/site.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import FormField from '$lib/components/ui/FormField.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	const SECTION_CLASS = 'space-y-3.5 rounded-md border border-line bg-surface p-4 sm:p-5';

	let status = $state<OfficeStatus | null>(null);
	let isEnabled = $state(true);
	let serverUrl = $state('');
	let formError = $state('');
	let isSaving = $state(false);
	let isTesting = $state(false);
	let testResult = $state<OfficeTestResult | null>(null);

	const addressToTest = $derived(serverUrl.trim() || status?.config_server_url || '');

	async function load() {
		try {
			const [settings, loadedStatus] = await Promise.all([fetchServerSettings(), fetchOfficeStatus()]);
			isEnabled = settings.office_editing_enabled;
			serverUrl = settings.office_server_url ?? '';
			status = loadedStatus;
		} catch (error) {
			formError = errorMessage(error);
		}
	}

	onMount(load);

	async function handleTest() {
		if (!addressToTest) return;
		isTesting = true;
		testResult = null;
		try {
			testResult = await testOfficeServer(addressToTest);
		} catch (error) {
			testResult = { is_reachable: false, file_type_count: 0, message: errorMessage(error) };
		} finally {
			isTesting = false;
		}
	}

	async function handleSave(event: SubmitEvent) {
		event.preventDefault();
		isSaving = true;
		formError = '';
		try {
			const latest = await fetchServerSettings();
			await saveServerSettings({
				...latest,
				office_editing_enabled: isEnabled,
				office_server_url: serverUrl.trim() || null
			});
			status = await fetchOfficeStatus();
			await site.reload();
			toasts.show('Office editing settings saved');
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isSaving = false;
		}
	}
</script>

{#if !status && !formError}
	<Skeleton class="h-64 w-full rounded-md" />
{:else}
	<form class="space-y-4" onsubmit={handleSave}>
		<section class={SECTION_CLASS} aria-label="Office server">
			<h2 class="text-[13px] font-semibold">Office server</h2>
			{#if status}
				<p class="flex items-start gap-2 rounded-md px-3 py-2 text-[12px] {status.is_available ? 'border border-line' : 'bg-subtle text-ink-muted'}">
					{#if status.is_available}
						<IconCheckCircle class="mt-0.5 size-4 shrink-0 text-success" />
						<span>Office editing is on, using <span class="font-mono">{status.effective_server_url}</span>.</span>
					{:else}
						<IconWarning class="mt-0.5 size-4 shrink-0 text-ink-faint" />
						<span>
							Office editing is off.
							{#if !status.public_url}
								It also needs <span class="font-mono">ZULUDRIVE_PUBLIC_URL</span>, which is not set.
							{/if}
						</span>
					{/if}
				</p>
			{/if}

			<label class="flex items-start gap-2">
				<input type="checkbox" bind:checked={isEnabled} class="mt-0.5 accent-accent" />
				<span>
					<span class="block">Let people edit Word, Excel and PowerPoint files in the browser</span>
					<span class="block text-[11px] text-ink-faint">Adds "Open in office editor" and new documents, spreadsheets and presentations.</span>
				</span>
			</label>

			<FormField
				label="Office server address"
				hint={status?.config_server_url
					? `Leave empty to use ${status.config_server_url} from the server configuration`
					: 'For example https://office.example.com. Collabora Online and ONLYOFFICE with WOPI both work.'}
			>
				<div class="flex gap-1.5">
					<input
						bind:value={serverUrl}
						type="url"
						placeholder={status?.config_server_url ?? 'https://office.example.com'}
						disabled={!isEnabled}
						class="{INPUT_CLASS} min-w-0 flex-1"
					/>
					<Button onclick={handleTest} disabled={isTesting || !addressToTest}>{isTesting ? 'Testing...' : 'Test connection'}</Button>
				</div>
			</FormField>

			{#if testResult}
				<p class="flex items-start gap-2 text-[12px] {testResult.is_reachable ? 'text-success' : 'text-danger'}">
					{#if testResult.is_reachable}
						<IconCheckCircle class="mt-0.5 size-4 shrink-0" />
					{:else}
						<IconWarning class="mt-0.5 size-4 shrink-0" />
					{/if}
					<span class="break-words">{testResult.message}</span>
				</p>
			{/if}

			{#if formError}
				<FormError message={formError} />
			{/if}
			<div class="flex justify-end">
				<Button type="submit" variant="primary" disabled={isSaving}>{isSaving ? 'Saving...' : 'Save'}</Button>
			</div>
		</section>

		<section class={SECTION_CLASS} aria-label="Setting up the office server">
			<h2 class="text-[13px] font-semibold">Setting up the office server</h2>
			<ul class="list-disc space-y-1.5 pl-5 text-[12px] text-ink-muted">
				<li>
					Both people's browsers and this server must reach the office server at the address above. Do not use an internal
					Docker name like <span class="font-mono">http://collabora:9980</span>.
				</li>
				<li>
					The office server must allow this drive's address. For Collabora set <span class="font-mono">aliasgroup1</span> to
					<span class="font-mono">{status?.public_url ?? 'your ZULUDRIVE_PUBLIC_URL'}</span>.
				</li>
				<li>Open ZuluDrive at exactly that address, or the editor's close and share buttons will not respond.</li>
				<li>Behind HTTPS, start Collabora with <span class="font-mono">--o:ssl.enable=false --o:ssl.termination=true</span> and allow WebSockets in the proxy.</li>
			</ul>
		</section>
	</form>
{/if}
