<script lang="ts" module>
	import type { NodeView } from '$lib/api/nodes';

	export type NameDialogState = { mode: 'create'; parentId: string } | { mode: 'rename'; node: NodeView };
	export type PickerState = { mode: 'move' | 'copy'; nodeIds: string[] };
</script>

<script lang="ts">
	import { createFolder, renameNode } from '$lib/api/nodes';
	import { copyItems, moveItems } from '$lib/files/item-actions';
	import { notifyFolderChanged } from '$lib/stores/file-events';
	import FolderPickerDialog from './FolderPickerDialog.svelte';
	import ShareDialog from '$lib/components/sharing/ShareDialog.svelte';
	import VersionHistoryDialog from './VersionHistoryDialog.svelte';
	import NameDialog from './NameDialog.svelte';
	import OrganizeDialog from './OrganizeDialog.svelte';
	import ActivityDialog from './ActivityDialog.svelte';
	import CommentsDialog from '$lib/components/comments/CommentsDialog.svelte';

	type Props = {
		nameDialog: NameDialogState | null;
		picker: PickerState | null;
		versionTarget?: NodeView | null;
		shareTarget?: NodeView | null;
		organizeTarget?: NodeView | null;
		activityTarget?: NodeView | null;
		commentsTarget?: NodeView | null;
		canEdit?: boolean;
		onclosename: () => void;
		onclosepicker: () => void;
		oncloseversions?: () => void;
		onclosesharing?: () => void;
		oncloseorganize?: () => void;
		oncloseactivity?: () => void;
		onclosecomments?: () => void;
	};

	let {
		nameDialog,
		picker,
		versionTarget = null,
		shareTarget = null,
		organizeTarget = null,
		activityTarget = null,
		commentsTarget = null,
		canEdit = true,
		onclosename,
		onclosepicker,
		oncloseversions = () => {},
		onclosesharing = () => {},
		oncloseorganize = () => {},
		oncloseactivity = () => {},
		onclosecomments = () => {}
	}: Props = $props();

	async function submitName(name: string) {
		if (!nameDialog) {
			return;
		}
		if (nameDialog.mode === 'create') {
			await createFolder(nameDialog.parentId, name);
		} else {
			await renameNode(nameDialog.node.id, name);
		}
		notifyFolderChanged();
	}

	async function confirmPicker(targetFolderId: string) {
		if (!picker) {
			return;
		}
		if (picker.mode === 'move') {
			await moveItems(picker.nodeIds, targetFolderId);
		} else {
			await copyItems(picker.nodeIds, targetFolderId);
		}
	}
</script>

<NameDialog
	open={nameDialog !== null}
	title={nameDialog?.mode === 'rename' ? 'Rename' : 'New folder'}
	submitLabel={nameDialog?.mode === 'rename' ? 'Rename' : 'Create'}
	initialValue={nameDialog?.mode === 'rename' ? nameDialog.node.name : 'New folder'}
	onsubmit={submitName}
	onclose={onclosename}
/>

<FolderPickerDialog
	open={picker !== null}
	title={picker?.mode === 'copy' ? 'Copy to' : 'Move to'}
	actionLabel={picker?.mode === 'copy' ? 'Copy here' : 'Move here'}
	excludedIds={picker?.nodeIds ?? []}
	onconfirm={confirmPicker}
	onclose={onclosepicker}
/>

<VersionHistoryDialog file={versionTarget} {canEdit} onclose={oncloseversions} />

<ShareDialog node={shareTarget} onclose={onclosesharing} />

<OrganizeDialog item={organizeTarget} {canEdit} onclose={oncloseorganize} />
<ActivityDialog item={activityTarget} onclose={oncloseactivity} />
<CommentsDialog item={commentsTarget} onclose={onclosecomments} />
