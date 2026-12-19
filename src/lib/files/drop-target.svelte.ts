import { isDroppable } from './drag';

export class DropTarget {
	activeId = $state<string | null>(null);

	over(event: DragEvent, targetId: string, enabled: boolean) {
		if (!enabled || !isDroppable(event)) {
			return;
		}
		event.preventDefault();
		event.stopPropagation();
		this.activeId = targetId;
	}

	leave(event: DragEvent, targetId: string) {
		const element = event.currentTarget as HTMLElement;
		if (element.contains(event.relatedTarget as Node | null)) {
			return;
		}
		if (this.activeId === targetId) {
			this.activeId = null;
		}
	}

	drop(
		event: DragEvent,
		targetId: string,
		enabled: boolean,
		ondrop: (dataTransfer: DataTransfer, targetId: string) => void
	) {
		this.activeId = null;
		if (!enabled || !isDroppable(event) || !event.dataTransfer) {
			return;
		}
		event.preventDefault();
		event.stopPropagation();
		ondrop(event.dataTransfer, targetId);
	}

	isActive(targetId: string): boolean {
		return this.activeId === targetId;
	}
}
