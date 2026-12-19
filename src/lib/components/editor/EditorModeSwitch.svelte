<script lang="ts">
	import IconEye from '~icons/ph/eye';
	import IconNotePencil from '~icons/ph/note-pencil';
	import IconPencil from '~icons/ph/pencil-simple';
	import { EDITOR_MODE_DESCRIPTIONS, EDITOR_MODE_LABELS, type EditorMode } from '$lib/files/editor-modes';

	let { modes, mode = $bindable() }: { modes: EditorMode[]; mode: EditorMode } = $props();

	const MODE_ICONS = { editing: IconPencil, suggesting: IconNotePencil, viewing: IconEye };

	const buttonClass = (isActive: boolean) =>
		`flex items-center gap-1 rounded-sm px-2 py-1 text-[12px] ${isActive ? 'bg-surface font-medium text-ink shadow-[0_1px_2px_rgb(0_0_0/0.08)]' : 'text-ink-muted hover:text-ink'}`;
</script>

{#if modes.length > 1}
	<div class="flex rounded-md bg-subtle p-0.5" role="radiogroup" aria-label="Mode">
		{#each modes as value (value)}
			{@const Icon = MODE_ICONS[value]}
			<button
				type="button"
				role="radio"
				aria-checked={mode === value}
				aria-label={EDITOR_MODE_LABELS[value]}
				title={EDITOR_MODE_DESCRIPTIONS[value]}
				class={buttonClass(mode === value)}
				onclick={() => (mode = value)}
			>
				<Icon class="size-3.5" />
				<span class="hidden lg:inline">{EDITOR_MODE_LABELS[value]}</span>
			</button>
		{/each}
	</div>
{/if}
