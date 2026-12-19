<script lang="ts">
	import type { HTMLButtonAttributes } from 'svelte/elements';

	type Variant = 'primary' | 'secondary' | 'ghost' | 'danger';

	type Props = HTMLButtonAttributes & {
		variant?: Variant;
	};

	let { variant = 'secondary', class: className = '', children, ...rest }: Props = $props();

	const variantClasses: Record<Variant, string> = {
		primary: 'border-transparent bg-accent text-accent-foreground hover:bg-accent-hover',
		secondary: 'border-line bg-surface text-ink hover:border-line-strong hover:bg-subtle',
		ghost: 'border-transparent text-ink-muted hover:bg-subtle hover:text-ink',
		danger: 'border-transparent bg-danger text-white hover:opacity-90'
	};
</script>

<button
	class="inline-flex h-7 items-center justify-center gap-1.5 rounded-md border px-2.5 text-[13px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent disabled:cursor-not-allowed disabled:opacity-50 {variantClasses[
		variant
	]} {className}"
	{...rest}
>
	{@render children?.()}
</button>
