<script lang="ts">
	import { page } from '$app/state';
	import SharePage from '$lib/components/share/SharePage.svelte';

	const token = $derived(page.params.token ?? '');
</script>

<SharePage {token} />
