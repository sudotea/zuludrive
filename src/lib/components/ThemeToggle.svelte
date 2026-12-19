<script lang="ts">
	import IconMoon from '~icons/ph/moon';
	import IconSun from '~icons/ph/sun';
	import { preferences } from '$lib/stores/preferences.svelte';
</script>

<button
	type="button"
	class="rounded-md p-1.5 text-ink-muted hover:bg-subtle hover:text-ink"
	aria-label={preferences.isDark ? 'Switch to light mode' : 'Switch to dark mode'}
	title={preferences.isDark ? 'Light mode' : 'Dark mode'}
	onclick={() => preferences.toggleTheme()}
>
	{#if preferences.isDark}
		<IconSun class="size-4" />
	{:else}
		<IconMoon class="size-4" />
	{/if}
</button>
