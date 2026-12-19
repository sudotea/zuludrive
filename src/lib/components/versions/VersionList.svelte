<script lang="ts">
	import IconClock from '~icons/ph/clock';
	import IconTag from '~icons/ph/tag-fill';
	import type { FileVersion } from '$lib/api/versions';
	import { region } from '$lib/stores/region.svelte';
	import UserAvatar from '$lib/components/UserAvatar.svelte';

	type Props = {
		versions: FileVersion[];
		selectedId: string | null;
		namedOnly: boolean;
		onselect: (version: FileVersion) => void;
	};

	let { versions, selectedId, namedOnly = $bindable(), onselect }: Props = $props();

	const visible = $derived(namedOnly ? versions.filter((version) => version.label) : versions);

	const days = $derived.by(() => {
		const formatter = new Intl.DateTimeFormat(region.languageTag, {
			weekday: 'long',
			month: 'long',
			day: 'numeric',
			year: 'numeric'
		});
		const groups: { label: string; versions: FileVersion[] }[] = [];
		for (const version of visible) {
			const label = formatter.format(new Date(version.created_at * 1000));
			const current = groups.at(-1);
			if (current?.label === label) current.versions.push(version);
			else groups.push({ label, versions: [version] });
		}
		return groups;
	});
</script>

<aside class="flex h-full flex-col bg-surface" aria-label="Versions">
	<div class="shrink-0 px-4 pt-4 pb-1">
		<h2 class="text-[14px] font-semibold">Version history</h2>
		<label class="mt-1.5 flex items-center gap-2 text-[12px] text-ink-muted">
			<input type="checkbox" bind:checked={namedOnly} class="accent-accent" />
			Named versions only
		</label>
	</div>

	<div class="min-h-0 flex-1 overflow-y-auto px-2 py-2">
		{#if visible.length === 0}
			<p class="px-2 py-6 text-center text-[12px] text-ink-faint">
				{namedOnly ? 'No named versions yet' : 'No versions yet'}
			</p>
		{/if}
		{#each days as day (day.label)}
			<p class="px-2 pt-3 pb-1.5 text-[11px] font-semibold tracking-wide text-ink-faint uppercase">{day.label}</p>
			<ul class="flex flex-col gap-1">
				{#each day.versions as version (version.id)}
					{@const isSelected = version.id === selectedId}
					<li>
						<button
							type="button"
							class="w-full rounded-md border px-3 py-2.5 text-left {isSelected
								? 'border-accent bg-accent-soft'
								: 'border-transparent hover:bg-subtle'}"
							aria-current={isSelected ? 'true' : undefined}
							onclick={() => onselect(version)}
						>
							<span class="flex items-center gap-2">
								<IconClock class="size-3.5 shrink-0 text-ink-faint" />
								<span class="min-w-0 flex-1 truncate font-semibold">
									{region.formatTime(new Date(version.created_at * 1000))}
								</span>
								<span
									class="shrink-0 rounded-sm px-1.5 py-px font-mono text-[9px] tracking-wide uppercase {version.is_current
										? 'bg-accent text-accent-foreground'
										: 'bg-subtle text-ink-faint'}"
								>
									{version.is_current ? 'Current' : version.label ? 'Named' : 'Auto saved'}
								</span>
							</span>
							{#if version.label}
								<span class="mt-1 flex items-center gap-1.5 text-[12px] text-ink">
									<IconTag class="size-3 shrink-0 text-accent" />
									<span class="truncate">{version.label}</span>
								</span>
							{/if}
							<span class="mt-1.5 flex items-center gap-2 text-[12px] text-ink-muted">
								<UserAvatar name={version.created_by_name ?? 'Unknown'} avatarUrl={version.created_by_avatar_url ?? null} />
								<span class="truncate">{version.created_by_name ?? 'Unknown'}</span>
							</span>
						</button>
					</li>
				{/each}
			</ul>
		{/each}
	</div>
</aside>
