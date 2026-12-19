import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import { fetchAllChildren, type NodeView } from '$lib/api/nodes';

type BranchState = {
	folders: NodeView[];
	isLoading: boolean;
	error: string;
};

export class FolderTree {
	private branches = new SvelteMap<string, BranchState>();
	private expandedIds = new SvelteSet<string>();
	private excludedIds: string[] = [];

	reset(excludedIds: string[]) {
		this.excludedIds = excludedIds;
		this.branches.clear();
		this.expandedIds.clear();
	}

	branch(folderId: string): BranchState | undefined {
		return this.branches.get(folderId);
	}

	isExpanded(folderId: string): boolean {
		return this.expandedIds.has(folderId);
	}

	hasNoSubfolders(folderId: string): boolean {
		const branch = this.branches.get(folderId);
		return branch !== undefined && !branch.isLoading && !branch.error && branch.folders.length === 0;
	}

	async expand(folderId: string) {
		this.expandedIds.add(folderId);
		await this.load(folderId);
	}

	collapse(folderId: string) {
		this.expandedIds.delete(folderId);
	}

	toggle(folderId: string) {
		if (this.isExpanded(folderId)) {
			this.collapse(folderId);
		} else {
			this.expand(folderId);
		}
	}

	async expandPath(folderIds: string[]) {
		for (const folderId of folderIds) {
			await this.expand(folderId);
		}
	}

	private async load(folderId: string) {
		const existing = this.branches.get(folderId);
		if (existing && !existing.error) {
			return;
		}
		this.branches.set(folderId, { folders: [], isLoading: true, error: '' });
		try {
			const children = await fetchAllChildren(folderId);
			const folders = children.filter((child) => child.kind === 'folder' && !this.excludedIds.includes(child.id));
			this.branches.set(folderId, { folders, isLoading: false, error: '' });
		} catch (error) {
			const message = error instanceof Error ? error.message : 'Could not load folders';
			this.branches.set(folderId, { folders: [], isLoading: false, error: message });
		}
	}
}
