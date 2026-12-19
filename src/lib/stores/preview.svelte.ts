import type { NodeView } from '$lib/api/nodes';
import { ownedFilesSource, type PreviewSource } from '$lib/files/preview-sources';

class PreviewStore {
	files = $state<NodeView[]>([]);
	index = $state(-1);
	source = $state<PreviewSource>(ownedFilesSource());
	isDetailsOpen = $state(false);

	get current(): NodeView | null {
		return this.files[this.index] ?? null;
	}

	get hasPrevious(): boolean {
		return this.index > 0;
	}

	get hasNext(): boolean {
		return this.index >= 0 && this.index < this.files.length - 1;
	}

	open(file: NodeView, siblings: NodeView[], source: PreviewSource = ownedFilesSource()) {
		const files = siblings.filter((item) => item.kind === 'file');
		const position = files.findIndex((item) => item.id === file.id);
		this.source = source;
		this.files = position === -1 ? [file] : files;
		this.index = Math.max(position, 0);
		this.reportViewed();
	}

	previous() {
		if (this.hasPrevious) {
			this.index -= 1;
			this.reportViewed();
		}
	}

	next() {
		if (this.hasNext) {
			this.index += 1;
			this.reportViewed();
		}
	}

	private reportViewed() {
		const file = this.current;
		if (file) {
			this.source.onviewed?.(file);
		}
	}

	toggleDetails() {
		this.isDetailsOpen = !this.isDetailsOpen;
	}

	close() {
		this.files = [];
		this.index = -1;
	}
}

export const preview = new PreviewStore();
