<script lang="ts">
	import { onMount } from 'svelte';
	import IconCheckCircle from '~icons/ph/check-circle-fill';
	import IconCircle from '~icons/ph/circle';
	import IconCircleHalf from '~icons/ph/circle-half-fill';
	import { errorMessage } from '$lib/api/client';
	import { fetchAbout, type AboutServer, type EnvironmentVariable, type VariableStatus } from '$lib/api/admin';
	import { formatDateTime } from '$lib/format';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import type { IconComponent } from '$lib/files/menu';

	let about = $state<AboutServer | null>(null);
	let loadError = $state('');

	onMount(async () => {
		try {
			about = await fetchAbout();
		} catch (error) {
			loadError = errorMessage(error);
		}
	});

	const STATUS_DISPLAY: Record<VariableStatus, { label: string; icon: IconComponent; iconClass: string; labelClass: string }> = {
		set: { label: 'Set', icon: IconCheckCircle, iconClass: 'text-success', labelClass: 'text-success' },
		default: { label: 'Default', icon: IconCircleHalf, iconClass: 'text-accent', labelClass: 'text-accent' },
		not_set: { label: 'Not set', icon: IconCircle, iconClass: 'text-ink-faint', labelClass: 'text-ink-faint' }
	};

	const details = $derived(
		about
			? [
					['Version', `${about.name} ${about.version}`],
					['System', `${about.operating_system} (${about.architecture})`],
					['Running since', formatDateTime(about.started_at)],
					['Public address', about.public_url ?? 'Not set'],
					['Listening on', about.bind_address],
					['Storage', about.storage_backend],
					['Data folder', about.data_dir],
					['Database', about.database_path],
					['Secure cookies', about.secure_cookies ? 'On' : 'Off'],
					['Trusted proxies', String(about.trusted_proxy_count)],
					['Sign-in providers', about.oidc_providers.length ? about.oidc_providers.join(', ') : 'None'],
					['SFTP', about.sftp_address ?? 'Off'],
					['SFTP host key', about.sftp_fingerprint ?? 'Not created'],
					[
						'Sign-in lasts',
						`${about.session_absolute_timeout_days} days, or ${Math.round(about.session_idle_timeout_minutes / 60)} hours without use`
					]
				]
			: []
	);

	const groupedVariables = $derived.by(() => {
		const groups = new Map<string, EnvironmentVariable[]>();
		for (const variable of about?.environment ?? []) {
			groups.set(variable.group, [...(groups.get(variable.group) ?? []), variable]);
		}
		return [...groups.entries()];
	});

	function countWith(status: VariableStatus): number {
		return about?.environment.filter((variable) => variable.status === status).length ?? 0;
	}
</script>

{#if loadError}
	<FormError message={loadError} />
{:else if !about}
	<Skeleton class="mb-3 h-64 rounded-md" />
	<Skeleton class="h-96 rounded-md" />
{:else}
	<section class="mb-4 rounded-md border border-line bg-surface p-4" aria-label="Server">
		<div class="mb-3 flex items-baseline gap-2">
			<p class="font-mono text-lg font-semibold tracking-tighter">Z:<span class="text-accent">//</span></p>
			<p class="font-mono text-xs text-ink-faint">v{about.version}</p>
		</div>
		<dl class="grid grid-cols-1 gap-x-6 gap-y-2 sm:grid-cols-2">
			{#each details as [label, value] (label)}
				<div class="min-w-0">
					<dt class="text-[11px] text-ink-faint">{label}</dt>
					<dd class="truncate font-mono text-[12px]" title={value}>{value}</dd>
				</div>
			{/each}
		</dl>
	</section>

	<section class="rounded-md border border-line bg-surface" aria-label="Environment variables">
		<header class="p-4 pb-3">
			<h2 class="text-[15px] font-semibold">Environment variables</h2>
			<p class="mt-0.5 text-xs text-ink-faint">
				{countWith('set')} set, {countWith('default')} using their default, {countWith('not_set')} not set, of {about.environment.length}
				supported variables. Values are never shown, so secrets stay on the server. Settings in the config file apply when a variable
				is not set.
			</p>
			<div class="mt-3 flex flex-wrap gap-4 text-xs text-ink-muted">
				{#each Object.values(STATUS_DISPLAY) as display (display.label)}
					<span class="flex items-center gap-1.5">
						<display.icon class="size-4 {display.iconClass}" />
						{display.label}
					</span>
				{/each}
			</div>
		</header>

		{#each groupedVariables as [groupName, variables] (groupName)}
			<div class="bg-canvas/50 px-4 py-3">
				<p class="mb-2 text-[11px] font-medium tracking-wide text-ink-faint uppercase">
					{groupName}
					<span class="ml-1 normal-case">{variables.filter((variable) => variable.status === 'set').length} of {variables.length} set</span>
				</p>
				<ul class="space-y-2.5">
					{#each variables as variable (variable.name)}
						{@const display = STATUS_DISPLAY[variable.status]}
						<li class="flex gap-2.5">
							<display.icon class="mt-0.5 size-4 shrink-0 {display.iconClass}" aria-hidden="true" />
							<div class="min-w-0">
								<p class="flex flex-wrap items-center gap-1.5">
									<code class="rounded-sm bg-subtle px-1.5 py-0.5 font-mono text-[12px]">{variable.name}</code>
									<span class="text-xs {display.labelClass}">{display.label}</span>
									{#if variable.status === 'default' && variable.default_value}
										<span class="rounded-sm bg-accent-soft px-1.5 py-0.5 font-mono text-[11px] text-accent">{variable.default_value}</span>
									{/if}
								</p>
								<p class="mt-0.5 text-xs text-ink-muted">{variable.description}</p>
							</div>
						</li>
					{/each}
				</ul>
			</div>
		{/each}
	</section>
{/if}
