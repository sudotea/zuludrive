<script lang="ts">
	let { class: className = '' }: { class?: string } = $props();

	const roundingClass = $derived(className.includes('rounded') ? '' : 'rounded-sm');
</script>

<div class="bg-subtle motion-safe:animate-pulse {roundingClass} {className}" aria-hidden="true"></div>
