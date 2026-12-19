<script lang="ts" generics="SectionId extends string">
	import type { Snippet } from 'svelte';
	import type { IconComponent } from '$lib/files/menu';

	type PageSection = {
		id: SectionId;
		label: string;
		description: string;
		icon: IconComponent;
	};

	type Props = {
		title: string;
		icon: IconComponent;
		sections: PageSection[];
		activeId: SectionId;
		onselect: (id: SectionId) => void;
		width?: 'narrow' | 'wide';
		children: Snippet;
	};

	let { title, icon: TitleIcon, sections, activeId, onselect, width = 'narrow', children }: Props = $props();

	const columnClass = $derived(width === 'wide' ? 'mx-auto w-full max-w-5xl' : 'mx-auto w-full max-w-3xl');

	const activeSection = $derived(sections.find((section) => section.id === activeId) ?? sections[0]);
</script>

<section class="flex h-full flex-col" aria-label={title}>
	<div class="{columnClass} flex shrink-0 items-center gap-1.5 px-3 pt-4 pb-2 sm:px-4">
		<a
			href="/"
			class="shrink-0 rounded-sm px-1 py-0.5 font-mono text-[13px] font-semibold tracking-tighter text-ink-muted hover:bg-subtle hover:text-ink"
		>
			Z:<span class="text-accent">//</span>
		</a>
		<TitleIcon class="size-4 shrink-0 text-accent" />
		<h1 class="truncate text-[15px] font-semibold tracking-tight">{title}</h1>
	</div>

	<div class="{columnClass} flex shrink-0 gap-0.5 overflow-x-auto px-2 pb-2 sm:px-3" aria-label="{title} sections" role="tablist">
			{#each sections as section (section.id)}
				{@const isActive = section.id === activeId}
				<button
					type="button"
					role="tab"
					aria-selected={isActive}
					class="flex shrink-0 items-center gap-1.5 rounded-md px-2.5 py-1 text-[13px] {isActive
						? 'bg-accent-soft font-medium text-accent'
						: 'text-ink-muted hover:bg-subtle hover:text-ink'}"
					onclick={() => onselect(section.id)}
				>
					<section.icon class="size-4 shrink-0" />
					{section.label}
				</button>
			{/each}
	</div>

	<div class="min-h-0 flex-1 overflow-y-auto pt-2 pb-24">
		<div class="{columnClass} px-3 sm:px-4">
			<p class="mb-2.5 text-xs text-ink-faint">{activeSection.description}</p>
			{@render children()}
		</div>
	</div>
</section>
