<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import IconArrowCounterClockwise from '~icons/ph/arrow-counter-clockwise';
	import IconArrowLeft from '~icons/ph/arrow-left';
	import IconFileX from '~icons/ph/file-x-duotone';
	import IconTag from '~icons/ph/tag';
	import { errorMessage } from '$lib/api/client';
	import { fetchNodeDetails, type NodeView } from '$lib/api/nodes';
	import { fetchVersions, fetchVersionText, restoreVersion, setVersionLabel, type FileVersion } from '$lib/api/versions';
	import { diffLines, diffStats, type DiffLine } from '$lib/files/line-diff';
	import { formatDateTime } from '$lib/format';
	import { toasts } from '$lib/stores/toasts.svelte';
	import PageHead from '$lib/components/PageHead.svelte';
	import UserAvatar from '$lib/components/UserAvatar.svelte';
	import NameDialog from '$lib/components/files/NameDialog.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import EmptyState from '$lib/components/ui/EmptyState.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import VersionDiff from './VersionDiff.svelte';
	import VersionList from './VersionList.svelte';

	type CompareMode = 'previous' | 'current';

	let { fileId }: { fileId: string } = $props();

	const selectClass = 'h-7 rounded-sm border border-line-strong bg-field px-2 text-[12px] text-ink outline-none focus:border-accent';

	let file = $state<NodeView | null>(null);
	let canEdit = $state(false);
	let versions = $state<FileVersion[]>([]);
	let selectedId = $state<string | null>(null);
	let compareMode = $state<CompareMode>('previous');
	let showAllLines = $state(false);
	let namedOnly = $state(false);
	let lines = $state<DiffLine[]>([]);
	let isLoading = $state(true);
	let isComparing = $state(false);
	let loadError = $state('');
	let isNaming = $state(false);
	let isRestoring = $state(false);

	const texts = new Map<string, Promise<string>>();

	const selectedIndex = $derived(versions.findIndex((version) => version.id === selectedId));
	const selected = $derived(selectedIndex >= 0 ? versions[selectedIndex] : null);
	const current = $derived(versions.find((version) => version.is_current) ?? null);
	const stats = $derived(diffStats(lines));

	function textOf(versionId: string): Promise<string> {
		let pending = texts.get(versionId);
		if (!pending) {
			pending = fetchVersionText(fileId, versionId);
			texts.set(versionId, pending);
		}
		return pending;
	}

	async function load() {
		try {
			const [details, list] = await Promise.all([fetchNodeDetails(fileId), fetchVersions(fileId)]);
			file = details.node ?? null;
			canEdit = details.can_edit;
			versions = list;
			selectedId ??= list[0]?.id ?? null;
		} catch (error) {
			loadError = errorMessage(error);
		} finally {
			isLoading = false;
		}
	}

	onMount(load);

	$effect(() => {
		const target = selected;
		const base = compareMode === 'previous' ? (versions[selectedIndex + 1] ?? null) : current;
		if (!target) return;
		let isStale = false;
		isComparing = true;
		Promise.all([textOf(target.id), base ? textOf(base.id) : Promise.resolve('')])
			.then(([targetText, baseText]) => {
				if (!isStale) lines = diffLines(baseText, targetText);
			})
			.catch((error: unknown) => {
				if (!isStale) toasts.show(errorMessage(error), 'error');
			})
			.finally(() => {
				if (!isStale) isComparing = false;
			});
		return () => {
			isStale = true;
		};
	});

	async function nameVersion(label: string) {
		if (!selected) return;
		await setVersionLabel(fileId, selected.id, label);
		toasts.show('Version named');
		versions = await fetchVersions(fileId);
	}

	async function restore() {
		if (!selected) return;
		isRestoring = true;
		try {
			await restoreVersion(fileId, selected.id);
			toasts.show('Version restored');
			await goto(`/edit/${encodeURIComponent(fileId)}`);
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			isRestoring = false;
		}
	}
</script>

<PageHead title={file ? `Version history, ${file.name}` : 'Version history'} description="Earlier versions of this file" />

