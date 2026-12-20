<script lang="ts">
	import { onMount } from 'svelte';
	import IconArrowClockwise from '~icons/ph/arrow-clockwise';
	import IconCpu from '~icons/ph/cpu';
	import IconFiles from '~icons/ph/files';
	import IconHardDrive from '~icons/ph/hard-drive';
	import IconImage from '~icons/ph/image';
	import IconMemory from '~icons/ph/memory';
	import IconPlugs from '~icons/ph/plugs-connected';
	import IconTimer from '~icons/ph/timer';
	import IconTrend from '~icons/ph/trend-up';
	import { errorMessage } from '$lib/api/client';
	import { fetchPerformance, type Performance, type PerformancePoint, type PerformanceRange } from '$lib/api/admin';
	import { formatBytes, formatClockTime, formatDuration } from '$lib/format';
	import FormError from '$lib/components/ui/FormError.svelte';
	import Skeleton from '$lib/components/ui/Skeleton.svelte';
	import LineChart, { type ChartPoint } from './LineChart.svelte';
	import StatTile from './StatTile.svelte';

	const REFRESH_INTERVAL_MS = 30_000;
	const SMALLEST_SPEED_SCALE = 1000;
	const RANGES: { value: PerformanceRange; label: string }[] = [
		{ value: 'hour', label: '1H' },
		{ value: 'six_hours', label: '6H' },
		{ value: 'day', label: '24H' }
	];

	let range = $state<PerformanceRange>('hour');
	let performance = $state<Performance | null>(null);
	let loadError = $state('');
	let isRefreshing = $state(false);
	let isTableVisible = $state(false);

	async function load() {
		isRefreshing = true;
		try {
			performance = await fetchPerformance(range);
			loadError = '';
		} catch (error) {
			loadError = errorMessage(error);
		} finally {
			isRefreshing = false;
		}
	}

	onMount(() => {
		const timer = setInterval(load, REFRESH_INTERVAL_MS);
		return () => clearInterval(timer);
	});

	$effect(() => {
		range;
		load();
	});

	const current = $derived(performance?.current);
	const series = $derived(performance?.series ?? []);
	const perMinute = $derived(performance?.minutes_per_point ?? 1);

	function pointsOf(pick: (point: PerformancePoint) => number | null): ChartPoint[] {
		return series.map((point) => ({ time: point.started_at, value: pick(point) }));
	}

	function ratio(used: number | null | undefined, total: number | null | undefined): number | null {
		return used != null && total ? used / total : null;
	}

	const formatCount = (value: number) => (value >= 100 ? Math.round(value).toLocaleString() : value.toFixed(value < 10 ? 1 : 0));
	const formatMilliseconds = (value: number) => `${value < 10 ? value.toFixed(1) : Math.round(value)} ms`;
	const formatPercent = (value: number) => `${value.toFixed(value < 10 ? 1 : 0)}%`;
	const formatBytesValue = (value: number) => formatBytes(Math.round(value));
	const formatSpeed = (value: number) => `${formatBytesValue(value)}/s`;

	const latest = $derived(series.findLast((point) => point.requests > 0 || point.cpu_percent !== null));

	const latestNetwork = $derived(series.findLast((point) => point.network_sent_per_second != null));

	function networkHeadline(speed: number | null | undefined, total: number): string {
		return speed != null ? `${formatSpeed(speed)}, ${formatBytes(total)} total` : 'No data';
	}

	const charts = $derived([
		{
			title: `Requests per ${perMinute === 1 ? 'minute' : `${perMinute} minutes`}`,
			points: pointsOf((point) => point.requests),
			format: formatCount,
			headline: `${series.reduce((sum, point) => sum + point.requests, 0).toLocaleString()} total`
		},
		{
			title: 'Average response time',
			points: pointsOf((point) => point.average_latency_ms),
			format: formatMilliseconds,
			headline: latest?.average_latency_ms != null ? formatMilliseconds(latest.average_latency_ms) : 'No data'
		},
		{
			title: 'Server errors',
			points: pointsOf((point) => point.server_errors),
			format: formatCount,
			headline: `${series.reduce((sum, point) => sum + point.server_errors, 0).toLocaleString()} total`
		},
		{
			title: 'CPU used by ZuluDrive',
			points: pointsOf((point) => point.cpu_percent),
			format: formatPercent,
			headline: current?.cpu_percent != null ? formatPercent(current.cpu_percent) : 'No data'
		},
		{
			title: 'Memory used by ZuluDrive',
			points: pointsOf((point) => point.memory_bytes),
			format: formatBytesValue,
			headline: current?.process_memory_bytes != null ? formatBytes(current.process_memory_bytes) : 'No data'
		},
		{
			title: 'Sent by web requests',
			points: pointsOf((point) => point.bytes_sent),
			format: formatBytesValue,
			headline: formatBytes(series.reduce((sum, point) => sum + point.bytes_sent, 0))
		},
		{
			title: 'Network received',
			points: pointsOf((point) => point.network_received_per_second ?? null),
			format: formatSpeed,
			headline: networkHeadline(
				latestNetwork?.network_received_per_second,
				series.reduce((sum, point) => sum + point.network_received_bytes, 0)
			),
			minimumMax: SMALLEST_SPEED_SCALE
		},
		{
			title: 'Network sent',
			points: pointsOf((point) => point.network_sent_per_second ?? null),
			format: formatSpeed,
			headline: networkHeadline(
				latestNetwork?.network_sent_per_second,
				series.reduce((sum, point) => sum + point.network_sent_bytes, 0)
			),
			minimumMax: SMALLEST_SPEED_SCALE
		}
	]);
