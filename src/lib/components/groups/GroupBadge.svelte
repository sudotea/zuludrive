<script lang="ts">
	import { groupIcon, swatch } from '$lib/groups/appearance';

	type Size = 'small' | 'large';

	let { icon, color, size = 'small' }: { icon: string; color: string; size?: Size } = $props();

	const Icon = $derived(groupIcon(icon));
	const hex = $derived(swatch(color));
	const sizeClasses: Record<Size, { box: string; glyph: string }> = {
		small: { box: 'size-8', glyph: 'size-4' },
		large: { box: 'size-11', glyph: 'size-6' }
	};
</script>

<span
	class="flex shrink-0 items-center justify-center rounded-md {sizeClasses[size].box}"
	style="background-color: color-mix(in srgb, {hex} 18%, transparent); color: {hex}"
	aria-hidden="true"
>
	<Icon class={sizeClasses[size].glyph} />
</span>
