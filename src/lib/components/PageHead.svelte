<script lang="ts">
	import { onMount } from 'svelte';
	import { site } from '$lib/stores/site.svelte';

	type Props = {
		title?: string;
		description?: string;
	};

	let { title, description }: Props = $props();

	onMount(() => site.load());

	const fullTitle = $derived(title ? `${title} - ${site.name}` : site.name);
	const fullDescription = $derived(description ?? `Your files on ${site.name}`);
</script>

<svelte:head>
	<title>{fullTitle}</title>
	<meta name="description" content={fullDescription} />
	<meta name="robots" content="noindex, nofollow" />
	<meta property="og:type" content="website" />
	<meta property="og:site_name" content={site.name} />
	<meta property="og:title" content={title ?? site.name} />
	<meta property="og:description" content={fullDescription} />
	<meta name="twitter:card" content="summary" />
</svelte:head>
