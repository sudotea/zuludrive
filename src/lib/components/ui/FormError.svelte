<script lang="ts">
	import IconCircleAlert from '~icons/ph/warning-circle';

	let { message }: { message: string } = $props();
</script>

<div
	role="alert"
	class="flex items-start gap-2 rounded-md border border-danger/30 bg-danger-soft px-3 py-2 text-danger"
>
	<IconCircleAlert class="mt-0.5 size-4 shrink-0" />
	<span>{message}</span>
</div>
