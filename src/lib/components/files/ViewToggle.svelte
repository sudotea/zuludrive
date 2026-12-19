<script lang="ts">
	import IconLayoutGrid from '~icons/ph/squares-four';
	import IconList from '~icons/ph/list-bullets';
	import { layout, type ViewMode } from '$lib/stores/layout.svelte';
	import type { IconComponent } from '$lib/files/menu';

	const options: { mode: ViewMode; label: string; icon: IconComponent }[] = [
		{ mode: 'list', label: 'List view', icon: IconList },
		{ mode: 'grid', label: 'Grid view', icon: IconLayoutGrid }
	];
</script>

<div class="flex shrink-0 rounded-md border border-line p-0.5" role="group" aria-label="View">
	{#each options as option (option.mode)}
		{@const isActive = layout.viewMode === option.mode}
		<button
			type="button"
			class="rounded-sm p-1 {isActive
				? 'bg-accent-soft text-accent'
				: 'text-ink-faint hover:bg-subtle hover:text-ink'}"
			aria-label={option.label}
			aria-pressed={isActive}
			title={option.label}
			onclick={() => layout.setViewMode(option.mode)}
		>
			<option.icon class="size-4" />
		</button>
	{/each}
</div>
