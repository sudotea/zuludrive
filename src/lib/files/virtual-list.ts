export const VIRTUALIZE_FROM_ITEMS = 200;

const OVERSCAN_ROWS = 6;

export type Box = { left: number; top: number; width: number; height: number };

export type GridGeometry = {
	itemCount: number;
	columns: number;
	rowPitch: number;
	itemHeight: number;
	columnPitch: number;
	itemWidth: number;
	top: number;
	left: number;
};

export type RowWindow = {
	start: number;
	end: number;
	paddingTop: number;
	paddingBottom: number;
};

function clamp(value: number, min: number, max: number): number {
	return Math.min(Math.max(value, min), max);
}

export function rowWindow(geometry: GridGeometry, scrollTop: number, viewportHeight: number): RowWindow {
	const { itemCount, columns, rowPitch, top } = geometry;
	const rowCount = Math.ceil(itemCount / columns);
	const firstRow = clamp(Math.floor((scrollTop - top) / rowPitch) - OVERSCAN_ROWS, 0, rowCount);
	const lastRow = clamp(Math.ceil((scrollTop + viewportHeight - top) / rowPitch) + OVERSCAN_ROWS, firstRow, rowCount);
	return {
		start: firstRow * columns,
		end: Math.min(lastRow * columns, itemCount),
		paddingTop: firstRow * rowPitch,
		paddingBottom: (rowCount - lastRow) * rowPitch
	};
}

export function indexesInBox(geometry: GridGeometry, box: Box): number[] {
	const { itemCount, columns, rowPitch, itemHeight, columnPitch, itemWidth, top, left } = geometry;
	const rowCount = Math.ceil(itemCount / columns);
	const firstRow = clamp(Math.floor((box.top - top) / rowPitch), 0, rowCount);
	const lastRow = clamp(Math.floor((box.top + box.height - top) / rowPitch), -1, rowCount - 1);
	const hits: number[] = [];
	for (let row = firstRow; row <= lastRow; row++) {
		const rowTop = top + row * rowPitch;
		if (rowTop >= box.top + box.height || rowTop + itemHeight <= box.top) continue;
		for (let column = 0; column < columns; column++) {
			const index = row * columns + column;
			if (index >= itemCount) break;
			const itemLeft = left + column * columnPitch;
			if (itemLeft < box.left + box.width && itemLeft + itemWidth > box.left) {
				hits.push(index);
			}
		}
	}
	return hits;
}

export function itemTop(geometry: GridGeometry, index: number): number {
	return geometry.top + Math.floor(index / geometry.columns) * geometry.rowPitch;
}

export function scrollRangeIntoView(container: HTMLElement, top: number, height: number, topInset: number) {
	if (top - topInset < container.scrollTop) {
		container.scrollTop = top - topInset;
	} else if (top + height > container.scrollTop + container.clientHeight) {
		container.scrollTop = top + height - container.clientHeight;
	}
}
