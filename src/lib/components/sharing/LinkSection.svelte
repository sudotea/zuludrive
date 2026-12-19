<script lang="ts">
	import { untrack } from 'svelte';
	import IconCheck from '~icons/ph/check';
	import IconClock from '~icons/ph/clock-counter-clockwise';
	import IconCopy from '~icons/ph/copy';
	import IconLink from '~icons/ph/link-simple';
	import IconLock from '~icons/ph/lock-simple';
	import IconPlus from '~icons/ph/plus';
	import IconTrash from '~icons/ph/trash';
	import { errorMessage } from '$lib/api/client';
	import type { NodeView } from '$lib/api/nodes';
	import {
		LINK_ROLE_DESCRIPTIONS,
		LINK_ROLE_LABELS,
		LINK_TYPE_DESCRIPTIONS,
		LINK_TYPE_LABELS,
		createShare,
		fetchShares,
		revokeShare,
		shareUrl,
		type LinkRole,
		type LinkType,
		type ShareView,
		type UploaderNameMode
	} from '$lib/api/shares';
	import { megabyteTextToBytes } from '$lib/bytes';
	import { isEditable } from '$lib/files/editor-setup';
	import { formatBytes, formatDateTime } from '$lib/format';
	import { notifyFolderChanged } from '$lib/stores/file-events';
	import { toasts } from '$lib/stores/toasts.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import AccessLogList from './AccessLogList.svelte';

	const SECONDS_PER_DAY = 86_400;
	const CUSTOM_EXPIRY = -1;
	const LINK_ROLES: LinkRole[] = ['viewer', 'commenter', 'editor'];
	const EXPIRY_OPTIONS = [
		{ label: 'Never', days: 0 },
		{ label: '1 day', days: 1 },
		{ label: '7 days', days: 7 },
		{ label: '30 days', days: 30 },
		{ label: 'Custom date', days: CUSTOM_EXPIRY }
	];

	let { node, oncount }: { node: NodeView; oncount: (count: number) => void } = $props();

	let links = $state<ShareView[]>([]);
	let isLoading = $state(true);
	let formError = $state('');
	let isCreating = $state(false);
	let linkType = $state<LinkType>('download');
	let linkRole = $state<LinkRole>('viewer');
	let password = $state('');
	let expiryDays = $state(0);
	let downloadLimit = $state('');
	let uploaderNameMode = $state<UploaderNameMode>('off');
	let maxFileMegabytes = $state('');
	let createdUrl = $state('');
	let hasCopied = $state(false);
	let openLogId = $state<string | null>(null);
	let isFormOpen = $state(false);
	let customExpiry = $state('');

	const acceptsUploads = $derived(linkType === 'upload_only' || linkType === 'upload_and_view');
	const offersRoles = $derived(isEditable(node));

	const availableTypes = $derived<LinkType[]>(
		node.kind === 'folder' ? ['view', 'download', 'upload_only', 'upload_and_view'] : ['view', 'download']
	);

	const inputClass =
		'h-7 w-full rounded-md border border-line-strong bg-field px-2 text-ink outline-none placeholder:text-ink-faint focus:border-accent focus:bg-surface focus:ring-2 focus:ring-accent-soft';

	async function loadLinks(nodeId: string) {
		isLoading = true;
		try {
			links = await fetchShares(nodeId);
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isLoading = false;
		}
	}

	$effect(() => {
		const nodeId = node.id;
		untrack(() => loadLinks(nodeId));
	});

	$effect(() => {
		oncount(links.length);
	});

	function expiryTimestamp(): number | undefined | null {
		if (expiryDays === CUSTOM_EXPIRY) {
			if (!customExpiry) return null;
			const endOfDay = new Date(`${customExpiry}T23:59:59`).getTime() / 1000;
			return endOfDay > Date.now() / 1000 ? Math.floor(endOfDay) : null;
		}
		return expiryDays ? Math.floor(Date.now() / 1000) + expiryDays * SECONDS_PER_DAY : undefined;
	}

	function parseDownloadLimit(): number | undefined | null {
		if (!downloadLimit.trim()) {
			return undefined;
		}
		const parsed = Number.parseInt(downloadLimit, 10);
		return Number.isFinite(parsed) && parsed >= 1 ? parsed : null;
	}

	async function handleCreate(event: SubmitEvent) {
		event.preventDefault();
		const limit = parseDownloadLimit();
		if (limit === null) {
			formError = 'Download limit must be a number of at least 1';
			return;
		}
		const expiresAt = expiryTimestamp();
		if (expiresAt === null) {
			formError = 'Pick an expiry date in the future';
			return;
		}
		const maxFileBytes = acceptsUploads ? megabyteTextToBytes(maxFileMegabytes) : null;
		if (maxFileBytes === undefined) {
			formError = 'File size limit must be a number of megabytes';
			return;
		}

		isCreating = true;
		formError = '';
		try {
			const created = await createShare(node.id, {
				link_type: linkType,
				password: password || undefined,
				expires_at: expiresAt,
				download_limit: limit,
				uploader_name: acceptsUploads ? uploaderNameMode : undefined,
				max_file_bytes: maxFileBytes ?? undefined,
				link_role: offersRoles ? linkRole : undefined
			});
			createdUrl = shareUrl(created.token);
			password = '';
			links = [created.share, ...links];
			isFormOpen = false;
			notifyFolderChanged();
			await copyLink();
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isCreating = false;
		}
	}

	async function copyLink() {
		try {
			await navigator.clipboard.writeText(createdUrl);
			hasCopied = true;
			toasts.show('Link copied');
		} catch {
			hasCopied = false;
		}
	}

	async function handleRevoke(link: ShareView) {
		try {
			await revokeShare(link.id);
			links = links.filter((existing) => existing.id !== link.id);
			toasts.show('Link removed');
			notifyFolderChanged();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	function linkSummary(link: ShareView): string {
		const parts = [formatDateTime(link.created_at)];
		if (link.created_by_name) {
			parts.push(link.created_by_name);
		}
		if (link.expires_at) {
			parts.push(link.is_expired ? 'expired' : `expires ${formatDateTime(link.expires_at)}`);
		}
		if (link.uploader_name !== 'off') {
			parts.push(link.uploader_name === 'required' ? 'name required' : 'asks for name');
		}
		if (link.max_file_bytes) {
			parts.push(`up to ${formatBytes(link.max_file_bytes)} per file`);
		}
		if (link.download_limit) {
			parts.push(`${link.download_count}/${link.download_limit} downloads`);
		} else if (link.download_count > 0) {
			parts.push(`${link.download_count} downloads`);
		}
		return parts.join(', ');
	}
</script>

<section class="space-y-3" aria-label="Share links">
	{#if createdUrl}
		<div class="rounded-md border border-accent/40 bg-accent-soft p-2.5">
			<div class="flex items-center gap-2">
				<input
					readonly
					value={createdUrl}
					class="min-w-0 flex-1 bg-transparent font-mono text-[11px] text-ink outline-none"
					aria-label="Share link"
					onfocus={(event) => event.currentTarget.select()}
				/>
				<Button onclick={copyLink}>
					{#if hasCopied}
						<IconCheck class="size-4 text-success" />
						Copied
					{:else}
						<IconCopy class="size-4" />
						Copy
					{/if}
				</Button>
			</div>
			<p class="mt-1 text-[11px] text-ink-muted">Copied to your clipboard. Save it now: links are only shown once.</p>
		</div>
	{/if}

	<div>
		<p class="mb-1 text-[11px] font-semibold tracking-wide text-ink-faint uppercase">Active links</p>
		{#if isLoading}
			<Skeleton class="h-10 w-full rounded-md" />
		{:else if links.length === 0}
			<p class="rounded-md bg-subtle px-3 py-2.5 text-xs text-ink-muted">
				No links yet. A link lets anyone who has it open {node.kind === 'folder' ? 'this folder' : 'this file'}, without an account.
			</p>
		{:else}
			<ul class="space-y-1">
				{#each links as link (link.id)}
					<li class="rounded-md border border-line px-2.5 py-2">
						<div class="flex items-center gap-2.5">
							<span class="flex size-7 shrink-0 items-center justify-center rounded-full {link.is_expired ? 'bg-subtle text-ink-faint' : 'bg-accent-soft text-accent'}">
								<IconLink class="size-4" />
							</span>
							<div class="min-w-0 flex-1">
								<p class="flex items-center gap-1.5 truncate text-[13px] font-medium">
									{LINK_TYPE_LABELS[link.link_type]}
									{#if link.link_role !== 'viewer'}
										<span class="rounded-sm bg-accent-soft px-1 font-mono text-[10px] font-normal text-accent uppercase">
											{LINK_ROLE_LABELS[link.link_role]}
										</span>
									{/if}
									{#if link.has_password}
										<IconLock class="size-3.5 text-ink-faint" aria-label="Password protected" />
									{/if}
									{#if link.is_expired}
										<span class="rounded-sm bg-subtle px-1 font-mono text-[10px] font-normal text-ink-faint uppercase">expired</span>
									{/if}
								</p>
								<p class="truncate font-mono text-[10px] text-ink-faint">{linkSummary(link)}</p>
							</div>
							<button
								type="button"
								class="rounded-sm p-1 hover:bg-subtle {openLogId === link.id ? 'text-accent' : 'text-ink-faint hover:text-ink'}"
								aria-label="Show activity"
								aria-pressed={openLogId === link.id}
								title="Activity"
								onclick={() => (openLogId = openLogId === link.id ? null : link.id)}
							>
								<IconClock class="size-4" />
							</button>
							<button
								type="button"
								class="rounded-sm p-1 text-ink-faint hover:bg-danger-soft hover:text-danger"
								aria-label="Remove link"
								title="Remove link"
								onclick={() => handleRevoke(link)}
							>
								<IconTrash class="size-4" />
							</button>
						</div>
						{#if openLogId === link.id}
							<AccessLogList shareId={link.id} />
						{/if}
					</li>
				{/each}
			</ul>
		{/if}
	</div>

	{#if !isFormOpen}
		<Button onclick={() => (isFormOpen = true)}>
			<IconPlus class="size-4" />
			New link
		</Button>
	{:else}
		<form class="space-y-2.5 rounded-md border border-line p-3" onsubmit={handleCreate}>
			<p class="text-[13px] font-medium">New link</p>
			<div class="grid grid-cols-1 gap-1 sm:grid-cols-2">
				{#each availableTypes as type (type)}
					<label
						class="flex cursor-pointer items-start gap-2 rounded-md border px-2 py-1.5 {linkType === type
							? 'border-accent bg-accent-soft'
							: 'border-line hover:bg-subtle'}"
					>
						<input type="radio" name="link-type" value={type} bind:group={linkType} class="mt-0.5 accent-accent" />
						<span class="min-w-0">
							<span class="block font-medium">{LINK_TYPE_LABELS[type]}</span>
							<span class="block text-[11px] leading-snug text-ink-faint">{LINK_TYPE_DESCRIPTIONS[type]}</span>
						</span>
					</label>
				{/each}
			</div>

			{#if offersRoles}
				<label class="block space-y-1">
					<span class="block text-[11px] font-semibold tracking-wide text-ink-faint uppercase">People with the link are</span>
					<select bind:value={linkRole} class={inputClass} aria-label="Access in the editor">
						{#each LINK_ROLES as role (role)}
							<option value={role}>{LINK_ROLE_LABELS[role]}: {LINK_ROLE_DESCRIPTIONS[role]}</option>
						{/each}
					</select>
				</label>
			{/if}

			<div class="grid grid-cols-1 gap-1.5 sm:grid-cols-3">
				<input
					type="password"
					autocomplete="new-password"
					placeholder="Password (optional)"
					aria-label="Link password (optional)"
					bind:value={password}
					class={inputClass}
				/>
				<select bind:value={expiryDays} class={inputClass} aria-label="Expires">
					{#each EXPIRY_OPTIONS as option (option.days)}
						<option value={option.days}>{option.days === CUSTOM_EXPIRY ? 'Expires on a date' : option.days ? `Expires in ${option.label}` : 'No expiry'}</option>
					{/each}
				</select>
				<input
					type="number"
					min="1"
					inputmode="numeric"
					placeholder="Download limit"
					aria-label="Download limit (optional)"
					bind:value={downloadLimit}
					class={inputClass}
				/>
			</div>
			{#if expiryDays === CUSTOM_EXPIRY}
				<input type="date" bind:value={customExpiry} aria-label="Expiry date" class="{inputClass} sm:w-48" />
			{/if}

			{#if acceptsUploads}
				<div class="grid grid-cols-2 gap-1.5">
					<select bind:value={uploaderNameMode} class={inputClass} aria-label="Ask for the uploader's name">
						<option value="off">Don't ask for a name</option>
						<option value="optional">Ask for a name</option>
						<option value="required">Require a name</option>
					</select>
					<input
						inputmode="decimal"
						placeholder="Max file size (MB)"
						aria-label="Largest file people can upload, in megabytes (optional)"
						bind:value={maxFileMegabytes}
						class={inputClass}
					/>
				</div>
			{/if}

			{#if formError}
				<FormError message={formError} />
			{/if}

			<div class="flex justify-end gap-1.5">
				<Button onclick={() => (isFormOpen = false)}>Cancel</Button>
				<Button type="submit" variant="primary" disabled={isCreating}>
					<IconLink class="size-4" />
					{isCreating ? 'Creating...' : 'Create and copy link'}
				</Button>
			</div>
		</form>
	{/if}
</section>
