<script lang="ts">
	import IconTrash from '~icons/ph/trash';
	import { errorMessage } from '$lib/api/client';
	import { groupTrashHref } from '$lib/api/nodes';
	import { emptyGroupTrash, saveGroupTrashRetention, type Group } from '$lib/api/people';
	import { retentionHint } from '$lib/files/trash-retention';
	import { pluralizeItems } from '$lib/format';
	import { confirmations } from '$lib/stores/confirmations.svelte';
	import { site } from '$lib/stores/site.svelte';
	import { toasts } from '$lib/stores/toasts.svelte';
	import TrashRetentionSelect from '$lib/components/storage/TrashRetentionSelect.svelte';
	import Button from '$lib/components/ui/Button.svelte';
	import SettingsGroup from '$lib/components/ui/SettingsGroup.svelte';
	import SettingsRow from '$lib/components/ui/SettingsRow.svelte';

	let { group, onchanged }: { group: Group; onchanged: () => void } = $props();

	let isBusy = $state(false);

	const isManager = $derived(group.role === 'manager');

	async function saveRetention(days: number | null) {
		isBusy = true;
		try {
			await saveGroupTrashRetention(group.id, days);
			toasts.show('Trash setting saved');
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			isBusy = false;
			onchanged();
		}
	}

	async function emptyTrash() {
		const confirmed = await confirmations.ask({
			title: `Empty the trash of ${group.name}?`,
			message: 'Everything in this group\'s trash is deleted forever, for every member. This cannot be undone.',
			confirmLabel: 'Empty trash',
			danger: true
		});
		if (!confirmed) return;
		isBusy = true;
		try {
			const result = await emptyGroupTrash(group.id);
			toasts.show(`Deleted ${pluralizeItems(result.deleted)} forever`);
		} catch (error) {
			toasts.show(errorMessage(error), 'error');
		} finally {
			isBusy = false;
		}
	}
</script>

<SettingsGroup
	title="Group trash"
	description={isManager ? 'Applies to every file deleted from this group' : 'Only managers can change these'}
>
	<SettingsRow label="Empty trash automatically" hint={retentionHint(site.trashRetentionDays)}>
		<TrashRetentionSelect
			days={group.trash_retention_days ?? null}
			disabled={!isManager || isBusy}
			onselect={saveRetention}
		/>
	</SettingsRow>
	<SettingsRow label="Deleted files" hint="See and restore what was deleted from this group">
		<a href={groupTrashHref(group.id)} class="text-[13px] font-medium text-accent hover:underline">Open trash</a>
	</SettingsRow>
	{#if isManager}
		<SettingsRow label="Empty trash" hint="Delete everything in the group's trash forever">
			<Button onclick={emptyTrash} disabled={isBusy}>
				<IconTrash class="size-4" />
				Empty trash
			</Button>
		</SettingsRow>
	{/if}
</SettingsGroup>
