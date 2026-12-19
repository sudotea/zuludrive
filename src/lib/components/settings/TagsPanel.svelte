<script lang="ts">
	import { onMount } from 'svelte';
	import IconTrash from '~icons/ph/trash';
	import { errorMessage } from '$lib/api/client';
	import { deleteTag, updateTag, type TagSummary } from '$lib/api/tags';
	import { COLOR_SWATCHES, swatch } from '$lib/groups/appearance';
	import { confirmations } from '$lib/stores/confirmations.svelte';
	import { notifyFolderChanged } from '$lib/stores/file-events';
	import { tags } from '$lib/stores/tags.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import SettingsGroup from '$lib/components/ui/SettingsGroup.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	onMount(() => tags.refresh());

	async function save(tag: TagSummary, changes: { name?: string; color?: string }) {
		try {
			await updateTag(tag.id, changes);
			await tags.refresh();
			notifyFolderChanged();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}

	function handleRename(tag: TagSummary, event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const name = input.value.trim();
		if (name && name !== tag.name) {
			save(tag, { name });
		} else {
			input.value = tag.name;
		}
	}

	async function handleDelete(tag: TagSummary) {
		const confirmed = await confirmations.ask({
			title: 'Delete tag',
			message: `Remove the tag "${tag.name}" from ${tag.item_count} items? The items themselves are not changed.`,
			confirmLabel: 'Delete tag',
			danger: true
		});
		if (!confirmed) return;
		try {
			await deleteTag(tag.id);
			await tags.refresh();
			notifyFolderChanged();
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		}
	}
</script>

<SettingsGroup title="Tags" description="Only you can see your tags. Add them from a file's menu.">
	{#if tags.list.length === 0}
		<p class="px-2 py-2 text-xs text-ink-faint">You have no tags yet.</p>
	{:else}
		<ul class="space-y-1 px-1 pb-1">
			{#each tags.list as tag (tag.id)}
				<li class="flex flex-wrap items-center gap-2 rounded-md px-2 py-1.5 hover:bg-subtle/60">
					<span class="size-3 shrink-0 rounded-full" style="background-color: {swatch(tag.color)}"></span>
					<input
						value={tag.name}
						maxlength="40"
						aria-label="Name of tag {tag.name}"
						class="{INPUT_CLASS} h-7 max-w-48 min-w-0 flex-1"
						onchange={(event) => handleRename(tag, event)}
					/>
					<span class="font-mono text-[11px] text-ink-faint">{tag.item_count} items</span>
					<div class="ml-auto flex gap-1" role="radiogroup" aria-label="Color of {tag.name}">
						{#each Object.entries(COLOR_SWATCHES) as [name, hex] (name)}
							<button
								type="button"
								role="radio"
								aria-checked={tag.color === name}
								aria-label={name}
								class="size-4 rounded-sm {tag.color === name ? 'ring-2 ring-ink ring-offset-1 ring-offset-surface' : 'hover:opacity-80'}"
								style="background-color: {hex}"
								onclick={() => save(tag, { color: name })}
							></button>
						{/each}
					</div>
					<button
						type="button"
						class="rounded-md p-1.5 text-ink-faint hover:bg-danger-soft hover:text-danger"
						aria-label="Delete tag {tag.name}"
						title="Delete tag"
						onclick={() => handleDelete(tag)}
					>
						<IconTrash class="size-4" />
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</SettingsGroup>
