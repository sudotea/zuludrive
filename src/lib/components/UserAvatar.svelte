<script lang="ts">
	type Size = 'tiny' | 'small' | 'medium' | 'large';

	type Props = {
		name: string;
		avatarUrl?: string | null;
		size?: Size;
	};

	let { name, avatarUrl = null, size = 'small' }: Props = $props();

	const sizeClasses: Record<Size, string> = {
		tiny: 'size-5 text-[9px]',
		small: 'size-7 text-[11px]',
		medium: 'size-9 text-sm',
		large: 'size-16 text-xl'
	};

	const initials = $derived(
		name
			.split(/\s+/)
			.filter(Boolean)
			.slice(0, 2)
			.map((word) => word[0]?.toUpperCase() ?? '')
			.join('') || '?'
	);
</script>

{#if avatarUrl}
	<img src={avatarUrl} alt="" class="{sizeClasses[size]} shrink-0 rounded-full object-cover" />
{:else}
	<span
		class="flex {sizeClasses[size]} shrink-0 items-center justify-center rounded-full bg-accent font-semibold text-accent-foreground"
		aria-hidden="true"
	>
		{initials}
	</span>
{/if}
