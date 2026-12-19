<script lang="ts">
	import IconCheck from '~icons/ph/check-bold';
	import IconPlus from '~icons/ph/plus-bold';
	import { errorMessage } from '$lib/api/client';
	import type { NodeView } from '$lib/api/nodes';
	import { createTag, setFolderColor, setItemTags } from '$lib/api/tags';
	import { swatch } from '$lib/groups/appearance';
	import { notifyFolderChanged } from '$lib/stores/file-events';
	import { tags } from '$lib/stores/tags.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import ColorPicker from '$lib/components/ColorPicker.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import Dialog from '$lib/components/ui/Dialog.svelte';
	import FormError from '$lib/components/ui/FormError.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	type Props = {
		item: NodeView | null;
		canEdit: boolean;
		onclose: () => void;
	};

	let { item, canEdit, onclose }: Props = $props();

	const NEW_TAG_COLORS = ['indigo', 'blue', 'violet', 'teal', 'green', 'orange', 'rose', 'slate'];

	let folderColor = $state<string | null>(null);
	let selectedTagIds = $state<string[]>([]);
	let newTagName = $state('');
	let formError = $state('');
	let isSaving = $state(false);

	$effect(() => {
		const current = item;
		if (!current) return;
		folderColor = current.color ?? null;
		selectedTagIds = (current.tags ?? []).map((tag) => tag.id);
		newTagName = '';
		formError = '';
		if (!tags.hasLoaded) tags.refresh();
	});

	const isFolder = $derived(item?.kind === 'folder');

	function toggleTag(tagId: string) {
		selectedTagIds = selectedTagIds.includes(tagId)
			? selectedTagIds.filter((id) => id !== tagId)
			: [...selectedTagIds, tagId];
	}

	async function handleCreateTag(event: SubmitEvent) {
		event.preventDefault();
		const name = newTagName.trim();
		if (!name) return;
		try {
			const color = NEW_TAG_COLORS[tags.list.length % NEW_TAG_COLORS.length];
			const created = await createTag(name, color);
			selectedTagIds = [...selectedTagIds, created.id];
			newTagName = '';
			await tags.refresh();
		} catch (error) {
			formError = errorMessage(error);
		}
	}

	async function handleSave() {
		if (!item) return;
		isSaving = true;
		formError = '';
		try {
			if (isFolder && canEdit && folderColor !== (item.color ?? null)) {
				await setFolderColor(item.id, folderColor);
			}
			await setItemTags(item.id, selectedTagIds);
			notifyFolderChanged();
			await tags.refresh();
			toasts.show('Saved');
			onclose();
		} catch (error) {
			formError = errorMessage(error);
		} finally {
			isSaving = false;
		}
	}
</script>

<Dialog open={item !== null} title={isFolder ? 'Color and tags' : 'Tags'} {onclose}>
	<div class="space-y-5">
		{#if isFolder}
			<section aria-label="Folder color">
				<p class="mb-1.5 text-xs font-medium text-ink-muted">Folder color</p>
				{#if canEdit}
					<ColorPicker value={folderColor} allowNone onchange={(color) => (folderColor = color)} />
				{:else}
					<p class="text-xs text-ink-faint">You need edit access to change the color.</p>
				{/if}
				<p class="mt-1.5 text-[11px] text-ink-faint">Everyone who can see this folder sees its color.</p>
			</section>
		{/if}

		<section aria-label="Tags">
			<p class="mb-1.5 text-xs font-medium text-ink-muted">Your tags</p>
			{#if tags.list.length > 0}
				<ul class="mb-3 flex flex-wrap gap-1.5">
					{#each tags.list as tag (tag.id)}
						{@const isSelected = selectedTagIds.includes(tag.id)}
						<li>
							<button
								type="button"
								aria-pressed={isSelected}
								class="flex items-center gap-1.5 rounded-md border px-2 py-1 text-xs {isSelected
									? 'border-transparent font-medium'
									: 'border-line text-ink-muted hover:bg-subtle'}"
								style={isSelected
									? `background-color: color-mix(in srgb, ${swatch(tag.color)} 18%, transparent); color: ${swatch(tag.color)}`
									: undefined}
								onclick={() => toggleTag(tag.id)}
							>
								{#if isSelected}
									<IconCheck class="size-3" />
								{:else}
									<span class="size-2 rounded-full" style="background-color: {swatch(tag.color)}"></span>
								{/if}
								{tag.name}
							</button>
						</li>
					{/each}
				</ul>
			{/if}
			<form class="flex gap-1.5" onsubmit={handleCreateTag}>
				<input bind:value={newTagName} maxlength="40" placeholder="New tag name" aria-label="New tag name" class="{INPUT_CLASS} h-8" />
				<Button type="submit" class="h-8" disabled={!newTagName.trim()}>
					<IconPlus class="size-4" />
					Add
				</Button>
			</form>
			<p class="mt-1.5 text-[11px] text-ink-faint">Tags are only visible to you.</p>
		</section>

		{#if formError}
			<FormError message={formError} />
		{/if}
	</div>

	{#snippet footer()}
		<Button onclick={onclose}>Cancel</Button>
		<Button variant="primary" disabled={isSaving} onclick={handleSave}>{isSaving ? 'Saving...' : 'Save'}</Button>
	{/snippet}
</Dialog>
