<script lang="ts">
	import IconCheck from '~icons/ph/check-bold';
	import IconMinus from '~icons/ph/minus-bold';

	type Props = {
		checked: boolean;
		indeterminate?: boolean;
		label: string;
		visible?: boolean;
		onchange: (event: MouseEvent) => void;
	};

	let { checked, indeterminate = false, label, visible = true, onchange }: Props = $props();

	function handleClick(event: MouseEvent) {
		event.stopPropagation();
		onchange(event);
	}
</script>

<button
	type="button"
	role="checkbox"
	aria-checked={indeterminate ? 'mixed' : checked}
	aria-label={label}
	class="flex size-4 shrink-0 items-center justify-center rounded-sm border transition-opacity {checked ||
	indeterminate
		? 'border-accent bg-accent text-accent-foreground opacity-100'
		: `border-line-strong bg-surface text-transparent hover:border-accent ${visible ? 'opacity-100' : 'opacity-0 group-hover:opacity-100 focus:opacity-100'}`}"
	onpointerdown={(event) => event.stopPropagation()}
	ondblclick={(event) => event.stopPropagation()}
	onclick={handleClick}
>
	{#if indeterminate}
		<IconMinus class="size-3" />
	{:else}
		<IconCheck class="size-3" />
	{/if}
</button>
