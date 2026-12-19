import type { NodeView } from '$lib/api/nodes';
import { writeDraggedNodeIds } from './drag';
import { handleFolderDrop } from './drop-actions';
import { DropTarget } from './drop-target.svelte';
import type { Selection } from './selection.svelte';

type InteractionOptions = {
	getItems: () => NodeView[];
	getCanEdit: () => boolean;
	selection: Selection;
	onopen: (item: NodeView) => void;
	onitemmenu: (x: number, y: number, item: NodeView, index: number) => void;
};

export class ItemInteractions {
	readonly dropTarget = new DropTarget();
	readonly isTouchDevice = window.matchMedia('(pointer: coarse)').matches;
	private options: InteractionOptions;

	constructor(options: InteractionOptions) {
		this.options = options;
	}

	private orderedIds(): string[] {
		return this.options.getItems().map((item) => item.id);
	}

	private canDropOn(item: NodeView): boolean {
		return (
			this.options.getCanEdit() && item.kind === 'folder' && !this.options.selection.has(item.id)
		);
	}

	get isDraggable(): boolean {
		return this.options.getCanEdit() && !this.isTouchDevice;
	}

	click = (event: MouseEvent, item: NodeView, index: number) => {
		const { selection, onopen } = this.options;
		if (this.isTouchDevice && selection.size === 0) {
			onopen(item);
			return;
		}
		if (this.isTouchDevice) {
			selection.handleClick({ shiftKey: false, ctrlKey: true, metaKey: false }, index, this.orderedIds());
			return;
		}
		const isDoubleClick = event.detail === 2;
		if (isDoubleClick) {
			onopen(item);
			return;
		}
		const isRepeatedClick = event.detail > 2;
		if (isRepeatedClick) {
			return;
		}
		selection.handleClick(event, index, this.orderedIds());
	};

	toggle = (item: NodeView, index: number) => {
		this.options.selection.toggle(item.id, index);
	};

	keydown = (event: KeyboardEvent, item: NodeView, index: number) => {
		if (event.key !== ' ') {
			return;
		}
		event.preventDefault();
		event.stopPropagation();
		this.toggle(item, index);
	};

	contextMenu = (event: MouseEvent, item: NodeView, index: number) => {
		event.preventDefault();
		event.stopPropagation();
		this.options.onitemmenu(event.clientX, event.clientY, item, index);
	};

	menuButton = (event: MouseEvent, item: NodeView, index: number) => {
		event.stopPropagation();
		const bounds = (event.currentTarget as HTMLElement).getBoundingClientRect();
		this.options.onitemmenu(bounds.left, bounds.bottom + 4, item, index);
	};

	dragStart = (event: DragEvent, item: NodeView, index: number) => {
		if (!event.dataTransfer) {
			return;
		}
		this.options.selection.ensureSelected(item.id, index);
		writeDraggedNodeIds(event.dataTransfer, [...this.options.selection.ids]);
	};

	dragEnd = () => {
		this.dropTarget.activeId = null;
	};

	dragOver = (event: DragEvent, item: NodeView) => {
		this.dropTarget.over(event, item.id, this.canDropOn(item));
	};

	dragLeave = (event: DragEvent, item: NodeView) => {
		this.dropTarget.leave(event, item.id);
	};

	drop = (event: DragEvent, item: NodeView) => {
		this.dropTarget.drop(event, item.id, this.canDropOn(item), handleFolderDrop);
	};
}
