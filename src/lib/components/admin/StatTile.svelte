<script lang="ts">
	import type { IconComponent } from '$lib/files/menu';

	type Props = {
		icon: IconComponent;
		label: string;
		value: string;
		detail?: string;
		fraction?: number | null;
	};

	let { icon: Icon, label, value, detail = '', fraction = null }: Props = $props();

	const percent = $derived(fraction === null ? null : Math.round(Math.min(1, Math.max(0, fraction)) * 100));
</script>

<div class="flex flex-col rounded-md border border-line bg-surface p-4">
	<p class="flex items-center gap-1.5 text-xs text-ink-muted">
		<Icon class="size-4 shrink-0 text-ink-faint" />
		{label}
	</p>
	<p class="mt-1 font-mono text-xl font-semibold tracking-tight tabular-nums">{value}</p>
	{#if percent !== null}
		<div
			class="mt-2 h-1.5 overflow-hidden rounded-sm bg-subtle"
			role="meter"
			aria-label={label}
			aria-valuemin={0}
			aria-valuemax={100}
			aria-valuenow={percent}
		>
			<div class="h-full rounded-sm bg-accent" style="width: {percent}%"></div>
		</div>
	{/if}
	{#if detail}
		<p class="mt-2 truncate text-[11px] text-ink-faint">{detail}</p>
	{/if}
</div>