<section class="flex h-dvh flex-col bg-canvas" aria-label="Version history">
	<header class="flex shrink-0 flex-wrap items-center gap-3 px-3 py-2 sm:px-4">
		<a
			href="/edit/{encodeURIComponent(fileId)}"
			class="rounded-md p-1.5 text-ink-muted hover:bg-subtle hover:text-ink"
			aria-label="Back to the editor"
			title="Back to the editor"
		>
			<IconArrowLeft class="size-4" />
		</a>
		<div class="min-w-0 flex-1">
			<p class="text-[11px] text-ink-faint">Version history</p>
			<h1 class="truncate text-[15px] font-semibold tracking-tight" translate="no">{file?.name ?? ''}</h1>
		</div>
		{#if canEdit && selected}
			<Button onclick={() => (isNaming = true)}>
				<IconTag class="size-4" />
				<span class="hidden sm:inline">{selected.label ? 'Rename version' : 'Name this version'}</span>
			</Button>
			<Button variant="primary" disabled={selected.is_current || isRestoring} onclick={restore}>
				<IconArrowCounterClockwise class="size-4" />
				<span class="hidden sm:inline">Restore this version</span>
			</Button>
		{/if}
	</header>

	<div class="flex min-h-0 flex-1 gap-2 px-2 pb-2 sm:px-3">
		{#if loadError}
			<div class="flex flex-1 items-center justify-center rounded-md border border-line bg-surface">
				<EmptyState icon={IconFileX} title="Version history cannot be shown" description={loadError} />
			</div>
		{:else if isLoading}
			<Skeleton class="h-full flex-1 rounded-md" />
			<Skeleton class="hidden h-full w-72 rounded-md md:block" />
		{:else}
			<div class="min-w-0 flex-1 overflow-y-auto rounded-md border border-line bg-surface p-3 sm:p-4">
				<select
					value={selectedId ?? ''}
					class="{selectClass} mb-3 h-8 w-full md:hidden"
					aria-label="Version"
					onchange={(event) => (selectedId = event.currentTarget.value)}
				>
					{#each versions as version (version.id)}
						<option value={version.id}>
							{formatDateTime(version.created_at)}{version.label ? `, ${version.label}` : ''}{version.is_current ? ' (current)' : ''}
						</option>
					{/each}
				</select>
				{#if selected}
					<div class="mb-3 flex flex-wrap items-center gap-3">
						<UserAvatar name={selected.created_by_name ?? 'Unknown'} avatarUrl={selected.created_by_avatar_url ?? null} size="medium" />
						<div class="min-w-0 flex-1">
							<p class="truncate font-semibold">
								{selected.label ?? (selected.is_current ? 'Current version' : 'Auto saved version')}
							</p>
							<p class="truncate text-[12px] text-ink-faint">
								{formatDateTime(selected.created_at)}{selected.created_by_name ? `, edited by ${selected.created_by_name}` : ''}
							</p>
						</div>
						<span class="font-mono text-[12px] tabular-nums" translate="no">
							<span class="text-success">+{stats.added}</span>
							<span class="ml-1 text-danger">-{stats.removed}</span>
						</span>
						<select bind:value={compareMode} class={selectClass} aria-label="Compare with">
							<option value="previous">Changes in this version</option>
							<option value="current">Compared to the current version</option>
						</select>
						<label class="flex items-center gap-1.5 text-[12px] text-ink-muted">
							<input type="checkbox" bind:checked={showAllLines} class="accent-accent" />
							Show all lines
						</label>
					</div>
					{#if isComparing && lines.length === 0}
						<Skeleton class="h-40 w-full rounded-md" />
					{:else if stats.added === 0 && stats.removed === 0 && !showAllLines}
						<p class="rounded-md bg-subtle px-4 py-6 text-center text-[13px] text-ink-muted">
							{compareMode === 'current' ? 'This version matches the current version' : 'No changes in this version'}
						</p>
					{:else}
						<VersionDiff {lines} {showAllLines} />
					{/if}
				{/if}
			</div>
			<div class="hidden w-72 shrink-0 overflow-hidden rounded-md border border-line md:block">
				<VersionList {versions} {selectedId} bind:namedOnly onselect={(version) => (selectedId = version.id)} />
			</div>
		{/if}
	</div>
</section>

<NameDialog
	open={isNaming}
	title="Name this version"
	submitLabel="Save name"
	initialValue={selected?.label ?? ''}
	onsubmit={nameVersion}
	onclose={() => (isNaming = false)}
/>
