<script lang="ts">
	import type { DiffLine } from '$lib/files/line-diff';

	type Props = {
		lines: DiffLine[];
		showAllLines: boolean;
	};

	type Block = { kind: 'line'; line: DiffLine } | { kind: 'hidden'; count: number };

	let { lines, showAllLines }: Props = $props();

	const CONTEXT_LINES = 3;

	const blocks = $derived.by((): Block[] => {
		if (showAllLines) return lines.map((line) => ({ kind: 'line', line }));
		const isNearChange = lines.map(() => false);
		lines.forEach((line, index) => {
			if (line.kind === 'same') return;
			const start = Math.max(0, index - CONTEXT_LINES);
			const end = Math.min(lines.length - 1, index + CONTEXT_LINES);
			for (let near = start; near <= end; near += 1) isNearChange[near] = true;
		});
		const result: Block[] = [];
		lines.forEach((line, index) => {
			if (isNearChange[index]) {
				result.push({ kind: 'line', line });
				return;
			}
			const last = result.at(-1);
			if (last?.kind === 'hidden') last.count += 1;
			else result.push({ kind: 'hidden', count: 1 });
		});
		return result;
	});

	const ROW_CLASSES: Record<DiffLine['kind'], string> = {
		same: '',
		added: 'bg-success/10',
		removed: 'bg-danger/10'
	};

	const SIGNS: Record<DiffLine['kind'], string> = { same: '', added: '+', removed: '-' };
	const SIGN_CLASSES: Record<DiffLine['kind'], string> = { same: '', added: 'text-success', removed: 'text-danger' };
</script>

<div class="overflow-hidden rounded-md border border-line bg-surface font-mono text-[12px]" translate="no">
	{#each blocks as block, index (index)}
		{#if block.kind === 'hidden'}
			<div class="bg-subtle/60 px-4 py-1 text-[11px] text-ink-faint">
				{block.count} unchanged {block.count === 1 ? 'line' : 'lines'}
			</div>
		{:else}
			<div class="grid grid-cols-[2.25rem_2.25rem_1rem_minmax(0,1fr)] sm:grid-cols-[3rem_3rem_1.25rem_minmax(0,1fr)] {ROW_CLASSES[block.line.kind]}">
				<span class="px-2 py-0.5 text-right text-ink-faint select-none">{block.line.oldNumber ?? ''}</span>
				<span class="px-2 py-0.5 text-right text-ink-faint select-none">{block.line.newNumber ?? ''}</span>
				<span class="py-0.5 select-none {SIGN_CLASSES[block.line.kind]}">{SIGNS[block.line.kind]}</span>
				<span class="py-0.5 pr-4 break-words whitespace-pre-wrap {block.line.kind === 'removed' ? 'text-ink-muted' : 'text-ink'}"
					>{block.line.text || ' '}</span
				>
			</div>
		{/if}
	{/each}
</div>
