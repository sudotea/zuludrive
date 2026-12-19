import { SvelteSet } from 'svelte/reactivity';

type ModifierEvent = Pick<MouseEvent, 'shiftKey' | 'ctrlKey' | 'metaKey'>;

export class Selection {
	ids = new SvelteSet<string>();
	private anchorIndex: number | null = null;

	get size(): number {
		return this.ids.size;
	}

	get anchor(): number | null {
		return this.anchorIndex;
	}

	has(id: string): boolean {
		return this.ids.has(id);
	}

	clear() {
		this.ids.clear();
		this.anchorIndex = null;
	}

	selectOnly(id: string, index: number) {
		this.ids.clear();
		this.ids.add(id);
		this.anchorIndex = index;
	}

	ensureSelected(id: string, index: number) {
		if (!this.ids.has(id)) {
			this.selectOnly(id, index);
		}
	}

	selectAll(orderedIds: string[]) {
		orderedIds.forEach((id) => this.ids.add(id));
	}

	handleClick(event: ModifierEvent, index: number, orderedIds: string[]) {
		const id = orderedIds[index];
		const isToggle = event.ctrlKey || event.metaKey;

		if (event.shiftKey && this.anchorIndex !== null) {
			if (!isToggle) {
				this.ids.clear();
			}
			const start = Math.min(this.anchorIndex, index);
			const end = Math.max(this.anchorIndex, index);
			for (let position = start; position <= end; position += 1) {
				this.ids.add(orderedIds[position]);
			}
			return;
		}

		if (isToggle) {
			if (this.ids.has(id)) {
				this.ids.delete(id);
			} else {
				this.ids.add(id);
			}
			this.anchorIndex = index;
			return;
		}

		this.selectOnly(id, index);
	}

	moveBy(step: number, orderedIds: string[], extend: boolean): number | null {
		if (orderedIds.length === 0) {
			return null;
		}

		const currentIndex = this.anchorIndex ?? (step > 0 ? -1 : orderedIds.length);
		const nextIndex = Math.min(Math.max(currentIndex + step, 0), orderedIds.length - 1);

		if (extend) {
			this.ids.add(orderedIds[nextIndex]);
			this.anchorIndex = nextIndex;
		} else {
			this.selectOnly(orderedIds[nextIndex], nextIndex);
		}
		return nextIndex;
	}

	toggle(id: string, index: number) {
		if (this.ids.has(id)) {
			this.ids.delete(id);
		} else {
			this.ids.add(id);
		}
		this.anchorIndex = index;
	}

	replaceWith(nextIds: Iterable<string>) {
		const next = new Set(nextIds);
		for (const id of [...this.ids]) {
			if (!next.has(id)) {
				this.ids.delete(id);
			}
		}
		for (const id of next) {
			if (!this.ids.has(id)) {
				this.ids.add(id);
			}
		}
	}

	retain(validIds: string[]) {
		const valid = new Set(validIds);
		for (const id of [...this.ids]) {
			if (!valid.has(id)) {
				this.ids.delete(id);
			}
		}
	}
}
