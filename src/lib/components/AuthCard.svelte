<script lang="ts">
	import type { Snippet } from 'svelte';
	import { onMount } from 'svelte';
	import { site } from '$lib/stores/site.svelte';
	import Logo from './Logo.svelte';
	import ThemeToggle from './ThemeToggle.svelte';

	let { title, description, children }: { title: string; description?: string; children: Snippet } =
		$props();

	onMount(() => site.load());
</script>

<div class="fixed top-3 right-3">
	<ThemeToggle />
</div>

<main class="flex min-h-dvh items-center justify-center bg-sidebar p-4">
	<div class="w-full max-w-sm">
		<div class="mb-6 flex flex-col items-center gap-2">
			<Logo size="large" />
			{#if site.isCustomName}
				<p class="text-sm font-medium text-ink-muted">{site.name}</p>
			{/if}
		</div>

		<section class="rounded-md border border-line bg-surface p-6 shadow-menu">
			<header class="mb-5">
				<h1 class="text-lg font-semibold tracking-tight">{title}</h1>
				{#if description}
					<p class="mt-1 text-ink-muted">{description}</p>
				{/if}
			</header>
			{@render children()}
		</section>
	</div>
</main>
