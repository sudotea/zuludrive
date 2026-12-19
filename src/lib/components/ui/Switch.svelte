<script lang="ts">
	type Props = {
		checked: boolean;
		label: string;
		onchange: () => void;
	};

	let { checked, label, onchange }: Props = $props();
</script>

<button
	type="button"
	role="switch"
	aria-checked={checked}
	aria-label={label}
	class="relative h-5 w-9 shrink-0 rounded-sm transition-colors {checked ? 'bg-accent' : 'bg-line-strong'}"
	onclick={onchange}
>
	<span class="absolute top-0.5 left-0.5 size-4 rounded-sm bg-white shadow-sm transition-transform {checked ? 'translate-x-4' : ''}"></span>
</button>
