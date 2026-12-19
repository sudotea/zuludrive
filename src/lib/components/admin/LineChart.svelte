<script lang="ts" module>
	export type ChartPoint = { time: number; value: number | null };
</script>

<script lang="ts">
	type Props = {
		title: string;
		points: ChartPoint[];
		formatValue: (value: number) => string;
		formatTime: (time: number) => string;
		headline: string;
		minimumMax?: number;
	};

	let { title, points, formatValue, formatTime, headline, minimumMax = 1 }: Props = $props();

	const PLOT_HEIGHT = 112;
	const TOP_PADDING = 6;
	const GRID_FRACTIONS = [0, 0.5, 1];

	let width = $state(0);
	let hoverIndex = $state<number | null>(null);

	function niceCeiling(value: number): number {
		if (value <= 0) return minimumMax;
		const magnitude = 10 ** Math.floor(Math.log10(value));
		const step = [1, 2, 2.5, 5, 10].find((multiplier) => multiplier * magnitude >= value) ?? 10;
		return Math.max(step * magnitude, minimumMax);
	}

	const maxValue = $derived(niceCeiling(Math.max(0, ...points.map((point) => point.value ?? 0))));
	const step = $derived(points.length > 1 ? width / (points.length - 1) : 0);

	function xAt(index: number): number {
		return index * step;
	}

	function yAt(value: number): number {
		return TOP_PADDING + (1 - value / maxValue) * (PLOT_HEIGHT - TOP_PADDING);
	}

	const segments = $derived.by(() => {
		const result: { index: number; value: number }[][] = [];
		let current: { index: number; value: number }[] = [];
		points.forEach((point, index) => {
			if (point.value === null) {
				if (current.length) result.push(current);
				current = [];
			} else {
				current.push({ index, value: point.value });
			}
		});
		if (current.length) result.push(current);
		return result;
	});

	function linePath(segment: { index: number; value: number }[]): string {
		return segment.map((point, order) => `${order === 0 ? 'M' : 'L'}${xAt(point.index)},${yAt(point.value)}`).join(' ');
	}

	function areaPath(segment: { index: number; value: number }[]): string {
		const first = segment[0];
		const last = segment[segment.length - 1];
		return `${linePath(segment)} L${xAt(last.index)},${PLOT_HEIGHT} L${xAt(first.index)},${PLOT_HEIGHT} Z`;
	}

	function handlePointerMove(event: PointerEvent) {
		const bounds = (event.currentTarget as SVGElement).getBoundingClientRect();
		if (!step) return;
		hoverIndex = Math.min(points.length - 1, Math.max(0, Math.round((event.clientX - bounds.left) / step)));
	}

	const hovered = $derived(hoverIndex === null ? null : points[hoverIndex]);
	const tooltipOnLeft = $derived(hoverIndex !== null && xAt(hoverIndex) > width * 0.65);
	const middleIndex = $derived(Math.floor((points.length - 1) / 2));
</script>

<section class="rounded-md border border-line bg-surface p-4" aria-label={title}>
	<header class="mb-2 flex items-baseline justify-between gap-2">
		<h3 class="text-xs text-ink-muted">{title}</h3>
		<p class="font-mono text-[13px] font-semibold tabular-nums">{headline}</p>
	</header>

	<div class="relative" bind:clientWidth={width}>
		{#if width > 0}
			<svg
				{width}
				height={PLOT_HEIGHT}
				class="block overflow-visible"
				role="img"
				aria-label="{title} over time, highest {formatValue(maxValue)}"
				onpointermove={handlePointerMove}
				onpointerleave={() => (hoverIndex = null)}
			>
				{#each GRID_FRACTIONS as fraction (fraction)}
					<line
						x1="0"
						x2={width}
						y1={yAt(maxValue * fraction)}
						y2={yAt(maxValue * fraction)}
						class="stroke-line"
						stroke-width="1"
						stroke-dasharray={fraction === 0 ? '' : '2 3'}
					/>
				{/each}
				{#each segments as segment, segmentIndex (segmentIndex)}
					<path d={areaPath(segment)} class="fill-accent/10" />
					<path d={linePath(segment)} class="stroke-accent" fill="none" stroke-width="2" stroke-linejoin="round" stroke-linecap="round" />
				{/each}
				{#if hovered && hoverIndex !== null}
					<line x1={xAt(hoverIndex)} x2={xAt(hoverIndex)} y1="0" y2={PLOT_HEIGHT} class="stroke-ink-faint" stroke-width="1" />
					{#if hovered.value !== null}
						<circle cx={xAt(hoverIndex)} cy={yAt(hovered.value)} r="4" class="fill-accent stroke-surface" stroke-width="2" />
					{/if}
				{/if}
				<rect x="0" y="0" {width} height={PLOT_HEIGHT} fill="transparent" />
			</svg>

			<span class="pointer-events-none absolute top-0 left-1 font-mono text-[10px] text-ink-faint">{formatValue(maxValue)}</span>

			{#if hovered && hoverIndex !== null}
				<div
					class="pointer-events-none absolute top-1 z-10 rounded-sm border border-line bg-surface px-2 py-1 shadow-menu"
					style={tooltipOnLeft ? `right: ${width - xAt(hoverIndex) + 8}px` : `left: ${xAt(hoverIndex) + 8}px`}
				>
					<p class="font-mono text-[10px] whitespace-nowrap text-ink-faint">{formatTime(hovered.time)}</p>
					<p class="font-mono text-[12px] font-semibold whitespace-nowrap tabular-nums">
						{hovered.value === null ? 'No data' : formatValue(hovered.value)}
					</p>
				</div>
			{/if}
		{/if}
	</div>

	{#if points.length > 0}
		<div class="mt-1 flex justify-between font-mono text-[10px] text-ink-faint">
			<span>{formatTime(points[0].time)}</span>
			<span class="hidden sm:inline">{formatTime(points[middleIndex].time)}</span>
			<span>{formatTime(points[points.length - 1].time)}</span>
		</div>
	{/if}
</section>