</script>

<div class="mb-4 flex flex-wrap items-center justify-between gap-2">
	<p class="text-xs text-ink-faint">Refreshes every 30 seconds. History is kept in memory for 24 hours and starts over when the server restarts.</p>
	<div class="flex items-center gap-1.5">
		<div class="flex rounded-md bg-subtle p-0.5" role="radiogroup" aria-label="Time range">
			{#each RANGES as option (option.value)}
				{@const isActive = range === option.value}
				<button
					type="button"
					role="radio"
					aria-checked={isActive}
					class="rounded-sm px-2.5 py-1 font-mono text-[12px] font-semibold {isActive
						? 'bg-surface text-accent shadow-[0_1px_2px_rgb(0_0_0/0.08)]'
						: 'text-ink-muted hover:text-ink'}"
					onclick={() => (range = option.value)}
				>
					{option.label}
				</button>
			{/each}
		</div>
		<button
			type="button"
			class="flex size-8 items-center justify-center rounded-md border border-line bg-surface text-ink-muted hover:bg-subtle hover:text-ink"
			aria-label="Refresh"
			title="Refresh"
			onclick={load}
		>
			<IconArrowClockwise class="size-4 {isRefreshing ? 'animate-spin' : ''}" />
		</button>
	</div>
</div>

{#if loadError}
	<FormError message={loadError} />
{/if}

{#if !current}
	<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
		{#each Array.from({ length: 8 }, (_, index) => index) as placeholder (placeholder)}
			<Skeleton class="h-28 rounded-md" />
		{/each}
	</div>
{:else}
	{@const machineUsed =
		current.system_memory_total_bytes != null && current.system_memory_available_bytes != null
			? current.system_memory_total_bytes - current.system_memory_available_bytes
			: null}
	{@const diskUsed =
		current.disk_total_bytes != null && current.disk_available_bytes != null
			? current.disk_total_bytes - current.disk_available_bytes
			: null}
	<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
		<StatTile icon={IconTimer} label="Uptime" value={formatDuration(current.uptime_seconds)} detail="Process {current.process_id}" />
		<StatTile
			icon={IconCpu}
			label="Server CPU"
			value={current.cpu_percent != null ? formatPercent(current.cpu_percent) : 'Unknown'}
			fraction={current.cpu_percent != null ? current.cpu_percent / 100 : null}
			detail="{current.cpu_cores} cores{current.thread_count ? `, ${current.thread_count} threads` : ''}"
		/>
		<StatTile
			icon={IconTrend}
			label="Load average"
			value={current.load_average ? current.load_average[0].toFixed(2) : 'Unknown'}
			fraction={current.load_average ? current.load_average[0] / current.cpu_cores : null}
			detail={current.load_average ? `5 min ${current.load_average[1].toFixed(2)}, 15 min ${current.load_average[2].toFixed(2)}` : ''}
		/>
		<StatTile
			icon={IconMemory}
			label="Server memory"
			value={current.process_memory_bytes != null ? formatBytes(current.process_memory_bytes) : 'Unknown'}
			fraction={ratio(machineUsed, current.system_memory_total_bytes)}
			detail={machineUsed != null && current.system_memory_total_bytes
				? `Machine: ${formatBytes(machineUsed)} of ${formatBytes(current.system_memory_total_bytes)} used`
				: ''}
		/>
		<StatTile
			icon={IconHardDrive}
			label="Disk"
			value={current.disk_available_bytes != null ? `${formatBytes(current.disk_available_bytes)} free` : 'Unknown'}
			fraction={ratio(diskUsed, current.disk_total_bytes)}
			detail={current.disk_total_bytes ? `${formatBytes(current.disk_total_bytes)} total at ${current.data_dir}` : ''}
		/>
		<StatTile
			icon={IconPlugs}
			label="Activity"
			value="{current.signed_in_sessions.toLocaleString()} signed in"
			detail="{current.requests_in_flight} other requests in progress, database {formatBytes(current.database_bytes)}"
		/>
		<StatTile
			icon={IconImage}
			label="Previews being made"
			value="{current.preview_renders_running} of {current.preview_render_slots}"
			fraction={current.preview_renders_running / current.preview_render_slots}
		/>
		<StatTile
			icon={IconFiles}
			label="Content"
			value="{current.file_count.toLocaleString()} files"
			detail="{current.user_count} users, {current.group_count} groups, {current.folder_count} folders ({formatBytes(current.stored_bytes)})"
		/>
	</div>

	<div class="mt-5 mb-2 flex items-center justify-between">
		<h2 class="text-[13px] font-semibold">History</h2>
		<button type="button" class="text-xs text-accent hover:underline" onclick={() => (isTableVisible = !isTableVisible)}>
			{isTableVisible ? 'Show charts' : 'Show as table'}
		</button>
	</div>

	{#if isTableVisible}
		<div class="overflow-x-auto rounded-md border border-line bg-surface">
			<table class="w-full text-left font-mono text-[11px] tabular-nums">
				<thead class="text-ink-faint">
					<tr>
						<th class="px-2.5 py-1.5 font-medium">Time</th>
						<th class="px-2.5 py-1.5 text-right font-medium">Requests</th>
						<th class="px-2.5 py-1.5 text-right font-medium">Avg time</th>
						<th class="px-2.5 py-1.5 text-right font-medium">Errors</th>
						<th class="px-2.5 py-1.5 text-right font-medium">CPU</th>
						<th class="px-2.5 py-1.5 text-right font-medium">Memory</th>
						<th class="px-2.5 py-1.5 text-right font-medium">Sent</th>
						<th class="px-2.5 py-1.5 text-right font-medium">Net in</th>
						<th class="px-2.5 py-1.5 text-right font-medium">Net out</th>
					</tr>
				</thead>
				<tbody>
					{#each [...series].reverse() as point (point.started_at)}
						<tr class="hover:bg-subtle">
							<td class="px-2.5 py-1">{formatClockTime(point.started_at)}</td>
							<td class="px-2.5 py-1 text-right">{point.requests}</td>
							<td class="px-2.5 py-1 text-right">{point.average_latency_ms != null ? formatMilliseconds(point.average_latency_ms) : '-'}</td>
							<td class="px-2.5 py-1 text-right">{point.server_errors}</td>
							<td class="px-2.5 py-1 text-right">{point.cpu_percent != null ? formatPercent(point.cpu_percent) : '-'}</td>
							<td class="px-2.5 py-1 text-right">{point.memory_bytes != null ? formatBytes(point.memory_bytes) : '-'}</td>
							<td class="px-2.5 py-1 text-right">{formatBytes(point.bytes_sent)}</td>
							<td class="px-2.5 py-1 text-right">{point.network_received_per_second != null ? formatSpeed(point.network_received_per_second) : '-'}</td>
							<td class="px-2.5 py-1 text-right">{point.network_sent_per_second != null ? formatSpeed(point.network_sent_per_second) : '-'}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	{:else}
		<p class="mb-2 text-xs text-ink-faint">
			Network counts all traffic, including SFTP, zip downloads and S3 storage. In Docker it covers ZuluDrive's container only; without Docker it
			covers the whole machine.
		</p>
		<div class="grid grid-cols-1 gap-3 lg:grid-cols-2">
			{#each charts as chart (chart.title)}
				<LineChart
					title={chart.title}
					points={chart.points}
					formatValue={chart.format}
					formatTime={formatClockTime}
					headline={chart.headline}
					minimumMax={chart.minimumMax}
				/>
			{/each}
		</div>
	{/if}
{/if}
