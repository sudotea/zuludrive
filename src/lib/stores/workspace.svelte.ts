import { ROOT_ID } from '$lib/api/nodes';

class WorkspaceStore {
	currentFolderId = $state(ROOT_ID);
	canEditCurrentFolder = $state(true);

	enterFolder(folderId: string, canEdit: boolean) {
		this.currentFolderId = folderId;
		this.canEditCurrentFolder = canEdit;
	}

	leaveFolder() {
		this.currentFolderId = ROOT_ID;
		this.canEditCurrentFolder = true;
	}
}

export const workspace = new WorkspaceStore();
