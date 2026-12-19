export type DiffLine = {
	kind: 'same' | 'added' | 'removed';
	text: string;
	oldNumber: number | null;
	newNumber: number | null;
};

export type DiffStats = {
	added: number;
	removed: number;
};

const MAX_EDIT_DISTANCE = 20_000;

function splitLines(text: string): string[] {
	if (text === '') return [];
	const lines = text.split('\n');
	if (lines[lines.length - 1] === '') lines.pop();
	return lines;
}

function shortestEditTrace(oldLines: string[], newLines: string[]): Map<number, number>[] | null {
	const maxDistance = Math.min(oldLines.length + newLines.length, MAX_EDIT_DISTANCE);
	let furthest = new Map<number, number>([[1, 0]]);
	const trace: Map<number, number>[] = [];
	for (let distance = 0; distance <= maxDistance; distance += 1) {
		trace.push(new Map(furthest));
		for (let diagonal = -distance; diagonal <= distance; diagonal += 2) {
			const goDown =
				diagonal === -distance ||
				(diagonal !== distance && (furthest.get(diagonal - 1) ?? -1) < (furthest.get(diagonal + 1) ?? -1));
			let oldIndex = goDown ? (furthest.get(diagonal + 1) ?? 0) : (furthest.get(diagonal - 1) ?? 0) + 1;
			let newIndex = oldIndex - diagonal;
			while (oldIndex < oldLines.length && newIndex < newLines.length && oldLines[oldIndex] === newLines[newIndex]) {
				oldIndex += 1;
				newIndex += 1;
			}
			furthest.set(diagonal, oldIndex);
			if (oldIndex >= oldLines.length && newIndex >= newLines.length) {
				trace.push(new Map(furthest));
				return trace;
			}
		}
		furthest = new Map(furthest);
	}
	return null;
}

function backtrack(oldLines: string[], newLines: string[], trace: Map<number, number>[]): DiffLine[] {
	const result: DiffLine[] = [];
	let oldIndex = oldLines.length;
	let newIndex = newLines.length;
	for (let distance = trace.length - 2; distance >= 0; distance -= 1) {
		const furthest = trace[distance];
		const diagonal = oldIndex - newIndex;
		const goDown =
			diagonal === -distance ||
			(diagonal !== distance && (furthest.get(diagonal - 1) ?? -1) < (furthest.get(diagonal + 1) ?? -1));
		const previousDiagonal = goDown ? diagonal + 1 : diagonal - 1;
		const previousOld = furthest.get(previousDiagonal) ?? 0;
		const previousNew = previousOld - previousDiagonal;
		while (oldIndex > previousOld && newIndex > previousNew) {
			oldIndex -= 1;
			newIndex -= 1;
			result.push({ kind: 'same', text: oldLines[oldIndex], oldNumber: oldIndex + 1, newNumber: newIndex + 1 });
		}
		if (distance === 0) break;
		if (goDown) {
			newIndex -= 1;
			result.push({ kind: 'added', text: newLines[newIndex], oldNumber: null, newNumber: newIndex + 1 });
		} else {
			oldIndex -= 1;
			result.push({ kind: 'removed', text: oldLines[oldIndex], oldNumber: oldIndex + 1, newNumber: null });
		}
	}
	return result.reverse();
}

function wholeReplacement(oldLines: string[], newLines: string[]): DiffLine[] {
	return [
		...oldLines.map((text, index): DiffLine => ({ kind: 'removed', text, oldNumber: index + 1, newNumber: null })),
		...newLines.map((text, index): DiffLine => ({ kind: 'added', text, oldNumber: null, newNumber: index + 1 }))
	];
}

export function diffLines(oldText: string, newText: string): DiffLine[] {
	const oldLines = splitLines(oldText);
	const newLines = splitLines(newText);
	const trace = shortestEditTrace(oldLines, newLines);
	return trace ? backtrack(oldLines, newLines, trace) : wholeReplacement(oldLines, newLines);
}

export function diffStats(lines: DiffLine[]): DiffStats {
	let added = 0;
	let removed = 0;
	for (const line of lines) {
		if (line.kind === 'added') added += 1;
		if (line.kind === 'removed') removed += 1;
	}
	return { added, removed };
}
